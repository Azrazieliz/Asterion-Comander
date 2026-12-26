//! An effectful application is split into an independently synthesized pure
//! transition procedure and typed, inert capability protocols. The generated
//! scheduling and receipt-admission code is native IR, not a domain runtime
//! template. A host must separately implement and authorize actual effects.
use super::{analysis,digest,nonempty,program,source_backends,source_projection,transfer_learning::Budget};
use super::finite_domain_program_synthesis::{and,arr,c,call,cat,cmp,filter,fold,fun,g,iff,len,rec,v};
use serde_json::{json,Value};use std::{collections::{BTreeMap,BTreeSet},sync::atomic::AtomicBool};
fn input(path:&str)->Value{json!({"op":"input","path":path})}
fn or(items:Vec<Value>)->Value{json!({"op":"or","items":items})}
fn eq(a:Value,b:Value)->Value{cmp("eq",a,b)}
fn sha(t:&str)->String{asterion_store::persistence::hash(t.as_bytes())}
fn exact_shape(s:&Value)->Result<(),String>{source_projection::validate(&json!({"schema":"asterion.control.source-input-projection/1","sourceLanguage":"original-effect-contract","shape":s}))}
fn matches(s:&Value,x:&Value)->Result<(),String>{if source_projection::matches_value_shape(s,x)?{Ok(())}else{Err("E_TYPE: original typed effect interface mismatch".into())}}
fn parts(s:&Value,p:&str)->Option<Value>{let mut current=s;for k in p.strip_prefix('/')?.split('/'){let k=k.replace("~1","/").replace("~0","~");if source_projection::record_field_optional(current,&k){return None;}current=current["fields"].get(k)?;}Some(current.clone())}
#[derive(Clone)]
struct Capability{name:String,resource:String,mode:String,key_path:String,request:Value,response:Value,event_response_path:String,event_ticket_path:String,event_operation_path:String,event:Value}
fn capabilities(contract:&Value,objective:&str)->Result<Vec<Capability>,String>{
 let mut out=vec![];let mut seen=BTreeSet::new();
 for row in contract["capabilities"].as_array().filter(|a|(1..=16).contains(&a.len())).ok_or("E_SCOPE: original typed capability extent")?{
  let name=nonempty(row,"name")?;let resource=nonempty(row,"resourceIdentity")?;let mode=nonempty(row,"access")?;let key_path=nonempty(row,"requestResourceKeyPath")?;
  if !seen.insert(name.clone())||!matches!(mode.as_str(),"read"|"write")||row["actualExecutionAuthorized"]!=false{return Err("E_SCOPE: unique inert typed capability and access contract required".into());}
  // Objective attachment is exact source evidence, not a guessed capability
  // chosen only because an operation name sounds useful.
  let span:[usize;2]=serde_json::from_value(row["originalObjectiveSpan"].clone()).map_err(|_|"E_SCOPE: original capability objective span")?;
  let text=nonempty(row,"originalObjectiveEvidence")?;
  if span[0]>=span[1]||objective.get(span[0]..span[1])!=Some(text.as_str()){return Err("E_PROVENANCE: capability is not attached to exact original objective".into());}
  let request=row["requestShape"].clone();let response=row["responseShape"].clone();exact_shape(&request)?;exact_shape(&response)?;
  let k=parts(&request,&key_path).ok_or("E_TYPE: exact declared required resource key projection")?;
  if !matches!(k["kind"].as_str(),Some("string"|"integer")){return Err("E_TYPE: resource identity requires a stable exact string or integer".into());}
  let event_response_path=nonempty(row,"receiptEventResponsePath")?;let event_ticket_path=nonempty(row,"receiptEventTicketPath")?;let event_operation_path=nonempty(row,"receiptEventOperationPath")?;
  let event=row.get("receiptEventShape").unwrap_or(&contract["eventShape"]);exact_shape(event)?;
  if event!=&contract["eventShape"]&&!contract["eventShape"]["options"].as_array().is_some_and(|a|a.contains(event)){return Err("E_TYPE: receipt event must be exact original event shape or declared union member".into());}
  if parts(event,&event_response_path)!=Some(response.clone())||parts(event,&event_ticket_path)!=Some(json!({"kind":"string"}))||parts(event,&event_operation_path)!=Some(json!({"kind":"string"})){return Err("E_TYPE: typed original receipt-to-event response/correlation projection unresolved".into());}
  if out.iter().any(|z:&Capability|z.resource==resource&&parts(&z.request,&z.key_path)!=Some(k.clone())){return Err("E_TYPE: same resource identity has incompatible key types".into());}
  out.push(Capability{name,resource,mode,key_path,request,response,event_response_path,event_ticket_path,event_operation_path,event:event.clone()});
 }
 Ok(out)
}
fn capability<'a>(caps:&'a[Capability],n:&Value)->Result<&'a Capability,String>{caps.iter().find(|x|n.as_str()==Some(x.name.as_str())).ok_or("E_SCOPE: unknown original capability".into())}
fn intent(caps:&[Capability],x:&Value)->Result<(),String>{
 let o=x.as_object().filter(|v|v.len()==3&&v.contains_key("ticket")&&v.contains_key("operation")&&v.contains_key("request")).ok_or("E_TYPE: exact intent record")?;
 if o["ticket"].as_str().is_none_or(str::is_empty){return Err("E_TYPE: distinct nonempty intent ticket required".into());}
 let cap=capability(caps,&o["operation"])?;matches(&cap.request,&o["request"])
}
fn descriptor(caps:&[Capability],intent:Value,kind:&str)->Value{
 let mut out=c(Value::Null);
 for cap in caps.iter().rev(){
  let body=match kind{"resource"=>c(json!(cap.resource)),"access"=>c(json!(cap.mode)),"key"=>g(g(intent.clone(),"/request"),&cap.key_path),_=>unreachable!()};
  out=iff(eq(g(intent.clone(),"/operation"),c(json!(cap.name))),body,out);
 }out
}
fn scheduler(caps:&[Capability])->Result<Value,String>{
 let a=v("candidate");let z=v("inflight");
 let same_ticket=eq(g(a.clone(),"/ticket"),g(z.clone(),"/ticket"));
 let same_resource=and(vec![eq(descriptor(caps,a.clone(),"resource"),descriptor(caps,z.clone(),"resource")),eq(descriptor(caps,a.clone(),"key"),descriptor(caps,z.clone(),"key"))]);
 let collision=or(vec![same_ticket,and(vec![same_resource,or(vec![eq(descriptor(caps,a.clone(),"access"),c(json!("write"))),eq(descriptor(caps,z.clone(),"access"),c(json!("write")))])])]);
 let defs=BTreeMap::from([("conflicts".into(),fun(&["candidate","inflight"],collision))]);
 let state=v("scheduler_state");let candidate=v("queued");let accepted=g(state.clone(),"/selected");let blocked=g(state.clone(),"/blocked");
 let unknown=cmp("eq",descriptor(caps,candidate.clone(),"resource"),c(Value::Null));
 let conflict=or(vec![unknown,cmp("gt",len(filter(cat(input("/running"),accepted.clone()),"active","active_index",call("conflicts",vec![candidate.clone(),v("active")]))),c(json!(0)))]);
 let body=iff(conflict,rec(vec![("selected",accepted.clone()),("blocked",cat(blocked.clone(),arr(vec![candidate.clone()])))]),rec(vec![("selected",cat(accepted,arr(vec![candidate]))),("blocked",blocked)]));
 let p=program(fold(input("/queued"),rec(vec![("selected",arr(vec![])),("blocked",arr(vec![]))]),"queued","scheduler_state",body),&defs);analysis::pure_closed(&p)?;Ok(p)
}
fn independent_scheduler(caps:&[Capability],running:&[Value],queued:&[Value])->Result<Value,String>{
 let mut active=running.to_vec();let mut selected=vec![];let mut blocked=vec![];
 for x in queued{intent(caps,x)?;let a=capability(caps,&x["operation"])?;let mut conflict=false;
  for y in &active{intent(caps,y)?;let z=capability(caps,&y["operation"])?;
   conflict|=x["ticket"]==y["ticket"]||a.resource==z.resource&&x["request"].pointer(&a.key_path)==y["request"].pointer(&z.key_path)&&(a.mode=="write"||z.mode=="write");
  }
  if conflict{blocked.push(x.clone());}else{selected.push(x.clone());active.push(x.clone());}
 }Ok(json!({"selected":selected,"blocked":blocked}))
}
fn receipt_admission(caps:&[Capability])->Result<Value,String>{
 let pending=input("/running");let receipt=input("/receipt");let expected=filter(pending,"active","active_index",and(vec![eq(g(v("active"),"/ticket"),g(receipt.clone(),"/ticket")),eq(g(v("active"),"/operation"),g(receipt.clone(),"/operation"))]));
 let known=or(caps.iter().map(|x|and(vec![
  eq(g(receipt.clone(),"/operation"),c(json!(x.name))),
  eq(g(g(receipt.clone(),"/event"),&x.event_response_path),g(receipt.clone(),"/response")),
  eq(g(g(receipt.clone(),"/event"),&x.event_ticket_path),g(receipt.clone(),"/ticket")),
  eq(g(g(receipt.clone(),"/event"),&x.event_operation_path),g(receipt.clone(),"/operation"))
 ])).collect());
 let p=program(and(vec![known,eq(len(expected),c(json!(1)))]),&BTreeMap::new());analysis::pure_closed(&p)?;Ok(p)
}
fn transition_shape(contract:&Value,x:&Value,y:&Value,caps:&[Capability])->Result<(),String>{
 if x.as_object().is_none_or(|o|o.len()!=2||!o.contains_key("state")||!o.contains_key("event"))||y.as_object().is_none_or(|o|o.len()!=2||!o.contains_key("state")||!o.contains_key("intents")){return Err("E_TYPE: transition requires exact state/event to next-state/intents records".into());}
 matches(&contract["stateShape"],&x["state"])?;matches(&contract["stateShape"],&y["state"])?;matches(&contract["eventShape"],&x["event"])?;
 let intents=y["intents"].as_array().filter(|a|a.len()<=128).ok_or("E_SCOPE: original transition intent list")?;let mut ids=BTreeSet::new();
 for i in intents{intent(caps,i)?;if !ids.insert(i["ticket"].to_string()){return Err("E_EVIDENCE: duplicate transition ticket".into());}}
 Ok(())
}
fn emitted(p:&Value,path:&str)->Result<Value,String>{
 let out=source_backends::emit(&json!({"program":p,"language":"python"}))?;
 let mut row=out["generatedFiles"][0].clone();row["path"]=json!(path);Ok(row)
}
fn python_shape(shape:&Value,x:&str,depth:usize)->Result<String,String>{
 if depth>20{return Err("E_RESOURCE: emitted typed effect validator nesting".into());}
 let pred=match shape["kind"].as_str().ok_or("E_TYPE: exact effect type kind")?{
  "any"=>"True".into(),"null"=>format!("{x} is None"),"boolean"=>format!("type({x}) is bool"),"string"=>format!("type({x}) is str"),
  "number"=>format!("(type({x}) is int or (type({x}) is float and math.isfinite({x})))"),
  "integer"=>format!("type({x}) is int and {} <= {x} <= {}",shape["minimum"].as_i64().unwrap_or(i64::MIN),shape["maximum"].as_i64().unwrap_or(i64::MAX)),
  "unsignedInteger"=>format!("type({x}) is int and {} <= {x} <= {}",shape["minimum"].as_u64().unwrap_or(0),shape["maximum"].as_u64().unwrap_or(u64::MAX)),
  "array"=>{let item=format!("item_{depth}");let mut checks=vec![format!("type({x}) is list")];if let Some(n)=shape["length"].as_u64(){checks.push(format!("len({x}) == {n}"));}
   checks.push(format!("all(({}) for {item} in {x})",python_shape(&shape["items"],&item,depth+1)?));checks.join(" and ")},
  "record"=>{let mut checks=vec![format!("type({x}) is dict")];let fields=shape["fields"].as_object().ok_or("E_TYPE: exact effect fields")?;
   if shape["additional"]==false{let keys=fields.keys().map(|k|json!(k).to_string()).collect::<Vec<_>>().join(",");checks.push(format!("set({x}).issubset(set([{keys}]))"));}
   for(k,t)in fields{let name=json!(k).to_string();let sub=python_shape(t,&format!("{x}[{name}]"),depth+1)?;
    checks.push(if source_projection::record_field_optional(shape,k){format!("({name} not in {x} or ({sub}))")}else{format!("({name} in {x} and ({sub}))")});
   }checks.join(" and ")},
  "union"=>shape["options"].as_array().ok_or("E_TYPE: effect union options")?.iter().map(|v|python_shape(v,x,depth+1).map(|p|format!("({p})"))).collect::<Result<Vec<_>,_>>()?.join(" or "),
  _=>return Err("E_UNSUPPORTED: typed effect validator source shape".into())
 };Ok(format!("({pred})"))
}
fn interface_source(contract:&Value,caps:&[Capability])->Result<Value,String>{
 let mut src=String::from("import math\nfrom transition import solve as _transition\nfrom schedule import solve as _schedule\nfrom receipt_admission import solve as _admit\n");
 src.push_str(&format!("def state_ok(x):\n    return {}\ndef event_ok(x):\n    return {}\n",python_shape(&contract["stateShape"],"x",0)?,python_shape(&contract["eventShape"],"x",0)?));
 let mut req=vec![];let mut response=vec![];
 for cap in caps{let op=json!(cap.name).to_string();req.push(format!("(op == {op} and {})",python_shape(&cap.request,"x",0)?));response.push(format!("(op == {op} and {} and {})",python_shape(&cap.response,"x",0)?,python_shape(&cap.event,"event",0)?));}
 src.push_str(&format!("def request_ok(op, x):\n    return {}\ndef response_ok(op, x, event):\n    return {}\n",req.join(" or "),response.join(" or ")));
 // Fixed adapter code only enforces the generated interface. All application
 // state transitions, scheduling relations and operation response bindings
 // remain independently synthesized native procedure bodies above.
 src.push_str(r#"
def intent_ok(x):
    return type(x) is dict and set(x) == {'ticket','operation','request'} and type(x['ticket']) is str and bool(x['ticket']) and request_ok(x['operation'], x['request'])

def transition(state, event):
    if not state_ok(state) or not event_ok(event):
        raise ValueError('original transition interface')
    out = _transition({'state': state, 'event': event})
    if type(out) is not dict or set(out) != {'state','intents'} or not state_ok(out['state']) or type(out['intents']) is not list or not all(intent_ok(x) for x in out['intents']) or len({x['ticket'] for x in out['intents']}) != len(out['intents']):
        raise ValueError('original transition result interface')
    return out

def schedule(running, queued):
    if type(running) is not list or type(queued) is not list or not all(intent_ok(x) for x in running + queued) or len({x['ticket'] for x in running + queued}) != len(running) + len(queued):
        raise ValueError('original scheduler intent interface')
    return _schedule({'running': running, 'queued': queued})

def admit_receipt(running, receipt):
    if type(running) is not list or not all(intent_ok(x) for x in running) or type(receipt) is not dict or set(receipt) != {'ticket','operation','response','event'}:
        return False
    if type(receipt['ticket']) is not str or not response_ok(receipt['operation'], receipt['response'], receipt['event']):
        return False
    return _admit({'running': running, 'receipt': receipt}) is True
"#);
 Ok(json!({"path":"effect_interfaces.py","sha256":sha(&src),"source":src}))
}
/// Original exact capability contract admits protocol generation but grants
/// no authority. The application-specific reducer comes only from native
/// objective fit, and independent traces are never consulted in its search.
pub(super) fn run(q:&Value,objective:&str,obligations:&Value,b:&mut Budget,cancel:&AtomicBool)->Result<Option<Value>,String>{
 let Some(doc)=q.get("reviewedEffectProtocolContract").filter(|v|!v.is_null())else{return Ok(None);};
 let (root,text,pin)=super::source_effect_architecture::exact_document(doc)?;
 let contract:Value=serde_json::from_str(&text).map_err(|_|"E_SOURCE: reviewed exact effect protocol JSON")?;
 if contract["schema"]!="asterion.control.original-effect-protocol-contract/1"||contract["originalObjectiveSha256"]!=sha(objective)||root==q["sourceRoot"]||contract["externalEffectsAuthorized"]!=false{return Err("E_PROVENANCE: distinct exact reviewed original objective-bound inert effect protocol contract".into());}
 let caps=capabilities(&contract,objective)?;exact_shape(&contract["stateShape"])?;exact_shape(&contract["eventShape"])?;
 let scheduler=scheduler(&caps)?;let admission=receipt_admission(&caps)?;
 let fit=super::repository_system_invention::examples(objective)?;
 let mut result=json!({"schema":"asterion.control.synthesized-effect-protocol/1","originalObjective":objective,"originalObligationContract":obligations,"originalCapabilityContractSourceRoot":root,"originalCapabilityContractSha256":pin,"actualTypedCapabilityInterfaces":contract["capabilities"],"stateInterface":contract["stateShape"],"eventInterface":contract["eventShape"],"generatedFiles":[],"actualWholeOriginalObjectiveFulfillmentEstablished":false,"actualExternalEffectHostImplemented":false,"externalEffectsAuthorized":false,"productionActivationAuthorized":false,"publicationAuthorized":false});
 if fit.len()<3{result["state"]=json!("native-effect-protocol-transition-behavior-unresolved");result["unresolvedOriginalRequirements"]=json!(["original state/event to state/intents transition constraints or source behavior","actual resource host implementation and independent effect execution","restart and concurrency histories"]);return Ok(Some(result));}
 for e in &fit{transition_shape(&contract,&e.input,&e.output,&caps)?;}
 let mut task=q.clone();for k in ["independentEvaluationDocument","independentEffectWorkflowDocument","reviewedServiceContractDocument","reviewedEffectProtocolContract"]{task.as_object_mut().unwrap().remove(k);}
 task["targetLanguage"]=json!("python");
 let fit_model=json!({"fitEvidence":{"actualOriginalTransitionExamples":fit.iter().map(|e|json!({"input":e.input,"output":e.output,"sourceSpan":[e.span.0,e.span.1]})).collect::<Vec<_>>(),"sourceContractSha256":pin,"independentOriginalEvidence":false},"falsificationCases":[]});
 let candidate=super::repository_system_invention::run_with_fit(&task,fit.clone(),Some(&fit_model),cancel)?;
 if !candidate["program"].is_object(){result["state"]=json!("native-effect-protocol-transition-synthesis-unresolved");result["actualTransitionSearch"]=candidate;return Ok(Some(result));}
 let reducer=&candidate["program"];analysis::pure_closed(reducer)?;
 let freeze=digest("control.original-effect-protocol.frozen",&json!({"contractSha256":pin,"reducer":reducer,"scheduler":scheduler,"receiptAdmission":admission}))?;
 let mut modules=vec![emitted(reducer,"transition.py")?,emitted(&scheduler,"schedule.py")?,emitted(&admission,"receipt_admission.py")?,interface_source(&contract,&caps)?];
 result["frozenArchitectureDigest"]=json!(freeze);result["transitionProgram"]=reducer.clone();result["scheduleProgram"]=scheduler.clone();result["receiptAdmissionProgram"]=admission.clone();result["actualTransitionSearch"]=candidate;
 // On original transition observations, compare generated scheduling IR
 // with a separately implemented conflict oracle. These are development
 // law replays, not independently authored original application evidence.
 let mut laws=vec![];for e in &fit{
  let queue=e.output["intents"].as_array().unwrap();let expected=independent_scheduler(&caps,&[],queue)?;
  let actual=b.run(&scheduler,&json!({"running":[],"queued":queue}),cancel)?;
  if actual["output"]!=expected{return Err("E_INTEGRITY: generated scheduler violated exact capability conflict relation".into());}
  laws.push(json!({"actual":actual["output"],"expectedFromTypedContract":expected,"independentOriginalEvidence":false,"receipt":actual["receipt"]}));
 }result["scheduleDevelopmentLawReplays"]=json!(laws);
 let mut independent=vec![];let mut all=true;
 if let Some(doc)=q.get("independentEffectProtocolDocument").filter(|v|!v.is_null()){
  let (r,t,h)=super::source_effect_architecture::exact_document(doc)?;
  if r==root||r==q["sourceRoot"]||h==pin||h==sha(objective)||q["reviewedSourceRepositories"].as_array().into_iter().flatten().any(|d|d["sourceRoot"]==r)||q["independentEvaluationDocument"]["sourceRoot"]==r||q["independentEvaluationDocument"]["sha256"]==h{return Err("E_PROVENANCE: distinct original independent effect traces required".into());}
  let d:Value=serde_json::from_str(&t).map_err(|_|"E_EVIDENCE: original independent protocol histories")?;
  if d["schema"]!="asterion.control.independent-effect-protocol-histories/1"||d["originalObjectiveSha256"]!=sha(objective){return Err("E_EVIDENCE: independent history original objective changed".into());}
  let mut seen=BTreeSet::new();
  for history in d["histories"].as_array().filter(|a|(2..=32).contains(&a.len())).ok_or("E_EVIDENCE: original independent effect histories")?{
   let mut state=history["initialState"].clone();matches(&contract["stateShape"],&state)?;
   let mut running=Vec::<Value>::new();let mut queued=Vec::<Value>::new();let mut issued=BTreeSet::<String>::new();let mut rows=vec![];
   for step in history["steps"].as_array().filter(|a|(1..=64).contains(&a.len())).ok_or("E_EVIDENCE: original independent history step extent")?{
    if let Some(checkpoint)=step.get("expectedRestartSnapshot").filter(|x|!x.is_null()){
     let actual=json!({"state":state,"running":running,"queued":queued,"issuedTickets":issued});let matched=actual==*checkpoint;all&=matched;rows.push(json!({"actualRestartSnapshot":actual,"matched":matched,"actualDiskPersistenceEstablished":false}));
    }
    if let Some(receipt)=step.get("receipt").filter(|x|!x.is_null()){
     let admitted=b.run(&admission,&json!({"running":running,"receipt":receipt}),cancel)?["output"]==true;
     let cap=capability(&caps,&receipt["operation"])?;
     if !admitted||matches(&cap.response,&receipt["response"]).is_err()||matches(&cap.event,&receipt["event"]).is_err(){all=false;rows.push(json!({"receiptRejected":true,"matched":false}));break;}
     running.retain(|i|i["ticket"]!=receipt["ticket"]);
     // Receipt is explicitly supplied by independent test, not fetched.
     // The original event must identify exactly this same receipt.
     if step["event"]!=receipt["event"]{all=false;rows.push(json!({"receiptEventBindingMismatch":true,"matched":false}));break;}
    }
    let input=json!({"state":state,"event":step["event"]});if fit.iter().any(|e|e.input==input)||!seen.insert(input.to_string()){return Err("E_PROVENANCE: independent transition input repeats original fit or prior independent case".into());}
    let actual=b.run(reducer,&input,cancel)?;transition_shape(&contract,&input,&actual["output"],&caps)?;
    let matched=actual["output"]==step["expectedTransition"];all&=matched;state=actual["output"]["state"].clone();
    for i in actual["output"]["intents"].as_array().unwrap(){if !issued.insert(nonempty(i,"ticket")?){return Err("E_INTEGRITY: application proposed previously issued capability ticket".into());}queued.push(i.clone());}
    let schedule=b.run(&scheduler,&json!({"running":running,"queued":queued}),cancel)?["output"].clone();
    let expected=step["expectedSchedule"].clone();let scheduled=schedule==expected;all&=scheduled;queued=schedule["blocked"].as_array().unwrap().clone();running.extend(schedule["selected"].as_array().unwrap().iter().cloned());
    rows.push(json!({"actualTransition":actual["output"],"actualSchedule":schedule,"expectedSchedule":expected,"matched":matched&&scheduled,"sourceReceipt":actual["receipt"]}));
   }independent.push(json!({"sourceRoot":r,"sourceSha256":h,"actualSteps":rows,"finalState":state,"running":running,"queued":queued}));
  }
 }
 result["actualIndependentInertProtocolHistories"]=json!(independent);result["actualIndependentNativeProtocolBehaviorEstablished"]=json!(all&&independent.len()>=2);
 result["state"]=json!(if !all{"native-frozen-effect-protocol-failed-independent-history"}else{"native-synthesized-effect-protocol-source-proposed-host-effects-unresolved"});
 if all{
  let manifest=json!({"schema":"asterion.control.synthesized-effect-protocol-abi/1","frozenArchitectureDigest":freeze,"contract":contract,"moduleInterfaces":{"transition.py":"state/event -> next-state/intents","schedule.py":"running/queued -> selected/blocked","receipt_admission.py":"running/receipt -> operation, ticket and exact event response correlation-admitted boolean"},"generatedTypedInterfaceModule":"effect_interfaces.py","actualHostUseOfTypedInterfaceEstablished":false,"actualExternalEffectExecutionAuthorized":false,"actualHostRestartPersistenceEstablished":false});
  let source=manifest.to_string();modules.push(json!({"path":"effect_protocol.json","source":source,"sha256":sha(&source)}));result["generatedFiles"]=json!(modules);
 }
 result["receipt"]=b.receipt();Ok(Some(result))
}
