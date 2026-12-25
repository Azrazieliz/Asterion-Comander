//! Compile the original program's eager binding order and named output shape
//! into separately observable executable units. Conditional dependency reads
//! are discovered by executing those units, not inferred from field names.
use super::{Emitter,compile_exact_i64_script};use super::super::{digest,resident_bytes,validate_owned_execution};
use serde_json::{json,Value};use std::collections::{BTreeMap,BTreeSet};use std::sync::atomic::{AtomicBool,Ordering};
struct Plan<'a>{emitter:Emitter,units:Vec<String>,meta:Vec<Value>,cancel:&'a AtomicBool}
impl Plan<'_>{
 fn unit(&mut self,expr:&Value,env:&BTreeMap<String,String>,role:&str,path:&str)->Result<usize,String>{
  if self.cancel.load(Ordering::Acquire){return Err("E_CANCELLED: revision-source lowering".into());}if self.units.len()>=128{return Err("E_RESOURCE: revision execution units".into());}
  let idx=self.units.len();let fold=expr["op"]=="fold";
  let code=if fold{
   let seq=self.emitter.expression(&expr["value"],env,0)?;let initial=self.emitter.expression(&expr["initial"],env,0)?;let mut local=env.clone();
   local.insert(expr["itemName"].as_str().unwrap_or("item").to_owned(),"rvItem".into());
   local.insert(expr["indexName"].as_str().unwrap_or("index").to_owned(),"rvIndex".into());
   local.insert(expr["accumulatorName"].as_str().unwrap_or("acc").to_owned(),"rvAcc".into());
   let body=self.emitter.expression(&expr["body"],&local,0)?;
   format!("{{sequence:(input,slot)=>({seq}),initial:(input,slot)=>({initial}),reduce:(input,slot,rvItem,rvIndex,rvAcc)=>({body})}}")
  }else{format!("(input,slot)=>({})",self.emitter.expression(expr,env,0)?)};
  self.units.push(code);self.meta.push(json!({"ordinal":idx,"role":role,"orderedPrefixReuseAvailable":fold,"sourceBindingOrOutput":path,"expressionDigest":digest("control.source.revision-subexpression",expr)?}));Ok(idx)
 }
 // Only lift the *first unconditionally evaluated operand*. Never move a
 // conditional branch, fallback, predicate or later sibling ahead of an error.
 // A generated lexical name cannot shadow a live source name; locally bound
 // source names are still scoped by the original emitter.
 fn stage(&mut self,expr:&Value,env:&BTreeMap<String,String>,role:&str,path:&str,depth:usize)->Result<usize,String>{
  if depth>64{return Err("E_RESOURCE: eager source partition depth".into());}
  let op=expr["op"].as_str().unwrap_or("");let value=&expr["value"];
  if matches!(op,"get"|"at"|"length"|"keys"|"entries"|"map"|"filter"|"sort"|"unique")&&matches!(value["op"].as_str(),Some("fold"|"map"|"filter"|"sort"|"unique"|"call"|"let"|"get"|"at"|"iterate")){
   let first=self.stage(value,env,"unconditional-original-first-operand",&format!("{path}/value"),depth+1)?;
   let mut local=env.clone();let mut name=format!("control:internal:revision:{first}");while local.contains_key(&name){name.push('_');}
   local.insert(name.clone(),format!("slot({first})"));let mut residual=expr.clone();residual["value"]=json!({"op":"var","name":name});
   let n=self.unit(&residual,&local,role,path)?;self.meta[n]["expressionDigest"]=json!(digest("control.source.revision-subexpression",expr)?);self.meta[n]["derivedFirstOperandUnit"]=json!(first);return Ok(n)
  }
  self.unit(expr,env,role,path)
 }
 fn outputs(&mut self,expr:&Value,env:&BTreeMap<String,String>,path:&str)->Result<Value,String>{
  if expr["op"]!="record"{return Ok(json!({"unit":self.stage(expr,env,"output",path,0)?}));}
  let fields=expr["fields"].as_object().ok_or("E_SOURCE: revision observation shape")?;let mut pairs=vec![];
  for(k,v)in fields{let p=format!("{path}/{}",k.replace("~","~0").replace("/","~1"));pairs.push(json!([k,self.outputs(v,env,&p)?]));}Ok(json!({"fields":pairs}))
 }
}
pub(super) fn lower(q:&Value,cancel:&AtomicBool)->Result<Value,String>{
 let p=&q["program"];let admission=quote(p,cancel)?;let declared=q["grant"]["memoryBytes"].as_u64().unwrap_or(64<<20).min(256<<20);
 if declared<admission["minimumMemoryBytes"].as_u64().unwrap_or(u64::MAX){return Err("E_RESOURCE: original revision source memory admission".into());}
 if q["grant"].get("work").is_some_and(|v|v.as_u64().is_none_or(|n|n<admission["minimumWork"].as_u64().unwrap_or(u64::MAX))){return Err("E_RESOURCE: original revision source logical compilation work admission".into());}
 validate_owned_execution(p)?;let pin=digest("control.target-source-program",p)?;
 if q.get("programDigest").is_some_and(|s|s!=&json!(pin)){return Err("E_INTEGRITY: original revision source".into());}
 let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(64<<20).min(256<<20);if resident_bytes(p)?>memory/8{return Err("E_RESOURCE: revision source".into());}
 let fs=p["functions"].as_object().ok_or("E_TYPE: original callable map")?;let mut plan=Plan{emitter:Emitter{names:fs.keys().enumerate().map(|(i,k)|(k.clone(),format!("mechanism{i}"))).collect(),serial:0,exact_i64:true},units:vec![],meta:vec![],cancel};
 let mut scope=BTreeMap::new();let mut body=&p["body"];let mut seen=BTreeSet::new();
 while body["op"]=="let"{
  let bindings=body["bindings"].as_array().ok_or("E_SOURCE: revision root bindings")?;
  for row in bindings{let name=row["name"].as_str().ok_or("E_TYPE: native revision binding name")?;let index=plan.stage(&row["value"],&scope,"eager-original-binding",name,0)?;scope.insert(name.into(),format!("slot({index})"));seen.insert(name.to_owned());}
  body=&body["body"];
 }
 let outputs=plan.outputs(body,&scope,"")?;
 if plan.units.len()<2{return Err("E_UNRESOLVED: original program has no separable eager bindings or observable output components".into());}
 let mut js=compile_exact_i64_script(p)?;js.push_str("\nconst UNITS=[");js.push_str(&plan.units.join(",\n"));js.push_str("];\nconst SHAPE=");js.push_str(&outputs.to_string());js.push_str(";\n");js.push_str(include_str!("revision_views_runtime.js"));js.push_str(include_str!("revision_self_study.js"));if js.len()as u64>memory/3{return Err("E_RESOURCE: local incremental source extent".into());}
 let worker=include_str!("revision_worker.mjs");let file=|path:&str,src:&str|json!({"path":path,"source":src,"sha256":asterion_store::persistence::hash(src.as_bytes())});
 Ok(json!({"schema":"asterion.control.source-derived-revision-engine/1","originalProgramDigest":pin,"sourceAdmission":admission,"emittedUnits":plan.meta,"originalOutputShape":outputs,"generatedFiles":[file("revision-program.mjs",&js),file("revision-worker.mjs",worker)],"recomputeModel":"actual conditional root reads, dynamically reached original lexical dependencies, unchanged-value propagation cutoff; field access under a previously read object is conservatively covered by that ancestor","sourceKindOrApplicationDomainRequired":false,"actualProgramExecutedByLowering":false,"measuredWallClockSpeedup":false,"externalEffectsAuthorized":false,"publicationAuthorized":false}))
}

