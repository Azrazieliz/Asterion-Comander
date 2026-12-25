//! Lift direct, source-resolved, total pure Boolean dependency applications
//! to independent formal results for parametric caller reasoning. In tandem
//! construct a concrete inlining for domain discovery only. Generated caller
//! source retains original callable routes, never embeds sampled helper output.
use super::source_types;use super::super::Site;
use super::super::super::{digest,nonempty,resident_bytes,rust_linker,source_symbolic_partition as symbolic,transfer_learning::Budget};
use serde_json::{json,Value};use std::{collections::{BTreeMap,BTreeSet},sync::atomic::{AtomicBool,Ordering}};
pub(super) struct Lift{pub abstracted:Value,pub concrete:Value,pub names:Vec<String>,pub rust_names:Vec<String>,pub types:Vec<Value>,pub weights:Vec<u64>,pub applications:Vec<Value>}
#[derive(Clone)]struct Contract{names:Vec<String>,types:Vec<Value>,program:Value,target:Value,mean_steps:u64,samples:usize,static_proof:Value}
struct Context<'a>{snapshot:&'a Value,raw:&'a Value,site:&'a Site,types:&'a[Value],q:&'a Value,budget:&'a mut Budget,cancel:&'a AtomicBool,contracts:BTreeMap<String,Contract>,apps:BTreeMap<String,Value>,owners:BTreeSet<String>,fuel:u64,memory:u64}
fn term(n:&Value,env:&BTreeMap<String,Value>,names:&[String])->Option<Value>{match n["op"].as_str(){
 Some("input")=>{let k=n["path"].as_str()?.strip_prefix('/')?;let i=names.iter().position(|v|v==k)?;Some(json!({"kind":"formal","index":i}))},
 Some("const")=>Some(json!({"kind":"literal","value":n["value"]})),Some("var")=>env.get(n["name"].as_str()?).cloned(),_=>None}}
fn arg_node(r:&Value,names:&[String])->Result<Value,String>{if r["kind"]=="literal"{return Ok(json!({"op":"const","value":r["value"]}));}let i=r["index"].as_u64().ok_or("E_SCOPE: original call argument index")?as usize;Ok(json!({"op":"input","path":format!("/{}",names.get(i).ok_or("E_SCOPE: original call input formal")?)}))}
fn arg_source(r:&Value,t:&str,names:&[String],types:&[Value])->Result<String,String>{if r["kind"]=="formal"{let i=r["index"].as_u64().ok_or("E_SCOPE: original source call formal")?as usize;
 if types.get(i).is_none_or(|v|v!=t){return Err("E_TYPE: dependent source input type differs from actual target signature".into());}return names.get(i).cloned().ok_or_else(||"E_SCOPE: original source call formal index".into());}
 let v=&r["value"];Ok(match t{"bool"=>v.as_bool().ok_or("E_TYPE: source dependency Boolean literal")?.to_string(),"&str"=>format!("{:?}",v.as_str().ok_or("E_TYPE: source dependency string literal")?),
 "i64"|"u64"|"i32"|"u32"|"usize"=>{let n=v.as_i64().map(i128::from).or_else(||v.as_u64().map(i128::from)).ok_or("E_TYPE: source dependency integer literal")?;let ok=match t{"i64"=>i64::try_from(n).is_ok(),"i32"=>i32::try_from(n).is_ok(),"u32"=>u32::try_from(n).is_ok(),"u64"=>u64::try_from(n).is_ok(),_=>usize::try_from(n).is_ok()};if !ok{return Err("E_TYPE: source dependency integer argument out of range".into());}format!("{n}{t}")},_=>return Err("E_TYPE: unadmitted literal source call signature".into())})}
fn sub(n:&Value,inputs:&BTreeMap<String,Value>,depth:usize,fuel:&mut u64)->Result<Value,String>{if depth>128||*fuel==0{return Err("E_RESOURCE: pure callee source specialization bound".into());}*fuel-=1;if n["op"]=="const"{return Ok(n.clone());}
 if n["op"]=="input"{let k=n["path"].as_str().and_then(|v|v.strip_prefix('/')).ok_or("E_SCOPE: pure callee direct projection")?;return inputs.get(k).cloned().ok_or_else(||"E_SCOPE: ambient callee reads cannot be specialized".into());}Ok(match n{Value::Array(a)=>Value::Array(a.iter().map(|x|sub(x,inputs,depth+1,fuel)).collect::<Result<_,_>>()?),Value::Object(o)=>Value::Object(o.iter().map(|(k,x)|Ok((k.clone(),sub(x,inputs,depth+1,fuel)?))).collect::<Result<_,String>>()?),v=>v.clone()})}
