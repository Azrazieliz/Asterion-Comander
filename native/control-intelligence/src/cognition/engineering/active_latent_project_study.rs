//! Query an explicitly reviewed, closed project only. Learner sees public
//! interactions and public results; neither its fit nor its source emitter
//! receives the teacher program. Original never changes or obtains rights.
use super::*;
fn arrays(v:&Value,p:&str,out:&mut BTreeSet<String>){match v{Value::Array(a) if !a.is_empty()&&a.iter().all(Value::is_object)=>{out.insert(p.into());},Value::Object(o)=>for(k,v)in o{arrays(v,&format!("{p}/{}",k.replace('~',"~0").replace('/',"~1")),out)},_=>{}}}
fn replace(base:&Value,p:&str,ev:&[Value])->Result<Value,String>{let mut a=base.clone();*a.pointer_mut(p).ok_or("E_SCOPE: original event envelope")?=json!(ev);Ok(a)}
fn result(mut y:&Value)->Result<(String,Vec<Value>),String>{let mut p=String::new();while let Some(o)=y.as_object(){if o.len()!=1{return Err("E_SCOPE: multiple possible public response fields".into());}let(k,v)=o.iter().next().unwrap();p.push('/');p.push_str(&k.replace('~',"~0").replace('/',"~1"));y=v;}Ok((p,y.as_array().ok_or("E_SCOPE: original public response is not a trace")?.clone()))}
fn rebound(p:&Value,base:&Value,path:&str,out:&str)->Result<Value,String>{
 let mut source=p.clone();let (nodes,_)=analysis::inspect_nodes(&source,None)?;for n in nodes.into_iter().filter(|n|n.operation=="input"){let x=source.pointer_mut(&n.path).ok_or("E_INTEGRITY: discovered source expression vanished")?;if x["path"]!="/events"{return Err("E_SCOPE: unexpected intrinsic external dependency".into());}x["path"]=json!(path);}
 let mut body=source["body"].clone();for k in out.strip_prefix('/').into_iter().flat_map(|x|x.split('/')).collect::<Vec<_>>().into_iter().rev(){body=json!({"op":"record","fields":BTreeMap::from([(k.replace("~1","/").replace("~0","~"),body)])});}
 fn guards(x:&Value,p:&str,target:&str,o:&mut Vec<Value>){if p==target{return;}if !target.starts_with(&format!("{p}/")){o.push(eq(json!({"op":"input","path":p}),cn(x.clone())));return;}if let Some(obj)=x.as_object(){for(k,v)in obj{guards(v,&format!("{p}/{}",k.replace('~',"~0").replace('/',"~1")),target,o);}}}
 let mut g=vec![];guards(base,"",path,&mut g);if !g.is_empty(){body=json!({"op":"assert","condition":{"op":"and","items":g},"code":"E_UNOBSERVED_SOURCE_CONTEXT","value":body});}source["body"]=body;analysis::pure_closed(&source)?;Ok(source)
}
struct Original<'a>{program:&'a Value,path:String,base:Value,response:Option<String>,limit:usize,seen:BTreeSet<String>,log:Vec<Value>}
impl Original<'_>{fn query(&mut self,ev:&[Value],kind:&str,b:&mut Budget,c:&AtomicBool)->Result<Option<Trace>,String>{let input=replace(&self.base,&self.path,ev)?;let pin=digest("control.project-observation-input",&input)?;if self.seen.contains(&pin){return Ok(None);}if self.seen.len()>=self.limit{return Err("E_RESOURCE: owner-reviewed original invocation allowance exhausted".into());}let actual=b.run(self.program,&input,c)?;let(out,ys)=result(&actual["output"])?;if ys.len()!=ev.len()||self.response.as_ref().is_some_and(|p|p!=&out){return Err("E_SCOPE: inconsistent original public trace response".into());}self.response=Some(out);self.seen.insert(pin.clone());self.log.push(json!({"fullInvocationDigest":pin,"actualPublicOutputDigest":digest("control.source-project.actual-output",&actual["output"])?,"phase":kind,"originalNativeReceipt":actual["receipt"]}));Ok(Some(Trace{events:ev.to_vec(),out:ys}))}}
fn propose(hs:&[Trace],model:&Model,seed:usize)->Vec<Value>{let h=&hs[seed%hs.len()].events;let mut ev=h.iter().take(24).cloned().collect::<Vec<_>>();if ev.is_empty(){return ev;}let l=ev.len();match (seed/hs.len())%4{0=>{let sample=ev[seed%l].clone();ev.insert((seed*3)%(l+1),sample);},1=>{ev.reverse();},2=>{let n=1+seed%l;ev.rotate_left(n%l);let other=&hs[(seed+1)%hs.len()].events;ev.extend(other.iter().take(4).cloned());},_=>{let at=seed%l;let keys=ev[at].as_object().unwrap().keys().filter(|k|*k!=&model.mode).cloned().collect::<Vec<_>>();if !keys.is_empty(){let k=&keys[seed%keys.len()];if let Some(v)=novel(&ev[at][k],seed){ev[at][k]=v;}}}}
 if seed%3==0{let at=seed%ev.len();for k in &model.keys{if let Some(fresh)=novel(&ev[at][k],seed){let old=ev[at][k].clone();for e in &mut ev{if e[k]==old{e[k]=fresh.clone();}}}}}ev}
