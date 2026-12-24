//! Compose independently constructed projects into a durable event-driven system.
//! Clauses name event kinds, retained project identities and typed ports; no
//! application-domain operation is supplied here. The native reducer derives
//! workflow topology, input adapters, transaction preconditions, event identity
//! and state/history updates from that contract. A local persistence host is
//! generic reusable infrastructure, never run during construction.
use super::{analysis,digest,program,resident_bytes};
use serde_json::{json,Value};
use std::{collections::{BTreeMap,BTreeSet},sync::atomic::{AtomicBool,Ordering}};
fn c(v:Value)->Value{json!({"op":"const","value":v})}
fn v(n:&str)->Value{json!({"op":"var","name":n})}
fn esc(s:&str)->String{s.replace('~',"~0").replace('/',"~1")}
fn unesc(s:&str)->String{s.replace("~1","/").replace("~0","~")}
fn get(base:Value,path:&str)->Value{if path.is_empty(){base}else{json!({"op":"get","value":base,"path":path})}}
fn g(base:Value,key:&str)->Value{get(base,&format!("/{}",esc(key)))}
fn rec(fields:Vec<(&str,Value)>)->Value{json!({"op":"record","fields":fields.into_iter().collect::<BTreeMap<_,_>>()})}
fn eq(a:Value,b:Value)->Value{json!({"op":"compare","operator":"eq","args":[a,b]})}
fn and(items:Vec<Value>)->Value{json!({"op":"and","items":items})}
fn iff(condition:Value,yes:Value,no:Value)->Value{json!({"op":"if","condition":condition,"then":yes,"else":no})}
fn letv(name:&str,value:Value,body:Value)->Value{json!({"op":"let","bindings":[{"name":name,"value":value}],"body":body})}
fn call(name:&str,args:Vec<Value>)->Value{json!({"op":"call","name":name,"args":args})}
fn fold(value:Value,initial:Value,item:&str,acc:&str,body:Value)->Value{json!({"op":"fold","value":value,"initial":initial,"itemName":item,"indexName":format!("event-project-index-{item}-{acc}"),"accumulatorName":acc,"body":body})}
fn function(parameters:&[&str],body:Value)->Value{json!({"parameters":parameters,"body":body})}
fn words(s:&str)->String{s.chars().filter(|c|c.is_alphanumeric()).flat_map(char::to_lowercase).collect()}
fn label(s:&str)->String{s.trim().trim_start_matches("the ").split_whitespace().collect::<Vec<_>>().join(" ")}
fn valid_label(s:&str)->bool{!s.is_empty()&&s.len()<=96&&s.chars().all(|c|c.is_alphanumeric()||matches!(c,' '|'_'|'-'))}
fn paths(x:&Value,p:&str,out:&mut BTreeSet<String>){match x{Value::Object(m)=>{if !p.is_empty(){out.insert(p.into());}for(k,v)in m{paths(v,&format!("{p}/{}",esc(k)),out);}},_=>{out.insert(p.into());}}}
fn match_port(query:&str,values:&[Value],skip_problem:bool)->Option<String>{let mut candidates=BTreeSet::new();paths(values.first()?,"",&mut candidates);let term=words(query);
 let matches=candidates.into_iter().filter(|p|{let a=words(p);let b=if skip_problem{words(p.strip_prefix("/problem/").unwrap_or(p))}else{a.clone()};(a==term||b==term)&&!p.is_empty()&&values.iter().all(|x|x.pointer(p).is_some())}).collect::<Vec<_>>();
 if let [path]=matches.as_slice(){Some(path.clone())}else{None}}
fn sample_inputs(p:&Value)->Result<Vec<Value>,String>{let mut reads=BTreeSet::new();super::program_application::input_paths(&p["program"],&mut reads);
 let wrapped=reads.iter().filter(|r|!r.is_empty()).all(|r|r=="/problem"||r.starts_with("/problem/"))&&reads.iter().any(|r|!r.is_empty());
 let rows=p["prospectiveEvaluation"].as_array().ok_or("E_EVIDENCE: original event project input evidence")?;
 let input=rows.iter().filter_map(|r|r.get("input")).map(|x|if wrapped&&x.get("problem").is_none(){json!({"problem":x})}else{x.clone()}).collect::<Vec<_>>();
 if input.len()<2||input.iter().any(|x|!x.is_object()){return Err("E_EVIDENCE: event projects require multiple record inputs".into());}Ok(input)}
