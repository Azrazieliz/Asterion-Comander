//! Guarded symbolic return values of pure, immutable source programs. A
//! region selects an output recipe, not a sampled literal: a field that
//! copies an input still varies with that input throughout the region.
use super::super::super::{nonempty,resident_bytes};
use serde_json::{json,Value};use std::{collections::{BTreeMap,BTreeSet},sync::atomic::{AtomicBool,Ordering}};
#[derive(Clone)]struct Branch{test:BTreeMap<usize,bool>,value:Value}
pub(super) struct Recipes{pub predicates:Vec<Value>,branches:Vec<Branch>,pub recipes:Vec<Value>,pub discovery_work:u64}
struct Builder<'a>{names:&'a[String],cap:usize,mem:u64,work:u64,fuel:u64,predicates:Vec<Value>,indices:BTreeMap<String,usize>,cancel:&'a AtomicBool}
fn literal(v:&Value)->Value{json!({"kind":"literal","value":v})}
fn one(v:Value)->Vec<Branch>{vec![Branch{test:BTreeMap::new(),value:v}]}
impl Builder<'_>{
 fn charge(&mut self,n:u64)->Result<(),String>{if self.cancel.load(Ordering::Acquire){return Err("E_CANCELLED: native source symbolic return derivation".into());}if n>self.fuel{return Err("E_RESOURCE: native source symbolic return derivation exceeds grant".into());}self.fuel-=n;self.work+=n;Ok(())}
 fn flat(&mut self,n:&Value,env:&BTreeMap<String,Value>,depth:usize)->Result<Value,String>{self.charge(1)?;if depth>128{return Err("E_RESOURCE: source return expression nesting".into());}let op=nonempty(n,"op")?;
  let mut v=n.clone();match op.as_str(){
   "var"=>{v=env.get(&nonempty(n,"name")?).ok_or("E_SCOPE: original immutable return source binding is not in scope")?.clone();self.charge(resident_bytes(&v)?/64+1)?;},
   "let"=>{let mut nested=env.clone();for b in n["bindings"].as_array().ok_or("E_SCOPE: source result lexical bindings")?{let value=self.flat(&b["value"],&nested,depth+1)?;nested.insert(nonempty(b,"name")?,value);}v=self.flat(&n["body"],&nested,depth+1)?;},
   "if"=>for k in ["condition","then","else"]{v[k]=self.flat(&n[k],env,depth+1)?;},
   "and"|"or"|"array"|"compare"=>{let k=if op=="compare"{"args"}else{"items"};let mut seq=vec![];for item in n[k].as_array().ok_or("E_SCOPE: original ordered source operands")?{seq.push(self.flat(item,env,depth+1)?);}v[k]=json!(seq);},
   "not"=>v["value"]=self.flat(&n["value"],env,depth+1)?,
   "record"=>{let mut fields=serde_json::Map::new();for (k,w)in n["fields"].as_object().ok_or("E_SCOPE: original returned field map")?{fields.insert(k.clone(),self.flat(w,env,depth+1)?);}v["fields"]=Value::Object(fields);},
   "const"|"input"=>(),k=>return Err(format!("E_UNSUPPORTED: source symbolic returns lack a complete output proof for {k}")),
  }if resident_bytes(&v)?>self.mem/8{return Err("E_RESOURCE: inlined immutable original result expression exceeds granted memory".into());}Ok(v)
 }
 fn atom(&mut self,n:&Value)->Result<usize,String>{let key=serde_json::to_string(n).map_err(|e|e.to_string())?;if let Some(&v)=self.indices.get(&key){return Ok(v);}if self.predicates.len()>=128{return Err("E_RESOURCE: source conditional return guard basis exceeds bound".into());}let i=self.predicates.len();self.predicates.push(n.clone());self.indices.insert(key,i);Ok(i)}
 fn put(b:&mut Branch,k:usize,v:bool)->bool{b.test.insert(k,v).is_none_or(|old|old==v)}
 fn combine(&mut self,l:Vec<Branch>,r:&[Branch],key:Option<&str>)->Result<Vec<Branch>,String>{let mut out=vec![];for x in &l{for y in r{self.charge(1)?;if x.test.iter().any(|(i,f)|y.test.get(i).is_some_and(|v|v!=f)){continue;}let mut b=x.clone();b.test.extend(y.test.iter().map(|(i,f)|(*i,*f)));
    if let Some(k)=key{b.value["fields"][k]=y.value.clone();}else{b.value["items"].as_array_mut().unwrap().push(y.value.clone());}out.push(b);if out.len()>self.cap{return Err("E_RESOURCE: complete structured return cross-product exceeds grant".into());}}}Ok(out)}
 fn terms(&mut self,n:&Value,depth:usize)->Result<Vec<Branch>,String>{self.charge(1)?;if depth>128{return Err("E_RESOURCE: symbolic source recipe nesting".into());}
  Ok(match nonempty(n,"op")?.as_str(){
   "const"=>one(literal(&n["value"])),"input"=>{let name=nonempty(n,"path")?;let k=name.strip_prefix('/').filter(|v|!v.contains('/')&&!v.contains('~')).ok_or("E_SCOPE: source return must copy a declared formal")?;let ix=self.names.iter().position(|v|v==k).ok_or("E_SCOPE: original projected return formal not found")?;one(json!({"kind":"input","formalIndex":ix}))},
   "if"=>{let i=self.atom(&n["condition"])?;let mut output=vec![];for (k,val)in [("then",true),("else",false)]{for mut b in self.terms(&n[k],depth+1)?{if Self::put(&mut b,i,val){output.push(b);if output.len()>self.cap{return Err("E_RESOURCE: complete symbolic return branches exceed grant".into());}}}}output},
   "not"|"and"|"or"|"compare"=>{let i=self.atom(n)?;[(false,literal(&json!(false))),(true,literal(&json!(true)))].into_iter().map(|(v,t)|Branch{test:BTreeMap::from([(i,v)]),value:t}).collect()},
   "record"=>{let mut x=one(json!({"kind":"record","fields":{}}));for(k,v)in n["fields"].as_object().ok_or("E_SCOPE: returned record fields")?{let y=self.terms(v,depth+1)?;x=self.combine(x,&y,Some(k))?;}x},
   "array"=>{let mut x=one(json!({"kind":"array","items":[]}));for v in n["items"].as_array().ok_or("E_SCOPE: returned array fields")?{let y=self.terms(v,depth+1)?;x=self.combine(x,&y,None)?;}x},
   k=>return Err(format!("E_UNSUPPORTED: source symbolic return recipe algebra excludes {k}"))
  })
 }
}
impl Recipes{
 pub(super) fn select(&self,flags:&[bool])->Result<usize,String>{if flags.len()!=self.predicates.len(){return Err("E_INTEGRITY: symbolic source guard evaluation extent".into());}
  let mut matched=self.branches.iter().filter(|b|b.test.iter().all(|(&i,&v)|flags[i]==v));let b=matched.next().ok_or("E_EVIDENCE: original symbolic output branch coverage incomplete")?;if matched.next().is_some(){return Err("E_EVIDENCE: original symbolic output branches are not disjoint".into());}self.recipes.iter().position(|v|v==&b.value).ok_or("E_INTEGRITY: source recipe identity absent".into())}
}
pub(super) fn extract(prog:&Value,names:&[String],grant:&Value,cancel:&AtomicBool)->Result<Recipes,String>{if !prog["functions"].as_object().is_some_and(|v|v.is_empty()){return Err("E_UNSUPPORTED: symbolic source recipe requires a closed original leaf entry".into());}
 let mut b=Builder{names,cap:grant["maxReturnBranches"].as_u64().unwrap_or(128).min(512)as usize,mem:grant["memoryBytes"].as_u64().unwrap_or(128<<20),fuel:grant["maxReturnAnalysisWork"].as_u64().unwrap_or(1000000).min(2000000),work:0,predicates:vec![],indices:BTreeMap::new(),cancel};let flat=b.flat(&prog["body"],&BTreeMap::new(),0)?;let branches=b.terms(&flat,0)?;let keys=branches.iter().map(|x|serde_json::to_string(&x.value).map_err(|e|e.to_string())).collect::<Result<BTreeSet<_>,_>>()?;
 let recipes=keys.iter().map(|s|serde_json::from_str(s).map_err(|e|e.to_string())).collect::<Result<Vec<_>,_>>()?;if recipes.len()>128{return Err("E_RESOURCE: distinct source return recipes exceed grant".into());}Ok(Recipes{predicates:b.predicates,branches,recipes,discovery_work:b.work})
}
pub(super) fn actual(v:&Value,args:&[Value])->Result<Value,String>{Ok(match v["kind"].as_str(){
 Some("literal")=>v["value"].clone(),Some("input")=>args.get(v["formalIndex"].as_u64().ok_or("E_SCOPE: copied source formal")?as usize).cloned().ok_or("E_SCOPE: source return argument index")?,
 Some("array")=>Value::Array(v["items"].as_array().ok_or("E_SCOPE: source return array elements")?.iter().map(|e|actual(e,args)).collect::<Result<Vec<_>,_>>()?),
 Some("record")=>Value::Object(v["fields"].as_object().ok_or("E_SCOPE: source return recipe fields")?.iter().map(|(k,e)|Ok((k.clone(),actual(e,args)?))).collect::<Result<serde_json::Map<_,_>,String>>()?),
 _=>return Err("E_TYPE: original symbolic return recipe".into())})}