impl Context<'_>{
 fn contract(&mut self,sym:&str)->Result<Contract,String>{if let Some(c)=self.contracts.get(sym){return Ok(c.clone());}
  let source=self.raw["resolvedSymbols"].as_array().and_then(|rs|rs.iter().find(|r|r["qualifiedSymbol"]==sym)).ok_or("E_SCOPE: dependency missing from actual source linkage")?;
  let path=nonempty(source,"path")?;let name=nonempty(source,"symbol")?;let callee=rust_linker::import(self.snapshot,&path,&name,self.memory/4,self.cancel)?;let binding=&callee["binding"];
  if callee["state"]!="linked"||binding["returnProjection"]!="boolean"||!callee["program"]["functions"].as_object().is_some_and(|v|v.is_empty())||binding["sourceSha256"]!=source["sourceSha256"]{return Err("E_UNSUPPORTED: interprocedural source learner requires exact owned total Boolean leaf dependencies".into());}
  let names=binding["parameters"].as_array().ok_or("E_SCOPE: dependent original formals")?.iter().map(|n|n.as_str().map(str::to_owned).ok_or("E_TYPE: source dependency formal".into())).collect::<Result<Vec<_>,String>>()?;let types=source_types(&callee,&names)?;
  let ev=symbolic::admit(&callee["program"],&names,&types,self.cancel)?;let max=self.q["grant"]["maxCalleeCostCells"].as_u64().unwrap_or(128).min(512)as usize;let mut steps=0;let mut samples=0;
  match symbolic::domain(std::slice::from_ref(&ev),max,self.memory/2,self.cancel){Ok(d)=>for w in d["actualPositionalCellWitnesses"].as_array().ok_or("E_SCOPE: source dependency cost samples")?{let args=w["representatives"].as_array().ok_or("E_SCOPE: dependency witness inputs")?;let inp=Value::Object(names.iter().cloned().zip(args.iter().cloned()).collect());let observed=self.budget.run(&callee["program"],&inp,self.cancel)?;steps+=observed["receipt"]["stepsThisGrant"].as_u64().ok_or("E_EVIDENCE: actual source dependency step observation")?;samples+=1;},Err(e)if e.starts_with("E_RESOURCE")=>(),Err(e)=>return Err(e)}
  let c=Contract{names,types,program:callee["program"].clone(),target:source.clone(),mean_steps:if samples==0{1}else{steps/samples as u64},samples,static_proof:ev.proof};self.contracts.insert(sym.to_owned(),c.clone());Ok(c)
 }
 fn call(&mut self,n:&Value,env:&BTreeMap<String,Value>)->Result<(Value,Value),String>{let qualified=nonempty(n,"name")?;let c=self.contract(&qualified)?;self.owners.insert(qualified.clone());
  let args=n["args"].as_array().filter(|v|v.len()==c.names.len()).ok_or("E_SCOPE: exact source call arity")?.iter().map(|a|term(a,env,&self.site.parameters).ok_or("E_UNSUPPORTED: parametric dependency arguments require original scalar formals, immutable aliases or literals".to_owned())).collect::<Result<Vec<_>,_>>()?;
  let route=self.raw["dependencyRoutes"].as_array().and_then(|rs|rs.iter().find(|r|r["fromSymbol"]==self.site.symbol&&r["qualifiedSymbol"]==qualified&&r["fromModule"]==self.raw["binding"]["module"])).ok_or("E_SCOPE: exact original Rust caller-to-callee route unavailable")?;
  let original=nonempty(route,"originalCall")?;syn::parse_str::<syn::Path>(&original).map_err(|_|"E_SOURCE: original source call route must be a Rust path")?;
  let source_args=args.iter().zip(&c.types).map(|(a,t)|arg_source(a,t.as_str().ok_or("E_TYPE: original source callee type")?,&self.site.parameters,self.types)).collect::<Result<Vec<_>,String>>()?;
  let identity=json!({"targetModule":c.target["module"],"targetPath":c.target["path"],"targetSymbol":c.target["symbol"],"scalarFormalTypes":c.types,"argProjections":args});
  let pin=digest("control.engineering.parametric-source-call-application",&identity)?;let var=format!("__asterion_interface_{}",&pin[..24]);if self.site.parameters.contains(&var){return Err("E_SCOPE: generated proof variable conflicts with original caller parameter".into());}
  let record=json!({"proofFormal":var,"identity":identity,"originalRoute":original,"actualSourceExpression":format!("{original}({})",source_args.join(", ")),"actualOwningSourceSha256":c.target["sourceSha256"],"actualMeanNativeDependencySteps":c.mean_steps,"actualMeasuredDependencyCells":c.samples,"actualPureTotalCalleeGrammar":c.static_proof});
  if let Some(old)=self.apps.get(&pin){if old!=&record{return Err("E_INTEGRITY: ambiguous source dependency application identity".into());}}else{if self.apps.len()>=self.q["grant"]["maxOpaqueSourceCalls"].as_u64().unwrap_or(8).min(12)as usize{return Err("E_RESOURCE: independent dependency result dimensions exceed grant".into());}self.apps.insert(pin,record);}
  let inputs=c.names.into_iter().zip(args.iter().map(|a|arg_node(a,&self.site.parameters)).collect::<Result<Vec<_>,_>>()?).collect();let concrete=sub(&c.program["body"],&inputs,0,&mut self.fuel)?;
  Ok((json!({"op":"input","path":format!("/{var}")}),concrete))
 }
 fn visit(&mut self,n:&Value,env:&BTreeMap<String,Value>,depth:usize)->Result<(Value,Value),String>{if self.cancel.load(Ordering::Acquire){return Err("E_CANCELLED: native source dependency abstraction".into());}if depth>128||self.fuel==0{return Err("E_RESOURCE: native source dependency abstraction extent".into());}self.fuel-=1;
  let op=nonempty(n,"op")?;let mut a=n.clone();let mut c=n.clone();match op.as_str(){
   "call"=>return self.call(n,env),"const"|"var"|"input"=>(),
   "let"=>{let mut nested=env.clone();let(mut aa,mut cc)=(vec![],vec![]);for b in n["bindings"].as_array().ok_or("E_SCOPE: caller lexical bindings")?{let name=nonempty(b,"name")?;let(x,y)=self.visit(&b["value"],&nested,depth+1)?;let alias=term(&b["value"],&nested,&self.site.parameters);if let Some(t)=alias{nested.insert(name.clone(),t);}else{nested.remove(&name);}aa.push(json!({"name":name,"value":x}));cc.push(json!({"name":name,"value":y}));}let(x,y)=self.visit(&n["body"],&nested,depth+1)?;a["bindings"]=json!(aa);c["bindings"]=json!(cc);a["body"]=x;c["body"]=y;},
   "if"|"not"=>{let ks:&[&str]=if op=="if"{&["condition","then","else"]}else{&["value"]};for &k in ks{let(x,y)=self.visit(&n[k],env,depth+1)?;a[k]=x;c[k]=y;}},
   "compare"|"array"|"and"|"or"=>{let k=if op=="compare"{"args"}else{"items"};let(mut aa,mut cc)=(vec![],vec![]);for node in n[k].as_array().ok_or("E_SCOPE: original caller operands")?{let(x,y)=self.visit(node,env,depth+1)?;aa.push(x);cc.push(y);}a[k]=json!(aa);c[k]=json!(cc);},
   "record"=>{let(mut aa,mut cc)=(serde_json::Map::new(),serde_json::Map::new());for(k,node)in n["fields"].as_object().ok_or("E_SCOPE: original caller record fields")?{let(x,y)=self.visit(node,env,depth+1)?;aa.insert(k.clone(),x);cc.insert(k.clone(),y);}a["fields"]=Value::Object(aa);c["fields"]=Value::Object(cc);},
   _=>return Err(format!("E_UNSUPPORTED: interprocedural source reasoning cannot prove {op}")),
  }if resident_bytes(&a)?.saturating_add(resident_bytes(&c)?)>self.memory/4{return Err("E_RESOURCE: native source dependency normalization exceeds memory grant".into());}Ok((a,c))
 }
}
pub(super) fn lift(snapshot:&Value,source:&Value,site:&Site,q:&Value,budget:&mut Budget,cancel:&AtomicBool)->Result<Lift,String>{
 let types=source_types(source,&site.parameters)?;let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(128<<20);
 let initial=q["grant"]["maxDependencyExpansionWork"].as_u64().unwrap_or(1000000).min(2000000);let mut ctx=Context{snapshot,raw:source,site,types:&types,q,budget,cancel,contracts:BTreeMap::new(),apps:BTreeMap::new(),owners:BTreeSet::new(),fuel:initial,memory};
 let(a,c)=ctx.visit(&source["program"]["body"],&BTreeMap::new(),0)?;
 if ctx.apps.is_empty()||source["program"]["functions"].as_object().is_none_or(|f|f.keys().any(|k|!ctx.owners.contains(k))){return Err("E_UNSUPPORTED: interprocedural source decision requires a completely covered direct owned call graph".into());}
 ctx.budget.spend(1,initial-ctx.fuel)?;let apps=ctx.apps.into_values().collect::<Vec<_>>();let mut names=site.parameters.clone();let mut srcnames=names.clone();let mut ts=types;let mut weights=vec![1;ts.len()];for app in &apps{names.push(nonempty(app,"proofFormal")?);srcnames.push(nonempty(app,"actualSourceExpression")?);ts.push(json!("bool"));weights.push(app["actualMeanNativeDependencySteps"].as_u64().unwrap_or(1).clamp(1,10000));}
 if names.len()>16{return Err("E_RESOURCE: total original and abstract interface formal extent exceeds complete source domain".into());}
 let mut abstracted=source["program"].clone();abstracted["functions"]=json!({});abstracted["body"]=a;let mut concrete=abstracted.clone();concrete["body"]=c;
 Ok(Lift{abstracted,concrete,names,rust_names:srcnames,types:ts,weights,applications:apps})
}