pub(in super::super) fn run(q:&Value,c:&AtomicBool)->Result<Value,String>{
 let mut budget=Budget::new(q)?;budget.memory(q)?;let p=&q["originalProgram"];analysis::pure_closed(p)?;let pd=digest("control.engineering.source",p)?;let domain=q["originalProgramDigestDomain"].as_str().unwrap_or("control.engineering.source");if !matches!(domain,"control.engineering.source"|"control.target-source-program"){return Err("E_PROVENANCE: unknown original program identity domain".into());}let reviewed=digest(domain,p)?;if q["originalProgramDigest"]!=reviewed{return Err("E_INTEGRITY: exact owner-reviewed source project required".into());}
 let samples=q["originalInputs"].as_array().filter(|a|(2..=32).contains(&a.len())).ok_or("E_EVIDENCE: original unlabeled invocations required")?;if q.get("expected").is_some()||q.get("histories").is_some(){return Err("E_SCOPE: self-study does not take expected outputs".into());}
 let mut paths=BTreeSet::new();arrays(&samples[0],"",&mut paths);paths.retain(|p|samples.iter().all(|s|s.pointer(p).and_then(Value::as_array).is_some_and(|v|!v.is_empty()&&v.len()<=256&&v.iter().all(Value::is_object)))&&samples.iter().all(|s|replace(s,p,&[]).ok()==replace(&samples[0],p,&[]).ok()));let ps=paths.into_iter().collect::<Vec<_>>();let [path]=ps.as_slice()else{return Err("E_SCOPE: original inputs do not isolate one causal event-array interface".into());};
 let limit=q["grant"]["maxOriginalQueries"].as_u64().unwrap_or(32).min(96)as usize;if limit<samples.len()+5{return Err("E_RESOURCE: original source grant must leave active and prospective invocations".into());}let mut orig=Original{program:p,path:path.clone(),base:samples[0].clone(),response:None,limit,seen:BTreeSet::new(),log:vec![]};let mut hs=vec![];for s in samples{let ev=s.pointer(path).unwrap().as_array().unwrap();let t=orig.query(ev,"original-unlabeled-input",&mut budget,c)?.ok_or("E_PROVENANCE: duplicate original invocation")?;hs.push(t);}
 if q.get("reviewedOperatorRepositories").is_some()||q.get("reviewedSourceOperators").is_some(){return active_composition(q,c,orig,hs,budget,pd,reviewed,domain);}
 let initial=hs.len();let mut b=Work{left:q["grant"]["maxInductionWork"].as_u64().unwrap_or(4_000_000).min(20_000_000),used:0};let mut falsified=0;let mut rounds=0;let mut cursor=0;let mut r=json!({"schema":"asterion.control.active-opaque-source-project-study/1","originalProgramDigest":pd,"reviewedOriginalProgramDigest":reviewed,"originalProgramDigestDomain":domain,"initialUnlabeledInputs":initial,"originalExpectedOutputsSupplied":false,"productionActivationAuthorized":false,"activationAuthorized":false,"publicationAuthorized":false,"externalEffectsAuthorized":false,"independentAuthorshipEstablished":false,"inductiveGeneralizationProven":false});
 loop{rounds+=1;let validated=prepare(&hs.iter().map(|t|json!({"events":t.events,"observations":t.out})).collect::<Vec<_>>())?;let best=fit(&validated,&mut b,c)?;if best.models.is_empty()||best.excess||orig.seen.len()+4>=limit{r["state"]=json!("native-active-project-reconstruction-unresolved");break;}
 if best.models.len()>1{let h=contrast(&best.models,&hs,&mut b,c)?;let Some(events)=h.as_ref().and_then(|row|row["events"].as_array())else{r["state"]=json!("native-active-project-needs-different-public-evidence");break;};let Some(t)=orig.query(events,"native-discriminating-architecture-hypotheses",&mut budget,c)?else{r["state"]=json!("native-active-project-could-not-separate-hypotheses");break;};hs.push(t);continue;}
 let model=&best.models[0];let mut inconsistent=false;let mut tested=0;while tested<3&&orig.seen.len()+4<limit&&cursor<1024{let ev=propose(&hs,model,cursor);cursor+=1;let Some(t)=orig.query(&ev,"active-before-freeze",&mut budget,c)?else{continue;};tested+=1;if simulate(model,&ev).as_ref()!=Some(&t.out){hs.push(t);falsified+=1;inconsistent=true;break;}}if inconsistent{continue;}if tested==0{r["state"]=json!("native-active-project-insufficient-new-investigations");break;}
 let learned=rebound(&lower(model)?,&orig.base,&orig.path,orig.response.as_deref().unwrap_or(""))?;let pin=digest("control.engineering.source",&learned)?;let mut prospective=vec![];let mut all=true;
 while prospective.len()<4&&orig.seen.len()<limit&&cursor<2048{let ev=propose(&hs,model,cursor);cursor+=1;let input=replace(&orig.base,path,&ev)?;if orig.seen.contains(&digest("control.project-observation-input",&input)?){continue;}let predicted=budget.run(&learned,&input,c)?;let t=orig.query(&ev,"prospective-after-freeze",&mut budget,c)?.ok_or("E_INTEGRITY: new experiment identity")?;let(_,obs)=result(&predicted["output"])?;let matched=obs==t.out;all&=matched;prospective.push(json!({"fullInvocationDigest":digest("control.project-observation-input",&input)?,"matched":matched,"candidateNativeReceipt":predicted["receipt"]}));}r["prospectiveAfterFreeze"]=json!(prospective);r["frozenProgramDigest"]=json!(pin);r["inferredArchitecture"]=desc(model);if all&&prospective.len()==4{r["state"]=json!("native-actively-reconstructed-hidden-project-proposed");r["program"]=learned;}else{r["state"]=json!("native-frozen-reconstruction-failed-or-insufficient-prospective-evidence");}break;}
 r["originalEventArrayPath"]=json!(orig.path);r["actualOriginalQueryOrigins"]=json!(orig.log);r["allQueriedOriginalInvocationDigests"]=json!(orig.seen);r["everyOriginalInvocationUsedFullInput"]=json!(true);r["provisionalModelsFalsified"]=json!(falsified);r["synthesisRounds"]=json!(rounds);r["inductionWork"]=json!(b.used);r["receipt"]=budget.receipt();Ok(r)
}