fn sample_outputs(p:&Value)->Vec<Value>{p["prospectiveEvaluation"].as_array().into_iter().flatten().filter_map(|r|r.get("actual").or_else(||r.get("fusedNativeExecution")).or_else(||if r["matched"]==true{r.get("expected")}else{None})).cloned().collect()}
fn project<'a>(rows:&'a[Value],label:&str)->Option<&'a Value>{let n=self::label(label);let found=rows.iter().filter(|r|r["label"].as_str().is_some_and(|s|self::label(&s.to_lowercase())==n)||r["aliases"].as_array().is_some_and(|a|a.iter().any(|s|s.as_str().is_some_and(|s|self::label(&s.to_lowercase())==n)))).collect::<Vec<_>>();if let [r]=found.as_slice(){Some(&r["candidate"])}else{None}}
fn shape(x:&Value)->Value{match x{Value::Object(m)=>json!(m.iter().map(|(k,y)|(k.clone(),shape(y))).collect::<BTreeMap<_,_>>()),Value::Array(a)=>json!({"array":a.iter().map(|y|shape(y).to_string()).collect::<BTreeSet<_>>()}),Value::Number(n)=>json!(if n.as_i64().is_some(){"integer"}else{"number"}),Value::String(_)=>json!("string"),Value::Bool(_)=>json!("boolean"),_=>json!("null")}}
fn clause_rows(original:&str,root:&str)->Result<Vec<Value>,String>{let mut rows=vec![];let mut start=0;
 for(end,ch)in original.char_indices().chain(std::iter::once((original.len(),'\n'))){if matches!(ch,'.'|';'|'\n'){if start<end&&!original[start..end].trim().is_empty(){let raw=&original[start..end];let record=json!({"sourceRoot":root,"span":[start,end],"text":raw});rows.push(json!({"id":digest("control.event-project.original-clause",&record)?,"source":record}));}start=end.saturating_add(ch.len_utf8());}}Ok(rows)}
