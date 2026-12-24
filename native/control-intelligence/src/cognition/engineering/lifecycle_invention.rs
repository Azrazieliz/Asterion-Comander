//! Native event-lifecycle graph construction and cross-language background
//! execution source. The event graph comes from original behavioral clauses;
//! the generic durable queue host lowering is reusable infrastructure, not
//! an application-domain engine or permission to invoke ambient effects.
use super::{digest,nonempty,resident_bytes};use serde_json::{json,Value};use std::{collections::{BTreeMap,BTreeSet,VecDeque},sync::atomic::{AtomicBool,Ordering}};
fn c(v:Value)->Value{json!({"op":"const","value":v})}fn v(n:&str)->Value{json!({"op":"var","name":n})}
fn g(x:Value,k:&str)->Value{json!({"op":"get","value":x,"path":format!("/{k}")})}
fn arr(x:Vec<Value>)->Value{json!({"op":"array","items":x})}fn rec(x:Vec<(&str,Value)>)->Value{json!({"op":"record","fields":x.into_iter().collect::<BTreeMap<_,_>>()})}
fn eq(a:Value,b:Value)->Value{json!({"op":"compare","operator":"eq","args":[a,b]})}
fn and(x:Vec<Value>)->Value{json!({"op":"and","items":x})}
fn iff(x:Value,y:Value,n:Value)->Value{json!({"op":"if","condition":x,"then":y,"else":n})}
fn letv(n:&str,x:Value,b:Value)->Value{json!({"op":"let","bindings":[{"name":n,"value":x}],"body":b})}
fn call(n:&str,args:Vec<Value>)->Value{json!({"op":"call","name":n,"args":args})}
fn add(a:Value,b:Value)->Value{json!({"op":"integer","operator":"add","args":[a,b]})}
fn concat(a:Value,b:Value)->Value{json!({"op":"concat","args":[a,b]})}
fn fold(x:Value,start:Value,item:&str,acc:&str,body:Value)->Value{json!({"op":"fold","value":x,"initial":start,"itemName":item,"indexName":format!("generated-lifecycle-ordinal:{item}:{acc}"),"accumulatorName":acc,"body":body})}
fn map(x:Value,item:&str,b:Value)->Value{json!({"op":"map","value":x,"itemName":item,"indexName":format!("generated-lifecycle-map:{item}"),"body":b})}
fn function(params:&[&str],body:Value)->Value{json!({"parameters":params,"body":body})}
fn words(source:&str)->Vec<String>{source.split(|c:char|!c.is_alphanumeric()&&c!='_').filter(|s|!s.is_empty()).map(str::to_lowercase).collect()}
fn state_name(s:&[String])->Option<String>{let words=s.iter().filter(|x|!matches!(x.as_str(),"the"|"a"|"an"|"state")).map(String::as_str).collect::<Vec<_>>();(!words.is_empty()).then(||words.join("_"))}
fn clauses(text:&str,root:&str)->Result<Vec<Value>,String>{let mut out=vec![];let mut a=0;
 for(end,ch)in text.char_indices().chain(std::iter::once((text.len(),'\n'))){if matches!(ch,'.'|';'|'\n'){if a<end&&!text[a..end].trim().is_empty(){let row=json!({"sourceRoot":root,"span":[a,end],"text":&text[a..end]});out.push(json!({"id":digest("control.lifecycle.original-clause",&row)?,"source":row}));}a=end.saturating_add(ch.len_utf8());}}
 Ok(out)}