/// Logical source-transformation admission, separate from native VM execution.
/// A unit is a traversed AST entry or a reserved block of generated text.
/// It is not a wall-clock, allocator, or interpreter-instruction measurement.
pub(super) fn quote(p:&Value,cancel:&AtomicBool)->Result<Value,String>{
 fn count(v:&Value,d:u32,n:&mut u64,text:&mut u64,c:&AtomicBool)->Result<(),String>{
  if c.load(Ordering::Acquire){return Err("E_CANCELLED: revision-source admission".into());}if d>128||*n>=100000{return Err("E_RESOURCE: bounded source transformation tree".into());}*n+=1;
  match v{Value::Object(o)=>for(k,v)in o{*text=text.saturating_add(k.len()as u64);count(v,d+1,n,text,c)?;},Value::Array(a)=>for v in a{count(v,d+1,n,text,c)?;},Value::String(s)=>*text=text.saturating_add(s.len()as u64),_=>{}}Ok(())
 }
 let(mut nodes,mut chars)=(0,0);count(p,0,&mut nodes,&mut chars,cancel)?;
 let reserved=131072u64.saturating_add(384u64.saturating_mul(nodes)).saturating_add(chars.saturating_mul(16));
 let work=nodes.saturating_mul(2).saturating_add(chars.div_ceil(64)).saturating_add(reserved.div_ceil(256)).saturating_add(128);
 let memory=resident_bytes(p)?.saturating_mul(12).saturating_add(reserved.saturating_mul(4)).saturating_add(512<<10);
 Ok(json!({"sourceEntries":nodes,"literalAndKeyBytes":chars,"sourceFileCeilingBytes":reserved,"minimumWork":work,"minimumMemoryBytes":memory,"accounting":"logical source entries and reserved emission blocks, not original-program execution or elapsed time"}))
}