fn possessive(s:&str,suffix:&str)->Option<(String,String)>{let (kind,path)=s.split_once("'s ").or_else(||s.split_once("’s "))?;let kind=label(kind.trim_start_matches("latest "));let path=path.trim().strip_suffix(suffix)?.trim();if valid_label(&kind)&&!path.is_empty(){Some((kind,path.into()))}else{None}}
fn compatible(p:&Value)->Result<bool,String>{if p["complete"]!=true||p["publicationAuthorized"]!=false||p["externalEffectsAuthorized"]!=false||!p["program"].is_object()||p["sourceRoot"].as_str().is_none_or(str::is_empty){return Ok(false);}analysis::pure_closed(&p["program"])?;let inputs=sample_inputs(p)?;let outputs=sample_outputs(p);Ok(inputs.len()==outputs.len())}
/// Natural-language clauses identify the workflow and retained project ports.
/// Preserve exact source span provenance and refuse unconsumed behavior clauses.
pub(super) fn probe(original:&str,root:&str,projects:&Value)->Result<Option<Value>,String>{
 let clauses=clause_rows(original,root)?;let Some(first)=clauses.first()else{return Ok(None)};let head=first["source"]["text"].as_str().unwrap_or("").trim().to_lowercase();
 let first_words=head.split_whitespace().collect::<Vec<_>>();
 if !first_words.first().is_some_and(|x|matches!(*x,"build"|"create"|"construct"|"design"|"implement"))||!first_words.iter().any(|x|matches!(*x,"persistent"|"durable"))||!first_words.iter().any(|x|matches!(*x,"workflow"|"system"|"application"|"service"))||!first_words.iter().any(|x|matches!(*x,"event"|"event-driven"|"eventbased"|"workflow")){return Ok(None);}
 // Only the generic system declaration is consumed as architecture; further
 // requirements must have exact event/port clauses, not implicit guesses.
 if first_words.iter().any(|x|!matches!(*x,"build"|"create"|"construct"|"design"|"implement"|"a"|"an"|"the"|"persistent"|"durable"|"event"|"event-driven"|"eventbased"|"workflow"|"system"|"application"|"service")){return Ok(None);}
 let Some(project_rows)=projects.as_array()else{return Ok(None)};
 let mut events=BTreeMap::<String,Value>::new();let mut connection_clauses=vec![];
 for row in clauses.iter().skip(1){let raw=row["source"]["text"].as_str().unwrap_or("").trim().to_lowercase();
  if let Some(rest)=raw.strip_prefix("when ").or_else(||raw.strip_prefix("on ")){
   let Some((kind,prj))=rest.split_once(", run ").or_else(||rest.split_once(", execute ")).or_else(||rest.split_once(" run "))else{return Ok(None)};
   let kind=label(kind.strip_suffix(" arrives").or_else(||kind.strip_suffix(" occurs")).or_else(||kind.strip_suffix(" is received")).unwrap_or(kind));
   let project_label=label(prj.trim_end_matches(" and remember its result").trim_end_matches(" and persist its result"));
   if !valid_label(&kind)||events.contains_key(&kind){return Ok(None);}
   let Some(p)=project(project_rows,&project_label)else{return Ok(None)};if !compatible(p)?{return Ok(None);}
   events.insert(kind.clone(),json!({"kind":kind,"projectLabel":project_label,"projectSource":p["sourceRoot"],"programDigest":digest("control.target-source-program",&p["program"])?,"sourceClause":row["id"],"bindings":[]}));
  }else if raw.starts_with("use ")||raw.starts_with("connect ")||raw.starts_with("link "){connection_clauses.push((row.clone(),raw));}else{return Ok(None);}
 }
 if events.len()<2||events.len()>16||connection_clauses.is_empty(){return Ok(None);}
 for(row,raw)in connection_clauses{let rest=raw.trim_start_matches("use ").trim_start_matches("connect ").trim_start_matches("link ");let Some((left,right))=rest.split_once(" as ").or_else(||rest.split_once(" to ")).or_else(||rest.split_once(" for "))else{return Ok(None)};
  let (Some((from,src)),Some((to,dst)))=(possessive(left," output"),possessive(right," input"))else{return Ok(None)};
  if from==to{return Ok(None);}
  let (Some(a),Some(b))=(events.get(&from),events.get(&to))else{return Ok(None)};
  let a=project(project_rows,a["projectLabel"].as_str().unwrap()).unwrap();let b=project(project_rows,b["projectLabel"].as_str().unwrap()).unwrap();
  let ao=sample_outputs(a);let bi=sample_inputs(b)?;
  let (Some(src_path),Some(dst_path))=(match_port(&src,&ao,false),match_port(&dst,&bi,true))else{return Ok(None)};
  let sig=ao.iter().filter_map(|v|v.pointer(&src_path)).chain(bi.iter().filter_map(|v|v.pointer(&dst_path))).map(|v|shape(v).to_string()).collect::<BTreeSet<_>>();if sig.len()!=1{return Ok(None);}
  let reads=super::program_application::source_read_projection(&b["program"]);if !reads.iter().any(|p|p.is_empty()||p==&dst_path||dst_path.starts_with(&(p.clone()+"/"))||p.starts_with(&(dst_path.clone()+"/"))){return Ok(None);}
  let bindings=events.get_mut(&to).unwrap()["bindings"].as_array_mut().unwrap();
  if bindings.iter().any(|r|r["toPath"].as_str().is_some_and(|p|p==dst_path||p.starts_with(&(dst_path.clone()+"/"))||dst_path.starts_with(&(p.to_owned()+"/")))){return Ok(None);}
  bindings.push(json!({"fromEvent":from,"fromPath":src_path,"toPath":dst_path,"observedCompatibleValueShape":sig.iter().next(),"sourceClause":row["id"]}));
 }
 // An actual schedulable prerequisite graph is required. Source state may
 // already contain earlier results at runtime but the blank system must work.
 let mut ready=BTreeSet::new();let mut order=vec![];
 while ready.len()<events.len(){let next=events.iter().find(|(k,r)|!ready.contains(*k)&&r["bindings"].as_array().unwrap().iter().all(|x|ready.contains(x["fromEvent"].as_str().unwrap()))).map(|(k,_)|k.clone());let Some(next)=next else{return Ok(None)};ready.insert(next.clone());order.push(next);}
 Ok(Some(json!({"schema":"asterion.control.event-project-contract/1","complete":true,"originalObjective":original,"sourceRoot":root,"events":events,"derivedPrerequisiteOrder":order,"sourceClauses":clauses,"stateArchitecture":{"latestOutputByEvent":true,"history":"accepted immutable original event identities","concurrency":"explicit expected revision; local commit serialized","duplicate":"same original event identity and exact input returns existing receipt without mutation","dependency":"missing source result rejects without commit"},"publicationAuthorized":false,"externalEffectsAuthorized":false})))
}
fn blank(events:&serde_json::Map<String,Value>)->Value{json!({"revision":0,"latest":events.keys().map(|k|(k.clone(),json!({"present":false,"result":null}))).collect::<BTreeMap<_,_>>(),"history":[],"outcome":null})}
fn state(world:Value,outcome:Value)->Value{rec(vec![("revision",g(world.clone(),"revision")),("latest",g(world.clone(),"latest")),("history",g(world,"history")),("outcome",outcome)])}
fn rejected(reason:&str)->Value{state(v("world"),rec(vec![("status",c(json!(reason))),("eventId",g(v("event"),"id")),("revision",g(v("world"),"revision")),("result",c(Value::Null))]))}
fn replace(base:Value,samples:&[&Value],keys:&[String],replacement:Value)->Result<Value,String>{if keys.is_empty(){return Ok(replacement);}let key=&keys[0];let schema=samples.first().and_then(|v|v.as_object()).ok_or("E_TYPE: event input adapter must traverse records")?;
 if samples.iter().any(|v|v.as_object().is_none_or(|m|m.keys().ne(schema.keys()))){return Err("E_TYPE: ambiguous event input record shape".into());}
 let mut fields=BTreeMap::new();for k in schema.keys(){let child=g(base.clone(),k);let expr=if k==key{let sub=samples.iter().map(|v|&v[k]).collect::<Vec<_>>();replace(child,&sub,&keys[1..],replacement.clone())?}else{child};fields.insert(k.clone(),expr);}if !fields.contains_key(key){return Err("E_EVIDENCE: mapped event input unavailable".into());}
 Ok(json!({"op":"record","fields":fields}))}