/// Derive an executable effect lifecycle when the original objective states
/// the product's transport, sink and execution requirements, but does not
/// tell Control the state graph. The generic effect algebra determines
/// creation, start, completion, failure, retry, cancellation and recovery;
/// labels and implementation details are inferred, not quoted owner rules.
fn infer_resource_lifecycle(original:&str,clauses:&[Value])->Option<Value>{
 let first=words(clauses.first()?["source"]["text"].as_str()?);
 if !first.first().is_some_and(|v|matches!(v.as_str(),"build"|"create"|"construct"|"implement"|"design"))||
    !first.iter().any(|v|matches!(v.as_str(),"application"|"app"|"manager"|"workspace"|"system")){return None;}
 if clauses.iter().any(|r|words(r["source"]["text"].as_str().unwrap_or("")).first().is_some_and(|w|w=="when")){return None;}
 let all=words(original);
 // Do not mistake explicitly requested unavailable behavior for a completed
 // design. These are currently unmapped technical requirements, not policy
 // or content restrictions.
 if all.iter().any(|w|matches!(w.as_str(),"pause"|"paused"|"resume"|"authentication"|"oauth"|"upload"|"checksum"|"range"|"conflict")){return None;}
 let mut roles=BTreeMap::<&str,Vec<Value>>::new();let mut unresolved=vec![];
 for row in clauses{
  let w=words(row["source"]["text"].as_str()?);let has=|choices:&[&str]|w.iter().any(|v|choices.contains(&v.as_str()));let mut used=false;
  let mut add_role=|role:&'static str,condition:bool|{if condition{roles.entry(role).or_default().push(row["id"].clone());used=true;}};
  add_role("transport",has(&["download","downloads","fetch","fetches","retrieve","retrieves","read","reads","transfer","transfers"])&&has(&["http","https","url","urls","uri","uris","addresses","endpoint","endpoints"]));
  add_role("sink",has(&["file","files"])&&has(&["local","save","saves","write","writes","store","stores","destination"]));
  add_role("concurrency",has(&["concurrent","concurrently","parallel","parallelism"]));
  add_role("background",has(&["background","asynchronous","async"]));
  add_role("persistence",has(&["persistent","persist","durable","restart","restarts","preserve","retain"]));
  add_role("history",has(&["history","journal"]));
  add_role("retry",has(&["retry","retries"]));
  add_role("cancellation",has(&["cancel","cancellation","cancelling"]));
  if !used{unresolved.push(row.clone());}
 }
 for role in ["transport","sink","concurrency","background","persistence","history","retry","cancellation"]{if !roles.contains_key(role){return None;}}
 if !unresolved.is_empty(){return None;}
 let entity=if all.iter().any(|w|matches!(w.as_str(),"job"|"jobs")){"job"}else if all.iter().any(|w|matches!(w.as_str(),"resource"|"resources")){"resource"}else if all.iter().any(|w|matches!(w.as_str(),"file"|"files")){"file"}else{return None;};
 let mut title=first.iter().skip(1).skip_while(|w|matches!(w.as_str(),"a"|"an"|"the")).take_while(|w|!matches!(w.as_str(),"application"|"app"|"that"|"which")).cloned().collect::<Vec<_>>().join(" ");
 if title.trim().is_empty(){title=format!("{entity} workspace");}
 let evidence=|roles_needed:&[&str]|roles_needed.iter().flat_map(|role|roles.get(role).into_iter().flatten().filter_map(Value::as_str).map(str::to_owned)).collect::<BTreeSet<_>>();
 let mut transitions=vec![];
 for (from,event,to,requirements,reason) in [
  ("pending","start","running",&["transport","background"][..],"a queued asynchronous effect begins execution"),
  ("running","complete","completed",&["transport","sink"][..],"successful read and atomic destination publication finish the effect"),
  ("running","fail","failed",&["transport","sink","retry"][..],"transport or sink failure leaves the prior destination intact"),
  ("failed","retry","pending",&["retry"][..],"an explicitly requested failed effect is queued for a fresh attempt"),
  ("pending","cancel","cancelled",&["cancellation"][..],"waiting work can be cancelled before external execution"),
  ("running","cancel","cancelled",&["cancellation"][..],"running work can be interrupted before destination publication"),
  ("running","interrupt","pending",&["persistence","background"][..],"restart restores interrupted unfinished work to the durable queue")
 ]{
  let evidence=evidence(requirements);let first=evidence.iter().next()?.clone();
  transitions.push(json!({"from":from,"event":event,"to":to,"sourceRequirement":first,"supportingSourceRequirements":evidence,"inferredImplementationTransition":true,"originalTransitionExplicitlyProvided":false,"derivation":reason}));
 }
 let effect=json!({"schema":"asterion.control.generated-stream-effect-pipeline/1","originalActiveState":"running","creationEvent":"enqueue","initialState":"pending","startEvent":"start","successEvent":"complete","failureEvent":"fail","retryEvent":"retry","cancellationEvent":"cancel","interruptionEvent":"interrupt",
  "inputFields":[{"id":"source_url","type":"owner-supplied-http-address"},{"id":"destination_file","type":"owner-supplied-local-file"}],
  "dataflow":[{"id":"source","primitive":"read-http-stream"},{"id":"sink","primitive":"atomic-local-file-publish","dependsOn":["source"]}],
  "parallelEffectWorkers":"caller supplied physical concurrency budget","durableJobManifest":true,"serialOriginalEventJournal":true,"externalEffectsAuthorizedDuringConstruction":false,"originalLifecycleEventLabelsPreserved":false,"eventLabelsDerivedAsImplementationChoices":true});
 Some(json!({"schema":"asterion.control.original-event-lifecycle-contract/1","complete":true,"graphDerivation":"inferred-typed-effect-lifecycle","productIntentTitle":title,"originalEntity":entity,"createEvent":"enqueue","initialState":"pending","states":["cancelled","completed","failed","pending","running"],"terminalStatesInferredFromOriginalGraph":["cancelled","completed"],"transitions":transitions,"effectPipeline":effect,"unresolvedOriginalClauses":[],"unreachableTransitions":[],"sourceClauses":clauses,"originalGoalRoleEvidence":roles,
  "inferredImplementationAssumptions":["Original effects use HTTP/HTTPS and local files.","Atomic local publication preserves prior destination on transport failure or cancellation.","A retry starts the incomplete effect again, not a byte-range partial resume.","Interrupted running effects return to a persistent pending queue.","One serial journal preserves member event order; effects may run concurrently under physical admission."],
  "executionArchitecture":{"mode":"durable-serial-event-worker","persistent":true,"historyRequested":true,"externalEffectsAuthorized":false,"assumption":"isolated entity IDs and atomic local lifecycle event application; one serial journal owner preserves event order, not an external effect executor"},"fullOriginalObjectiveInterpreted":false}))
}
/// Events, states and entity identities are original semantic roles. The
/// compiler has no fixed "download", "media", "sync" or domain operation list.
fn derive(original:&str,root:&str)->Result<Value,String>{
 let clauses=clauses(original,root)?;let mut initial=None;let mut entity=None;let mut create_event=None;let mut transitions=vec![];let mut unresolved=vec![];let mut async_required=false;let mut durable=false;let mut history=false;let mut read_state=None;let mut source_http=false;let mut sink_atomic=false;let mut parallel_effects=false;
 // Derive the new-record event first, regardless of original clause order.
 for row in &clauses{
  let w=words(row["source"]["text"].as_str().unwrap_or(""));
  if w.first().is_none_or(|x|x!="when"){continue;}
  let Some(new)=w.iter().position(|x|x=="new")else{continue;};
  let Some(at)=w.iter().rposition(|x|matches!(x.as_str(),"begins"|"starts"|"becomes"))else{continue;};
  if at<new+3{continue;}
  let label=w[new+1].clone();let event=state_name(&w[new+2..at].iter().filter(|x|!matches!(x.as_str(),"it"|"is"|"are")).cloned().collect::<Vec<_>>());
  let state=state_name(&w[at+1..]);if let(Some(event),Some(state))=(event,state){
   if initial.as_ref().is_some_and(|x|x!=&state)||entity.as_ref().is_some_and(|x|x!=&label)||create_event.as_ref().is_some_and(|x|x!=&event){return Ok(json!({"complete":false,"reason":"conflicting original initial lifecycle clauses"}));}
   initial=Some(state);entity=Some(label);create_event=Some(event);
  }
 }
 let(Some(initial),Some(entity),Some(create_event))=(initial,entity,create_event)else{
  if let Some(inferred)=infer_resource_lifecycle(original,&clauses){return Ok(inferred);}
  return Ok(json!({"complete":false,"reason":"original creation event, entity and initial state not established; no complete supported high-level effect lifecycle derivation","sourceClauses":clauses}));
 };
 for row in &clauses{
  let w=words(row["source"]["text"].as_str().unwrap_or(""));let mut used=false;
  if w.first().is_some_and(|x|x=="when"){
   let Some(at)=w.iter().rposition(|x|matches!(x.as_str(),"begins"|"starts"|"becomes"))else{unresolved.push(row.clone());continue;};
   let prefix=&w[1..at];if prefix.iter().any(|x|x=="new"){used=true;}
   else if let Some(pos)=prefix.iter().position(|x|x==&entity){
    let before=state_name(&prefix[..pos]);let event=state_name(&prefix[pos+1..].iter().filter(|x|!matches!(x.as_str(),"it"|"is"|"are"|"receives")).cloned().collect::<Vec<_>>());let after=state_name(&w[at+1..]);
    if let(Some(before),Some(event),Some(after))=(before,event,after){
     let conflicting=transitions.iter().any(|r:&Value|r["from"]==before&&r["event"]==event&&r["to"]!=after);
     if conflicting{return Ok(json!({"complete":false,"reason":"conflicting original event transitions","sourceClause":row}));}
     if !transitions.iter().any(|r:&Value|r["from"]==before&&r["event"]==event){transitions.push(json!({"from":before,"event":event,"to":after,"sourceRequirement":row["id"]}));}used=true;
    }
   }
  }else if w.first().is_some_and(|x|x=="while")&&w.iter().any(|x|matches!(x.as_str(),"read"|"retrieve"|"fetch"))&&w.iter().any(|x|x=="http")&&w.iter().any(|x|matches!(x.as_str(),"url"|"uri"|"endpoint"))&&w.iter().any(|x|x=="bytes"){
   if let Some(state)=w.get(1){if read_state.as_ref().is_some_and(|v|v!=state){return Ok(json!({"complete":false,"reason":"original resource effect has ambiguous active states"}));}read_state=Some(state.clone());source_http=true;used=true;}
  }else if w.iter().any(|x|matches!(x.as_str(),"store"|"write"|"persist"))&&w.iter().any(|x|matches!(x.as_str(),"atomic"|"atomically"))&&w.iter().any(|x|x=="bytes")&&w.iter().any(|x|x=="destination")&&w.iter().any(|x|x=="file"){
   sink_atomic=true;used=true;
  }else if w.first().is_some_and(|x|matches!(x.as_str(),"create"|"build"|"design"|"manage"|"track"|"construct"|"preserve"|"retain"|"return"|"report"|"run")){
   if w.iter().any(|x|matches!(x.as_str(),"background"|"asynchronous"|"async")){async_required=true;used=true;}
   if w.iter().any(|x|matches!(x.as_str(),"concurrent"|"concurrently"|"parallel"|"parallelism")){parallel_effects=true;used=true;}
   if w.iter().any(|x|matches!(x.as_str(),"persistent"|"persist"|"durable"|"restart"|"sessions"|"preserve"|"retain")){durable=true;used=true;}
   if w.iter().any(|x|matches!(x.as_str(),"history"|"journal"|"events")){history=true;used=true;}
   if w.iter().any(|x|matches!(x.as_str(),"lifecycle"|"state"|"workspace")){used=true;}
  }
  if !used{unresolved.push(row.clone());}
 }
 if transitions.is_empty(){return Ok(json!({"complete":false,"reason":"no original executable lifecycle transition derived","sourceClauses":clauses}));}
 let mut states=BTreeSet::from([initial.clone()]);let mut frontier=vec![initial.clone()];let mut reachable=vec![];
 while let Some(state)=frontier.pop(){for t in &transitions{if t["from"]==state{reachable.push(t.clone());let after=t["to"].as_str().unwrap().to_owned();if states.insert(after.clone()){frontier.push(after);}}}}
 let inaccessible=transitions.iter().filter(|t|!reachable.contains(t)).cloned().collect::<Vec<_>>();
 let terminal=states.iter().filter(|s|!transitions.iter().any(|r|r["from"]==**s)).cloned().collect::<Vec<_>>();
 let mut effect=Value::Null;
 if source_http||sink_atomic{
  if !(source_http&&sink_atomic&&async_required&&durable&&parallel_effects){return Ok(json!({"complete":false,"reason":"original resource pipeline requires a complete transport, atomic destination and declared durable concurrent worker architecture","sourceClauses":clauses}));}
  let active=read_state.unwrap();if !states.contains(&active){return Ok(json!({"complete":false,"reason":"original resource effect active state is unreachable","sourceClauses":clauses}));}
  let unique=|rows:Vec<&Value>|->Option<Value>{if rows.len()==1{Some(rows[0].clone())}else{None}};
  let start=unique(transitions.iter().filter(|r|r["from"]==initial&&r["to"]==active).collect());
  let success=unique(transitions.iter().filter(|r|r["from"]==active&&r["event"].as_str().is_some_and(|e|e.starts_with("succeed")||e.starts_with("complete")||e.starts_with("finish"))).collect());
  let failure=unique(transitions.iter().filter(|r|r["from"]==active&&r["event"].as_str().is_some_and(|e|e.starts_with("fail"))).collect());
  let cancel=unique(transitions.iter().filter(|r|r["from"]==active&&r["event"].as_str().is_some_and(|e|e.starts_with("cancel"))).collect());
  let(Some(start),Some(success),Some(failure),Some(cancel))=(start,success,failure,cancel)else{return Ok(json!({"complete":false,"reason":"original graph does not uniquely bind resource start, success, failure and cancellation events"}));};
  let retry=unique(transitions.iter().filter(|r|r["from"]==failure["to"]&&r["to"]==initial).collect());
  let Some(retry)=retry else{return Ok(json!({"complete":false,"reason":"original graph does not uniquely bind failed resource retry"}));};
  if !transitions.iter().any(|r|r["from"]==initial&&r["event"]==cancel["event"]){return Ok(json!({"complete":false,"reason":"original graph does not establish queued resource cancellation"}));}
  let recovery=unique(transitions.iter().filter(|r|r["from"]==active&&r["event"].as_str().is_some_and(|e|e.starts_with("interrupt"))).collect()).map(|r|r["event"].clone()).unwrap_or(Value::Null);
  effect=json!({"schema":"asterion.control.generated-stream-effect-pipeline/1","originalActiveState":active,"creationEvent":create_event,"initialState":initial,"startEvent":start["event"],"successEvent":success["event"],"failureEvent":failure["event"],"retryEvent":retry["event"],"cancellationEvent":cancel["event"],"interruptionEvent":recovery,
   "inputFields":[{"id":"source_url","type":"owner-supplied-http-address"},{"id":"destination_file","type":"owner-supplied-local-file"}],
   "dataflow":[{"id":"source","primitive":"read-http-stream"},{"id":"sink","primitive":"atomic-local-file-publish","dependsOn":["source"]}],
   "parallelEffectWorkers":"caller supplied physical concurrency budget","durableJobManifest":true,"serialOriginalEventJournal":true,"externalEffectsAuthorizedDuringConstruction":false,"originalLifecycleEventLabelsPreserved":true});
 }
 Ok(json!({"schema":"asterion.control.original-event-lifecycle-contract/1","complete":unresolved.is_empty()&&inaccessible.is_empty(),"originalEntity":entity,"createEvent":create_event,"initialState":initial,"states":states,"terminalStatesInferredFromOriginalGraph":terminal,"transitions":transitions,"effectPipeline":effect,"unresolvedOriginalClauses":unresolved,"unreachableTransitions":inaccessible,"sourceClauses":clauses,
 "executionArchitecture":{"mode":if async_required{"durable-serial-event-worker"}else{"explicit-event-application"},"persistent":durable,"historyRequested":history,"externalEffectsAuthorized":false,"assumption":"isolated entity IDs and atomic local lifecycle event application; one serial journal owner preserves event order, not an external effect executor"},"fullOriginalObjectiveInterpreted":false}))
}
fn blank()->Value{json!({"records":[],"history":[],"accepted":0,"rejected":0})}
fn build(contract:&Value)->Result<Value,String>{
 let initial=contract["initialState"].clone();let create=contract["createEvent"].clone();
 let mut functions=BTreeMap::<String,Value>::new();
 functions.insert("lookup".into(),function(&["records","id"],fold(v("records"),rec(vec![("found",c(json!(false))),("state",c(Value::Null)),("revision",c(json!(0)))]),"record","prior",
  iff(eq(g(v("record"),"id"),v("id")),rec(vec![("found",c(json!(true))),("state",g(v("record"),"state")),("revision",g(v("record"),"revision"))]),v("prior")))));
 let mut route=rec(vec![("accepted",c(json!(false))),("next",v("state"))]);
 for edge in contract["transitions"].as_array().ok_or("E_LIFECYCLE: original transitions")?.iter().rev(){
  route=iff(and(vec![eq(v("state"),c(edge["from"].clone())),eq(v("event"),c(edge["event"].clone()))]),rec(vec![("accepted",c(json!(true))),("next",c(edge["to"].clone()))]),route);
 }
 functions.insert("transition".into(),function(&["state","event"],route));
 let selection=iff(g(v("prior"),"found"),call("transition",vec![g(v("prior"),"state"),g(v("event"),"kind")]),
  iff(eq(g(v("event"),"kind"),c(create)),rec(vec![("accepted",c(json!(true))),("next",c(initial))]),rec(vec![("accepted",c(json!(false))),("next",c(Value::Null))])));
 let chosen=iff(eq(g(v("event"),"id"),c(json!(""))),rec(vec![("accepted",c(json!(false))),("next",g(v("prior"),"state"))]),selection);
 let new_record=rec(vec![("id",g(v("event"),"id")),("state",g(v("route"),"next")),("revision",add(g(v("prior"),"revision"),c(json!(1))))]);
 let updated=iff(g(v("route"),"accepted"),
  iff(g(v("prior"),"found"),map(g(v("world"),"records"),"row",iff(eq(g(v("row"),"id"),g(v("event"),"id")),v("next_record"),v("row"))),concat(g(v("world"),"records"),arr(vec![v("next_record")]))),
  g(v("world"),"records"));
 let log=rec(vec![("id",g(v("event"),"id")),("kind",g(v("event"),"kind")),("before",g(v("prior"),"state")),("after",g(v("route"),"next")),("accepted",g(v("route"),"accepted"))]);
 let result=rec(vec![("records",updated),("history",concat(g(v("world"),"history"),arr(vec![log]))),("accepted",add(g(v("world"),"accepted"),iff(g(v("route"),"accepted"),c(json!(1)),c(json!(0))))),("rejected",add(g(v("world"),"rejected"),iff(g(v("route"),"accepted"),c(json!(0)),c(json!(1)))))]);
 functions.insert("step".into(),function(&["world","event"],letv("prior",call("lookup",vec![g(v("world"),"records"),g(v("event"),"id")]),letv("route",chosen,letv("next_record",new_record,result)))));
 let body=letv("problem",json!({"op":"input","path":"/problem"}),fold(g(v("problem"),"events"),iff(eq(g(v("problem"),"prior"),c(Value::Null)),c(blank()),g(v("problem"),"prior")),"event","world",call("step",vec![v("world"),v("event")])));
 let program=json!({"schema":"asterion.program/1","numericPolicy":"strict-reference-v1","functions":functions,"body":body});super::analysis::pure_closed(&program)?;Ok(program)
}
/// Separate imperative transition lookup is an oracle over the explicit
/// original graph, not the generated candidate state function.
pub(super) fn oracle(contract:&Value,problem:&Value)->Result<Value,String>{
 let mut world=if problem["prior"].is_null(){blank()}else{problem["prior"].clone()};
 let mut records=world["records"].as_array().ok_or("E_LIFECYCLE: original records")?.clone();
 let mut history=world["history"].as_array().ok_or("E_LIFECYCLE: original history")?.clone();let(mut accepted,mut rejected)=(world["accepted"].as_u64().unwrap_or(0),world["rejected"].as_u64().unwrap_or(0));
 for event in problem["events"].as_array().ok_or("E_LIFECYCLE: original events")?{
  let id=event["id"].as_str().ok_or("E_LIFECYCLE: event owner member")?;let kind=event["kind"].as_str().ok_or("E_LIFECYCLE: event kind")?;
  let pos=records.iter().position(|r|r["id"]==id);let before=pos.map(|p|records[p]["state"].clone()).unwrap_or(Value::Null);
  let next=if id.is_empty(){None}else if let Some(p)=pos{contract["transitions"].as_array().unwrap().iter().find(|r|r["from"]==records[p]["state"]&&r["event"]==kind).map(|r|r["to"].clone())}
  else if contract["createEvent"]==kind{Some(contract["initialState"].clone())}else{None};
  let ok=next.is_some();let after=next.unwrap_or_else(||before.clone());
  if ok{accepted+=1;let revision=pos.map(|p|records[p]["revision"].as_u64().unwrap_or(0)+1).unwrap_or(1);let row=json!({"id":id,"state":after,"revision":revision});if let Some(p)=pos{records[p]=row;}else{records.push(row);}}else{rejected+=1;}
  history.push(json!({"id":id,"kind":kind,"before":before,"after":after,"accepted":ok}));
 }
 world["records"]=json!(records);world["history"]=json!(history);world["accepted"]=json!(accepted);world["rejected"]=json!(rejected);Ok(world)
}
fn scenarios(contract:&Value)->Result<Vec<Value>,String>{
 let edges=contract["transitions"].as_array().unwrap();let initial=contract["initialState"].as_str().unwrap();let create=contract["createEvent"].as_str().unwrap();
 let mut paths=BTreeMap::from([(initial.to_owned(),Vec::<String>::new())]);let mut queue=VecDeque::from([initial.to_owned()]);
 while let Some(state)=queue.pop_front(){for edge in edges.iter().filter(|r|r["from"]==state){let to=edge["to"].as_str().unwrap().to_owned();if !paths.contains_key(&to){let mut path=paths[&state].clone();path.push(edge["event"].as_str().unwrap().to_owned());paths.insert(to.clone(),path);queue.push_back(to);}}}
 let mut cases=vec![];
 let mut push=|events:Vec<Value>,prior:Value,partition:&str,origin:&str|->Result<(),String>{let problem=json!({"prior":prior,"events":events});let expected=oracle(contract,&problem)?;cases.push(json!({"id":digest("control.lifecycle.original-prospective",&json!({"problem":problem,"origin":origin}))?,"input":problem,"expected":expected,"partition":partition,"origin":origin,"independentlyAuthored":false}));Ok(())};
 for(i,edge)in edges.iter().enumerate(){let id=format!("original_member_{i}");let mut events=vec![json!({"id":id,"kind":create})];for event in &paths[edge["from"].as_str().unwrap()]{events.push(json!({"id":id,"kind":event}));}events.push(json!({"id":id,"kind":edge["event"]}));push(events,Value::Null,if i%3==0{"fit"}else if i%3==1{"candidate-selection"}else{"final-evaluation"},"original graph reachable transition witness")?;}
 let unknown="__original_unrecognized_event__";push(vec![json!({"id":"a","kind":unknown}),json!({"id":"a","kind":create}),json!({"id":"a","kind":create}),json!({"id":"a","kind":unknown})],Value::Null,"fit","invalid event, first creation, duplicate creation and invalid transition")?;
 let mut interleaved=vec![json!({"id":"a","kind":create}),json!({"id":"b","kind":create})];
 for(path_index,path)in paths.values().enumerate(){let id=format!("member_{path_index}");interleaved.push(json!({"id":id,"kind":create}));for event in path{interleaved.push(json!({"id":id,"kind":event}));}}
 let split=interleaved.len()/2;let prior=oracle(contract,&json!({"prior":null,"events":&interleaved[..split]}))?;
 push(interleaved[split..].to_vec(),prior,"final-evaluation","separate entity histories and prior durable snapshot continuation")?;
 push(vec![],Value::Null,"candidate-selection","empty original event batch")?;Ok(cases)
}
const PY_WORKER:&str=r#"
import asyncio, json, os, tempfile, hashlib
from pathlib import Path
class LifecycleWorker:
    def __init__(self, path):
        self.path=Path(path);self.state=None;self.queue=asyncio.Queue();self.worker=None
        if self.path.exists():
            envelope=json.loads(self.path.read_text(encoding="utf-8"))
            payload=envelope["payload"]
            if envelope["contract"]!=CONTRACT_DIGEST or hashlib.sha256(payload.encode()).hexdigest()!=envelope["sha256"]:
                raise ValueError("durable lifecycle snapshot identity changed")
            self.state=json.loads(payload)
    def _commit(self,state):
        self.path.parent.mkdir(parents=True,exist_ok=True)
        payload=json.dumps(state,ensure_ascii=False,separators=(",",":"),sort_keys=True)
        data=json.dumps({"contract":CONTRACT_DIGEST,"payload":payload,"sha256":hashlib.sha256(payload.encode()).hexdigest()},ensure_ascii=False).encode()
        fd,temporary=tempfile.mkstemp(prefix=".lifecycle-",dir=self.path.parent)
        try:
            with os.fdopen(fd,"wb") as stream:
                stream.write(data);stream.flush();os.fsync(stream.fileno())
            os.replace(temporary,self.path)
            if hasattr(os,"O_DIRECTORY"):
                directory=os.open(self.path.parent,os.O_RDONLY|os.O_DIRECTORY)
                try:os.fsync(directory)
                finally:os.close(directory)
        finally:
            if os.path.exists(temporary):os.unlink(temporary)
    async def submit(self,entity_id,event_kind):
        if self.worker is None:self.worker=asyncio.create_task(self._run())
        future=asyncio.get_running_loop().create_future()
        await self.queue.put(({"id":entity_id,"kind":event_kind},future))
        return await future
    async def _run(self):
        while True:
            item=await self.queue.get()
            try:
                if item is None:return
                event,future=item
                try:
                    candidate=await asyncio.to_thread(apply,{"prior":self.state,"events":[event]})
                    await asyncio.to_thread(self._commit,candidate)
                    self.state=candidate
                    if not future.cancelled():future.set_result(candidate["history"][-1])
                except Exception as error:
                    if not future.cancelled():future.set_exception(error)
            finally:self.queue.task_done()
    async def close(self):
        if self.worker is not None:
            await self.queue.put(None);await self.worker;self.worker=None
    async def snapshot(self):
        await self.queue.join()
        return json.loads(json.dumps(self.state)) if self.state is not None else None
