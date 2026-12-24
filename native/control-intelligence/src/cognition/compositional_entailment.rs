//! Source-grounded controlled-language reasoning. This does not claim that
//! arbitrary English is a formal sentence or that differently named atoms
//! are unrelated in the world. Exact finite factors implement Boolean
//! composition, nonnegative integer cardinalities, and temporal precedence.
use super::factor_graph::{self, Factor, Maximum};
use serde::Serialize;
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};
use std::cmp::Ordering as CmpOrdering;
use std::sync::atomic::{AtomicBool, Ordering};
#[derive(Clone, Debug, Serialize)]
#[serde(tag="kind",rename_all="kebab-case")]
enum Expr {
    Atom { subject:String, copula:String, predicate:String },
    Count { property:String, comparison:Comparison, number:Decimal },
    Before { earlier:String, later:String },
    Not { operand:Box<Expr> },
    Binary { operator:Logical, left:Box<Expr>, right:Box<Expr> },
}
#[derive(Clone,Copy,Debug,Serialize)] #[serde(rename_all="kebab-case")]
enum Logical { And, Or, Implies }
#[derive(Clone,Copy,Debug,Serialize)] #[serde(rename_all="kebab-case")]
enum Comparison { AtLeast, AtMost, Exactly }
/// Canonical nonnegative decimal identity, ordered numerically without an
/// arbitrary machine-integer upper bound. Only threshold boundaries enter
/// the finite domain; sizes of represented numbers are not domain extents.
#[derive(Clone,Debug,Eq,PartialEq,Serialize)]
#[serde(transparent)]
struct Decimal(String);
impl Ord for Decimal{fn cmp(&self,o:&Self)->CmpOrdering{self.0.len().cmp(&o.0.len()).then_with(||self.0.cmp(&o.0))}}
impl PartialOrd for Decimal{fn partial_cmp(&self,o:&Self)->Option<CmpOrdering>{Some(self.cmp(o))}}
impl Decimal{
 fn parse(s:&str)->Result<Self,String>{if s.is_empty()||!s.bytes().all(|b|b.is_ascii_digit()){return Err("cardinality requires an explicit nonnegative integer".into())}let t=s.trim_start_matches('0');Ok(Self(if t.is_empty(){"0".into()}else{t.into()}))}
 fn zero()->Self{Self("0".into())}
 fn next(&self)->Self{let mut b=self.0.as_bytes().to_vec();for d in b.iter_mut().rev(){if *d<b'9'{*d+=1;return Self(String::from_utf8(b).unwrap())}*d=b'0';}b.insert(0,b'1');Self(String::from_utf8(b).unwrap())}
 fn prior(&self)->Option<Self>{if *self==Self::zero(){return None}let mut b=self.0.as_bytes().to_vec();for d in b.iter_mut().rev(){if *d>b'0'{*d-=1;break}*d=b'9';}Self::parse(std::str::from_utf8(&b).unwrap()).ok()}
}
fn not(e:Expr)->Expr{Expr::Not{operand:Box::new(e)}}
fn norm(s:&str)->String{s.trim().trim_end_matches('.').split_whitespace().map(str::to_lowercase).collect::<Vec<_>>().join(" ")}
fn words(s:&str)->bool{
 !s.is_empty() && s.chars().all(|c|c.is_alphanumeric()||matches!(c,' '|'_'|'-'|'\'')) &&
 !s.split_whitespace().any(|w|matches!(w,"and"|"or"|"if"|"then"|"not"|"before"|"after"|"every"|"all"|"some"|"no"|"any"|"unless"|"except"|"only"|"never"|"always"|"possibly"|"maybe"))
}
fn group(s:&str)->Result<(&str,&str),String>{
 if !s.starts_with('('){return Err("explicit parentheses required for compound operands".into());}
 let mut depth=0usize;
 for (i,c) in s.char_indices(){match c{'('=>depth+=1,')'=>{depth-=1;if depth==0{return Ok((&s[1..i],s[i+1..].trim_start()));}},_=>{}}}
 Err("unclosed logical group".into())
}
fn binary(op:Logical,l:Expr,r:Expr)->Expr{Expr::Binary{operator:op,left:Box::new(l),right:Box::new(r)}}
fn parse(s:&str)->Result<Expr,String>{
 let s=norm(s);parse_normal(&s)
}
fn parse_normal(s:&str)->Result<Expr,String>{
 if let Some(t)=s.strip_prefix("not "){let (g,rest)=group(t)?;if !rest.is_empty(){return Err("negated scope must be a complete group".into())}return Ok(not(parse_normal(g.trim())?));}
 if let Some(t)=s.strip_prefix("if "){let (a,rest)=group(t)?;let rest=rest.strip_prefix("then ").ok_or("conditional requires then")?;let (b,end)=group(rest)?;if !end.is_empty(){return Err("conditional group has trailing language".into())}return Ok(binary(Logical::Implies,parse_normal(a.trim())?,parse_normal(b.trim())?));}
 if s.starts_with('('){let (a,rest)=group(s)?;let l=parse_normal(a.trim())?;if rest.is_empty(){return Ok(l)}let (op,rest)=if let Some(r)=rest.strip_prefix("and "){(Logical::And,r)}else if let Some(r)=rest.strip_prefix("or "){(Logical::Or,r)}else{return Err("unrecognized logical connection".into())};let (b,end)=group(rest)?;if !end.is_empty(){return Err("ambiguous compound scope; group the connection".into())}return Ok(binary(op,l,parse_normal(b.trim())?));}
 for (prefix,comparison) in [("at least ",Comparison::AtLeast),("at most ",Comparison::AtMost),("exactly ",Comparison::Exactly)]{
  if let Some(t)=s.strip_prefix(prefix){let (n,property)=t.split_once(' ').ok_or("cardinality requires a property")?;let number=Decimal::parse(n)?;
   if !words(property){return Err("ambiguous cardinality property".into())}
   return Ok(Expr::Count{property:property.into(),comparison,number})
  }
 }
 for (rel,reversed) in [(" before ",false),(" after ",true)]{if let Some((a,b))=s.split_once(rel){
  if !words(a)||!words(b){return Err("ambiguous temporal endpoints".into());}
  let (earlier,later)=if reversed{(b,a)}else{(a,b)};
  return Ok(Expr::Before{earlier:earlier.into(),later:later.into()});
 }}
 for copula in [" is "," are "," was "," were "]{
  if let Some((a,b))=s.split_once(copula){
   let (b,negative)=b.strip_prefix("not ").map_or((b,false),|v|(v,true));
   if !words(a)||!words(b)||[" is "," are "," was "," were "].iter().any(|w|a.contains(w)||b.contains(w)){return Err("ambiguous atomic clause".into())}
   let atom=Expr::Atom{subject:a.into(),copula:copula.trim().into(),predicate:b.into()};
   return Ok(if negative{not(atom)}else{atom});
  }
 }
 Err("statement outside the explicit compositional fragment".into())
}
type AtomKey=(String,String,String);
#[derive(Default)]
struct Vocabulary{atoms:BTreeSet<AtomKey>,counts:BTreeMap<String,BTreeSet<Decimal>>,events:BTreeSet<String>}
impl Vocabulary{
 fn collect(&mut self,e:&Expr){
  match e{
   Expr::Atom{subject,copula,predicate}=>{self.atoms.insert((subject.clone(),copula.clone(),predicate.clone()));}
   Expr::Count{property,number,..}=>{let ns=self.counts.entry(property.clone()).or_default();ns.insert(Decimal::zero());ns.insert(number.clone());if let Some(n)=number.prior(){ns.insert(n);}ns.insert(number.next());}
   Expr::Before{earlier,later}=>{self.events.insert(earlier.clone());self.events.insert(later.clone());}
   Expr::Not{operand}=>self.collect(operand),
   Expr::Binary{left,right,..}=>{self.collect(left);self.collect(right);}
  }
 }
}
struct Graph{domains:Vec<usize>,factors:Vec<Factor>,atoms:BTreeMap<AtomKey,usize>,counts:BTreeMap<String,(usize,Vec<Decimal>)>,events:BTreeMap<String,usize>,memory:u64,allocated:u64}
impl Graph{
 fn new(v:Vocabulary,memory:u64)->Self{
  let mut g=Self{domains:vec![],factors:vec![],atoms:BTreeMap::new(),counts:BTreeMap::new(),events:BTreeMap::new(),memory,allocated:0};
  for k in v.atoms{let id=g.var(2);g.atoms.insert(k,id);}
  for (k,values) in v.counts{let values=values.into_iter().collect::<Vec<_>>();let id=g.var(values.len());g.counts.insert(k,(id,values));}
  let n=v.events.len();for k in v.events{let id=g.var(n);g.events.insert(k,id);}
  g
 }
 fn var(&mut self,n:usize)->usize{let id=self.domains.len();self.domains.push(n);id}
 fn constraint(&mut self,variables:&[usize],predicate:impl Fn(&[usize])->bool,c:&AtomicBool)->Result<(),String>{
  let mut vars=variables.to_vec();vars.sort_unstable();vars.dedup();
  let n=vars.iter().try_fold(1usize,|p,&v|p.checked_mul(self.domains[v])).ok_or("E_RESOURCE: compositional factor extent")?;
  self.allocated=self.allocated.saturating_add((n as u64).saturating_mul(8)).saturating_add(128);
  if self.allocated>self.memory/2{return Err("E_RESOURCE: source compositional factor allocation".into());}
  let mut scores=Vec::new();scores.try_reserve_exact(n).map_err(|_|"E_RESOURCE: source compositional factor allocation")?;
  let positions=variables.iter().map(|v|vars.binary_search(v).unwrap()).collect::<Vec<_>>();
  let mut values=vec![0;vars.len()];let mut inputs=vec![0;variables.len()];
  for row in 0..n{if row%1024==0&&c.load(Ordering::Acquire){return Err("E_CANCELLED: compositional inference".into())}let mut x=row;for(i,&v)in vars.iter().enumerate().rev(){values[i]=x%self.domains[v];x/=self.domains[v];}for(i,&p)in positions.iter().enumerate(){inputs[i]=values[p];}scores.push(if predicate(&inputs){0.}else{f64::NEG_INFINITY});}
  self.factors.push(Factor{variables:vars,log_scores:scores});Ok(())
 }
 fn compile(&mut self,e:&Expr,c:&AtomicBool)->Result<usize,String>{
  if c.load(Ordering::Acquire){return Err("E_CANCELLED: compositional inference".into())}
  match e{
   Expr::Atom{subject,copula,predicate}=>Ok(self.atoms[&(subject.clone(),copula.clone(),predicate.clone())]),
   Expr::Count{property,comparison,number}=>{let (v,ns)=self.counts[property].clone();let out=self.var(2);
    self.constraint(&[v,out],|a| (a[1]==1)==match comparison{Comparison::AtLeast=>&ns[a[0]]>=number,Comparison::AtMost=>&ns[a[0]]<=number,Comparison::Exactly=>&ns[a[0]]==number},c)?;Ok(out)}
   Expr::Before{earlier,later}=>{let a=self.events[earlier];let b=self.events[later];let out=self.var(2);self.constraint(&[a,b,out],|x|(x[2]==1)==(x[0]<x[1]),c)?;Ok(out)}
   Expr::Not{operand}=>{let a=self.compile(operand,c)?;let out=self.var(2);self.constraint(&[a,out],|x|x[0]!=x[1],c)?;Ok(out)}
   Expr::Binary{operator,left,right}=>{let a=self.compile(left,c)?;let b=self.compile(right,c)?;let out=self.var(2);self.constraint(&[a,b,out],|x|(x[2]==1)==match operator{Logical::And=>x[0]==1&&x[1]==1,Logical::Or=>x[0]==1||x[1]==1,Logical::Implies=>x[0]==0||x[1]==1},c)?;Ok(out)}
  }
 }
 fn model(&self,r:Option<Maximum>)->Value{
  let Some(r)=r else{return Value::Null};let a=r.assignment;
  json!({"atomicAssignments":self.atoms.iter().map(|((subject,copula,predicate),&id)|json!({"subject":subject,"copula":copula,"predicate":predicate,"truth":a[id]==1})).collect::<Vec<_>>(),"countAssignments":self.counts.iter().map(|(property,(id,values))|json!({"property":property,"representativeCount":values[a[*id]]})).collect::<Vec<_>>(),"temporalRanks":self.events.iter().map(|(event,&id)|json!({"event":event,"rank":a[id]})).collect::<Vec<_>>(),"largestInducedFactorEntries":r.largest_factor_entries})
 }
 fn witness(&self,h:usize,truth:bool,c:&AtomicBool)->Result<Value,String>{
  let mut f=self.factors.iter().map(|f|Factor{variables:f.variables.clone(),log_scores:f.log_scores.clone()}).collect::<Vec<_>>();
  f.push(Factor{variables:vec![h],log_scores:if truth{vec![f64::NEG_INFINITY,0.]}else{vec![0.,f64::NEG_INFINITY]}});
  let r=factor_graph::maximize(&self.domains,f,self.memory.saturating_sub(self.allocated),c)?;
  Ok(self.model(r))
 }
}
pub fn execute(q:&Value,c:&AtomicBool)->Result<Value,String>{
 let inputs=q["premises"].as_array().ok_or("E_TYPE: explicit premise strings")?;
 let hypothesis=q["hypothesis"].as_str().ok_or("E_TYPE: explicit hypothesis string")?;
 let mut premises=Vec::new();
 for (i,source) in inputs.iter().enumerate(){let t=source.as_str().ok_or("E_TYPE: premise string")?;match parse(t){Ok(p)=>premises.push(p),Err(why)=>return Ok(json!({"schema":"asterion.control.controlled-compositional-entailment/1","state":"unresolved","objectiveComplete":false,"relation":"unresolved","source":i,"reason":why,"parsed":false,"worldTruthEstablished":false}))}}
 let h=match parse(hypothesis){Ok(h)=>h,Err(why)=>return Ok(json!({"schema":"asterion.control.controlled-compositional-entailment/1","state":"unresolved","objectiveComplete":false,"relation":"unresolved","source":"hypothesis","reason":why,"parsed":false,"worldTruthEstablished":false}))};
 let mut v=Vocabulary::default();for p in &premises{v.collect(p);}v.collect(&h);
 let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(64<<20);
 let mut g=Graph::new(v,memory);
 for p in &premises{let id=g.compile(p,c)?;g.constraint(&[id],|a|a[0]==1,c)?;}
 let id=g.compile(&h,c)?;
 let yes=g.witness(id,true,c)?;let no=g.witness(id,false,c)?;
 let relation=match (yes.is_null(),no.is_null()){(false,true)=>"entailed",(true,false)=>"contradicted",(true,true)=>"inconsistent-premises",(false,false)=>"underdetermined"};
 Ok(json!({"schema":"asterion.control.controlled-compositional-entailment/1","relation":relation,"state":"computed","objectiveComplete":true,"parsed":true,"parsedPremises":premises,"parsedHypothesis":h,"models":{"premisesAndHypothesis":yes,"premisesAndNegatedHypothesis":no},"formalVariables":g.domains.len(),"formalFactors":g.factors.len(),"scope":"exact only for the explicit compositional interpretation; no imported lexical equivalence or implicit world facts","worldTruthEstablished":false,"generalLanguageQualified":false,"externalModel":false,"externalEffectsAuthorized":false}))
}
/// Only an explicitly hypothetical question enters this path. No
/// premises are inserted into the factual knowledge store.
pub(super) fn surface(source:&str)->Option<(Vec<String>,String)>{
 let text=source.trim().strip_suffix('?')?.trim();let lower=text.to_lowercase();
 let tail=lower.strip_prefix("given that ").or_else(||lower.strip_prefix("given "))?;
 let (p,h)=tail.split_once(", does it follow that ").or_else(||tail.split_once(". does it follow that "))?;
 let premises=p.split(';').map(|s|s.trim().to_owned()).collect::<Vec<_>>();
 if premises.iter().any(|s|s.is_empty())||h.trim().is_empty(){return None;}
 Some((premises,h.trim().to_owned()))
}
pub(super) fn answer(result:&Value)->Option<&'static str>{
 match result["relation"].as_str()?{
  "entailed"=>Some("Yes. Under the explicit stated premises, the conclusion follows. No countermodel satisfies the premises and negates it."),
  "contradicted"=>Some("No. Under the explicit stated premises, the opposite conclusion follows."),
  "underdetermined"=>Some("The stated premises do not settle it. Both the conclusion and its negation have consistent interpretations."),
  "inconsistent-premises"=>Some("The explicit premises are mutually inconsistent, so they cannot establish this conclusion."),
  _=>None,
 }
}
#[cfg(test)]mod tests{
 use super::*;
 #[test]fn arbitrary_count_boundaries(){let c=AtomicBool::new(false);let q=json!({"premises":["At least 18446744073709551615 replicas exist.","Not (exactly 18446744073709551615 replicas exist)."],"hypothesis":"At least 18446744073709551616 replicas exist."});assert_eq!(execute(&q,&c).unwrap()["relation"],"entailed");}
 #[test]fn basic_composition(){let c=AtomicBool::new(false);let q=json!({"premises":["If (the relay is active) then (the gate is open).","The gate is not open."],"hypothesis":"The relay is not active."});assert_eq!(execute(&q,&c).unwrap()["relation"],"entailed");}
 #[test]fn same_event_not_strictly_before_itself(){let c=AtomicBool::new(false);let q=json!({"premises":[],"hypothesis":"Export before export."});assert_eq!(execute(&q,&c).unwrap()["relation"],"contradicted");}
 #[test]fn cancellation_and_resource_are_not_logical_results(){let q=json!({"premises":["The relay is active."],"hypothesis":"The gate is open.","grant":{"memoryBytes":1}});assert!(execute(&q,&AtomicBool::new(false)).unwrap_err().starts_with("E_RESOURCE"));assert!(execute(&q,&AtomicBool::new(true)).unwrap_err().starts_with("E_CANCELLED"));}
}