fn build(contract:&Value,rows:&[Value])->Result<Value,String>{let events=contract["events"].as_object().ok_or("E_TYPE: event project contract")?;
 let mut functions=BTreeMap::<String,Value>::new();let mut branches=rejected("unknown-event");
 for (kind,e) in events.iter().rev(){let p=project(rows,e["projectLabel"].as_str().unwrap()).ok_or("E_EVIDENCE: event source project")?;let (f,root)=super::mechanism_linker::link(&p["program"],&format!("event-project-{kind}"))?;
  for(k,y)in f{if functions.insert(k,y).is_some(){return Err("E_COMPOSE: event callable collision".into());}}
  let inputs=sample_inputs(p)?;let refs=inputs.iter().collect::<Vec<_>>();let mut checks=vec![];let mut adapter=g(v("event"),"input");
  for b in e["bindings"].as_array().unwrap(){let from=b["fromEvent"].as_str().unwrap();let prior=g(g(v("world"),"latest"),from);checks.push(eq(g(prior.clone(),"present"),c(json!(true))));let value=get(g(prior,"result"),b["fromPath"].as_str().unwrap());let keys=b["toPath"].as_str().unwrap().trim_start_matches('/').split('/').map(unesc).collect::<Vec<_>>();adapter=replace(adapter,&refs,&keys,value)?;}
  let next_revision=json!({"op":"integer","operator":"add","args":[g(v("world"),"revision"),c(json!(1))]});
  let latest=events.keys().map(|k|(k.clone(),if k==kind{rec(vec![("present",c(json!(true))),("result",v("value"))])}else{g(g(v("world"),"latest"),k)})).collect::<BTreeMap<_,_>>();
  let receipt=rec(vec![("event",v("event")),("revision",v("next_revision")),("result",v("value"))]);
  let outcome=rec(vec![("status",c(json!("committed"))),("eventId",g(v("event"),"id")),("revision",v("next_revision")),("result",v("value"))]);
  let new_world=rec(vec![("revision",v("next_revision")),("latest",json!({"op":"record","fields":latest})),("history",json!({"op":"concat","args":[g(v("world"),"history"),{"op":"array","items":[receipt]}]})),("outcome",outcome)]);
  let successful=letv("value",call(&root,vec![adapter]),letv("next_revision",next_revision,new_world));
  let branch=if checks.is_empty(){successful}else{iff(and(checks),successful,rejected("missing-prerequisite"))};
  branches=iff(eq(g(v("event"),"kind"),c(json!(kind))),branch,branches);
 }
 let duplicate_outcome=rec(vec![("status",c(json!("duplicate"))),("eventId",g(v("event"),"id")),("revision",g(v("prior_receipt"),"revision")),("result",g(v("prior_receipt"),"result"))]);
 let lookup=fold(g(v("world"),"history"),c(Value::Null),"receipt","found",iff(eq(g(g(v("receipt"),"event"),"id"),g(v("event"),"id")),v("receipt"),v("found")));
 let guarded=iff(eq(g(v("event"),"id"),c(json!(""))),rejected("invalid-identity"),iff(eq(v("prior_receipt"),c(Value::Null)),iff(eq(g(v("event"),"expectedRevision"),g(v("world"),"revision")),branches,rejected("revision-conflict")),iff(eq(g(v("prior_receipt"),"event"),v("event")),state(v("world"),duplicate_outcome),rejected("identity-conflict"))));
 functions.insert("event_project_step".into(),function(&["world","event"],letv("prior_receipt",lookup,guarded)));
 let body=letv("problem",json!({"op":"input","path":"/problem"}),fold(g(v("problem"),"events"),iff(eq(g(v("problem"),"prior"),c(Value::Null)),c(blank(events)),g(v("problem"),"prior")),"event","world",call("event_project_step",vec![v("world"),v("event")])));
 let result=program(body,&functions);analysis::pure_closed(&result)?;Ok(result)
}
fn outcome(status:&str,event:&Value,rev:Value,result:Value)->Value{json!({"status":status,"eventId":event["id"],"revision":rev,"result":result})}
/// Separate imperative transaction and original project evaluations are the
/// prospective oracle. The generated reducer is NOT used to predict itself.
fn oracle(contract:&Value,rows:&[Value],problem:&Value,grant:&Value,cancel:&AtomicBool)->Result<(Value,bool),String>{let events=contract["events"].as_object().unwrap();let mut world=if problem["prior"].is_null(){blank(events)}else{problem["prior"].clone()};let mut distinguished=false;
 for event in problem["events"].as_array().ok_or("E_TYPE: event sequence")?{if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: event project oracle".into());}
  let rev=world["revision"].clone();let prior=world["history"].as_array().ok_or("E_TYPE: committed history")?.iter().find(|r|r["event"]["id"]==event["id"]).cloned();
  let result=if event["id"]==""{outcome("invalid-identity",event,rev,Value::Null)}else if let Some(prior)=prior{if prior["event"]==*event{outcome("duplicate",event,prior["revision"].clone(),prior["result"].clone())}else{outcome("identity-conflict",event,rev,Value::Null)}}else if event["expectedRevision"]!=rev{outcome("revision-conflict",event,rev,Value::Null)}else if let Some(e)=event["kind"].as_str().and_then(|k|events.get(k)){
   let bindings=e["bindings"].as_array().unwrap();if bindings.iter().any(|b|world["latest"][b["fromEvent"].as_str().unwrap()]["present"]!=true){outcome("missing-prerequisite",event,rev,Value::Null)}else{
    let mut input=event["input"].clone();for b in bindings{let from=b["fromEvent"].as_str().unwrap();let replacement=world["latest"][from]["result"].pointer(b["fromPath"].as_str().unwrap()).ok_or("E_EVIDENCE: oracle source output")?.clone();let target=input.pointer_mut(b["toPath"].as_str().unwrap()).ok_or("E_EVIDENCE: oracle target input")?;distinguished|=*target!=replacement;*target=replacement;}
    let p=project(rows,e["projectLabel"].as_str().unwrap()).unwrap();let run=crate::cognition::continuation::run(&p["program"],&input,grant,cancel)?;if run["state"]!="completed"{return Err("E_RESOURCE: original event project oracle unresolved".into());}
    let result=run["result"].clone();let next=rev.as_i64().ok_or("E_TYPE: event revision")?.checked_add(1).ok_or("E_INVARIANT: revision overflow")?;world["revision"]=json!(next);world["latest"][event["kind"].as_str().unwrap()]=json!({"present":true,"result":result});world["history"].as_array_mut().unwrap().push(json!({"event":event,"revision":next,"result":result}));outcome("committed",event,json!(next),result)
   }
  }else{outcome("unknown-event",event,rev,Value::Null)};world["outcome"]=result;
 }Ok((world,distinguished))}
