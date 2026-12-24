//! Compose durable ongoing data-management interactions from the product's
//! source-declared record identities. Independent computational mechanisms
//! stay authoritative for every committed revision and resulting workspace.
use super::{digest,resident_bytes};
use serde_json::{json,Value};use std::{collections::{BTreeMap,BTreeSet},sync::atomic::{AtomicBool,Ordering}};
fn replace(source:&str,old:&str,new:&str)->Result<String,String>{if source.matches(old).count()!=1{return Err(format!("E_SOURCE: workspace reusable boundary changed near {old}"));}Ok(source.replacen(old,new,1))}
fn original_keys(contract:&Value,field:&str)->BTreeSet<String>{
 let mut keys=BTreeSet::new();
 // Source contracts expose exact declared key roles in different structures.
 // This adapter reads declaration evidence, not the component's domain name.
 if let Some(key)=contract["entities"][field]["key"].as_str(){keys.insert(key.into());}
 for (name,roles)in [("jobCollection","jobRoles"),("resourceCollection","resourceRoles")]{
  if contract[name]==field{if let Some(key)=contract[roles]["identity"].as_str(){keys.insert(key.into());}}
 }
 if contract["collection"]==field{if let Some(key)=contract["identityField"].as_str(){keys.insert(key.into());}}
 keys
}
fn derive(product:&Value,app:&Value)->Result<Value,String>{
 let components=product["contract"]["components"].as_array().ok_or("E_EVIDENCE: original product components unavailable")?;
 let shape=&app["serviceContract"]["inputShape"]["fields"]["problem"];let Some(fields)=shape["fields"].as_object()else{return Err("E_TYPE: original product logical record input required".into());};
 let external=product["architecture"]["externalInputs"].as_object().ok_or("E_EVIDENCE: product external ports")?;
 let mut collections=BTreeMap::new();let mut empty=BTreeMap::new();
 for (name,spec)in fields{
  if spec["kind"]!="array"||spec["item"]["kind"]!="record"||spec["optional"]==true||spec["nullable"]==true{return Err(format!("E_TYPE: persistent product requires source-declared keyed record collections; {name} has no such shape"));}
  let bindings=external.get(name).and_then(Value::as_array).ok_or("E_EVIDENCE: external source role unavailable")?;
  let mut declarations=vec![];let mut keys=BTreeSet::new();let mut tuple_keys=BTreeSet::<Vec<String>>::new();
  for binding in bindings{let (component,field)=binding.as_str().and_then(|v|v.split_once('.')).ok_or("E_EVIDENCE: source component port")?;
   let original=components.iter().find(|c|c["name"]==component).ok_or("E_EVIDENCE: original source contract")?;
   for key in original_keys(&original["contract"],field){keys.insert(key.clone());declarations.push(json!({"component":component,"field":field,"identity":key,"sourceRoot":original["sourceRoot"]}));}
   // A relation is a set of typed facts. Its complete tuple is the exact
   // identity implied by set semantics, unless a cooperating source contract
   // declares a stronger key. No arbitrary first-field choice.
   let relation=&original["contract"]["semantics"]["relations"][field];
   if original["contract"]["outputOrderSemantics"].as_str().is_some_and(|x|x.starts_with("unordered sets"))&&relation["input"]==true{
    let fields=relation["fields"].as_array().ok_or("E_EVIDENCE: original typed relation fields")?;
    let fields=fields.iter().map(|f|f[0].as_str().map(str::to_owned).ok_or("E_TYPE: relational fact field")).collect::<Result<Vec<_>,_>>()?;
    if fields.is_empty(){return Err("E_TYPE: empty relational fact identity".into());}
    let mut canonical=fields.clone();canonical.sort();tuple_keys.insert(canonical);declarations.push(json!({"component":component,"field":field,"identityFields":fields,"identitySemantics":"whole set fact","sourceRoot":original["sourceRoot"]}));
   }
  }
  let keys=keys.into_iter().collect::<Vec<_>>();let (identity,tuple)=match keys.as_slice(){[key] if tuple_keys.iter().all(|fields|fields.contains(key))=>(vec![key.clone()],false),
   [] if tuple_keys.len()==1=>{let fields=tuple_keys.into_iter().next().unwrap();let tuple=fields.len()>1;(fields,tuple)},
   _=>return Err(format!("E_EVIDENCE: {name} has missing or incompatible source-declared record identities"))};
  let kinds=identity.iter().map(|key|{let key_shape=&spec["item"]["fields"][key];let kind=key_shape["kind"].as_str().filter(|k|matches!(*k,"string"|"integer"|"boolean")).ok_or("E_TYPE: source identity scalar")?;
   if key_shape["optional"]==true||key_shape["nullable"]==true{return Err("E_TYPE: nullable or optional source identity");}Ok(kind)}).collect::<Result<Vec<_>,_>>()?;
  let mut spec=json!({"identityFields":identity,"identityKinds":kinds,"wholeFactIdentity":keys.is_empty(),"identityKind":if tuple{"tuple"}else{kinds[0]},"recordShape":spec["item"],"sourceIdentityDeclarations":declarations,"operations":["put","remove","order"]});
  if !tuple{spec["identityField"]=json!(identity[0]);}collections.insert(name.clone(),spec);empty.insert(name.clone(),json!([]));
 }
 if collections.is_empty(){return Err("E_EVIDENCE: no persistent source collections".into());}
 let mut body=json!({"schema":"asterion.control.native-product-workspace-contract/1","originalProgramSource":product["sourceRoot"],"programDigest":product["mechanismDigest"],"collections":collections,"emptyOriginalInput":{"problem":empty},"persistence":"one source-bound durable workspace revision; atomic typed record changes, explicit collection ordering, exact request identities and original computational recomputation","endpoints":[{"method":"GET","path":"/workspace"},{"method":"POST","path":"/workspace/changes"}],"initialData":"empty source-declared collections, no synthetic observations imported as user records","remoteExposureAuthorized":false});
 if product["incrementalPlan"].is_object(){
  let plan=product["incrementalPlan"]["planDigest"].as_str().ok_or("E_EVIDENCE: incremental product plan digest")?;
  let plan_sha=product["generatedFiles"].as_array().into_iter().flatten().find(|f|f["path"]=="incremental/incremental-plan.json").and_then(|f|f["sha256"].as_str()).ok_or("E_EVIDENCE: exact incremental plan source")?;
  body["incrementalPlanDigest"]=json!(plan);body["incrementalPlanSha256"]=json!(plan_sha);body["incrementalExecution"]=json!("source-bound stage input digest and output hash cache, atomically retained with each workspace revision");
  body["endpoints"].as_array_mut().unwrap().push(json!({"method":"GET","path":"/workspace/verify","purpose":"explicit recomputation of exact fused source for comparison"}));
 }
 body["workspaceSchemaDigest"]=json!(digest("control.native-product-workspace",&body)?);Ok(body)
}
fn add(files:&mut Vec<Value>,path:&str,source:String){files.push(json!({"path":path,"sha256":asterion_store::persistence::hash(source.as_bytes()),"source":source}));}
pub(super) fn augment(product:&Value,app:&mut Value,grant:&Value,cancel:&AtomicBool)->Result<(),String>{
 if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: product workspace".into());}
 let contract=derive(product,app)?;let old_plan=app["interfacePlan"].clone();let mut plan=old_plan.clone();
 plan["workspaceContract"]=contract.clone();plan["execution"]=json!("explicit source-bound durable record revisions with atomic validation and composed output recomputation");plan["localPersistence"]=json!("local editable draft, endpoint, exact pending revision request and latest confirmed workspace baseline");
 let old_literal=serde_json::to_string(&serde_json::to_string(&old_plan).map_err(|e|e.to_string())?).map_err(|e|e.to_string())?;
 let new_literal=serde_json::to_string(&serde_json::to_string(&plan).map_err(|e|e.to_string())?).map_err(|e|e.to_string())?;
 let package=app["applicationId"].as_str().ok_or("E_SOURCE: generated Android package")?.to_owned();
 let files=app["generatedFiles"].as_array_mut().ok_or("E_SOURCE: generated product application files")?;let mut found=BTreeSet::new();let mut added=vec![];
 for file in files.iter_mut(){let path=file["path"].as_str().ok_or("E_SOURCE: generated path")?.to_owned();let original=file["source"].as_str().ok_or("E_SOURCE: generated source")?;let mut source=original.to_owned();
  if path=="server/service.py"{
   found.insert("server");
   source=replace(&source,"from source_program import solve","from source_program import solve\nfrom workspace_runtime import Workspace,serve_changes")?;
   source=replace(&source,"        if path == '/health':","        if path == '/workspace':\n            return self.reply(200,self.server.workspace.state())\n        if path == '/workspace/verify':\n            return self.reply(200,self.server.workspace.verify())\n        if path == '/health':")?;
   source=replace(&source,"        if urlsplit(self.path).path != '/jobs':","        if urlsplit(self.path).path == '/workspace/changes':\n            return serve_changes(self)\n        if urlsplit(self.path).path != '/jobs':")?;
   source=replace(&source,"    jobs=Jobs(args.database)","    jobs=Jobs(args.database)\n    workspace=Workspace(args.database,check,CONTRACT)")?;
   source=replace(&source,"            server.jobs=jobs","            server.jobs=jobs\n            server.workspace=workspace")?;
   add(&mut added,"server/workspace_runtime.py",include_str!("product_workspace_runtime.py").into());
   add(&mut added,"server/workspace-contract.json",serde_json::to_string_pretty(&contract).map_err(|e|e.to_string())?);
  }else if path.ends_with("NativeServiceClient.java"){
   found.insert("client");source=replace(&source,"private JSONObject request(","JSONObject request(")?;
   add(&mut added,&path.replace("NativeServiceClient.java","NativeWorkspaceClient.java"),include_str!("product_workspace_client.java").replace("@PACKAGE@",&package));
  }else if path.ends_with("MainActivity.java"){
   found.insert("activity");source=replace(&source,&old_literal,&new_literal)?;
   source=replace(&source,"run=button(\"Submit job\",true);","run=button(\"Save changes\",true);")?;
   source=replace(&source,"run.setOnClickListener(v->execute());","run.setOnClickListener(v->saveWorkspace());")?;
   source=replace(&source,"root.addView(recovery);","root.addView(recovery);recovery.setVisibility(View.GONE);")?;
   source=replace(&source,"check.setOnClickListener(v->recover(false));resend.setOnClickListener(v->recover(true));",
    "check.setOnClickListener(v->recover(false));resend.setOnClickListener(v->recover(true));\n        LinearLayout workspaceControls=new LinearLayout(this);workspaceLoad=button(\"Load workspace\",false);workspaceRetry=button(\"Retry save\",false);workspaceControls.addView(workspaceLoad,new LinearLayout.LayoutParams(0,-2,1));workspaceControls.addView(workspaceRetry,new LinearLayout.LayoutParams(0,-2,1));root.addView(workspaceControls);workspaceLoad.setOnClickListener(v->loadWorkspace());workspaceRetry.setOnClickListener(v->retryWorkspace());updateWorkspaceButtons();if(getPreferences(MODE_PRIVATE).contains(\"workspaceRevision\"))status.setText(\"Local draft from workspace revision \"+getPreferences(MODE_PRIVATE).getLong(\"workspaceRevision\",0)+\". Connect to save edits.\");")?;
   if source.matches("updateRecovery();").count()!=2{return Err("E_SOURCE: reusable connection and completion boundaries changed".into());}
   source=source.replace("updateRecovery();","updateRecovery();updateWorkspaceButtons();");
   source=replace(&source,"client=null;connectedOrigin=null;run.setEnabled(false);connect.setEnabled(false);check.setEnabled(false);resend.setEnabled(false);","client=null;connectedOrigin=null;run.setEnabled(false);connect.setEnabled(false);check.setEnabled(false);resend.setEnabled(false);updateWorkspaceButtons();")?;
   let end=source.trim_end().strip_suffix('}').ok_or("E_SOURCE: generated activity boundary")?.to_owned();source=end+include_str!("product_workspace_activity.java")+"\n}\n";
  }else if path=="network-application-plan.json"{found.insert("plan");source=serde_json::to_string_pretty(&plan).map_err(|e|e.to_string())?;}
  if source!=original{file["sha256"]=json!(asterion_store::persistence::hash(source.as_bytes()));file["source"]=json!(source);}
 }
 if found.len()!=4{return Err("E_SOURCE: incomplete generated workspace integration surfaces".into());}
 add(&mut added,"WORKSPACE.md","# Generated persistent product workspace\n\nConnect explicitly to the local generated service. Load the latest durable workspace and edit source-defined records. Save changes commits typed record puts/removes/order changes atomically at the loaded revision and recomputes the original integrated product. An unconfirmed save retains its exact request identity for retry; revision conflicts preserve your local draft. Opening the Android app never submits changes or connects automatically. No remote deployment, account provisioning or external effects are authorized.\n".into());
 files.extend(added);app["interfacePlan"]=plan;app["workspaceContract"]=contract;app["durableTypedWorkspaceGenerated"]=json!(true);
 let memory=grant["memoryBytes"].as_u64().unwrap_or(128<<20);if resident_bytes(app)?.saturating_mul(2)>memory{return Err("E_RESOURCE: persistent product source retention".into());}Ok(())
}
