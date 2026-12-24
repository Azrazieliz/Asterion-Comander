//! A source-bound compositional integer recurrence grammar. The parser binds
//! arbitrary names against the original declaration, rather than selecting
//! a domain engine or directly substituting one fixed expression shape.
use serde::{Deserialize,Serialize};
use serde_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet};

#[derive(Clone,Debug,Serialize,Deserialize)]
#[serde(tag="kind",rename_all="camelCase")]
pub(super) enum Formula {
 Local,
 Literal{value:i64},
 Aggregate{operator:String,#[serde(default,skip_serializing_if="Option::is_none")] empty:Option<i64>},
 Binary{operator:String,left:Box<Formula>,right:Box<Formula>},
}
pub(super) fn tokens(text:&str)->Vec<String>{
 let mut out=vec![];let mut word=String::new();let mut chars=text.chars().peekable();
 while let Some(c)=chars.next(){
  if c.is_alphanumeric()||c=='_'||(c=='-'&&word.chars().last().is_some_and(|x|x.is_alphabetic())&&chars.peek().is_some_and(|x|x.is_alphabetic())){word.extend(c.to_lowercase());}
  else{if !word.is_empty(){out.push(std::mem::take(&mut word));}if matches!(c,'('|')'|'+'|'-'|'*'|'='){out.push(c.to_string());}}
 }
 if !word.is_empty(){out.push(word);}out
}
fn named(s:&str)->bool{s.chars().next().is_some_and(|c|c.is_alphabetic())&&s.chars().all(|c|c.is_alphanumeric()||c=='_'||c=='-')}
fn scalar(s:&str)->Option<i64>{match s{"zero"=>Some(0),"one"=>Some(1),_=>s.parse().ok()}}
fn signed_scalar(w:&[&str])->Option<i64>{match w{[v]=>scalar(v),["-"|"negative",v]=>format!("-{v}").parse().ok().or_else(||scalar(v)?.checked_neg()),_=>None}}
struct Parser<'a>{words:&'a[String],at:usize,local:&'a str,result:&'a str,deps:&'a str,bounds:&'a BTreeMap<String,InferredBound>,used_bounds:BTreeSet<String>}
impl<'a> Parser<'a>{
 fn peek(&self)->&str{self.words.get(self.at).map(String::as_str).unwrap_or("")}
 fn take(&mut self,word:&str)->bool{if self.peek()==word{self.at+=1;true}else{false}}
 fn skip_articles(&mut self){while matches!(self.peek(),"a"|"an"|"the"|"its"|"their"){self.at+=1;}}
 fn primary(&mut self)->Option<Formula>{
  self.skip_articles();
  if self.take("("){let r=self.sum()?;if !self.take(")"){return None;}return Some(r);}
  if self.take("-")||self.take("negative"){if let Some(value)=signed_scalar(&["-",self.peek()]){self.at+=1;return Some(Formula::Literal{value});}let right=self.primary()?;return Some(Formula::Binary{operator:"sub".into(),left:Box::new(Formula::Literal{value:0}),right:Box::new(right)});}
  let token=self.peek().to_owned();if token.is_empty(){return None;}self.at+=1;
  if token==self.local{return Some(Formula::Local);}
  if let Some(bound)=self.bounds.get(&token){
   if bound.recursive_result!=self.result||bound.dependency_field!=self.deps{return None;}
   self.used_bounds.insert(token);return Some(Formula::Aggregate{operator:bound.derived_operator.clone(),empty:Some(bound.empty)});
  }
  if let Some(value)=scalar(&token){return Some(Formula::Literal{value});}
  let operator=match token.as_str(){"maximum"|"max"=>"maximum","minimum"|"min"=>"minimum","sum"=>"sum",_=>return None};
  self.take("of");self.skip_articles();let result=self.result;if !self.take(result){return None;}
  if !matches!(self.peek(),"over"|"among"|"across"|"from"){return None;}self.at+=1;self.skip_articles();
  let deps=self.deps;if !self.take(deps){return None;}Some(Formula::Aggregate{operator:operator.into(),empty:None})
 }
 fn product(&mut self)->Option<Formula>{let mut left=self.primary()?;
  loop{if self.take("times")||self.take("*"){}else if self.take("multiplied"){if !self.take("by"){return None;}}else{break;}
   left=Formula::Binary{operator:"mul".into(),left:Box::new(left),right:Box::new(self.primary()?)};
  }Some(left)
 }
 fn sum(&mut self)->Option<Formula>{let mut left=self.product()?;loop{let operator=if self.take("plus")||self.take("+"){"add"}else if self.take("minus")||self.take("-"){"sub"}else{break;};
  left=Formula::Binary{operator:operator.into(),left:Box::new(left),right:Box::new(self.product()?)};
 }Some(left)}
}
pub(super) fn declaration(text:&str)->Option<(String,String,String)>{
 let w=tokens(text);let ww=w.iter().map(String::as_str).filter(|x|!matches!(*x,"a"|"an"|"the")).collect::<Vec<_>>();
 if ww.len()!=6||!matches!(ww[0],"each"|"every")||!matches!(ww[2],"has"|"contains"|"stores")||ww[4]!="and"||![ww[1],ww[3],ww[5]].iter().all(|s|named(s)){return None;}
 Some((ww[1].into(),ww[3].into(),ww[5].into()))
}
pub(super) fn empty_for(text:&str,deps:&str,role:&str)->Option<i64>{
 let w=tokens(text);let w=w.iter().map(String::as_str).collect::<Vec<_>>();
 let after=if w.starts_with(&["if","there","are","no",deps,"use"]){&w[6..]}else if w.starts_with(&["when",deps,"are","empty","use"]){&w[5..]}else{return None;};
 for suffix in [&["for","the",role,"value"][..],&["for","the",role][..],&["as","the",role,"value"][..],&["as","the",role][..]]{
  if after.ends_with(suffix){return signed_scalar(&after[..after.len()-suffix.len()]);}
 }None
}
pub(super) fn separate_empty(text:&str,deps:&str)->Option<i64>{empty_for(text,deps,"aggregate")}
#[derive(Clone,Debug,Serialize,Deserialize)]
#[serde(rename_all="camelCase")]
pub(super) struct InferredBound{
 pub symbol:String,pub recursive_result:String,pub dependency_field:String,pub inequality:String,pub optimization:String,
 pub empty:i64,pub derived_operator:String,pub source_clause_ids:Vec<String>,
}
pub(super) fn inequality(text:&str,deps:&str)->Option<(String,String,String)>{
 let t=tokens(text);let mut w=t.iter().map(String::as_str).collect::<Vec<_>>();
 if w.first()==Some(&"the"){w.remove(0);}let symbol=*w.first()?;if !named(symbol){return None;}let mut at=1;
 if w.get(at..at+2)==Some(&["must","be"][..]){at+=2;}else if w.get(at)==Some(&"is"){at+=1;}else{return None;}
 let (operation,advance)=if w.get(at..at+2)==Some(&["at","least"][..]){("lower",2)}else if w.get(at..at+2)==Some(&["at","most"][..]){("upper",2)}
 else if w.get(at..at+3)==Some(&["no","less","than"][..]){("lower",3)}else if w.get(at..at+3)==Some(&["no","greater","than"][..]){("upper",3)}else{return None;};
 at+=advance;if !matches!(w.get(at),Some(&"each"|&"every"|&"all")){return None;}at+=1;
 let result=*w.get(at)?;if !named(result){return None;}at+=1;
 if !matches!(w.get(at),Some(&"over"|&"among"|&"of"|&"from")){return None;}at+=1;
 if matches!(w.get(at),Some(&"its"|&"the"|&"their")){at+=1;}
 if w.get(at)!=Some(&deps)||at+1!=w.len(){return None;}Some((symbol.into(),result.into(),operation.into()))
}
pub(super) fn optimization(text:&str)->Option<(String,String)>{
 let t=tokens(text);let w=t.iter().map(String::as_str).filter(|v|*v!="the").collect::<Vec<_>>();
 if w.len()!=4||!matches!(w[0],"choose"|"use"|"select")||!matches!(w[2],"valid"|"possible"|"feasible")||!named(w[3]){return None;}
 let op=match w[1]{"smallest"|"minimum"=>"minimum","largest"|"maximum"=>"maximum",_=>return None};
 Some((w[3].into(),op.into()))
}
impl InferredBound{
 pub(super) fn construct(symbol:String,result:String,deps:String,inequality:String,optimization:String,empty:i64,source_clause_ids:Vec<String>)->Option<Self>{
  // Eliminate an original scalar inequality optimization by deriving the
  // extremal feasible dependency value. This does not depend on the names
  // or domain of the original application.
  let op=match (inequality.as_str(),optimization.as_str()){("lower","minimum")=>"maximum",("upper","maximum")=>"minimum",_=>return None};
  Some(Self{symbol,recursive_result:result,dependency_field:deps,inequality,optimization,empty,derived_operator:op.into(),source_clause_ids})
 }
 pub(super) fn prospective_proof(&self,values:&[i64])->Result<Value,String>{
  if values.is_empty(){return Ok(json!({"symbol":self.symbol,"emptyOriginalRequirement":true,"chosen":self.empty,"proved":true}));}
  let optimum=if self.derived_operator=="maximum"{*values.iter().max().unwrap()}else{*values.iter().min().unwrap()};
  // Independently check the original bounds and the immediate better integer.
  // Monotonic feasibility then rules out every more extreme candidate.
  let feasible=|candidate:i64|values.iter().all(|v|if self.inequality=="lower"{candidate>=*v}else{candidate<=*v});
  let better=if self.optimization=="minimum"{optimum.checked_sub(1)}else{optimum.checked_add(1)};
  let proved=feasible(optimum)&&better.is_none_or(|v|!feasible(v));
  if !proved{return Err("E_PROOF: original integer extremal dependency bound not established".into());}
  Ok(json!({"symbol":self.symbol,"chosen":optimum,"allOriginalInequalitiesSatisfied":true,"strictlyBetterIntegerRejectedOrOutsideSignedDomain":true,"proved":true,"sourceClauseIds":self.source_clause_ids}))
 }
}
pub(super) fn derive(text:&str,entity:&str,local:&str,deps:&str,other_empty:Option<i64>,bounds:&BTreeMap<String,InferredBound>)->Option<(String,Formula,i64)>{
 let words=tokens(text);let w=words.iter().map(String::as_str).collect::<Vec<_>>();
 let (result,start)=if w.len()>=4&&matches!(w[0],"derive"|"compute"|"calculate")&&matches!(w[2],"as"|"equals"|"="){(w[1],3)}
 else{
  let eq=w.iter().position(|v|matches!(*v,"equals"|"="))?;
  let mut subject=&w[..eq];if subject.first().is_some_and(|x|matches!(*x,"a"|"an"|"the")){subject=&subject[1..];}
  if subject.len()==3&&subject[0]==entity&&subject[1]=="s"{subject=&subject[2..];}
  if subject.len()!=1{return None;}(subject[0],eq+1)
 };
 if !named(result)||[local,deps,"id"].contains(&result){return None;}
 let mut end=words.len();let inline_empty=if let Some(at)=w.windows(2).rposition(|v|v==["with","empty"]){let v=signed_scalar(&w[at+2..])?;end=at;Some(v)}else{None};
 let global_empty=match(inline_empty,other_empty){(Some(a),Some(b))if a!=b=>return None,(Some(a),_)=>Some(a),(_,Some(b))=>Some(b),_=>None};
 if end<=start{return None;}let mut p=Parser{words:&words[start..end],at:0,local,result,deps,bounds,used_bounds:BTreeSet::new()};let formula=p.sum()?;
 if p.at!=p.words.len()||formula.aggregates().is_empty()||p.used_bounds.len()!=bounds.len(){return None;}
 if formula.requires_global_empty()&&global_empty.is_none(){return None;}
 let empty=global_empty.or_else(||bounds.values().next().map(|b|b.empty))?;
 Some((result.into(),formula,empty))
}
fn c(v:Value)->Value{json!({"op":"const","value":v})}fn v(name:&str)->Value{json!({"op":"var","name":name})}
fn cmp(op:&str,a:Value,b:Value)->Value{json!({"op":"compare","operator":op,"args":[a,b]})}
fn iff(a:Value,b:Value,d:Value)->Value{json!({"op":"if","condition":a,"then":b,"else":d})}
fn int(op:&str,a:Value,b:Value)->Value{json!({"op":"integer","operator":op,"args":[a,b]})}
fn reduction(operator:&str,empty:i64)->Value{
 let values=json!({"op":"input","path":"/problem/dependencyValues"});
 let (init,body)=if operator=="sum"{(c(json!(0)),int("add",v("acc"),v("dependency")))}
 else{(c(Value::Null),iff(cmp("eq",v("acc"),c(Value::Null)),v("dependency"),iff(cmp(if operator=="maximum"{"gt"}else{"lt"},v("dependency"),v("acc")),v("dependency"),v("acc"))))};
 let nonempty=json!({"op":"fold","value":values,"initial":init,"itemName":"dependency","indexName":"ordinal","accumulatorName":"acc","body":body});
 iff(cmp("eq",json!({"op":"length","value":values}),c(json!(0))),c(json!(empty)),nonempty)
}
impl Formula{
 pub(super) fn legacy(arithmetic:&str,aggregate:&str)->Self{Self::Binary{operator:arithmetic.into(),left:Box::new(Self::Local),right:Box::new(Self::Aggregate{operator:aggregate.into(),empty:None})}}
 pub(super) fn arithmetic(&self)->&str{match self{Self::Binary{operator,..}=>operator,_=>"none"}}
 pub(super) fn aggregates(&self)->BTreeSet<String>{let mut out=BTreeSet::new();match self{Self::Aggregate{operator,..}=>{out.insert(operator.clone());},Self::Binary{left,right,..}=>{out.extend(left.aggregates());out.extend(right.aggregates());},_=>{}}out}
 pub(super) fn requires_global_empty(&self)->bool{match self{Self::Aggregate{empty,..}=>empty.is_none(),Self::Binary{left,right,..}=>left.requires_global_empty()||right.requires_global_empty(),_=>false}}
 pub(super) fn lower(&self,empty:i64)->Value{match self{
  Self::Local=>json!({"op":"input","path":"/problem/local"}),Self::Literal{value}=>c(json!(value)),
  Self::Aggregate{operator,empty:own}=>reduction(operator,own.unwrap_or(empty)),Self::Binary{operator,left,right}=>int(operator,left.lower(empty),right.lower(empty))
 }}
 pub(super) fn evaluate(&self,local:i64,values:&[i64],empty:i64)->Result<i64,String>{match self{
  Self::Local=>Ok(local),Self::Literal{value}=>Ok(*value),Self::Aggregate{operator,empty:own}=>if values.is_empty(){Ok(own.unwrap_or(empty))}else{match operator.as_str(){
    "sum"=>values.iter().try_fold(0i64,|acc,&v|acc.checked_add(v)).ok_or("E_NUMERIC: original sum overflow".into()),
    "maximum"=>Ok(*values.iter().max().unwrap()),"minimum"=>Ok(*values.iter().min().unwrap()),_=>Err("E_TYPE: original aggregate".into())
  }},
  Self::Binary{operator,left,right}=>{let a=left.evaluate(local,values,empty)?;let b=right.evaluate(local,values,empty)?;match operator.as_str(){"add"=>a.checked_add(b),"sub"=>a.checked_sub(b),"mul"=>a.checked_mul(b),_=>None}.ok_or("E_NUMERIC: original recurrence overflow".into())}
 }}
}