"#;
const JAVA_WORKER:&str=r#"
import java.util.*;
import java.util.concurrent.*;
import java.nio.file.*;
import java.nio.charset.StandardCharsets;
import java.nio.channels.FileChannel;
import java.nio.ByteBuffer;
import java.security.MessageDigest;
import org.json.*;
public final class __WORKER__ implements AutoCloseable {
    private static final String CONTRACT="__DIGEST__";
    private final Path path; private Object state;
    private final ExecutorService queue=Executors.newSingleThreadExecutor();
    public __WORKER__(Path path) throws Exception {
        this.path=path.toAbsolutePath();state=null;
        if(Files.exists(this.path)){
            JSONObject envelope=new JSONObject(Files.readString(this.path));String payload=envelope.getString("payload");
            if(!CONTRACT.equals(envelope.getString("contract"))||!sha(payload).equals(envelope.getString("sha256")))
                throw new IllegalStateException("durable lifecycle snapshot identity changed");
            state=decode(new JSONObject(payload));
        }
    }
    private static String sha(String value)throws Exception{
        byte[] raw=MessageDigest.getInstance("SHA-256").digest(value.getBytes(StandardCharsets.UTF_8));return java.util.HexFormat.of().formatHex(raw);
    }
    static Object decode(Object x)throws Exception{
        if(x==JSONObject.NULL)return null;
        if(x instanceof JSONObject o){Map<String,Object> m=new LinkedHashMap<>();for(java.util.Iterator<String> it=o.keys();it.hasNext();){String key=it.next();m.put(key,decode(o.get(key)));}return m;}
        if(x instanceof JSONArray a){List<Object> list=new ArrayList<>();for(int i=0;i<a.length();i++)list.add(decode(a.get(i)));return list;}
        if(x instanceof Number n)return n.longValue();return x;
    }
    static Object encode(Object x)throws Exception{
        if(x==null)return JSONObject.NULL;
        if(x instanceof Map<?,?> m){JSONObject o=new JSONObject();for(var e:m.entrySet())o.put(e.getKey().toString(),encode(e.getValue()));return o;}
        if(x instanceof List<?> list){JSONArray a=new JSONArray();for(Object value:list)a.put(encode(value));return a;}
        return x;
    }
    private void commit(Object candidate)throws Exception{
        Files.createDirectories(path.getParent());String payload=encode(candidate).toString();
        byte[] bytes=new JSONObject().put("contract",CONTRACT).put("payload",payload).put("sha256",sha(payload)).toString().getBytes(StandardCharsets.UTF_8);
        Path temporary=Files.createTempFile(path.getParent(),".lifecycle-",".tmp");
        try{
            try(FileChannel channel=FileChannel.open(temporary,StandardOpenOption.WRITE)){ByteBuffer buffer=ByteBuffer.wrap(bytes);while(buffer.hasRemaining())channel.write(buffer);channel.force(true);}
            Files.move(temporary,path,StandardCopyOption.ATOMIC_MOVE,StandardCopyOption.REPLACE_EXISTING);
        }finally{Files.deleteIfExists(temporary);}
    }
    public CompletableFuture<JSONObject> submit(String id,String kind){
        return CompletableFuture.supplyAsync(()->{
            try{
                Map<String,Object> problem=new LinkedHashMap<>();problem.put("prior",state);problem.put("events",List.of(Map.of("id",id,"kind",kind)));
                Object next=__SOLVER__.solve(Map.of("problem",problem));commit(next);state=next;
                JSONArray history=((JSONObject)encode(state)).getJSONArray("history");return history.getJSONObject(history.length()-1);
            }catch(Exception error){throw new CompletionException(error);}
        },queue);
    }
    public CompletableFuture<JSONObject> snapshot(){
        return CompletableFuture.supplyAsync(()->{try{return state==null?null:(JSONObject)encode(state);}catch(Exception error){throw new CompletionException(error);}},queue);
    }
    public void close()throws InterruptedException{queue.shutdown();while(!queue.awaitTermination(1,TimeUnit.DAYS)){}}
}
"#;
pub(super) fn conversational_contract(original:&str,root:&str)->Result<Option<Value>,String>{
 let contract=derive(original,root)?;
 if contract["complete"]!=true{return Ok(None);}
 let explicit=contract["sourceClauses"].as_array().into_iter().flatten().any(|r|{
  let w=words(r["source"]["text"].as_str().unwrap_or(""));
  w.first().is_some_and(|x|matches!(x.as_str(),"create"|"construct"|"build"|"implement"))&&w.iter().any(|x|matches!(x.as_str(),"lifecycle"|"application"|"system"))
 });
 Ok(explicit.then_some(contract))
}
pub(super) fn recognizes(q:&Value)->Result<bool,String>{
 if q["checkpoint"]["state"]["schema"]=="asterion.control.lifecycle-invention-cursor/1"{return Ok(true);}
 if q.get("checkpoint").is_some(){return Ok(false);}
 let objective=nonempty(q,"objective")?;let root=nonempty(q,"sourceRoot")?;
 Ok(derive(&objective,&root)?["complete"]==true)
}
fn input_pin(q:&Value)->Result<String,String>{digest("control.lifecycle.original-objective",&json!({"objective":q["objective"],"sourceRoot":q["sourceRoot"]}))}
fn suspended(state:&Value,blocker:Value)->Result<Value,String>{Ok(json!({"schema":"asterion.control.lifecycle-invention/1","state":"suspended","complete":false,"objectiveComplete":false,
 "checkpoint":{"state":state,"digest":digest("control.lifecycle.invention-cursor",state)?},"blocker":blocker,"progress":{"case":state["at"],"total":state["cases"].as_array().map_or(0,Vec::len)},"publicationAuthorized":false,"externalEffectsAuthorized":false}))}