fn event(id:&str,kind:&str,rev:i64,input:&Value)->Value{json!({"id":id,"kind":kind,"expectedRevision":rev,"input":input})}
fn make_cases(contract:&Value,rows:&[Value],grant:&Value,cancel:&AtomicBool)->Result<Vec<Value>,String>{let events=contract["events"].as_object().unwrap();let order=contract["derivedPrerequisiteOrder"].as_array().unwrap();let mut cases=vec![];let mut prior=Value::Null;let mut distinguish=false;
 for round in 0..3{let mut sequence=vec![];let mut rev=prior["revision"].as_i64().unwrap_or(0);
  for (i,k) in order.iter().enumerate(){let kind=k.as_str().unwrap();let p=project(rows,events[kind]["projectLabel"].as_str().unwrap()).unwrap();let inputs=sample_inputs(p)?;let sample=&inputs[(round+i)%inputs.len()];sequence.push(event(&format!("round-{round}-event-{i}"),kind,rev,sample));rev+=1;}
  // Prospective restart transfer: predecessor state is the actual imperative
  // oracle state from the previous separately executed input sequence.
  let problem=json!({"prior":prior,"events":sequence});let (expected,dist)=oracle(contract,rows,&problem,grant,cancel)?;distinguish|=dist;cases.push(json!({"input":{"problem":problem},"expected":expected,"origin":"derived-prerequisite-order-and-restart"}));prior=expected;
 }
 let dependent=events.values().find(|r|!r["bindings"].as_array().unwrap().is_empty()).unwrap();let source=project(rows,dependent["projectLabel"].as_str().unwrap()).unwrap();let input=sample_inputs(source)?.remove(0);let kind=dependent["kind"].as_str().unwrap();
 let first=prior["history"].as_array().unwrap()[0]["event"].clone();let mut conflict=first.clone();conflict["kind"]=json!("identity-mismatch");
 let stale=event("stale-revision",kind,0,&input);let unknown=event("unknown-event", "unknown-event-contract-witness",prior["revision"].as_i64().unwrap(),&input);
 let reject_pairs=vec![(Value::Null,event("missing-prior",kind,0,&input),"missing-prerequisite"),(prior.clone(),first,"duplicate"),(prior.clone(),conflict,"identity-conflict"),(prior.clone(),stale,"revision-conflict"),(prior,unknown,"unknown-event")];
 for (prior,evt,witness) in reject_pairs{let problem=json!({"prior":prior,"events":[evt]});let (expected,_)=oracle(contract,rows,&problem,grant,cancel)?;if expected["outcome"]["status"]!=witness{return Err("E_INVARIANT: generated event witness failed oracle".into());}cases.push(json!({"input":{"problem":problem},"expected":expected,"origin":witness}));}
 if !distinguish{return Err("E_EVIDENCE: original source inputs did not distinguish state adapter from unpatched input".into());}Ok(cases)}