fn text_literal(v:&Value)->Result<String,String>{Ok(match v{Value::Null=>"null".into(),Value::Bool(b)=>b.to_string(),Value::String(s)=>format!("{s:?}"),Value::Number(n)=>{if let Some(v)=n.as_i64(){format!("{v}i64")}else if let Some(v)=n.as_u64(){format!("{v}u64")}else{return Err("E_UNSUPPORTED: exact symbolic return literal must be integer, string, Boolean or null".into());}},_=>return Err("E_UNSUPPORTED: structured constants must be represented by native record/array creators".into())})}
fn tokens(v:&Value,names:&[String])->Result<String,String>{Ok(match v["kind"].as_str(){
 Some("literal")=>text_literal(&v["value"])?,Some("input")=>names.get(v["formalIndex"].as_u64().ok_or("E_SCOPE: projected source formal")?as usize).cloned().ok_or("E_SCOPE: source formal token")?,
 Some("record")=>format!("{{{}}}",v["fields"].as_object().ok_or("E_SCOPE: source output fields")?.iter().map(|(k,e)|Ok(format!("{k:?}:{}",tokens(e,names)?))).collect::<Result<Vec<_>,String>>()?.join(",")),
 Some("array")=>format!("[{}]",v["items"].as_array().ok_or("E_SCOPE: source output array")?.iter().map(|e|tokens(e,names)).collect::<Result<Vec<_>,_>>()?.join(",")),
 _=>return Err("E_TYPE: source output recipe kind".into())})}
pub(super) fn render_json(v:&Value,names:&[String])->Result<String,String>{Ok(format!("serde_json::json!({})",tokens(v,names)?))}
