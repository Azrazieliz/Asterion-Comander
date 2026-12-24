//! Original dependency recurrence construction. An arbitrary original named
//! entity and recurrence expression are compiled into a new owned program;
//! generic graph traversal and atomic journal code are reusable platform
//! infrastructure. No domain-specific application engine is selected.
use super::{digest,nonempty,resident_bytes};
use serde_json::{json,Value};use std::{collections::{BTreeMap,BTreeSet},sync::atomic::{AtomicBool,Ordering}};
fn words(s:&str)->Vec<String>{s.split(|c:char|!c.is_alphanumeric()&&c!='_'&&c!='-').filter(|s|!s.is_empty()).map(str::to_lowercase).collect()}
fn clauses(s:&str,root:&str)->Result<Vec<Value>,String>{let mut out=vec![];let mut start=0;for(end,ch)in s.char_indices().chain(std::iter::once((s.len(),'\n'))){if matches!(ch,'.'|';'|'\n'){if start<end&&!s[start..end].trim().is_empty(){let evidence=json!({"sourceRoot":root,"span":[start,end],"text":&s[start..end]});out.push(json!({"id":digest("control.graph.recurrence.original-clause",&evidence)?,"source":evidence}));}start=end.saturating_add(ch.len_utf8());}}Ok(out)}
fn graph_title(w:&[&str])->bool{
 w.first().is_some_and(|x|matches!(*x,"create"|"construct"|"build"))&&w.ends_with(&["dependency","graph"])&&
 w[1..w.len()-2].iter().all(|x|matches!(*x,"a"|"an"|"the"|"incremental"|"persistent"))
}
fn singular(word:&str)->String{if let Some(v)=word.strip_suffix("ies"){format!("{v}y")}else{word.strip_suffix('s').unwrap_or(word).to_owned()}}
fn policy(w:&[&str],entity:&str,deps:&str)->Option<(bool,bool,bool)>{
 let w=if w.first()==Some(&"only"){&w[1..]}else{w};
 if w.len()==6&&w[0]=="reject"&&matches!(w[1],"unknown"|"missing")&&
 (singular(w[2])==singular(deps)||w[2]=="dependency")&&w[3]=="references"&&w[4]=="and"&&w[5]=="cycles"{return Some((true,false,false));}
 if matches!(w,["reject","unknown"|"missing","references","and","cycles"]|["reject","unknown"|"missing","references","and","cyclic","dependencies"]|["reject","unknown"|"missing","dependency","references","and","cyclic","dependencies"]){return Some((true,false,false));}
 if w.len()==5&&matches!(w[0],"recompute"|"recalculate")&&w[1]=="affected"&&singular(w[2])==singular(entity)&&w[3]=="after"&&matches!(w[4],"updates"|"changes"){return Some((false,true,false));}
 if w.len()==4&&matches!(w[0],"preserve"|"retain"|"persist")&&w[1]=="state"&&matches!(w[2],"between"|"across")&&matches!(w[3],"sessions"|"restarts"){return Some((false,false,true));}
 None
}
fn policies(w:&[&str],entity:&str,deps:&str)->Option<(bool,bool,bool)>{
 if let Some(p)=policy(w,entity,deps){return Some(p);}
 for at in 1..w.len(){if w[at]=="and"{if let(Some(a),Some(b))=(policy(&w[..at],entity,deps),policy(&w[at+1..],entity,deps)){return Some((a.0||b.0,a.1||b.1,a.2||b.2));}}}None
}
fn derive(s:&str,root:&str)->Result<Value,String>{
 let rows=clauses(s,root)?;let mut admitted=BTreeSet::new();let mut declaration=None;let mut empty=None;let mut recurrence=None;let mut validate=false;let mut incremental=false;let mut durable=false;
 for (i,row) in rows.iter().enumerate(){if let Some(d)=super::graph_formula::declaration(row["source"]["text"].as_str().unwrap_or("")){
  if declaration.replace(d).is_some(){return Ok(json!({"complete":false,"reason":"ambiguous original graph entity declaration","sourceClauses":rows}));}admitted.insert(i);
 }}
 let Some((entity,local,deps))=declaration else{return Ok(json!({"complete":false,"reason":"original named dependency declaration not established","sourceClauses":rows}));};
 if local==deps||local=="id"||deps=="id"{return Ok(json!({"complete":false,"reason":"original graph roles are inconsistent","sourceClauses":rows}));}
 for (i,row) in rows.iter().enumerate(){if admitted.contains(&i){continue;}if let Some(n)=super::graph_formula::separate_empty(row["source"]["text"].as_str().unwrap_or(""),&deps){
  if empty.is_some_and(|v|v!=n){return Ok(json!({"complete":false,"reason":"conflicting original empty aggregates","sourceClauses":rows}));}empty=Some(n);admitted.insert(i);
 }}
 let mut inequality=BTreeMap::new();let mut optimization=BTreeMap::new();
 for (i,row) in rows.iter().enumerate(){if admitted.contains(&i){continue;}let text=row["source"]["text"].as_str().unwrap_or("");
  if let Some((symbol,result,kind))=super::graph_formula::inequality(text,&deps){
   if symbol==local||symbol==deps||symbol==result||symbol=="id"||inequality.insert(symbol,(result,kind,i)).is_some(){return Ok(json!({"complete":false,"reason":"ambiguous original bound constraint","sourceClauses":rows}));}
  }else if let Some((symbol,optimum))=super::graph_formula::optimization(text){
   if optimization.insert(symbol,(optimum,i)).is_some(){return Ok(json!({"complete":false,"reason":"ambiguous original optimization constraint","sourceClauses":rows}));}
  }
 }
 let mut bounds=BTreeMap::new();
 for (symbol,(result,kind,relation_at)) in inequality{
  let Some((optimum,optimization_at))=optimization.remove(&symbol)else{return Ok(json!({"complete":false,"reason":"original dependency bound has no stated extremum","sourceClauses":rows}));};
  let mut default:Option<(i64,usize)>=None;
  for (i,row) in rows.iter().enumerate(){if admitted.contains(&i){continue;}if let Some(value)=super::graph_formula::empty_for(row["source"]["text"].as_str().unwrap_or(""),&deps,&symbol){
   if default.replace((value,i)).is_some(){return Ok(json!({"complete":false,"reason":"ambiguous empty original bound","sourceClauses":rows}));}
  }}
  let Some((default,default_at))=default else{return Ok(json!({"complete":false,"reason":"original extremal variable lacks the empty dependency behavior","sourceClauses":rows}));};
  let source_ids=[relation_at,optimization_at,default_at].iter().map(|i|rows[*i]["id"].as_str().unwrap_or("").to_owned()).collect();
  let Some(bound)=super::graph_formula::InferredBound::construct(symbol.clone(),result,deps.clone(),kind,optimum,default,source_ids)else{return Ok(json!({"complete":false,"reason":"the original inequalities do not establish the requested finite optimal dependency bound","sourceClauses":rows}));};
  admitted.extend([relation_at,optimization_at,default_at]);bounds.insert(symbol,bound);
 }
 if !optimization.is_empty(){return Ok(json!({"complete":false,"reason":"original extremum has no dependency bound","sourceClauses":rows}));}
 for (i,row) in rows.iter().enumerate(){if admitted.contains(&i){continue;}
  let text=row["source"]["text"].as_str().unwrap_or("");let w=words(text);let ww=w.iter().map(String::as_str).collect::<Vec<_>>();
  if let Some(r)=super::graph_formula::derive(text,&entity,&local,&deps,empty,&bounds){
   if recurrence.replace(r).is_some(){return Ok(json!({"complete":false,"reason":"ambiguous original recurrence expression","sourceClauses":rows}));}admitted.insert(i);
  }else if graph_title(&ww){admitted.insert(i);}
  else if let Some((v,n,d))=policies(&ww,&entity,&deps){validate|=v;incremental|=n;durable|=d;admitted.insert(i);}
 }
 let Some((result,formula,empty))=recurrence else{return Ok(json!({"complete":false,"reason":"original source-bound compositional recurrence not established","sourceClauses":rows}));};
 let unknown=rows.iter().enumerate().filter(|(i,_)|!admitted.contains(i)).map(|(_,r)|r.clone()).collect::<Vec<_>>();
 let aggregates=formula.aggregates();let aggregate=if aggregates.len()==1{aggregates.iter().next().unwrap().as_str()}else{"composed"};
 Ok(json!({"schema":"asterion.control.original-dependency-recurrence/1","complete":unknown.is_empty()&&validate&&incremental&&durable,"entity":entity,"localField":local,"dependencyField":deps,"resultField":result,"arithmetic":formula.arithmetic(),"aggregate":aggregate,"aggregateKinds":aggregates,"recurrenceExpression":formula,"inferredOptimalDependencyBounds":bounds,"emptyAggregate":empty,"sourceClauses":rows,"unresolvedOriginalClauses":unknown,"originalGraphValidationRequested":validate,"incrementalRequested":incremental,"durableRequested":durable,"algorithmDerived":"topological dependency evaluation with reverse descendant invalidation and original compositional recurrence","scopeAssumptions":["distinct string identities, exact signed integers, dependencies are a set","unknown references and cycles reject entire candidate transaction"],"fullOriginalObjectiveInterpreted":false}))
}
fn formula(contract:&Value)->Result<super::graph_formula::Formula,String>{
 if let Some(f)=contract.get("recurrenceExpression"){serde_json::from_value(f.clone()).map_err(|e|format!("E_TYPE: original recurrence expression: {e}"))}
 else{Ok(super::graph_formula::Formula::legacy(contract["arithmetic"].as_str().ok_or("E_TYPE: original operator")?,contract["aggregate"].as_str().ok_or("E_TYPE: original aggregate")?))}
}
fn build(contract:&Value)->Result<Value,String>{
 let empty=contract["emptyAggregate"].as_i64().ok_or("E_TYPE: original empty aggregate")?;
 let body=formula(contract)?.lower(empty);let program=json!({"schema":"asterion.program/1","numericPolicy":"strict-reference-v1","functions":{},"body":body});super::analysis::pure_closed(&program)?;Ok(program)
}
fn oracle(contract:&Value,local:i64,values:&[i64])->Result<i64,String>{
 formula(contract)?.evaluate(local,values,contract["emptyAggregate"].as_i64().ok_or("E_TYPE: empty aggregate")?)
}
fn cases(contract:&Value)->Result<Vec<Value>,String>{
 let samples=vec![(0,vec![]),(-7,vec![]),(5,vec![2]),(-3,vec![-9,-2,-12]),(6,vec![4,1,7,4]),(0,vec![0,0]),(3,vec![10,-4,6]),(8,vec![1,5,2,9,3])];
 samples.into_iter().enumerate().map(|(i,(l,d))|{let expected=oracle(contract,l,&d)?;let input=json!({"local":l,"dependencyValues":d});
 let proofs=contract["inferredOptimalDependencyBounds"].as_object().into_iter().flat_map(|m|m.values()).map(|b|{
  let bound:super::graph_formula::InferredBound=serde_json::from_value(b.clone()).map_err(|e|e.to_string())?;
  bound.prospective_proof(&d)
 }).collect::<Result<Vec<_>,String>>()?;
 Ok(json!({"id":digest("control.graph.recurrence.prospective",&input)?,"input":input,"expected":expected,"originalBoundFeasibilityProofs":proofs,"partition":if i%3==0{"fit"}else if i%3==1{"candidate-selection"}else{"final-evaluation"},"independentlyAuthored":false}))}).collect()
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
pub(super) fn conversational_contract(original:&str,root:&str)->Result<Option<Value>,String>{
 let source=clauses(original,root)?;
 // A direct creation target must actually be stated, not inferred merely
 // because an ordinary question mentions a dependency graph.
 if !source.iter().any(|r|{let w=words(r["source"]["text"].as_str().unwrap_or(""));let ww=w.iter().map(String::as_str).collect::<Vec<_>>();graph_title(&ww)}){return Ok(None);}
 let request=json!({"objective":original,"sourceRoot":root});
 if !recognizes(&request)?{return Ok(None);}
 Ok(Some(derive(original,root)?))
}
pub(super) fn recognizes(q:&Value)->Result<bool,String>{
 if q["checkpoint"]["state"]["schema"]=="asterion.control.graph-recurrence-cursor/1"{return Ok(true);}if q.get("checkpoint").is_some(){return Ok(false);}
 let objective=nonempty(q,"objective")?;let root=nonempty(q,"sourceRoot")?;
 let parsed=derive(&objective,&root)?;
 let w=words(&objective);
 Ok(parsed["complete"]==true||(w.windows(2).any(|p|p[0]=="dependency"&&p[1]=="graph")&&w.iter().any(|v|matches!(v.as_str(),"derive"|"equals"|"compute"|"calculate"))))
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
