//! Original dependency recurrence construction. An arbitrary original named
//! entity and recurrence expression are compiled into a new owned program;
//! generic graph traversal and atomic journal code are reusable platform
//! infrastructure. No domain-specific application engine is selected.
use super::{digest,nonempty,resident_bytes};
use serde_json::{json,Value};use std::{collections::{BTreeMap,BTreeSet},sync::atomic::{AtomicBool,Ordering}};
fn words(s:&str)->Vec<String>{s.split(|c:char|!c.is_alphanumeric()&&c!='_'&&c!='-').filter(|s|!s.is_empty()).map(str::to_lowercase).collect()}
fn scalar(s:&str)->Option<i64>{match s{"zero"=>Some(0),"one"=>Some(1),_=>s.parse().ok()}}
fn clauses(s:&str,root:&str)->Result<Vec<Value>,String>{let mut out=vec![];let mut start=0;for(end,ch)in s.char_indices().chain(std::iter::once((s.len(),'\n'))){if matches!(ch,'.'|';'|'\n'){if start<end&&!s[start..end].trim().is_empty(){let evidence=json!({"sourceRoot":root,"span":[start,end],"text":&s[start..end]});out.push(json!({"id":digest("control.graph.recurrence.original-clause",&evidence)?,"source":evidence}));}start=end.saturating_add(ch.len_utf8());}}Ok(out)}
fn derive(s:&str,root:&str)->Result<Value,String>{
 let rows=clauses(s,root)?;let mut entity=None;let mut local=None;let mut deps=None;let mut result=None;let mut math=None;let mut aggregate=None;let mut empty=None;let mut validate=false;let mut incremental=false;let mut durable=false;let mut unknown=vec![];
 for row in &rows{let w=words(row["source"]["text"].as_str().unwrap_or(""));let ww=w.iter().map(String::as_str).collect::<Vec<_>>();let mut used=false;
  // Original typed record declaration: Each <entity> has <local> and <dependencies>.
  if ww.len()==6&&ww[0]=="each"&&ww[2]=="has"&&ww[4]=="and"{
   if entity.is_some(){return Ok(json!({"complete":false,"reason":"ambiguous original graph entity declaration"}));}
   entity=Some(w[1].clone());local=Some(w[3].clone());deps=Some(w[5].clone());used=true;
  }else if ww.len()==13&&ww[0]=="derive"&&ww[2]=="as"&&ww[6]=="of"&&ww[8]=="over"&&ww[10]=="with"&&ww[11]=="empty"{
   // Derive <result> as <local> <operator> <aggregate> of <result> over <dependencies> with empty <integer>.
   if result.is_some()||ww[1]!=ww[7]{return Ok(json!({"complete":false,"reason":"ambiguous or nonrecursive original result role"}));}
   let op=match ww[4]{"plus"=>"add","minus"=>"sub","times"=>"mul",_=>""};
   let agg=match ww[5]{"maximum"|"max"=>"maximum","minimum"|"min"=>"minimum","sum"=>"sum",_=>""};
   if !op.is_empty()&&!agg.is_empty(){result=Some(w[1].clone());math=Some(op.to_owned());aggregate=Some(agg.to_owned());empty=scalar(ww[12]);used=true;}
  }else if ww.first().is_some_and(|x|*x=="create"||*x=="construct"||*x=="build")&&ww.contains(&"dependency")&&ww.contains(&"graph"){used=true;}
  else if ww.first()==Some(&"reject")&&ww.contains(&"unknown")&&ww.contains(&"cycles"){validate=true;used=true;}
  else if ww.first()==Some(&"recompute")&&ww.contains(&"affected")&&ww.contains(&"updates"){incremental=true;used=true;}
  else if ww.first()==Some(&"preserve")&&ww.contains(&"state")&&ww.contains(&"sessions"){durable=true;used=true;}
  if !used{unknown.push(row.clone());}
 }
 let(Some(entity),Some(local),Some(deps),Some(result),Some(math),Some(aggregate),Some(empty))=(entity,local,deps,result,math,aggregate,empty)else{return Ok(json!({"complete":false,"reason":"original named dependency recurrence not established","sourceClauses":rows}));};
 // Bind recurrence field identities against their independent declaration,
 // not just matching the recurrence's operation vocabulary.
 let matching=rows.iter().any(|r|{let w=words(r["source"]["text"].as_str().unwrap_or(""));w.len()==13&&w[0]=="derive"&&w[3]==local&&w[9]==deps});
 if !matching||local==deps||result==local||result==deps||[&local,&deps,&result].iter().any(|v|v.as_str()=="id"){return Ok(json!({"complete":false,"reason":"original dependency and local value roles are inconsistent"}));}
 Ok(json!({"schema":"asterion.control.original-dependency-recurrence/1","complete":unknown.is_empty()&&validate&&incremental&&durable,"entity":entity,"localField":local,"dependencyField":deps,"resultField":result,"arithmetic":math,"aggregate":aggregate,"emptyAggregate":empty,"sourceClauses":rows,"unresolvedOriginalClauses":unknown,"originalGraphValidationRequested":validate,"incrementalRequested":incremental,"durableRequested":durable,"algorithmDerived":"topological dependency evaluation with reverse descendant invalidation","scopeAssumptions":["distinct string identities, exact signed integers, dependencies are a set","unknown references and cycles reject entire candidate transaction"],"fullOriginalObjectiveInterpreted":false}))
}
fn c(v:Value)->Value{json!({"op":"const","value":v})}fn v(name:&str)->Value{json!({"op":"var","name":name})}
fn cmp(op:&str,a:Value,b:Value)->Value{json!({"op":"compare","operator":op,"args":[a,b]})}
fn iff(a:Value,b:Value,d:Value)->Value{json!({"op":"if","condition":a,"then":b,"else":d})}
fn integer(op:&str,a:Value,b:Value)->Value{json!({"op":"integer","operator":op,"args":[a,b]})}
fn build(contract:&Value)->Result<Value,String>{
 let values=json!({"op":"input","path":"/problem/dependencyValues"});let local=json!({"op":"input","path":"/problem/local"});
 let op=contract["aggregate"].as_str().ok_or("E_TYPE: original reducer")?;
 let (init,body)=if op=="sum"{(c(json!(0)),integer("add",v("acc"),v("dependency")))}
 else{(c(Value::Null),iff(cmp("eq",v("acc"),c(Value::Null)),v("dependency"),iff(cmp(if op=="maximum"{"gt"}else{"lt"},v("dependency"),v("acc")),v("dependency"),v("acc"))))};
 let nonempty= json!({"op":"fold","value":values,"initial":init,"itemName":"dependency","indexName":"ordinal","accumulatorName":"acc","body":body});
 let aggregate=iff(cmp("eq",json!({"op":"length","value":values}),c(json!(0))),c(contract["emptyAggregate"].clone()),nonempty);
 let body=integer(contract["arithmetic"].as_str().unwrap(),local,aggregate);let program=json!({"schema":"asterion.program/1","numericPolicy":"strict-reference-v1","functions":{},"body":body});super::analysis::pure_closed(&program)?;Ok(program)
}
fn oracle(contract:&Value,local:i64,values:&[i64])->Result<i64,String>{
 let a=if values.is_empty(){contract["emptyAggregate"].as_i64().ok_or("E_TYPE: empty aggregate")?}
 else{match contract["aggregate"].as_str().unwrap(){"sum"=>values.iter().try_fold(0i64,|acc,&v|acc.checked_add(v)).ok_or("E_NUMERIC: original sum overflow")?,"maximum"=>*values.iter().max().unwrap(),"minimum"=>*values.iter().min().unwrap(),_=>return Err("E_TYPE: original aggregate".into())}};
 match contract["arithmetic"].as_str().unwrap(){"add"=>local.checked_add(a),"sub"=>local.checked_sub(a),"mul"=>local.checked_mul(a),_=>None}.ok_or("E_NUMERIC: original recurrence overflow".into())
}
fn cases(contract:&Value)->Result<Vec<Value>,String>{
 let samples=vec![(0,vec![]),(-7,vec![]),(5,vec![2]),(-3,vec![-9,-2,-12]),(6,vec![4,1,7,4]),(0,vec![0,0]),(3,vec![10,-4,6]),(8,vec![1,5,2,9,3])];
 samples.into_iter().enumerate().map(|(i,(l,d))|{let expected=oracle(contract,l,&d)?;let input=json!({"local":l,"dependencyValues":d});Ok(json!({"id":digest("control.graph.recurrence.prospective",&input)?,"input":input,"expected":expected,"partition":if i%3==0{"fit"}else if i%3==1{"candidate-selection"}else{"final-evaluation"},"independentlyAuthored":false}))}).collect()
}
fn graph_oracle(contract:&Value,nodes:&[Value])->Result<Value,String>{
 let field=contract["localField"].as_str().ok_or("E_TYPE: original local field")?;let dep=contract["dependencyField"].as_str().ok_or("E_TYPE: original dependency field")?;
 let mut records=BTreeMap::new();for row in nodes{let id=row["id"].as_str().filter(|v|!v.is_empty()).ok_or("invalid identity")?;if records.insert(id,row).is_some(){return Err("duplicate identity".into());}}
 fn visit<'a>(id:&'a str,records:&BTreeMap<&'a str,&'a Value>,field:&str,dep:&str,contract:&Value,active:&mut BTreeSet<&'a str>,done:&mut BTreeMap<&'a str,i64>)->Result<i64,String>{
  if let Some(v)=done.get(id){return Ok(*v);}if !active.insert(id){return Err("cycle".into());}
  let row=records.get(id).ok_or("unknown dependency")?;let local=row[field].as_i64().ok_or("invalid local")?;let ds=row[dep].as_array().ok_or("invalid dependencies")?;
  let mut values=vec![];let mut seen=BTreeSet::new();for d in ds{let d=d.as_str().ok_or("invalid dependency")?;if !seen.insert(d){return Err("duplicate dependency".into());}values.push(visit(d,records,field,dep,contract,active,done)?);}
  let result=oracle(contract,local,&values)?;active.remove(id);done.insert(id,result);Ok(result)
 }
 let mut done=BTreeMap::new();for id in records.keys(){visit(id,&records,field,dep,contract,&mut BTreeSet::new(),&mut done)?;}Ok(json!(done))
}
fn graph_scenarios(contract:&Value)->Result<Vec<Value>,String>{
 let local=contract["localField"].as_str().ok_or("E_TYPE: original local field")?;let dep=contract["dependencyField"].as_str().ok_or("E_TYPE: original dependency field")?;
 let node=|id:&str,value:i64,ds:&[&str]|{let mut fields=serde_json::Map::new();fields.insert("id".into(),json!(id));fields.insert(local.into(),json!(value));fields.insert(dep.into(),json!(ds));Value::Object(fields)};
 let diamond=vec![node("origin",4,&[]),node("left",-2,&["origin"]),node("right",7,&["origin"]),node("join",3,&["left","right"]),node("separate",0,&[])];
 let cases=vec![("empty",vec![]),("independent",vec![node("a",-4,&[]),node("b",1,&[])]),("diamond",diamond.clone()),("unknown",vec![node("a",1,&["absent"])]),("cycle",vec![node("a",1,&["b"]),node("b",2,&["a"])]),("duplicate",vec![node("a",1,&[]),node("b",1,&["a","a"])])];
 cases.into_iter().map(|(origin,nodes)|{let evaluated=graph_oracle(contract,&nodes);let expect=match evaluated{Ok(v)=>json!({"accepted":true,"values":v}),Err(v)=>json!({"accepted":false,"reason":v})};Ok(json!({"id":digest("control.graph.recurrence.prospective-graph",&json!({"nodes":nodes,"origin":origin}))?,"origin":origin,"nodes":nodes,"expected":expect,"independentlyAuthored":false,"oracle":"separate original recurrence depth-first evaluation, not host topological implementation"}))}).collect()
}
pub(super) fn recognizes(q:&Value)->Result<bool,String>{
 if q["checkpoint"]["state"]["schema"]=="asterion.control.graph-recurrence-cursor/1"{return Ok(true);}if q.get("checkpoint").is_some(){return Ok(false);}
 Ok(derive(&nonempty(q,"objective")?,&nonempty(q,"sourceRoot")?)?["complete"]==true)
}
fn file(path:&str,source:String,kind:&str)->Value{json!({"path":path,"source":source,"sha256":asterion_store::persistence::hash(source.as_bytes()),"language":kind})}
fn graph_interface(contract:&Value,program:&Value,fingerprint:&str)->Result<Value,String>{
 let config=json!({"digest":fingerprint,"entity":contract["entity"],"localField":contract["localField"],"dependencyField":contract["dependencyField"],"resultField":contract["resultField"],"arithmetic":contract["arithmetic"],"aggregate":contract["aggregate"],"emptyAggregate":contract["emptyAggregate"].as_i64().ok_or("E_TYPE: graph interface empty aggregate")?.to_string()});
 let package=format!("com.asterion.generated.graph.g{}",&fingerprint[..12]);
 let entity=config["entity"].as_str().ok_or("E_TYPE: graph workspace entity")?;
 let label=format!("{} graph",entity.replace('&',"&amp;").replace('<',"&lt;").replace('\"',"&quot;"));
 let mut assets=vec![
  file("graph_contract.js",format!("const GRAPH_CONTRACT = Object.freeze({});\n{}",serde_json::to_string(&config).map_err(|e|e.to_string())?,super::mechanism_javascript::compile_exact_i64_script(program)?),"javascript"),
  file("graph_workspace.html",include_str!("graph_workspace.html").into(),"html"),
  file("graph_workspace.css",include_str!("graph_workspace.css").into(),"css"),
  file("graph_workspace.js",include_str!("graph_workspace.js").into(),"javascript"),
  file("graph_workspace_worker.js",include_str!("graph_workspace_worker.js").into(),"javascript")
 ];
 let mut android=vec![
  file("AndroidManifest.xml",format!(r#"<manifest xmlns:android="http://schemas.android.com/apk/res/android" package="{package}" android:versionCode="1" android:versionName="1.0"><uses-sdk android:minSdkVersion="26" android:targetSdkVersion="35"/><application android:label="{label}" android:allowBackup="false" android:theme="@android:style/Theme.Material.NoActionBar"><activity android:name=".GraphActivity" android:exported="true"><intent-filter><action android:name="android.intent.action.MAIN"/><category android:name="android.intent.category.LAUNCHER"/></intent-filter></activity></application></manifest>"#),"xml"),
  file(&format!("src/{}/GraphActivity.java",package.replace('.',"/")),include_str!("graph_workspace_activity.java").replace("__PACKAGE__",&package),"java")
 ];
 for asset in &mut assets{android.push(file(&format!("assets/{}",asset["path"].as_str().unwrap()),asset["source"].as_str().unwrap().into(),asset["language"].as_str().unwrap()));}
 Ok(json!({"schema":"asterion.control.graph-workspace-interface/1","originalMechanismDigest":fingerprint,"config":config,"plan":{"informationStructure":"directed dependency topology","layout":"topology canvas and selected-node inspector","navigation":"direct node selection and explicit dependency links","interaction":"validated atomic edits, asynchronous evaluation, affected-node indication","numericPolicy":"exact signed 64-bit integers represented as decimal strings at the UI boundary","storage":"local contract-bound state with recomputation at reopening","originalUseCaseInferred":true},"generatedFiles":assets,"androidCandidate":{"package":package,"generatedFiles":android,"permissions":[],"apkAssembled":false,"androidDeviceExecuted":false},"provenance":{"originalFieldRolesAndRecurrenceDerived":true,"graphLayoutAndRuntimeManuallyImplemented":true,"recurrenceJavaScriptCompiledFromSameNativeProgram":true,"independentInterfaceInventionQualified":false,"browserExecutionObserved":false},"publicationAuthorized":false,"objectiveComplete":false}))
}
fn suspend(state:&Value,blocker:Value)->Result<Value,String>{Ok(json!({"schema":"asterion.control.graph-recurrence-invention/1","state":"suspended","complete":false,"objectiveComplete":false,"checkpoint":{"state":state,"digest":digest("control.graph.recurrence.cursor",state)?},"blocker":blocker,"publicationAuthorized":false}))}
fn finish(state:&Value,memory:u64,held:u64)->Result<Value,String>{
 let contract=&state["contract"];let program=&state["program"];let fingerprint=digest("control.graph.recurrence.program",&json!({"contract":contract,"program":program}))?;let class=format!("Recurrence{}",&fingerprint[..12]);let session=format!("GraphSession{}",&fingerprint[..12]);
 let (expression,prelude)=super::python_backend::compile("",&json!({"parameters":["problem"]}),program)?;
 let py=format!("{prelude}\nCONTRACT_DIGEST = {fingerprint:?}\n\ndef combine(problem):\n    return {expression}\n");
 let java=super::mechanism_java::compile(program,&class)?;
 let lower=|s:&str|s.replace("__CONTRACT__",&fingerprint).replace("__LOCAL__",&contract["localField"].to_string()).replace("__DEPS__",&contract["dependencyField"].to_string()).replace("__RESULT__",&contract["resultField"].to_string()).replace("__SESSION__",&session).replace("__RECURRENCE__",&class);
 let files=vec![file("recurrence.py",py,"python"),file(&format!("{class}.java"),java,"java"),file("graph_session.py",lower(include_str!("graph_recurrence_session.py")),"python-graph"),file(&format!("{session}.java"),lower(include_str!("graph_recurrence_session.java")),"java-graph")];
 let result=json!({"schema":"asterion.control.graph-recurrence-invention/1","state":"native-incremental-graph-source-proposed","complete":true,"objectiveComplete":false,"originalObjective":state["objective"],"sourceRoot":state["root"],"contract":contract,"program":program,"mechanismDigest":fingerprint,"generatedFiles":files,"interfaceCandidate":graph_interface(contract,program,&fingerprint)?,"prospectiveEvaluation":state["cases"],"nativeGeneratedGraphScenarios":graph_scenarios(contract)?,"nativeProspectiveAssessment":state["receipts"],"provenance":{"recurrenceExpressionDerivedFromOriginalClauses":true,"generatedRecurrenceProgram":true,"genericGraphTraversalAndJournalLoweringManuallyImplemented":true,"existingApplicationDomainFrameworkUsed":false,"hostExecutionObserved":false,"androidDeviceExecuted":false},"originalSnapshotModified":false,"publicationAuthorized":false,"externalEffectsAuthorized":false,"generalEngineeringQualified":false});
 let need=resident_bytes(&result)?.saturating_mul(2);if need>memory{return suspend(state,json!({"kind":"memory","minimumMemoryBytes":held.saturating_add(need)}));}Ok(result)
}
pub(super) fn invent(q:&Value,cancel:&AtomicBool)->Result<Value,String>{
 let objective=nonempty(q,"objective")?;let root=nonempty(q,"sourceRoot")?;let pin=digest("control.graph.recurrence.objective",&json!({"objective":objective,"root":root}))?;let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(64<<20);
 let mut state=if let Some(cursor)=q.get("checkpoint"){let r=&cursor["state"];if cursor["digest"]!=digest("control.graph.recurrence.cursor",r)?||r["inputDigest"]!=pin{return Err("E_REVISION: original graph recurrence continuation changed".into());}r.clone()}
 else{let contract=derive(&objective,&root)?;if contract["complete"]!=true{return Ok(json!({"state":"graph-original-recurrence-unresolved","complete":true,"objectiveComplete":false,"contract":contract,"publicationAuthorized":false}));}let program=build(&contract)?;let cases=cases(&contract)?;json!({"schema":"asterion.control.graph-recurrence-cursor/1","inputDigest":pin,"objective":objective,"root":root,"contract":contract,"program":program,"cases":cases,"receipts":[],"at":0,"vm":null})};
 if cancel.load(Ordering::Acquire){return suspend(&state,json!({"kind":"interrupted"}));}
 let held=resident_bytes(q)?.saturating_mul(2).saturating_add(resident_bytes(&state)?.saturating_mul(2));let Some(remaining)=memory.checked_sub(held).filter(|v|*v>0)else{return suspend(&state,json!({"kind":"memory","minimumMemoryBytes":held.saturating_add(1)}));};
 let at=state["at"].as_u64().unwrap_or(0)as usize;let Some(case)=state["cases"].get(at).cloned()else{return finish(&state,remaining,held);};
 if state["vm"].is_null(){state["vm"]=crate::cognition::continuation::start(&state["program"],&json!({"problem":case["input"]}))?;return suspend(&state,Value::Null);}
 let mut grant=q.get("grant").cloned().unwrap_or_else(||json!({}));grant["memoryBytes"]=json!(remaining);
 let actual=crate::cognition::continuation::resume(&state["vm"],&grant,cancel)?;
 if actual["state"]=="suspended"{state["vm"]=actual["checkpoint"].clone();let mut b=actual["blocker"].clone();super::include_parent_memory(&mut b,held);return suspend(&state,b);}
 let matched=actual["state"]=="completed"&&actual["result"]==case["expected"];state["receipts"].as_array_mut().unwrap().push(json!({"id":case["id"],"matched":matched,"partition":case["partition"],"nativeExecution":actual["receipt"],"independentlyAuthored":false}));
 if !matched{return Ok(json!({"state":"native-graph-prospective-assessment-failed","complete":true,"objectiveComplete":false,"failedCase":case,"actualResult":actual["result"],"publicationAuthorized":false}));}
 state["at"]=json!(at+1);state["vm"]=Value::Null;suspend(&state,Value::Null)
}