// Invent a new architecture using unrelated source-linked operator closures.
// The teacher remains behind Original::query. Training sees no original AST,
// output labels, architecture hints, or post-freeze test observations.
fn composition_probe(hs:&[Trace],architecture:&Value,seed:usize)->Vec<Value>{
 let mut ev=hs[seed%hs.len()].events.iter().take(32).cloned().collect::<Vec<_>>();
 let n=ev.len();if n==0{return ev;}let other=&hs[(seed+1)%hs.len()].events;
 match (seed/hs.len())%6 {
  0=>{let item=ev[seed%n].clone();ev.insert((seed*7)%(n+1),item);},
  1=>ev.reverse(),
  2=>{ev.rotate_left(seed%n);ev.extend(other.iter().take(5).cloned());},
  3=>{ev.remove(seed%n);if ev.is_empty(){ev.extend(other.iter().take(2).cloned());}},
  4=>{let item=ev[seed%n].clone();ev.extend([item.clone(),item]);},
  _=>ev.extend(other.iter().rev().take(6).cloned())
 }
 if ev.is_empty(){return ev;}
 let at=seed%ev.len();let fields=ev[at].as_object().unwrap().keys().filter(|k|architecture["mode"].as_str()!=Some(k.as_str())).cloned().collect::<Vec<_>>();
 if architecture.is_object()&&!fields.is_empty()&&(seed%2==0||(seed/hs.len())%6==5){let k=&fields[(seed/2)%fields.len()];let old=ev[at][k].clone();if let Some(new)=novel(&old,seed){if seed%3==0{for x in &mut ev{if x[k]==old{x[k]=new.clone();}}}else{ev[at][k]=new;}}}
 ev
}
fn active_composition(q:&Value,c:&AtomicBool,mut orig:Original<'_>,mut hs:Vec<Trace>,mut budget:Budget,pd:String,reviewed:String,domain:&str)->Result<Value,String>{
 let root=super::super::nonempty(q,"targetSourceRoot")?;let mut w=Work{left:q["grant"]["maxInductionWork"].as_u64().unwrap_or(4_000_000).min(20_000_000),used:0};
 let initial=hs.len();let mut cursor=0usize;let mut rounds=0;let mut falsified=0;let mut remaining_operator_calls=q["grant"]["maxOperatorExecutions"].as_u64().unwrap_or(12000).min(100000);let initial_operator_limit=remaining_operator_calls;let mut r=json!({"schema":"asterion.control.active-opaque-source-project-study/1","studyMethod":"independent-original-source-operator-composition","originalProgramDigest":pd,"reviewedOriginalProgramDigest":reviewed,"originalProgramDigestDomain":domain,"initialUnlabeledInputs":initial,"originalExpectedOutputsSupplied":false,"productionActivationAuthorized":false,"activationAuthorized":false,"publicationAuthorized":false,"externalEffectsAuthorized":false,"independentAuthorshipEstablished":false,"inductiveGeneralizationProven":false});
 loop {
  if orig.seen.len()+5>=orig.limit||rounds>=8||remaining_operator_calls==0 {r["state"]=json!("native-source-composition-unresolved-under-grant");break;}
  rounds+=1;let mut learner=json!({"histories":hs.iter().map(|t|json!({"events":t.events,"observations":t.out})).collect::<Vec<_>>(),"targetSourceRoot":root,"grant":q["grant"]});
  for key in ["reviewedOperatorRepositories","reviewedSourceOperators"]{if let Some(value)=q.get(key){learner[key]=value.clone();}}
  learner["grant"]["maxOperatorExecutions"]=json!(remaining_operator_calls);
  let candidate=super::composition::run_shared(&learner,c,&mut budget,&mut w)?;remaining_operator_calls=remaining_operator_calls.checked_sub(candidate["uniqueOriginalOperatorInvocations"].as_u64().unwrap_or(0)).ok_or("E_RESOURCE: shared source invocation allowance")?;
  if candidate["state"]=="native-no-independent-original-operator-interfaces-supported"{r["state"]=candidate["state"].clone();r["originalSourceRepositoryInventory"]=candidate["sourceInventory"].clone();break;}
  let architecture=&candidate["inferredArchitecture"];let program=if candidate["state"]=="native-source-composed-hidden-state-implementation-proposed"{Some(rebound(&candidate["program"],&orig.base,&orig.path,orig.response.as_deref().unwrap_or(""))?)}else{None};
  let mut changed=false;let mut tested=0;
  while tested<3&&orig.seen.len()+4<orig.limit&&cursor<2048{
   let ev=composition_probe(&hs,architecture,cursor);cursor+=1;if ev.is_empty(){continue;}
   let input=replace(&orig.base,&orig.path,&ev)?;if orig.seen.contains(&digest("control.project-observation-input",&input)?){continue;}
   let predicted=match program.as_ref(){Some(p)=>Some(budget.run(p,&input,c)?["output"].clone()),None=>None};
   let t=orig.query(&ev,"active-source-composition-before-freeze",&mut budget,c)?.ok_or("E_INTEGRITY: active composition query not novel")?;tested+=1;
   let matched=if let Some(y)=predicted{let(_,obs)=result(&y)?;obs==t.out}else{false};
   if !matched{hs.push(t);changed=true;if program.is_some(){falsified+=1;}break;}
  }
  if changed{continue;}if tested==0||program.is_none(){r["state"]=json!("native-source-composition-insufficient-active-investigation");break;}
  let frozen=program.unwrap();let pin=digest("control.engineering.source",&frozen)?;let mut prospective=vec![];let mut all=true;
  while prospective.len()<4&&orig.seen.len()<orig.limit&&cursor<4096{
   let ev=composition_probe(&hs,architecture,cursor);cursor+=1;if ev.is_empty(){continue;}
   let input=replace(&orig.base,&orig.path,&ev)?;let id=digest("control.project-observation-input",&input)?;if orig.seen.contains(&id){continue;}
   let predicted=budget.run(&frozen,&input,c)?;let t=orig.query(&ev,"prospective-source-composition-after-freeze",&mut budget,c)?.ok_or("E_INTEGRITY: frozen composition query not novel")?;
   let(_,obs)=result(&predicted["output"])?;let matched=obs==t.out;all&=matched;prospective.push(json!({"fullInvocationDigest":id,"matched":matched,"candidateNativeReceipt":predicted["receipt"]}));
  }
  r["prospectiveAfterFreeze"]=json!(prospective);r["frozenProgramDigest"]=json!(pin);r["inferredArchitecture"]=architecture.clone();r["independentlyWiredOriginalOperators"]=candidate["independentlyWiredOriginalOperators"].clone();r["originalSourceRepositoryInventory"]=candidate["originalSourceRepositoryInventory"].clone();
  if all&&prospective.len()==4{r["state"]=json!("native-actively-reconstructed-hidden-project-proposed");r["program"]=frozen;}else{r["state"]=json!("native-frozen-reconstruction-failed-or-insufficient-prospective-evidence");}break;
 }
 r["originalEventArrayPath"]=json!(orig.path);r["actualOriginalQueryOrigins"]=json!(orig.log);r["allQueriedOriginalInvocationDigests"]=json!(orig.seen);r["everyOriginalInvocationUsedFullInput"]=json!(true);r["provisionalModelsFalsified"]=json!(falsified);r["synthesisRounds"]=json!(rounds);r["inductionWork"]=json!(w.used);r["uniqueOriginalOperatorInvocationsAcrossRounds"]=json!(initial_operator_limit-remaining_operator_calls);r["receipt"]=budget.receipt();Ok(r)
}
