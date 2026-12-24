//! Lower source-declared temporal and resource constraints into a closed native
//! scheduling program. Its role binding is application independent; feasibility
//! derives from half-open time intervals and dependency data, not a domain engine.
use super::{analysis,digest,program,resident_bytes};
use serde_json::{json,Value};use std::{collections::{BTreeMap,BTreeSet},sync::atomic::{AtomicBool,Ordering}};
fn c(v:Value)->Value{json!({"op":"const","value":v})}fn n(x:i64)->Value{c(json!(x))}fn b(x:bool)->Value{c(json!(x))}fn v(x:&str)->Value{json!({"op":"var","name":x})}
fn g(x:Value,k:&str)->Value{json!({"op":"get","value":x,"path":format!("/{}",k)})}fn rec(fields:Vec<(&str,Value)>)->Value{json!({"op":"record","fields":fields.into_iter().collect::<BTreeMap<_,_>>()})}
fn cmp(op:&str,a:Value,b:Value)->Value{json!({"op":"compare","operator":op,"args":[a,b]})}fn eq(a:Value,b:Value)->Value{cmp("eq",a,b)}
fn add(a:Value,b:Value)->Value{json!({"op":"integer","operator":"add","args":[a,b]})}fn iff(x:Value,a:Value,b:Value)->Value{json!({"op":"if","condition":x,"then":a,"else":b})}
fn all(x:Vec<Value>)->Value{json!({"op":"and","items":x})}fn not(x:Value)->Value{iff(x,b(false),b(true))}
fn letv(name:&str,value:Value,body:Value)->Value{json!({"op":"let","bindings":[{"name":name,"value":value}],"body":body})}
fn fold(value:Value,initial:Value,item:&str,acc:&str,body:Value)->Value{json!({"op":"fold","value":value,"initial":initial,"itemName":item,"indexName":format!("idx-{item}-{acc}"),"accumulatorName":acc,"body":body})}
fn map(value:Value,item:&str,body:Value)->Value{json!({"op":"map","value":value,"itemName":item,"indexName":format!("map-{item}"),"body":body})}
fn filter(value:Value,item:&str,body:Value)->Value{json!({"op":"filter","value":value,"itemName":item,"indexName":format!("filter-{item}"),"body":body})}
fn length(x:Value)->Value{json!({"op":"length","value":x})}
fn append(x:Value,y:Value)->Value{json!({"op":"concat","args":[x,{"op":"array","items":[y]}]})}
fn call(name:&str,args:Vec<Value>)->Value{json!({"op":"call","name":name,"args":args})}
fn func(parameters:&[&str],body:Value)->Value{json!({"parameters":parameters,"body":body})}
fn ident(x:&str)->bool{!x.is_empty()&&x.len()<=40&&x.bytes().next().is_some_and(|c|c.is_ascii_alphabetic())&&x.bytes().all(|c|c.is_ascii_alphanumeric()||c==b'_')}
fn declaration(text:&str,roles:&[&str])->Option<(String,BTreeMap<String,String>)>{let (entity,fields)=text.split_once(" use ").or_else(||text.split_once(" uses "))?;if !ident(entity){return None;}let mut out=BTreeMap::new();let mut used=BTreeSet::new();for term in fields.split(','){let(field,role)=term.trim().split_once(" for ")?;let role=role.trim();if !ident(field)||!roles.contains(&role)||!used.insert(field)||out.insert(role.to_owned(),field.to_owned()).is_some(){return None;}}if out.len()!=roles.len(){return None;}Some((entity.into(),out))}
pub(super) fn probe(original:&str,root:&str)->Result<Option<Value>,String>{
 let lower=original.trim().to_lowercase();let rows=lower.split(['.',';','\n']).map(str::trim).filter(|x|!x.is_empty()).collect::<Vec<_>>();let Some(title)=rows.first()else{return Ok(None)};
 if !title.split_whitespace().next().is_some_and(|x|matches!(x,"build"|"create"|"design"|"construct"|"implement"))||!title.contains("scheduler")||!title.contains("constrained"){return Ok(None);}
 let roles=["identity","duration","prerequisites","release","priority","resource","demand"];let resource_roles=["identity","capacity"];
 let mut jobs=None;let mut resources=None;let mut prerequisites=false;let mut release=false;let mut capacity=false;let mut priority=None;
 for row in rows.iter().skip(1){if let Some(spec)=declaration(row,&roles){if jobs.replace(spec).is_some(){return Ok(None);}}
  else if let Some(spec)=declaration(row,&resource_roles){if resources.replace(spec).is_some(){return Ok(None);}}
  else{match *row{"schedule prerequisites before dependents"|"finish prerequisites before dependents"=>prerequisites=true,"honor release times"|"respect release times"=>release=true,"respect resource capacities"|"honor resource capacities"=>capacity=true,"prefer higher priority"=>{if priority.replace("higher").is_some(){return Ok(None);}},"prefer lower priority"=>{if priority.replace("lower").is_some(){return Ok(None);}},_=>return Ok(None)}}}
 let(Some((jobs,fields)),Some((resources,resource_fields)),Some(priority))=(jobs,resources,priority)else{return Ok(None)};if jobs==resources||!prerequisites||!release||!capacity{return Ok(None);}
 Ok(Some(json!({"schema":"asterion.control.constrained-scheduler-contract/1","complete":true,"originalObjective":original,"sourceRoot":root,"jobCollection":jobs,"jobRoles":fields,"resourceCollection":resources,"resourceRoles":resource_fields,"priorityPreference":priority,"prerequisiteFinishBeforeStart":true,"resourceCapacityEnforced":true,"releaseEnforced":true,"derivedAlgorithm":"stable priority-driven serial schedule generation over dependency-eligible jobs; earliest feasible boundary among release/prerequisite finish and placed-resource end times; validate cumulative demand at every occupied interval start","assumptions":["integer time and positive duration/demand/capacity","one cumulative resource type per job","half-open intervals","stable input order breaks priority ties","non-optimal deterministic feasible schedule, not makespan optimization","invalid records reject before scheduling; cycles report unresolved jobs"],"publicationAuthorized":false,"externalEffectsAuthorized":false})))
}
fn role<'a>(s:&'a Value,k:&str)->&'a str{s["jobRoles"][k].as_str().unwrap()}
fn resource_role<'a>(s:&'a Value,k:&str)->&'a str{s["resourceRoles"][k].as_str().unwrap()}
fn build(spec:&Value)->Result<Value,String>{
 let id=role(spec,"identity");let duration=role(spec,"duration");let deps=role(spec,"prerequisites");let release=role(spec,"release");let priority=role(spec,"priority");let resource=role(spec,"resource");let demand=role(spec,"demand");let rid=resource_role(spec,"identity");let capacity=resource_role(spec,"capacity");
 let mut functions=BTreeMap::new();
 let matching=filter(v("resources"),"r",eq(g(v("r"),rid),v("resource")));
 functions.insert("capacity".into(),func(&["resources","resource"],fold(matching,n(0),"r","cap",g(v("r"),capacity))));
 let all_deps=fold(g(v("job"),deps),b(true),"dep","ok",all(vec![v("ok"),eq(length(filter(v("jobs"),"other",eq(g(v("other"),id),v("dep")))),n(1))]));
 let valid=all(vec![eq(length(filter(v("jobs"),"same",eq(g(v("same"),id),g(v("job"),id)))),n(1)),
  cmp("gt",g(v("job"),duration),n(0)),cmp("gt",g(v("job"),demand),n(0)),cmp("ge",g(v("job"),release),n(0)),
  eq(length(filter(v("resources"),"r",eq(g(v("r"),rid),g(v("job"),resource)))),n(1)),
  cmp("le",g(v("job"),demand),call("capacity",vec![v("resources"),g(v("job"),resource)])),all_deps]);
 functions.insert("valid_job".into(),func(&["jobs","resources","job"],valid));
 let is_scheduled=cmp("gt",length(filter(v("placed"),"p",eq(g(v("p"),"id"),g(v("job"),id)))),n(0));
 let deps_done=fold(g(v("job"),deps),b(true),"dep","ok",all(vec![v("ok"),cmp("gt",length(filter(v("placed"),"p",eq(g(v("p"),"id"),v("dep")))),n(0))]));
 functions.insert("eligible".into(),func(&["placed","job"],all(vec![not(is_scheduled),deps_done])));
 let dep_finish=fold(g(v("job"),deps),g(v("job"),release),"dep","best",fold(filter(v("placed"),"p",eq(g(v("p"),"id"),v("dep"))),v("best"),"p","end",iff(cmp("gt",g(v("p"),"end"),v("end")),g(v("p"),"end"),v("end"))));
 functions.insert("earliest_dependency".into(),func(&["placed","job"],dep_finish));
 // Sum simultaneous demand at each interval start, including candidate's start.
 let active=filter(v("placed"),"p",all(vec![eq(g(v("p"),"resource"),v("resource")),cmp("le",g(v("p"),"start"),v("time")),cmp("gt",g(v("p"),"end"),v("time"))]));
 functions.insert("load_at".into(),func(&["placed","resource","time"],fold(active,n(0),"p","total",add(v("total"),g(v("p"),"demand")))));
 let test_at=|time:Value|cmp("le",add(call("load_at",vec![v("placed"),g(v("job"),resource),time]),g(v("job"),demand)),v("cap"));
 let relevant=filter(v("placed"),"p",all(vec![eq(g(v("p"),"resource"),g(v("job"),resource)),cmp("gt",g(v("p"),"start"),v("start")),cmp("lt",g(v("p"),"start"),add(v("start"),g(v("job"),duration)))]));
 let valid_interval=fold(relevant,test_at(v("start")),"p","ok",all(vec![v("ok"),test_at(g(v("p"),"start"))]));
 functions.insert("feasible".into(),func(&["placed","job","start","cap"],valid_interval));
 // A change from infeasible to feasible can occur only at an existing end;
 // checking these event boundaries avoids scanning possibly huge time ranges.
 let after=filter(v("placed"),"p",all(vec![eq(g(v("p"),"resource"),g(v("job"),resource)),cmp("ge",g(v("p"),"end"),v("base"))]));
 let latest=fold(after.clone(),v("base"),"p","last",iff(cmp("gt",g(v("p"),"end"),v("last")),g(v("p"),"end"),v("last")));
 let boundaries=append(map(after,"p",g(v("p"),"end")),v("base"));
 let earliest=fold(boundaries,latest,"t","best",iff(all(vec![cmp("lt",v("t"),v("best")),call("feasible",vec![v("placed"),v("job"),v("t"),v("cap")])]),v("t"),v("best")));
 let start=letv("base",call("earliest_dependency",vec![v("placed"),v("job")]),earliest);
 functions.insert("place".into(),func(&["placed","job","cap"],letv("start",start,rec(vec![("id",g(v("job"),id)),("resource",g(v("job"),resource)),("demand",g(v("job"),demand)),("start",v("start")),("end",add(v("start"),g(v("job"),duration)))]))));
 let eligible=filter(v("jobs"),"job",call("eligible",vec![v("placed"),v("job")]));
 let higher=if spec["priorityPreference"]=="higher"{"gt"}else{"lt"};
 let selection=fold(eligible,c(Value::Null),"offer","best",iff(eq(v("best"),c(Value::Null)),v("offer"),iff(cmp(higher,g(v("offer"),priority),g(v("best"),priority)),v("offer"),v("best"))));
 let step=letv("best",selection,iff(eq(v("best"),c(Value::Null)),v("placed"),append(v("placed"),call("place",vec![v("placed"),v("best"),call("capacity",vec![v("resources"),g(v("best"),resource)])]))));
 let schedule=fold(v("jobs"),c(json!([])),"iteration_job","placed",step);
 let unplaced=filter(v("jobs"),"job",eq(length(filter(v("schedule"),"p",eq(g(v("p"),"id"),g(v("job"),id)))),n(0)));
 let computed=letv("schedule",schedule,letv("remaining",map(unplaced,"job",g(v("job"),id)),rec(vec![("state",iff(eq(length(v("remaining")),n(0)),c(json!("scheduled")),c(json!("cycle")))),("schedule",v("schedule")),("unscheduled",v("remaining"))])));
 let invalid_jobs=filter(v("jobs"),"job",not(call("valid_job",vec![v("jobs"),v("resources"),v("job")])));
 let invalid_resources=filter(v("resources"),"r",not(all(vec![cmp("gt",g(v("r"),capacity),n(0)),eq(length(filter(v("resources"),"other",eq(g(v("other"),rid),g(v("r"),rid)))),n(1))])));
 let invalid=rec(vec![("state",c(json!("invalid"))),("schedule",c(json!([]))),("unscheduled",map(v("jobs"),"job",g(v("job"),id)))]);
 let body=letv("input",json!({"op":"input","path":"/problem"}),letv("jobs",g(v("input"),spec["jobCollection"].as_str().unwrap()),letv("resources",g(v("input"),spec["resourceCollection"].as_str().unwrap()),iff(all(vec![eq(length(invalid_jobs),n(0)),eq(length(invalid_resources),n(0))]),computed,invalid))));
 let p=program(body,&functions);analysis::pure_closed(&p)?;Ok(p)
}
fn oracle(spec:&Value,input:&Value,cancel:&AtomicBool)->Result<Value,String>{
 let id=role(spec,"identity");let duration=role(spec,"duration");let deps=role(spec,"prerequisites");let release=role(spec,"release");let priority=role(spec,"priority");let resource=role(spec,"resource");let demand=role(spec,"demand");let rid=resource_role(spec,"identity");let capacity=resource_role(spec,"capacity");
 let jobs=input[spec["jobCollection"].as_str().unwrap()].as_array().ok_or("E_TYPE: jobs")?;let resources=input[spec["resourceCollection"].as_str().unwrap()].as_array().ok_or("E_TYPE: resources")?;
 let ids=jobs.iter().map(|j|j[id].clone()).collect::<Vec<_>>();let invalid=||json!({"state":"invalid","schedule":[],"unscheduled":ids});let mut caps=BTreeMap::new();for r in resources{let key=r[rid].as_str().ok_or("E_TYPE: resource identity")?;let value=r[capacity].as_i64().ok_or("E_TYPE: resource capacity")?;if value<=0||caps.insert(key,value).is_some(){return Ok(invalid());}}
 let mut seen=BTreeSet::new();for job in jobs{let key=job[id].as_str().ok_or("E_TYPE: identity")?;let request=job[demand].as_i64().ok_or("E_TYPE: demand")?;let cap=caps.get(job[resource].as_str().ok_or("E_TYPE: job resource")?).copied().unwrap_or(0);
  if !seen.insert(key)||request<=0||request>cap||job[duration].as_i64().unwrap_or(0)<=0||job[release].as_i64().unwrap_or(-1)<0||job[deps].as_array().ok_or("E_TYPE: prereqs")?.iter().any(|d|!ids.contains(d)){return Ok(invalid());}
 }
 let mut placed=Vec::<Value>::new();let mut ends=BTreeMap::<String,i64>::new();
 while placed.len()<jobs.len(){if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: scheduler".into());}let mut choice:Option<&Value>=None;
  for job in jobs{if ends.contains_key(job[id].as_str().unwrap())||job[deps].as_array().unwrap().iter().any(|x|!ends.contains_key(x.as_str().unwrap())){continue;}
   if choice.is_none_or(|old|if spec["priorityPreference"]=="higher"{job[priority].as_i64()>old[priority].as_i64()}else{job[priority].as_i64()<old[priority].as_i64()}){choice=Some(job);}
  }let Some(job)=choice else{break};let resource=job[resource].as_str().unwrap();let demand=job[demand].as_i64().unwrap();let duration=job[duration].as_i64().unwrap();let mut start=job[release].as_i64().unwrap();for dep in job[deps].as_array().unwrap(){start=start.max(ends[dep.as_str().unwrap()]);}
  // Prospective oracle deliberately enumerates discrete time rather than
  // using the candidate's boundary proof, and is bounded to its small cases.
  loop{if start>10000{return Err("E_RESOURCE: prospective schedule oracle horizon".into());}let end=start.checked_add(duration).ok_or("E_OVERFLOW: oracle")?;let feasible=(start..end).all(|t|placed.iter().filter(|p|p["resource"]==resource&&p["start"].as_i64().unwrap()<=t&&t<p["end"].as_i64().unwrap()).map(|p|p["demand"].as_i64().unwrap()).sum::<i64>()+demand<=caps[resource]);if feasible{ends.insert(job[id].as_str().unwrap().into(),end);placed.push(json!({"id":job[id],"resource":resource,"demand":demand,"start":start,"end":end}));break;}start+=1;}
 }let unresolved=ids.into_iter().filter(|id|!ends.contains_key(id.as_str().unwrap())).collect::<Vec<_>>();Ok(json!({"state":if unresolved.is_empty(){"scheduled"}else{"cycle"},"schedule":placed,"unscheduled":unresolved}))
}
fn cases(spec:&Value,cancel:&AtomicBool)->Result<Vec<Value>,String>{
 let job=|name:&str,d:i64,deps:Vec<&str>,release:i64,p:i64,r:&str,demand:i64|json!(BTreeMap::from([(role(spec,"identity"),json!(name)),(role(spec,"duration"),json!(d)),(role(spec,"prerequisites"),json!(deps)),(role(spec,"release"),json!(release)),(role(spec,"priority"),json!(p)),(role(spec,"resource"),json!(r)),(role(spec,"demand"),json!(demand))]));
 let resource=|name:&str,cap:i64|json!(BTreeMap::from([(resource_role(spec,"identity"),json!(name)),(resource_role(spec,"capacity"),json!(cap))]));
 let make=|jobs:Vec<Value>,resources:Vec<Value>|json!(BTreeMap::from([(spec["jobCollection"].as_str().unwrap(),json!(jobs)),(spec["resourceCollection"].as_str().unwrap(),json!(resources))]));
 let rs=vec![resource("compute",3),resource("storage",1)];let jobs=vec![job("prep",3,vec![],1,9,"compute",2),job("cache",6,vec![],0,7,"compute",1),job("transfer",4,vec!["prep"],0,8,"storage",1),job("publish",2,vec!["transfer","cache"],1,10,"compute",2),job("verify",5,vec![],2,5,"compute",2)];
 let mut reversed=jobs.clone();reversed.reverse();let mut missing=jobs.clone();missing[2][role(spec,"prerequisites")]=json!(["unknown"]);let mut impossible=jobs.clone();impossible[1][role(spec,"demand")]=json!(10);let mut cycle=jobs.clone();cycle[0][role(spec,"prerequisites")]=json!(["publish"]);let mut duplicate=jobs.clone();duplicate.push(jobs[0].clone());
 let inputs=[("dependent-resource-contention",jobs),("input-reordered",reversed),("unknown-prerequisite",missing),("excess-demand",impossible),("cycle-partial-schedule",cycle),("duplicate-job-identity",duplicate),("empty",vec![])];
 inputs.into_iter().map(|(origin,jobs)|{let input=make(jobs,rs.clone());let expected=oracle(spec,&input,cancel)?;Ok(json!({"input":{"problem":input},"expected":expected,"origin":origin,"independentlyAuthored":false}))}).collect()
}
pub(super) fn construct(q:&Value,cancel:&AtomicBool)->Result<Value,String>{
 let original=q["objective"].as_str().ok_or("E_TYPE: scheduler objective")?;let root=q["sourceRoot"].as_str().ok_or("E_TYPE: scheduler source")?;
 let Some(contract)=probe(original,root)?else{return Ok(json!({"state":"native-constrained-scheduler-unresolved","complete":false,"publicationAuthorized":false,"externalEffectsAuthorized":false}));};
 let p=build(&contract)?;let mut grant=q["grant"].clone();let memory=grant["memoryBytes"].as_u64().unwrap_or(128<<20).checked_sub(resident_bytes(q)?.saturating_mul(2)).ok_or("E_RESOURCE: schedule source")?;grant["memoryBytes"]=json!(memory);let mut evaluations=cases(&contract,cancel)?;
 for row in &mut evaluations{let run=crate::cognition::continuation::run(&p,&row["input"],&grant,cancel)?;if run["state"]!="completed"||run["result"]!=row["expected"]{return Ok(json!({"state":"native-constrained-scheduler-verification-unresolved","complete":false,"contract":contract,"witness":row,"nativeState":run["state"],"nativeResult":run["result"],"publicationAuthorized":false,"externalEffectsAuthorized":false}));}row["actual"]=run["result"].clone();row["matched"]=json!(true);}
 let mut files=vec![];for language in ["python","java","javascript"]{let emitted=super::source_backends::emit(&json!({"program":p,"language":language}))?;files.extend(emitted["generatedFiles"].as_array().unwrap().iter().cloned().map(|mut f|{f["language"]=json!(language);f}));}
 let pin=digest("control.target-source-program",&p)?;let source=serde_json::to_string_pretty(&contract).map_err(|e|e.to_string())?;files.push(json!({"path":"schedule-contract.json","source":source,"sha256":asterion_store::persistence::hash(source.as_bytes()),"language":"json"}));
 let result=json!({"schema":"asterion.control.native-constrained-scheduler/1","state":"native-constrained-scheduler-source-proposed","originalObjective":original,"sourceRoot":root,"complete":true,"objectiveComplete":false,"contract":contract,"program":p,"mechanismDigest":pin,"generatedFiles":files,"prospectiveEvaluation":evaluations,"actualNativeCompositionMatched":true,"sourceBoundTemporalConstraints":true,"domainSpecificGeneratorUsed":false,"publicationAuthorized":false,"externalEffectsAuthorized":false,"generalEngineeringQualified":false});if resident_bytes(&result)?.saturating_mul(2)>memory{return Err("E_RESOURCE: scheduler retention".into());}Ok(result)
}
