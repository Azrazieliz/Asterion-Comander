//! Compose a typed original computation graph with a locally authorized
//! application boundary. Source-derived input/output and named dependencies
//! drive the interface and exact durable run lifecycle. Explicit unknown
//! platform or remote-service obligations are never substituted silently.
use super::*;
pub(super) struct HostPlan{pub(super) core:String,web:bool,api:bool,durable:bool,background:bool,spans:Vec<Value>,mapping:Vec<(usize,usize,usize)>}
impl HostPlan{pub(super) fn span(&self,range:(usize,usize))->(usize,usize){if self.mapping.is_empty(){return range;}let rows=self.mapping.iter().filter(|(a,z,_)|*a<range.1&&range.0<*z).collect::<Vec<_>>();if let (Some((a,_,base)),Some((last,z,last_base)))=(rows.first().copied(),rows.last().copied()){(*base+range.0.max(*a)-*a,*last_base+range.1.min(*z)-*last)}else{range}}}
fn boundary(text:&str)->Option<(bool,bool,bool,bool)>{
 let lower=text.to_ascii_lowercase();let w=words(text);let start=lower.split_whitespace().next()?;
 if !matches!(start,"provide"|"persist"|"save"|"retain"|"run"|"execute"|"expose"|"add"|"store"|"create"){return None;}
 if w.iter().any(|x|matches!(x.as_str(),"not"|"never"|"without"|"android"|"ios"|"desktop"|"remote"|"external"|"postgresql"|"mysql"|"mongodb")){return None;}
 // Only complete host-specific clauses are separable. Unknown domain
 // actions remain in the original computation text rather than disappear.
 let admitted=["provide","persist","save","retain","run","execute","expose","add","store","create","a","an","the","and","or","with","in","on","for","across","between","after","using","local","browser","web","interface","ui","application","app","workspace","dashboard","api","persistent","sqlite","restart","restarts","history","durable","input","inputs","result","results","runs","computations","background","asynchronous","async","queue","worker","workers","execution","jobs","compute","named","typed","exact","dependency","graph","read","write","recover","recovery","status","cancel","cancellation","editing","edit","view","views","original","all","each","user","access","to","from","of","through","concurrent","parallel"];
 if w.iter().any(|v|!admitted.contains(&v.as_str())){return None;}

 let web=w.iter().any(|x|matches!(x.as_str(),"web"|"browser"))&&w.iter().any(|x|matches!(x.as_str(),"interface"|"ui"|"application"|"app"|"workspace"|"dashboard"));
 let api=w.contains("api")&&w.contains("local");
 let durable=w.iter().any(|x|matches!(x.as_str(),"persistent"|"persist"|"save"|"retain"|"store"|"sqlite"|"restart"|"restarts"|"history"|"durable"))&&w.iter().any(|x|matches!(x.as_str(),"input"|"inputs"|"result"|"results"|"run"|"runs"|"history"|"computations"));
 let background=w.iter().any(|x|matches!(x.as_str(),"background"|"asynchronous"|"async"|"queue"|"worker"|"workers"))&&w.iter().any(|x|matches!(x.as_str(),"run"|"runs"|"computations"|"execution"|"jobs"|"compute"));
 (web||api||durable||background).then_some((web,api,durable,background))
}
pub(super) fn split(objective:&str)->HostPlan{
 let mut core=vec![];let mut mapping=vec![];let mut core_len=0usize;let mut spans=vec![];let mut flags=(false,false,false,false);let mut start=0;let mut quoted=false;let mut escaped=false;let mut depth=0i32;
 for(i,ch)in objective.char_indices().chain(std::iter::once((objective.len(),';'))){
  if quoted{if escaped{escaped=false}else if ch=='\\'{escaped=true}else if ch=='"'{quoted=false}continue;}
  match ch{'"'=>quoted=true,'('| '['=>depth+=1,')'|']'=>depth-=1,';' if depth==0=>{let chunk=&objective[start..i];if let Some(role)=boundary(chunk.trim()){flags=(flags.0||role.0,flags.1||role.1,flags.2||role.2,flags.3||role.3);spans.push(json!({"exactOriginalSpan":[start,i],"exactOriginalBoundaryClause":chunk,"web":role.0,"localApi":role.1,"durableRunState":role.2,"backgroundRunLifecycle":role.3}));}else if !chunk.trim().is_empty(){let trimmed=chunk.trim();if !core.is_empty(){core_len+=2;}let a=core_len;let z=a+trimmed.len();let source=start+(chunk.len()-chunk.trim_start().len());mapping.push((a,z,source));core_len=z;core.push(trimmed);}start=i.saturating_add(1);},_=>{}}
 }
 HostPlan{core:if spans.is_empty(){objective.into()}else{core.join("; ")},web:flags.0,api:flags.1,durable:flags.2,background:flags.3,mapping:if spans.is_empty(){vec![]}else{mapping},spans}
}
fn file(path:&str,source:String)->Value{json!({"path":path,"source":source,"sha256":hash(&source)})}
pub(super) fn integrate(plan:&HostPlan,objective:&str,files:&mut Vec<Value>,language:&Value,input:&Value,output:&Value,program:&Value,graph:&Value)->Result<Value,String>{
 if plan.spans.is_empty(){return Ok(Value::Null);}
 // A local runtime is generated only for explicit persistence/background
 // or web/local API requests, never as an implicit external service.
 if !files.iter().any(|r|r["path"]=="source_program.py")&&files.iter().any(|r|r["path"]=="engine.py")&&files.iter().any(|r|r["path"]=="component_graph.json"){
  files.push(file("source_program.py","from engine import solve\n".into()));
 }
 let mut backend=BTreeMap::new();for name in ["source_program.py","interfaces.py"]{let Some(row)=files.iter().find(|r|r["path"]==name)else{return Ok(json!({"state":"native-original-computation-host-platform-unresolved","actualOriginalHostBoundarySpans":plan.spans,"actualUnsubstitutedTargetLanguage":language["selectedLanguage"]}));};backend.insert(name.to_owned(),row["sha256"].clone());}
 // The local host binds all actually generated component source bytes;
 // no worker is an unpinned auxiliary or silently replaced runtime.
 if files.iter().any(|r|r["path"]=="component_graph.json"){for row in files.iter(){if let Some(path)=row["path"].as_str(){if path.starts_with("components/")||matches!(path,"component_graph.json"|"engine.py"|"component_wire.py"|"component_callback.py"){backend.insert(path.to_owned(),row["sha256"].clone());}}}}
 // Native contract project partitions have actual module files outside the
 // ordinary components/ package. Their complete frozen emitted source
 // inventory and module graph participate in the existing host pin.
 if files.iter().any(|r|r["path"]=="checked_contract_source_graph.json"){for row in files.iter(){if let Some(path)=row["path"].as_str(){if path.ends_with(".py")||matches!(path,"checked_contract_source_graph.json"|"source_module_graph.json"){let source=row["source"].as_str().ok_or("E_INTEGRITY: generated source module bytes absent")?;if row["sha256"]!=hash(source){return Err("E_INTEGRITY: generated source module hash changed before host binding".into());}backend.insert(path.to_owned(),row["sha256"].clone());}}}}

 if !(plan.web||plan.api||plan.durable||plan.background){return Ok(Value::Null);}
 let title=graph.as_array().and_then(|a|a.last()).and_then(|r|r["name"].as_str().or_else(||r["actualOriginalProcedureName"].as_str())).map(|t|t.replace('_'," ")).unwrap_or_else(||"Original computation project".into());
 let program_pin=digest("control.target-source-program",program)?;
 let resume=input["fields"].get("checkpoint").is_some_and(|t|output["fields"].get("checkpoint")==Some(t))&&input["fields"]["workLimit"]["kind"]=="integer"&&output["fields"]["complete"]["kind"]=="boolean";
 let contract=json!({"schema":"asterion.control.source-computation-application/1","originalObjectiveSha256":hash(objective),"sourceProgramDigest":program_pin,"actualBackendSourceFiles":backend,"title":title,"summary":"Derived input and output roles, retained exact computations and original dependency graph.","input":input,"output":output,"computations":graph,"web":plan.web,"localApi":plan.api,"durableRunHistoryRequested":plan.durable,"backgroundLifecycleRequested":plan.background,"actualOriginalBoundarySpans":plan.spans,"trustedPriorRunResume":resume,"actualCheckpointInputCannotBeSuppliedByLocalUser":resume,"actualSourceExecutionEntry":"source_program.solve","actualHostBehaviorQualified":false,"externalEffectsAuthorized":false});
 let mut added=vec![file("computation_project_contract.json",contract.to_string()),file("computation_project_runtime.py",include_str!("computation_project_runtime.py").into())];
 if plan.web{added.extend([file("computation_project.html",include_str!("computation_project.html").into()),file("computation_project.css",include_str!("computation_project.css").into()),file("computation_project.js",include_str!("computation_project.js").into())]);}
 if added.iter().any(|n|files.iter().any(|r|r["path"]==n["path"])){return Err("E_INTEGRITY: original computation application source path collision".into());}
 let generated=added.iter().map(|r|json!({"path":r["path"],"sha256":r["sha256"]})).collect::<Vec<_>>();files.extend(added);
 Ok(json!({"state":"native-source-computation-project-host-candidate","contract":contract,"generatedSourceManifest":generated,"actualTypedSourceRunLifecycleIntegrated":true,"actualOriginalDependencyGraphPresented":plan.web,"actualLocalApiSourceProposed":true,"actualSqliteRunIdentityAndRestartRecoverySourceProposed":true,"actualBackgroundWorkerLifecycleSourceProposed":true,"actualTrustedStoredSourceCheckpointResumptionProposed":resume,"actualCancellationDiscardsUnfinishedPureResult":true,"actualRemoteExternalServiceNotSubstituted":true,"actualHostExecutionEstablished":false,"externalEffectsAuthorized":false}))
}
