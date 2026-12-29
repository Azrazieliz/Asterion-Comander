//! Reopen a frozen native program to observe actual original call arguments
//! and return values through its lexical control-flow. Primitive computation
//! delegates to the owned native VM; each traced function result is compared
//! to an independent direct invocation of that exact source closure. Unknown
//! syntax is executed intact and its hidden call coverage stays unresolved.
//! No protected independent output labels or external actions are involved.
use super::*;
type R<T>=Result<T,String>;
type Env=BTreeMap<String,Value>;
#[derive(Clone)]pub(super) struct Observation{pub name:String,pub caller:String,pub path:String,pub input:Vec<Value>,pub output:Value,pub global_digest:String,pub receipt:Value,pub fit_identity:String,pub occurrences:u64}
pub(super) struct Cohort{pub observations:Vec<Observation>,pub fit_inputs:BTreeMap<String,Value>,pub opaque:Vec<Value>,pub completed:usize,pub pending:bool,pub actual_root_receipts:Vec<Value>,pub source_pin:String}
fn constant(v:Value)->Value{json!({"op":"const","value":v})}
fn text<'a>(v:&'a Value,k:&str)->R<&'a str>{v[k].as_str().ok_or_else(||format!("E_TYPE: actual native expression {k}"))}
fn list<'a>(v:&'a Value,k:&str)->R<&'a Vec<Value>>{v[k].as_array().ok_or_else(||format!("E_TYPE: actual native expression {k} operands"))}
fn truth(v:&Value)->R<bool>{v.as_bool().ok_or("E_TYPE: actual native control predicate".into())}
fn node_path(base:&str,part:&str)->String{format!("{base}/{part}")}
fn bind_env(expr:Value,env:&Env)->Value{if env.is_empty(){expr}else{json!({"op":"let","bindings":env.iter().map(|(n,v)|json!({"name":n,"value":constant(v.clone())})).collect::<Vec<_>>(),"body":expr})}}
/// Runtime call and input discovery excludes literal and pattern data even
/// where that data contains a property named "op".
pub(super) fn calls_and_global(v:&Value,calls:&mut BTreeSet<String>,global:&mut bool){
 if v["op"]=="const"{return;}if v["op"]=="call"{if let Some(n)=v["name"].as_str(){calls.insert(n.into());}}if v["op"]=="input"{*global=true;}
 match v{Value::Object(o)=>for(k,x)in o{if v["op"]!="match"||k!="pattern"{calls_and_global(x,calls,global);}},Value::Array(a)=>for x in a{calls_and_global(x,calls,global)},_=>{}}
}
fn exact_closure(body:&Value,defs:&BTreeMap<String,Value>)->R<BTreeMap<String,Value>>{let mut pending=BTreeSet::new();let mut global=false;calls_and_global(body,&mut pending,&mut global);let mut result=BTreeMap::new();while let Some(n)=pending.pop_first(){if result.contains_key(&n){continue;}let f=defs.get(&n).ok_or("E_INTEGRITY: exact native invocation closure missing")?;calls_and_global(&f["body"],&mut pending,&mut global);result.insert(n,f.clone());}Ok(result)}
fn exact_program(body:Value,defs:&BTreeMap<String,Value>,numeric:&Value,env:&Env)->R<Value>{let body=bind_env(body,env);let mut p=program(body.clone(),&exact_closure(&body,defs)?);p["numericPolicy"]=numeric.clone();analysis::pure_closed(&p)?;Ok(p)}
struct Watched<'a>{
 paths:&'a BTreeMap<String,BTreeSet<String>>,
 states:BTreeMap<String,BTreeMap<String,Value>>,
 unresolved:BTreeSet<String>,
}
impl Watched<'_>{
 fn record(&mut self,path:&str,env:&Env,value:&Value,b:&mut Budget)->R<()>{
  let Some(names)=self.paths.get(path)else{return Ok(());};let mut bindings=BTreeMap::new();for name in names{let Some(v)=env.get(name)else{self.unresolved.insert(path.into());return Ok(());};bindings.insert(name.clone(),v.clone());}
  let pin=digest("control.polyglot.actual-source-expression-lexical-state",&json!([bindings,value]))?;let rows=self.states.entry(path.into()).or_default();
  // Repeated identical calls are memoized; this is a distinct reached
  // lexical-state observation, not an asserted complete occurrence count.
  if !rows.contains_key(&pin){rows.insert(pin,json!({"actualLexicalBindings":bindings,"actualOriginalLocalValue":value,"actualDistinctReachedLexicalState":true}));if rows.len().is_power_of_two(){b.memory(&json!(self.states))?;}}
  Ok(())
 }
 fn opaque(&mut self,path:&str,source:&Value,defs:&BTreeMap<String,Value>){
  let mut pending=BTreeSet::new();let mut visited=BTreeSet::new();let mut global=false;calls_and_global(source,&mut pending,&mut global);while let Some(name)=pending.pop_first(){if !visited.insert(name.clone()){continue;}if let Some(f)=defs.get(&name){calls_and_global(&f["body"],&mut pending,&mut global);}}
  for key in self.paths.keys(){if key.strip_prefix(path).is_some_and(|tail|tail.starts_with('/'))||visited.iter().any(|name|{let root=format!("/functions/{}/body",escape(name));key==&root||key.strip_prefix(&root).is_some_and(|tail|tail.starts_with('/'))}){self.unresolved.insert(key.clone());}}
 }
}
struct Trace<'a,'b>{
 watched:Option<Watched<'a>>,
 defs:&'a BTreeMap<String,Value>,numeric:&'a Value,global:&'a Value,fit_identity:String,b:&'b mut Budget,c:&'a AtomicBool,
 rows:Vec<Observation>,positions:BTreeMap<(String,String,String,String),usize>,opaque:Vec<Value>,memo:BTreeMap<(String,String),(Value,Value)>,primitive_memo:BTreeMap<String,Value>,active:BTreeSet<(String,String)>,depth:usize
}
impl Trace<'_,'_>{
 fn exact(&mut self,expr:Value,env:&Env)->R<Value>{self.b.run(&exact_program(expr,self.defs,self.numeric,env)?,self.global,self.c)}
 fn opaque(&mut self,v:&Value,env:&Env,caller:&str,path:&str)->R<Value>{if let Some(watched)=&mut self.watched{watched.opaque(path,v,self.defs);}let mut calls=BTreeSet::new();let mut global=false;calls_and_global(v,&mut calls,&mut global);if !calls.is_empty(){self.opaque.push(json!({"originalCaller":caller,"originalSourcePath":path,"actualSourceOpcode":v["op"],"actualPossiblyHiddenSourceCalls":calls,"actualHiddenInvocationEvidenceEstablished":false}));}Ok(self.exact(v.clone(),env)?["output"].clone())}
 fn walk(&mut self,v:&Value,env:&Env,caller:&str,path:&str)->R<Value>{
  if self.c.load(Ordering::Acquire){return Err("E_CANCELLED: native source invocation investigation".into());}self.b.spend(1,1)?;
  // The actual owned VM has a checked source depth limit. Unknown deeply
  // nested continuation is evaluated intact instead of claiming call trace.
  let result=if self.depth>=256{self.opaque(v,env,caller,path)}else{self.depth+=1;let actual=self.inner(v,env,caller,path);self.depth-=1;actual};
  if let(Ok(value),Some(watched))=(&result,&mut self.watched){watched.record(path,env,value,self.b)?;}result
 }
 fn child(&mut self,v:&Value,k:&str,env:&Env,caller:&str,path:&str)->R<Value>{self.walk(v.get(k).ok_or_else(||format!("E_TYPE: original native operand {k}"))?,env,caller,&node_path(path,k))}
 fn strict_children(&mut self,v:&Value,env:&Env,caller:&str,path:&str)->R<Value>{
  if v["op"].is_string(){return Ok(constant(self.walk(v,env,caller,path)?));}
  Ok(match v{Value::Array(a)=>Value::Array(a.iter().enumerate().map(|(i,x)|self.strict_children(x,env,caller,&node_path(path,&i.to_string()))).collect::<R<Vec<_>>>()?),Value::Object(o)=>Value::Object(o.iter().map(|(k,x)|Ok((k.clone(),self.strict_children(x,env,caller,&node_path(path,&escape(k)))?))).collect::<R<serde_json::Map<String,Value>>>()?),_=>v.clone()})
 }
 fn strict(&mut self,v:&Value,env:&Env,caller:&str,path:&str)->R<Value>{
  let mut replaced=v.clone();for(k,x)in v.as_object().ok_or("E_TYPE: original native expression object")?{if k=="op"||v["op"]=="match"&&k=="pattern"{continue;}replaced[k]=self.strict_children(x,env,caller,&node_path(path,&escape(k)))?;}
  let key=digest("control.polyglot.actual-native-primitive-reduction",&replaced)?;if let Some(value)=self.primitive_memo.get(&key){return Ok(value.clone());}let output=self.exact(replaced,&Env::new())?["output"].clone();self.primitive_memo.insert(key,output.clone());if self.primitive_memo.len().is_power_of_two(){self.b.memory(&json!(self.primitive_memo))?;}Ok(output)
 }
 fn call(&mut self,v:&Value,env:&Env,caller:&str,path:&str)->R<Value>{
  let name=text(v,"name")?.to_owned();let f=self.defs.get(&name).ok_or("E_INTEGRITY: exact original native function declaration missing")?.clone();let params=list(&f,"parameters")?;let mut args=vec![];for (i,arg)in list(v,"args")?.iter().enumerate(){args.push(self.walk(arg,env,caller,&node_path(path,&format!("args/{i}")))?);}
  if args.len()!=params.len(){return Err("E_INTEGRITY: original native call arity inconsistent".into());}
  let args_pin=digest("control.polyglot.actual-source-invocation-argument", &json!(args))?;let key=(name.clone(),args_pin.clone());
  let (output,receipt)=if let Some((output,receipt))=self.memo.get(&key){(output.clone(),receipt.clone())}else{
   if !self.active.insert(key.clone()){return Err("E_RESOURCE: recursive source invocation observation revisited an active exact state".into());}
   // Execute the exact original callable once at its actual argument values.
   // The traced callee is separate lexical replay of that actual execution.
   let original=self.exact(json!({"op":"call","name":name,"args":args.iter().cloned().map(constant).collect::<Vec<_>>()}),&Env::new())?;
   let locals=params.iter().zip(&args).map(|(k,v)|Ok((k.as_str().ok_or("E_INTEGRITY: native parameter name")?.to_owned(),v.clone()))).collect::<R<Env>>()?;
   let actual=self.walk(&f["body"],&locals,&name,&format!("/functions/{}/body",escape(&name)))?;if actual!=original["output"]{return Err("E_TRACE: reopened native call trace differs from separately executed original source closure".into());}
   self.active.remove(&key);let receipt=original["receipt"].clone();self.memo.insert(key,(actual.clone(),receipt.clone()));(actual,receipt)};
  let position=(name.clone(),caller.to_owned(),path.to_owned(),args_pin);if let Some(i)=self.positions.get(&position){let row=&mut self.rows[*i];row.occurrences=row.occurrences.saturating_add(1);}else{let index=self.rows.len();self.positions.insert(position,index);self.rows.push(Observation{name,caller:caller.into(),path:path.into(),input:args,output:output.clone(),global_digest:digest("control.polyglot.observed-global-input",self.global)?,receipt,fit_identity:self.fit_identity.clone(),occurrences:1});}
  // Evidence and memo are bounded by the same original memory grant.
  if self.rows.len().is_power_of_two(){self.b.memory(&json!(self.rows.iter().map(observation_row).collect::<Vec<_>>()))?;}Ok(output)
 }
 fn inner(&mut self,v:&Value,env:&Env,caller:&str,path:&str)->R<Value>{let op=text(v,"op")?;match op{
  "const"=>v.get("value").cloned().ok_or("E_TYPE: actual native constant".into()),
  "input"=>self.global.pointer(v["path"].as_str().unwrap_or("")).cloned().ok_or("E_PATH: actual native input path".into()),
  "var"=>env.get(text(v,"name")?).cloned().ok_or("E_SCOPE: actual native variable missing".into()),
  "let"=>{let mut local=env.clone();for(i,row)in list(v,"bindings")?.iter().enumerate(){let value=self.walk(&row["value"],&local,caller,&node_path(path,&format!("bindings/{i}/value")))?;local.insert(text(row,"name")?.into(),value);}self.child(v,"body",&local,caller,path)},
  "if"=>{let test=self.child(v,"condition",env,caller,path)?;self.child(v,if truth(&test)?{"then"}else{"else"},env,caller,path)},
  "and"|"or"=>{let and=op=="and";for(i,row)in list(v,"items")?.iter().enumerate(){let value=self.walk(row,env,caller,&node_path(path,&format!("items/{i}")))?;if truth(&value)?!=and{return Ok(json!(!and));}}Ok(json!(and))},
  "assert"=>{if truth(&self.child(v,"condition",env,caller,path)?)?{self.child(v,"value",env,caller,path)}else{self.opaque(v,env,caller,path)}},
  "get"=>{let base=self.child(v,"value",env,caller,path)?;let actual_path=if let Some(s)=v["path"].as_str(){s.to_owned()}else{let p=self.child(v,"path",env,caller,path)?;p.as_str().ok_or("E_TYPE: original computed pointer")?.to_owned()};if let Some(result)=base.pointer(&actual_path){return Ok(result.clone());}if v.get("default").is_some(){self.child(v,"default",env,caller,path)}else{self.opaque(v,env,caller,path)}},
  "call"=>self.call(v,env,caller,path),
  "map"|"filter"|"fold"=>{let sequence=self.child(v,"value",env,caller,path)?;let rows=sequence.as_array().ok_or("E_TYPE: original native collection")?;let folding=op=="fold";let mut accumulator=if folding{self.child(v,"initial",env,caller,path)?}else{Value::Null};let item=v["itemName"].as_str().unwrap_or("item");let index=v["indexName"].as_str().unwrap_or("index");let acc=v["accumulatorName"].as_str().unwrap_or("acc");let mut output=vec![];
   for(i,row)in rows.iter().enumerate(){let mut local=env.clone();local.insert(item.into(),row.clone());local.insert(index.into(),json!(i));if folding{local.insert(acc.into(),accumulator.clone());}let value=self.child(v,"body",&local,caller,path)?;if folding{accumulator=value;}else if op=="map"{output.push(value);}else if truth(&value)?{output.push(row.clone());}}
   if folding{Ok(accumulator)}else{Ok(json!(output))}},
  "iterate"=>{let state=v["stateName"].as_str().unwrap_or("state");let index=v["indexName"].as_str().unwrap_or("iteration");if state==index||state.is_empty()||index.is_empty(){return Err("E_TYPE: distinct source iterate lexical bindings".into());}let mut current=self.child(v,"initial",env,caller,path)?;let maximum=self.child(v,"maximum",env,caller,path)?.as_u64().ok_or("E_TYPE: actual native iterate extent")?;let mut i=0u64;loop{let mut local=env.clone();local.insert(state.into(),current.clone());local.insert(index.into(),json!(i));let running=truth(&self.child(v,"condition",&local,caller,path)?)?;if !running||i==maximum{return Ok(json!({"state":current,"iterations":i,"complete":!running}));}current=self.child(v,"body",&local,caller,path)?;i=i.checked_add(1).ok_or("E_RESOURCE: actual native iteration counter")?;}},
  // Sorting/grouping key evaluation sees the actual original collection
  // elements; the owned runtime alone determines canonical ordering.
  "sort"|"unique"|"group"=>{if let(Some(watched),Some(key))=(&mut self.watched,v.get("key")){watched.opaque(&node_path(path,"key"),key,self.defs);if watched.paths.contains_key(&node_path(path,"key")){watched.unresolved.insert(node_path(path,"key"));}}let sequence=self.child(v,"value",env,caller,path)?;let rows=sequence.as_array().ok_or("E_TYPE: actual original ordering source")?;if v.get("key").is_some(){for(i,row)in rows.iter().enumerate(){let mut local=env.clone();if op=="group"{local.insert(v["itemName"].as_str().unwrap_or("item").into(),row.clone());local.insert(v["indexName"].as_str().unwrap_or("index").into(),json!(i));}else{local.insert("item".into(),row.clone());}self.child(v,"key",&local,caller,path)?;}}Ok(self.exact(v.clone(),env)?["output"].clone())},
  "source.value"|"source.resource"|"source.exception-type"|"source.exception-text"|"source.exception-matches"|"record"|"array"|"object"|"entries"|"keys"|"length"|"at"|"not"|"integer"|"arithmetic"|"compare"|"concat"|"merge"|"range"|"match"|"normalize"|"digest"|"text.chars"|"text.byte-length"|"bytes.length"=>self.strict(v,env,caller,path),
  // Attempt/rewrite and unfamiliar owned opcodes may have additional
  // lexical/evaluation contracts. Preserve exact outcomes but abstain on
  // their hidden calls rather than speculatively tracing dead branches.
  _=>self.opaque(v,env,caller,path)
 }}
}
fn observation_row(o:&Observation)->Value{json!({"actualOriginalCallable":o.name,"actualOriginalCaller":o.caller,"actualOriginalCallSite":o.path,"actualArguments":o.input,"actualReturn":o.output,"actualOriginalFitIdentity":o.fit_identity,"actualOriginalGlobalInputDigest":o.global_digest,"actualExactSameContextInvocationOccurrences":o.occurrences,"actualNativeReceipt":o.receipt})}
pub(super) fn run(p:&Value,fit:&[Example],b:&mut Budget,c:&AtomicBool)->R<Cohort>{
 let defs=p["functions"].as_object().ok_or("E_SCOPE: exact source function inventory")?.iter().map(|(k,v)|(k.clone(),v.clone())).collect::<BTreeMap<_,_>>();let source_pin=digest("control.target-source-program",p)?;let mut result=Cohort{observations:vec![],fit_inputs:BTreeMap::new(),opaque:vec![],completed:0,pending:false,actual_root_receipts:vec![],source_pin};
 // A failed exploratory trace never spends the complete source-generation
 // grant. Only complete frozen original fit rows contribute observations.
 let mut child=match b.investigation_slice(4){Ok(v)=>v,Err(_)=>{result.pending=true;return Ok(result);}};
 let observed=(||->R<()>{for row in fit{if c.load(Ordering::Acquire){return Err("E_CANCELLED: native component call investigation".into());}let fit_identity=digest("control.polyglot.original-fit-invocation",&json!({"source":result.source_pin,"input":row.input,"originalSpan":row.span}))?;let root=child.run(p,&row.input,c)?;if root["output"]!=row.output{return Err("E_INTEGRITY: frozen original native program disagrees with original fit".into());}
   let mut trace=Trace{watched:None,defs:&defs,numeric:&p["numericPolicy"],global:&row.input,fit_identity:fit_identity.clone(),b:&mut child,c,rows:vec![],positions:BTreeMap::new(),opaque:vec![],memo:BTreeMap::new(),primitive_memo:BTreeMap::new(),active:BTreeSet::new(),depth:0};let traced=trace.walk(&p["body"],&Env::new(),"<public>","/body")?;
   if traced!=root["output"]{return Err("E_TRACE: source call investigation did not reproduce frozen native root outcome".into());}let next_rows=trace.rows;let next_opaque=trace.opaque;child.memory(&json!({"actualSourceObservations":result.observations.iter().chain(&next_rows).map(observation_row).collect::<Vec<_>>(),"actualOriginalFitInputs":result.fit_inputs,"nextOriginalInput":row.input}))?;result.observations.extend(next_rows);result.opaque.extend(next_opaque);result.completed+=1;result.fit_inputs.insert(fit_identity.clone(),row.input.clone());result.actual_root_receipts.push(json!({"actualOriginalFitIdentity":fit_identity,"actualOriginalNativeRootOutcome":root["output"],"actualOriginalNativeRootReceipt":root["receipt"],"actualReopenedLexicalControlOutcomeMatched":true}));}
   Ok(())})();
 b.settle_investigation(&child)?;match observed{Ok(())=>{},Err(e)if e.starts_with("E_RESOURCE")||e.starts_with("E_TRACE")=>{result.pending=true;result.opaque.push(json!({"actualUnfinishedOriginalFitOrdinal":result.completed,"actualNativeCallTraceBlocker":e}));},Err(e)=>return Err(e)}Ok(result)
}
pub(super) fn report(c:&Cohort,total:usize)->Value{json!({"actualOriginalNativeProgramDigest":c.source_pin,"actualCompletedOriginalFitInvocations":c.completed,"actualAvailableOriginalFitInvocations":total,"actualOriginalSourceCallObservations":c.observations.iter().map(observation_row).collect::<Vec<_>>(),"actualOriginalRootReplayReceipts":c.actual_root_receipts,"actualOpaqueSourceControlRegions":c.opaque,"actualOriginalInvocationFrontierPending":c.pending,"actualDistinctObservedSourceCallCoverageEstablished":!c.pending&&c.opaque.is_empty()&&c.completed==total,"actualCompleteDynamicCallOccurrenceCountsEstablished":false,"actualIndependentOriginalOutcomeLabelsOpened":false,"actualHostExecutionEstablished":false,"externalEffectsAuthorized":false})}