fn file(path:&str,source:String,language:&str)->Value{json!({"path":path,"source":source,"sha256":asterion_store::persistence::hash(source.as_bytes()),"language":language})}
fn finish(state:&Value,memory:u64,held:u64,cancel:&AtomicBool)->Result<Value,String>{
 let contract=&state["contract"];let program=&state["program"];let fingerprint=digest("control.lifecycle.generated-source",&json!({"contract":contract,"program":program}))?;
 let suffix=&fingerprint[..12];let class=format!("Lifecycle{suffix}");let worker=format!("LifecycleWorker{suffix}");
 let (expression,prelude)=super::python_backend::compile("",&json!({"parameters":["problem"]}),program)?;
 let py=format!("{prelude}\nCONTRACT_DIGEST = {fingerprint:?}\n\ndef apply(problem):\n    return {expression}\n");
 let java=super::mechanism_java::compile(program,&class)?;
 let mut files=if contract["executionArchitecture"]["mode"]=="durable-serial-event-worker"&&contract["executionArchitecture"]["persistent"]==true{
  vec![file("lifecycle.py",format!("{py}\n{PY_WORKER}"),"python"),file(&format!("{class}.java"),java,"java"),file(&format!("{worker}.java"),JAVA_WORKER.replace("__WORKER__",&worker).replace("__SOLVER__",&class).replace("__DIGEST__",&fingerprint),"java-worker")]
 }else{vec![file("lifecycle.py",py,"python"),file(&format!("{class}.java"),java,"java")]};
 if contract["effectPipeline"].is_object(){
  let effect=&contract["effectPipeline"];let pipeline=format!("ResourcePipeline{suffix}");
  let lower=|template:&str,python:bool|{
   let mut source=template.replace("__PIPELINE__",&pipeline).replace("__LIFECYCLE__",&worker).replace("__DIGEST__",&fingerprint);
   for (marker,field) in [("__START__","startEvent"),("__SUCCESS__","successEvent"),("__FAIL__","failureEvent"),("__RETRY__","retryEvent"),("__CANCEL__","cancellationEvent"),("__CREATE__","creationEvent"),("__INITIAL__","initialState"),("__ACTIVE__","originalActiveState"),("__RECOVERY__","interruptionEvent")]{
    let value=&effect[field];let rendered=if value.is_null(){if python{"None".to_owned()}else{"null".to_owned()}}else{value.to_string()};source=source.replace(marker,&rendered);
   }source
  };
  files.push(file("resource_pipeline.py",lower(super::resource_pipeline_sources::PY,true),"python-effects"));
  files.push(file(&format!("{pipeline}.java"),lower(super::resource_pipeline_sources::JAVA,false),"java-effects"));
 }
 let mut result=json!({"schema":"asterion.control.lifecycle-invention/1","state":"native-lifecycle-source-proposed","complete":true,"objectiveComplete":false,
 "originalObjective":state["objective"],"sourceRoot":state["sourceRoot"],"contract":contract,"program":program,"mechanismDigest":fingerprint,"generatedFiles":files,
 "prospectiveEvaluation":state["cases"],"nativeProspectiveAssessment":state["receipts"],"provenance":{"originalGraphDerivedFromExplicitOwnerClauses":contract["graphDerivation"]!="inferred-typed-effect-lifecycle","graphDerivedFromOriginalEffectAndExecutionRequirements":contract["graphDerivation"]=="inferred-typed-effect-lifecycle","genericStateGraphCompilerManuallyImplemented":true,"generatedStateMachineNewSource":true,"genericAsyncDurableWorkerLoweringManuallyImplemented":true,"workerArchitectureDerivedFromOriginalObjective":contract["executionArchitecture"]["persistent"]==true&&contract["executionArchitecture"]["mode"]=="durable-serial-event-worker","effectPipelineDerivedFromOriginalObjective":contract["effectPipeline"].is_object(),"genericTransportAndAtomicSinkLoweringManuallyImplemented":contract["effectPipeline"].is_object(),"predefinedApplicationFrameworkUsed":false,"hostExecutionObserved":false,"androidDeviceExecuted":false},
 "originalSnapshotModified":false,"publicationAuthorized":false,"externalEffectsAuthorized":false,"generalEngineeringQualified":false});
 let base=resident_bytes(&result)?.saturating_mul(2);
 if base>memory{return suspended(state,json!({"kind":"memory","minimumMemoryBytes":held.saturating_add(base)}));}
 if contract["graphDerivation"]=="inferred-typed-effect-lifecycle"{
  let Some(available)=memory.checked_sub(base).filter(|v|*v>0)else{return suspended(state,json!({"kind":"memory","minimumMemoryBytes":held.saturating_add(base).saturating_add(1)}));};
  let interface=super::lifecycle_interface::plan(&result,available,cancel)?;
  if interface["state"]=="suspended"{
   let mut blocker=interface["blocker"].clone();super::include_parent_memory(&mut blocker,held.saturating_add(base));return suspended(state,blocker);
  }
  if interface["state"]!="native-lifecycle-interface-source-proposed"||interface["originalMechanismDigest"]!=result["mechanismDigest"]||interface["externalEffectsAuthorized"]!=false{return Err("E_INVARIANT: inferred resource Android source projection changed".into());}
  result["interfaceCandidate"]=json!({"androidCandidate":interface,"generatedFromInferredLifecycle":true,"externalEffectsAuthorized":false});
 }
 let need=resident_bytes(&result)?.saturating_mul(2);if need>memory{return suspended(state,json!({"kind":"memory","minimumMemoryBytes":held.saturating_add(need)}));}Ok(result)
}
pub(super) fn invent(q:&Value,cancel:&AtomicBool)->Result<Value,String>{
 let pin=input_pin(q)?;let objective=nonempty(q,"objective")?;let source=nonempty(q,"sourceRoot")?;let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(64<<20);
 let mut state=if let Some(cursor)=q.get("checkpoint"){let s=&cursor["state"];if cursor["digest"]!=digest("control.lifecycle.invention-cursor",s)?||s["inputDigest"]!=pin{return Err("E_REVISION: original lifecycle source or continuation changed".into());}s.clone()}
 else{let contract=derive(&objective,&source)?;if contract["complete"]!=true{return Ok(json!({"schema":"asterion.control.lifecycle-invention/1","state":"lifecycle-original-contract-unresolved","contract":contract,"complete":true,"objectiveComplete":false,"publicationAuthorized":false}));}
  let program=build(&contract)?;let cases=scenarios(&contract)?;json!({"schema":"asterion.control.lifecycle-invention-cursor/1","inputDigest":pin,"objective":objective,"sourceRoot":source,"contract":contract,"program":program,"cases":cases,"receipts":[],"at":0,"vm":null})};
 if cancel.load(Ordering::Acquire){return suspended(&state,json!({"kind":"interrupted"}));}
 let held=resident_bytes(q)?.saturating_mul(2).saturating_add(resident_bytes(&state)?.saturating_mul(2));let Some(remaining)=memory.checked_sub(held).filter(|v|*v>0)else{return suspended(&state,json!({"kind":"memory","minimumMemoryBytes":held.saturating_add(1)}));};
 let at=state["at"].as_u64().unwrap_or(0)as usize;
 let Some(case)=state["cases"].get(at).cloned()else{return finish(&state,remaining,held,cancel);};
 if state["vm"].is_null(){state["vm"]=crate::cognition::continuation::start(&state["program"],&json!({"problem":case["input"]}))?;return suspended(&state,Value::Null);}
 let mut grant=q.get("grant").cloned().unwrap_or_else(||json!({}));grant["memoryBytes"]=json!(remaining);
 let result=crate::cognition::continuation::resume(&state["vm"],&grant,cancel)?;
 if result["state"]=="suspended"{state["vm"]=result["checkpoint"].clone();let mut b=result["blocker"].clone();super::include_parent_memory(&mut b,held);return suspended(&state,b);}
 let matched=result["state"]=="completed"&&result["result"]==case["expected"];state["receipts"].as_array_mut().unwrap().push(json!({"id":case["id"],"partition":case["partition"],"matched":matched,"nativeExecution":result["receipt"],"independentlyAuthored":false}));
 if !matched{return Ok(json!({"schema":"asterion.control.lifecycle-invention/1","state":"native-lifecycle-prospective-assessment-failed","complete":true,"objectiveComplete":false,"contract":state["contract"],"failedCase":case,"actualResult":result["result"],"publicationAuthorized":false}));}
 state["at"]=json!(at+1);state["vm"]=Value::Null;suspended(&state,Value::Null)
}

#[cfg(test)]mod inferred_resource_lifecycle_tests{
 use super::*;
 #[test]fn derive_resource_lifecycle_from_effect_and_execution_requirements_without_original_event_graph(){
  let objective="Build a resource application that reads HTTP bytes and writes local files. Run concurrently in the background. Preserve durable history across restart. Allow retry and cancel.";
  let r=derive(objective,"original-high-level").unwrap();
  assert_eq!(r["complete"],true);assert_eq!(r["graphDerivation"],"inferred-typed-effect-lifecycle");
  assert_eq!(r["transitions"].as_array().unwrap().len(),7);
  assert!(r["transitions"].as_array().unwrap().iter().all(|e|e["originalTransitionExplicitlyProvided"]==false&&e["supportingSourceRequirements"].as_array().is_some_and(|s|!s.is_empty())));
  assert_eq!(r["effectPipeline"]["dataflow"][0]["primitive"],"read-http-stream");
  assert_eq!(r["effectPipeline"]["dataflow"][1]["primitive"],"atomic-local-file-publish");
  assert_eq!(r["fullOriginalObjectiveInterpreted"],false);
  assert_eq!(derive(&format!("{objective} Pause partial downloads."),"original-unresolved").unwrap()["complete"],false);
 }
}
