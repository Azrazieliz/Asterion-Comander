//! Compose a generated native computational program with a source-derived client
//! and an independently executing durable asynchronous service. The same
//! exact program is pinned across both sides of the network boundary.
use super::{analysis,digest,resident_bytes};
use serde_json::{json,Value};use std::sync::atomic::{AtomicBool,Ordering};
fn project<'a>(rows:&'a[Value],label:&str)->Option<&'a Value>{let found=rows.iter().filter(|r|r["label"].as_str()==Some(label)||r["aliases"].as_array().is_some_and(|a|a.iter().any(|v|v.as_str()==Some(label)))).collect::<Vec<_>>();if let [r]=found.as_slice(){Some(&r["candidate"])}else{None}}
fn file(files:&mut Vec<Value>,path:&str,source:String){files.push(json!({"path":path,"sha256":asterion_store::persistence::hash(source.as_bytes()),"source":source}));}
fn replace(src:&str,original:&str,replacement:&str)->Result<String,String>{if src.matches(original).count()!=1{return Err(format!("E_SOURCE: reusable native application interface changed near {original}"));}Ok(src.replacen(original,replacement,1))}
pub(super) fn probe(original:&str,root:&str,projects:&Value)->Result<Option<Value>,String>{
 let lower=original.trim().trim_end_matches(['.','!']).to_lowercase();let Some((verb,rest))=lower.strip_prefix("please ").unwrap_or(&lower).split_once(' ')else{return Ok(None)};
 if !matches!(verb,"turn"|"convert"|"build"|"create"|"make"|"generate"|"implement"){return Ok(None);}
 let suffixes=[" into a networked android application"," as a networked android application"," into a client-server android application"," as a client-server android application"," into a client-server android app"," as a client-server android app"," into a networked android app"," as a networked android app"];
 let Some(reference)=suffixes.iter().find_map(|s|rest.strip_suffix(s))else{return Ok(None)};let reference=reference.trim().trim_start_matches("the ");let Some(rows)=projects.as_array()else{return Ok(None)};let Some(p)=project(rows,reference)else{return Ok(None)};
 if p["complete"]!=true||p["publicationAuthorized"]!=false||p["externalEffectsAuthorized"]!=false||!p["prospectiveEvaluation"].is_array(){return Ok(None);}
 analysis::pure_closed(&p["program"])?;let pin=digest("control.target-source-program",&p["program"])?;
 if p.get("mechanismDigest").is_some()&&p["mechanismDigest"]!=pin{return Err("E_EVIDENCE: exact original program changed".into());}
 Ok(Some(json!({"schema":"asterion.control.network-application-construction-contract/1","complete":true,"originalObjective":original,"sourceRoot":root,"originalProgramSource":p["sourceRoot"],"programDigest":pin,"projectLabel":reference,"interfaceObjective":"typed source-derived Android client with explicit peer identity, asynchronous durable execution, recoverable job receipts and independently executing service","publicationAuthorized":false,"externalEffectsAuthorized":false})))
}
pub(super) fn construct(q:&Value,cancel:&AtomicBool)->Result<Value,String>{
 if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: network application".into());}
 let original=q["objective"].as_str().ok_or("E_TYPE: network application objective")?;let root=q["sourceRoot"].as_str().ok_or("E_TYPE: network application source")?;let Some(contract)=probe(original,root,&q["projects"])?else{return Ok(json!({"state":"native-network-application-unresolved","complete":false,"publicationAuthorized":false,"externalEffectsAuthorized":false}));};
 let prior=project(q["projects"].as_array().unwrap(),contract["projectLabel"].as_str().unwrap()).unwrap();let arguments=json!({"candidate":prior,"programDigest":contract["programDigest"],"grant":q["grant"]});
 let service=super::program_service::plan(&arguments,cancel)?;if service["complete"]!=true{return Ok(service);}
 let app=super::program_application::plan(&arguments,cancel)?;if app["complete"]!=true{return Ok(app);}
 let old_package=app["applicationId"].as_str().ok_or("E_SOURCE: missing app identity")?;let package=format!("{old_package}.network");
 let pin=contract["programDigest"].as_str().unwrap();let mut ui=app["interfacePlan"].clone();
 ui["execution"]=json!("explicit HTTP job submission with typed input and durable exact request identity");
 ui["localPersistence"]=json!("draft, selected endpoint and last exact job identity/input");
 ui["serviceContract"]=service["serviceContract"].clone();
 ui["outputVisualizations"]=super::output_visual_plan::derive(prior);
 let mut files=vec![];
 for f in service["generatedFiles"].as_array().ok_or("E_SOURCE: no service source")?{
  let name=f["path"].as_str().ok_or("E_SOURCE: invalid service source path")?;
  let mut source=f["source"].as_str().ok_or("E_SOURCE: invalid service source")?.to_owned();
  if name=="service.py"{
   // Pin existing durable receipts to their original computation. A new
   // generated service must never re-label a prior service's result.
   source=replace(&source,"            # Restart is not implicit approval to replay an interrupted job.",concat!(
    "            db.execute('CREATE TABLE IF NOT EXISTS program_identity (singleton INTEGER PRIMARY KEY CHECK(singleton=1), digest TEXT NOT NULL)')\n",
    "            db.execute('BEGIN IMMEDIATE')\n",
    "            stored=db.execute('SELECT digest FROM program_identity WHERE singleton=1').fetchone()\n",
    "            if stored is None:\n",
    "                if db.execute('SELECT COUNT(*) FROM jobs').fetchone()[0]:\n",
    "                    raise ValueError('existing job database has no original program identity')\n",
    "                db.execute('INSERT INTO program_identity VALUES (1,?)',(CONTRACT['programDigest'],))\n",
    "            elif stored['digest'] != CONTRACT['programDigest']:\n",
    "                raise ValueError('job database belongs to a different source program')\n",
    "            # Restart is not implicit approval to replay an interrupted job."))?;
  }
  file(&mut files,&format!("server/{name}"),source);
 }
 for f in app["generatedFiles"].as_array().ok_or("E_SOURCE: no Android source")?{
  let path=f["path"].as_str().ok_or("E_SOURCE: invalid Android source path")?;
  if path.ends_with("GeneratedProgram.java"){continue;}
  let mut source=f["source"].as_str().ok_or("E_SOURCE: invalid Android source")?.replace(old_package,&package);
  if path.ends_with("MainActivity.java"){
   // Preserve the established reusable editor, replacing only the execution
   // transport, connection panel and lifecycle of a submitted durable job.
   source=replace(&source,"Inputs remain on this device.","Connect explicitly to the intended service. Drafts remain local until submitted.")?;
   source=replace(&source,"Local workspace","Connected workspace")?;
   source=replace(&source,&serde_json::to_string(&serde_json::to_string(&app["interfacePlan"]).map_err(|e|e.to_string())?).map_err(|e|e.to_string())?,&serde_json::to_string(&serde_json::to_string(&ui).map_err(|e|e.to_string())?).map_err(|e|e.to_string())?)?;
   source=replace(&source,"run=button(\"Evaluate\",true);cancel=button(\"Cancel\",false);cancel.setEnabled(false);","run=button(\"Submit job\",true);run.setEnabled(false);cancel=button(\"Stop waiting\",false);cancel.setEnabled(false);")?;
   source=replace(&source,"root.addView(heading(TITLE,27));root.addView(text(\"Connected workspace\",13,MUTED));",
    "root.addView(heading(TITLE,27));root.addView(text(\"Connected workspace\",13,MUTED));\n        LinearLayout connection=new LinearLayout(this);endpoint=new EditText(this);endpoint.setSingleLine(true);endpoint.setInputType(InputType.TYPE_CLASS_TEXT|InputType.TYPE_TEXT_VARIATION_URI);endpoint.setText(getPreferences(MODE_PRIVATE).getString(\"endpoint\",\"http://10.0.2.2:8765\"));endpoint.setContentDescription(\"Service origin\");connection.addView(endpoint,new LinearLayout.LayoutParams(0,-2,1));connect=button(\"Connect\",false);connection.addView(connect);root.addView(connection);connect.setOnClickListener(v->connect());")?;
   source=replace(&source,"run.setOnClickListener(v->execute());cancel.setOnClickListener(v->cancel());",
    "run.setOnClickListener(v->execute());cancel.setOnClickListener(v->cancel());\n        LinearLayout recovery=new LinearLayout(this);check=button(\"Check last job\",false);resend=button(\"Resend same job\",false);check.setEnabled(false);resend.setEnabled(false);recovery.addView(check,new LinearLayout.LayoutParams(0,-2,1));recovery.addView(resend,new LinearLayout.LayoutParams(0,-2,1));root.addView(recovery);check.setOnClickListener(v->recover(false));resend.setOnClickListener(v->recover(true));")?;
   let result_start=source.find("    private void output(LinearLayout parent,Object value,String key){").ok_or("E_SOURCE: missing reusable result boundary")?;
   let begin=source.find("    private void execute(){").ok_or("E_SOURCE: missing reusable execution boundary")?;
   if result_start>=begin{return Err("E_SOURCE: reordered reusable result boundary".into());}
   source.truncate(result_start);source.push_str(include_str!("network_application_visuals_activity.java"));
   source.push_str(&include_str!("network_application_activity_tail.java").replace("@DIGEST@",&serde_json::to_string(pin).unwrap()));
   let path=path.replace(&old_package.replace('.',"/"),&package.replace('.',"/"));file(&mut files,&path,source);
   file(&mut files,&path.replace("MainActivity.java","NativeServiceClient.java"),include_str!("network_application_client.java").replace("@PACKAGE@",&package));
   file(&mut files,&path.replace("MainActivity.java","NativeResultViews.java"),include_str!("network_application_visuals.java").replace("@PACKAGE@",&package));
  }else if path.ends_with("AndroidManifest.xml"){
   source=replace(&source,"<application ","<uses-permission android:name=\"android.permission.INTERNET\"/><application android:networkSecurityConfig=\"@xml/network_security_config\" ")?;
   file(&mut files,path,source);
   file(&mut files,"app/src/main/res/xml/network_security_config.xml","<?xml version=\"1.0\" encoding=\"utf-8\"?><network-security-config><base-config cleartextTrafficPermitted=\"false\"/><domain-config cleartextTrafficPermitted=\"true\"><domain>localhost</domain><domain>127.0.0.1</domain><domain>10.0.2.2</domain><domain>::1</domain></domain-config></network-security-config>".into());
  }else{file(&mut files,path,source);}
 }
 file(&mut files,"network-application-plan.json",serde_json::to_string_pretty(&ui).map_err(|e|e.to_string())?);
 file(&mut files,"README.md","# Generated networked native application\n\nRun the generated server locally with `python server/service.py --port 8765`. Build the Android app locally. Explicitly connect to the intended server origin (the default Android emulator endpoint is 10.0.2.2:8765). The client checks the exact original program digest, sends typed inputs only when requested, and retains the exact most recent job identity and input for status recovery or idempotent retry. Stopping local polling does not cancel remote work. Server is loopback-only by default; no remote deployment, endpoint provisioning or automatic connection is authorized.\n".into());
 let result=json!({"schema":"asterion.control.native-network-application/1","state":"native-network-application-source-proposed","originalObjective":original,"sourceRoot":root,"contract":contract,"interfacePlan":ui,"serviceContract":service["serviceContract"],"applicationId":package,"mechanismDigest":pin,"originalProgramSource":prior["sourceRoot"],"complete":true,"objectiveComplete":false,"program":prior["program"],"prospectiveEvaluation":prior["prospectiveEvaluation"],"generatedFiles":files,"retainsExactSourceProgram":true,"sourceDerivedClientSchema":true,"genericClientAndServerInfrastructureReused":true,"actualCompilationEstablished":false,"actualNetworkExecutionEstablished":false,"androidDeviceExecuted":false,"publicationAuthorized":false,"externalEffectsAuthorized":false});
 let need=resident_bytes(&result)?.saturating_mul(2);let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(128<<20);if need>memory{return Ok(json!({"state":"suspended","complete":false,"blocker":{"kind":"memory","minimumMemoryBytes":need}}));}Ok(result)
}