/// Collect distinct lexical expression states across the actual original
/// call/loop graph using the shared native invocation observer. The caller
/// supplies only previously observed original-fit input/output pairs and
/// exact source-expression paths; no desired or held labels enter tracing.
pub(super) fn observe_lexical_sites(p:&Value,fit:&[(Value,Value,Value)],paths:&BTreeMap<String,BTreeSet<String>>,b:&mut Budget,c:&AtomicBool)->R<Value>{
 let defs=p["functions"].as_object().ok_or("E_SCOPE: exact source function inventory")?.iter().map(|(k,v)|(k.clone(),v.clone())).collect::<BTreeMap<_,_>>();
 let source_pin=digest("control.target-source-program",p)?;let mut rows=vec![];let mut incomplete=false;let mut blocker=Value::Null;
 let Some(mut child)=b.investigation_slice(3).ok()else{return Ok(json!({"actualSourceLexicalObservationCohortIncomplete":true,"actualSourceLexicalObservationRows":[],"originalSourceProgramDigest":source_pin}));};
 for (id,input,before) in fit{
  if c.load(Ordering::Acquire){return Err("E_CANCELLED: native repair lexical source cohort".into());}
  let identity=digest("control.polyglot.original-fit-site-invocation",&json!([source_pin,id,input]))?;
  let watched=Watched{paths,states:BTreeMap::new(),unresolved:BTreeSet::new()};
  let mut trace=Trace{watched:Some(watched),defs:&defs,numeric:&p["numericPolicy"],global:input,fit_identity:identity.clone(),b:&mut child,c,rows:vec![],positions:BTreeMap::new(),opaque:vec![],memo:BTreeMap::new(),primitive_memo:BTreeMap::new(),active:BTreeSet::new(),depth:0};
  match trace.walk(&p["body"],&Env::new(),"<public>","/body"){
   Ok(actual) if &actual==before=>{
    let observed=trace.watched.take().ok_or("E_INVARIANT: original source lexical observer missing")?;
    let states=observed.states.into_iter().map(|(k,v)|(k,v.into_values().collect::<Vec<_>>())).collect::<BTreeMap<_,_>>();
    let row=json!({"actualOriginalFitProbeId":id,"actualOriginalInputIdentity":identity,"actualOriginalPublicOutcomeReproduced":true,"actualDistinctReachedSourceLexicalStates":states,"actualIncompleteSourceExpressionPaths":observed.unresolved,"actualCompleteDynamicOccurrenceCountsEstablished":false});
    drop(trace);rows.push(row);if let Err(e)=child.memory(&json!(rows)){rows.pop();incomplete=true;blocker=json!({"actualOriginalFitProbeId":id,"actualLexicalObservationBlocker":e});break;}
   },
   Ok(_)=>{incomplete=true;blocker=json!({"actualOriginalFitProbeId":id,"actualReopenedLexicalControlOutcomeDiverged":true});break;},
   Err(e) if e.starts_with("E_CANCELLED")||e.starts_with("E_INTEGRITY")=>return Err(e),
   Err(e)=>{incomplete=true;blocker=json!({"actualOriginalFitProbeId":id,"actualLexicalObservationBlocker":e});break;},
  }
 }
 b.settle_investigation(&child)?;
 Ok(json!({"originalSourceProgramDigest":source_pin,"actualSourceLexicalObservationRows":rows,"actualSourceLexicalObservationCohortIncomplete":incomplete,"actualObservationBlocker":blocker,"actualIndependentOriginalOutcomeLabelsOpened":false,"actualHostExecutionEstablished":false}))
}