pub(super) fn construct(q:&Value,cancel:&AtomicBool)->Result<Value,String>{let original=q["objective"].as_str().ok_or("E_TYPE: event system objective")?;let root=q["sourceRoot"].as_str().ok_or("E_TYPE: event system source")?;let Some(contract)=probe(original,root,&q["projects"])?else{return Ok(json!({"state":"native-event-project-unresolved","complete":false,"publicationAuthorized":false,"externalEffectsAuthorized":false}));};
 let rows=q["projects"].as_array().unwrap();let p=build(&contract,rows)?;let mut grant=q["grant"].clone();let mem=grant["memoryBytes"].as_u64().unwrap_or(128<<20).checked_sub(resident_bytes(q)?.saturating_mul(2)).ok_or("E_RESOURCE: event project source evidence")?;grant["memoryBytes"]=json!(mem);
 let mut evaluations=make_cases(&contract,rows,&grant,cancel)?;for row in &mut evaluations{if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: event project construction".into());}let run=crate::cognition::continuation::run(&p,&row["input"],&grant,cancel)?;if run["state"]!="completed"||run["result"]!=row["expected"]{return Ok(json!({"state":"native-event-project-verification-unresolved","complete":false,"contract":contract,"witness":row,"nativeState":run["state"],"nativeResult":run["result"],"publicationAuthorized":false,"externalEffectsAuthorized":false}));}row["actual"]=run["result"].clone();row["matched"]=json!(true);row["independentlyAuthored"]=json!(false);}
 let mut files=vec![];for language in ["python","java","javascript"]{let emitted=super::source_backends::emit(&json!({"program":p,"language":language}))?;files.extend(emitted["generatedFiles"].as_array().unwrap().iter().cloned().map(|mut f|{f["language"]=json!(language);f}));}
 let pin=digest("control.target-source-program",&p)?;let mut add=|path:&str,source:String,language:&str|files.push(json!({"path":path,"sha256":asterion_store::persistence::hash(source.as_bytes()),"source":source,"language":language}));
 add("event-contract.json",serde_json::to_string_pretty(&json!({"contract":contract,"programDigest":pin})).map_err(|e|e.to_string())?,"json");add("event_store.py",include_str!("event_project_store.py").into(),"python");add("README.md","# Generated stateful event system\n\nRun `python event_store.py path/to/local.sqlite3`, then send one JSON event per line: `{\"id\":\"unique\",\"kind\":\"event kind\",\"expectedRevision\":0,\"input\":{...}}`. `kind` and full input shape come from exact retained projects in `event-contract.json`. Each accepted event commits the original reducer's next state and receipt atomically; identical committed IDs are idempotent and stale revisions or absent prerequisites reject. Each invocation returns the retained revision and latest outcome. Local runtime only; no database or process is created during generation.\n".into(),"markdown");
 let result=json!({"schema":"asterion.control.native-event-project/1","state":"native-event-project-source-proposed","originalObjective":original,"sourceRoot":root,"complete":true,"objectiveComplete":false,"contract":contract,"program":p,"mechanismDigest":pin,"generatedFiles":files,"prospectiveEvaluation":evaluations,"actualNativeCompositionMatched":true,"genericTransactionStoreReused":true,"domainSpecificGeneratorUsed":false,"publicationAuthorized":false,"externalEffectsAuthorized":false,"generalEngineeringQualified":false});
 if resident_bytes(&result)?.saturating_mul(2)>mem{return Err("E_RESOURCE: event project result retention".into());}Ok(result)}
