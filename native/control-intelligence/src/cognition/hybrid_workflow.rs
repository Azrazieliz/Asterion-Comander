//! Closed, recoverable hybrid executor: pure native skills and existing
//! source-pinned read-only connector contracts. The native planner requests
//! observations, never opens a connector, authorizes a mutation or invents
//! endpoint/credentials. All intermediate values flow from actual receipts.
use serde_json::{json,Value};
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool,Ordering};
use super::{engineering,integration,native_skill,integration_report};
#[path="hybrid_workflow_scheduling.rs"]
mod hybrid_workflow_scheduling;
#[path="hybrid_workflow_adaptation.rs"]
mod hybrid_workflow_adaptation;
#[path="hybrid_objective.rs"]
mod hybrid_objective;
#[path="hybrid_report.rs"]
mod hybrid_report;
#[path="hybrid_research.rs"]
pub(crate) mod hybrid_research;
#[path="hybrid_foreach.rs"]
mod hybrid_foreach;
#[path="hybrid_collection_inference.rs"]
mod hybrid_collection_inference;
#[path="hybrid_semantic_fields.rs"]
mod hybrid_semantic_fields;
#[path="hybrid_collection_clarification.rs"]
mod hybrid_collection_clarification;
#[path="hybrid_reviewed_proposal.rs"]
mod hybrid_reviewed_proposal;
#[path="hybrid_conditional.rs"]
mod hybrid_conditional;
#[path="hybrid_workflow_native_frontier.rs"]mod native_frontier;
const SCHEMA:&str="asterion.control.hybrid-native-workflow/1";
fn pin(domain:&str,v:&Value)->Result<String,String>{asterion_store::operative::digest(domain,v).map_err(|e|e.to_string())}
fn field<'a>(v:&'a Value,k:&str)->Result<&'a str,String>{v[k].as_str().filter(|s|!s.is_empty()).ok_or_else(||format!("E_TYPE: hybrid workflow {k}"))}
fn id(s:&str)->bool{!s.is_empty()&&s.len()<=72&&s.chars().all(|c|c.is_ascii_alphanumeric()||matches!(c,'-'|'_'|':'))}
fn parts(s:&str)->Result<Vec<String>,String>{if s.is_empty(){return Ok(vec![]);}if !s.starts_with('/'){return Err("E_TYPE: workflow JSON pointer".into());}s[1..].split('/').map(|x|{let mut p=String::new();let mut c=x.chars();while let Some(v)=c.next(){if v=='~'{match c.next(){Some('0')=>p.push('~'),Some('1')=>p.push('/'),_=>return Err("E_TYPE: unescaped workflow pointer".into())}}else{p.push(v)}}Ok(p)}).collect()}
fn overlap(a:&str,b:&str)->bool{a.is_empty()||b.is_empty()||a==b||a.starts_with(&(b.to_owned()+"/"))||b.starts_with(&(a.to_owned()+"/"))}
fn insert(dst:&mut Value,path:&[String],value:&Value)->Result<(),String>{if path.is_empty(){if dst.is_null()||dst==value{*dst=value.clone();return Ok(());}return Err("E_SCOPE: result binding would replace an explicit input".into());}if dst.is_null(){*dst=json!({});}let map=dst.as_object_mut().ok_or("E_TYPE: binding parent is not a record")?;let child=map.entry(path[0].clone()).or_insert(Value::Null);insert(child,&path[1..],value)}
fn memory(q:&Value)->u64{q["grant"]["memoryBytes"].as_u64().unwrap_or(64<<20)}
fn bound(v:&Value,m:u64)->Result<(),String>{if engineering::resident_bytes(v)?.saturating_mul(2)>m{Err("E_RESOURCE: hybrid workflow state exceeds current memory grant".into())}else{Ok(())}}
fn stop(cancel:&AtomicBool)->Result<(),String>{if cancel.load(Ordering::Acquire){Err("E_CANCELLED: hybrid workflow".into())}else{Ok(())}}
fn source_schemas<'a>(n:&'a Value,path:&str)->Result<Option<&'a Value>,String>{
 if n["kind"]=="native"{let mut shape=&n["capsule"]["body"]["outputShape"];for p in parts(path)?{if shape["kind"]!="record"{return Ok(None);}let Some(v)=shape["fields"].get(p)else{return Ok(None);};shape=v;}return Ok(Some(shape));}
 Ok(None)
}
fn target_shape<'a>(n:&'a Value,path:&str)->Result<Option<&'a Value>,String>{
 let mut shape=if n["kind"]=="native"{&n["capsule"]["body"]["externalInputShape"]}else{&n["descriptor"]["inputSchema"]};
 for p in parts(path)?{let key=if n["kind"]=="native"{"fields"}else{"properties"};let Some(v)=shape[key].get(p)else{return Ok(None);};shape=v;}
 if shape["kind"]=="supplied-by-upstream"{return Ok(None);}Ok(Some(shape))
}
fn kind(s:&Value)->Option<&str>{s["kind"].as_str().or_else(||s["type"].as_str()).map(|v|match v{"record"=>"object",other=>other})}
fn accepts(v:&Value,s:&Value)->bool{
 if s.get("kind").is_none(){
  let extent=engineering::resident_bytes(v).ok().zip(engineering::resident_bytes(s).ok()).map(|(a,b)|a.saturating_add(b)).unwrap_or(0);
  let mut work=extent.saturating_mul(64).max(2048);
  return super::contract_schema::matches_declared_value(s,s,v,&mut work,&AtomicBool::new(false)).ok().flatten()==Some(true);
 }
 if v.is_null(){return s["nullable"]==true||kind(s)==Some("null");}
 (match kind(s){
 Some("object")=>v.as_object().is_some_and(|m|{let properties=s.get("properties").or_else(||s.get("fields")).and_then(Value::as_object);if let Some(p)=properties{
  if s["additionalProperties"]==false&&m.keys().any(|k|!p.contains_key(k)){return false;}
  if s["required"].as_array().into_iter().flatten().filter_map(Value::as_str).any(|k|!m.contains_key(k)){return false;}
  m.iter().all(|(k,x)|p.get(k).is_none_or(|t|accepts(x,t)))
 }else{true}}),
 Some("integer")=>v.as_i64().is_some()||v.as_u64().is_some(),
 Some("number")=>v.is_number(),Some("string")=>v.is_string(),Some("boolean")=>v.is_boolean(),
 Some("array")=>v.as_array().is_some_and(|a|s.get("items").or_else(||s.get("item")).or_else(||s.get("element")).is_none_or(|t|a.iter().all(|x|accepts(x,t)))),Some("null")=>false,_=>false
 })&&bounds(v,s)
}
fn bounds(v:&Value,s:&Value)->bool{
 let n=v.as_f64();if let Some(n)=n{if s["minimum"].as_f64().is_some_and(|x|n<x)||s["maximum"].as_f64().is_some_and(|x|n>x){return false;}}
 let len=v.as_str().map(|x|x.chars().count()).or_else(||v.as_array().map(Vec::len));if let Some(len)=len{for (k,lower) in [("minLength",true),("minItems",true),("maxLength",false),("maxItems",false)]{if let Some(n)=s[k].as_u64(){if lower&&(len as u64)<n||!lower&&(len as u64)>n{return false;}}}}
 true
}
fn validate_descriptor(n:&Value)->Result<(),String>{
 let d=&n["descriptor"]; if d["provider"]!="paired-windows-worker"||!matches!(d["access"].as_str(),Some("local-read"|"public-source-read"))||d["externalEffectsAuthorized"]!=false||d["availableMechanism"]!=true||d["ownerScopeReviewRequired"]==true{return Err("E_SCOPE: hybrid workflow accepts only existing paired read capabilities".into());}
 let mut c=d.clone();let rev=c.as_object_mut().and_then(|v|v.remove("revision")).ok_or("E_EVIDENCE: exact service descriptor revision")?;
 let raw=serde_json::to_vec(&c).map_err(|e|e.to_string())?;if rev!=asterion_store::persistence::hash(&raw){return Err("E_INTEGRITY: hybrid service revision changed".into());}Ok(())
}
fn nodes(body:&Value)->Result<&Vec<Value>,String>{body["nodes"].as_array().filter(|v|!v.is_empty()).ok_or("E_SCOPE: original hybrid graph nodes".into())}
fn find<'a>(body:&'a Value,name:&str)->Result<&'a Value,String>{nodes(body)?.iter().find(|x|x["id"]==name).ok_or("E_SCOPE: workflow node not present".into())}
fn checked_graph(body:&Value)->Result<(),String>{
 if body["schema"]!=SCHEMA||body["externalEffectsAuthorized"]!=false||body["hostAuthorityGranted"]!=false{return Err("E_SCOPE: hybrid workflow authority boundary".into());}
 let ns=nodes(body)?;let mut pos=BTreeMap::new();
 for(i,n)in ns.iter().enumerate(){let name=field(n,"id")?;if !id(name)||pos.insert(name,i).is_some()||!n["inputs"].is_object(){return Err("E_TYPE: node identity or input contract".into());}match n["kind"].as_str(){Some("read")=>validate_descriptor(n)?,Some("native")=>native_skill::validate_capsule(&n["capsule"])?,Some("conditional-read")=>hybrid_conditional::validate(body,n)?,Some("reviewed-proposal")=>{if i+1!=ns.len(){return Err("E_SCOPE: review-only action draft is a terminal artifact".into());}hybrid_reviewed_proposal::validate(n)?;for source in n["after"].as_array().into_iter().flatten(){let source=source.as_str().ok_or("E_TYPE: draft original evidence dependency")?;if find(body,source)?["kind"]=="reviewed-proposal"{return Err("E_SCOPE: draft cannot derive authority from another draft".into());}}},Some("foreach")=>{hybrid_foreach::validate(n)?;let source=field(n,"sourceNode")?;if !n["after"].as_array().into_iter().flatten().any(|v|v==source)||!matches!(find(body,source)?["kind"].as_str(),Some("read"|"native"|"conditional-read"|"foreach")){return Err("E_SCOPE: foreach requires exact preceding collection producer".into());}},Some("research-analysis")=>{field(n,"objective")?;let names=n["sourceNodes"].as_array().filter(|v|!v.is_empty()).ok_or("E_SCOPE: original research sources")?;for name in names{let source=name.as_str().ok_or("E_TYPE: research source node")?;if !n["after"].as_array().into_iter().flatten().any(|v|v==source)||!matches!(find(body,source)?["descriptor"]["id"].as_str(),Some("crawler.capture"|"crawler.research")){return Err("E_SCOPE: original research dependencies must be exact crawler reads".into());}}},Some("report")=>{if i+1!=ns.len(){return Err("E_SCOPE: native document artifact must be the terminal workflow node".into());}field(n,"objective")?;let names=n["sourceNodes"].as_array().filter(|v|!v.is_empty()).ok_or("E_EVIDENCE: report source dependencies")?;for name in names{let source=name.as_str().ok_or("E_TYPE: report source identity")?;if !n["after"].as_array().into_iter().flatten().any(|v|v==source)||!matches!(find(body,source)?["kind"].as_str(),Some("read"|"conditional-read")){return Err("E_SCOPE: report dependencies must be explicit preceding read nodes".into());}}for name in n["analysisNodes"].as_array().into_iter().flatten(){let source=name.as_str().ok_or("E_TYPE: report analysis node")?;if !n["after"].as_array().into_iter().flatten().any(|v|v==source)||find(body,source)?["kind"]!="research-analysis"{return Err("E_SCOPE: report research analysis dependencies must be explicit preceding stages".into());}}},_=>return Err("E_SCOPE: hybrid node is not pure or read-only".into())}}
 let edges=body["links"].as_array().ok_or("E_TYPE: original hybrid links")?;
 let dependencies=hybrid_workflow_scheduling::dependencies(ns,edges)?;
 for (node,parents) in dependencies{for parent in parents{if pos[parent.as_str()]>=pos[node.as_str()]{return Err("E_SCOPE: graph execution order contradicts dependency".into());}}}
 if body.get("executionFrontiers").is_some(){let (ordered,frontiers)=hybrid_workflow_scheduling::schedule(ns.clone(),edges)?;if ordered!=*ns||frontiers!=body["executionFrontiers"]{return Err("E_INTEGRITY: graph execution frontiers changed".into());}}
 let mut consumed=Vec::new();
 for e in edges{let a=field(e,"fromNode")?;let b=field(e,"toNode")?;let from=e["fromPath"].as_str().ok_or("E_TYPE: output path")?;let to=e["toPath"].as_str().ok_or("E_TYPE: input path")?;parts(from)?;parts(to)?;if to.is_empty(){return Err("E_TYPE: hybrid consumer must be a named input port".into());}
 if pos.get(a).zip(pos.get(b)).is_none_or(|(a,b)|a>=b){return Err("E_SCOPE: workflow dependencies must be acyclic and ordered".into());}
 if consumed.iter().any(|(node,p):&(&str,&str)|*node==b&&overlap(p,to)){return Err("E_SCOPE: overlapping workflow input producers".into());}consumed.push((b,to));
 let sn=find(body,a)?;let tn=find(body,b)?;if matches!(sn["kind"].as_str(),Some("report"|"research-analysis"|"reviewed-proposal"))||matches!(tn["kind"].as_str(),Some("report"|"research-analysis"|"foreach"|"reviewed-proposal"))||tn["kind"]=="conditional-read"{return Err("E_SCOPE: terminal document artifact consumes exact receipts, not an arbitrary result binding".into());}if tn["kind"]=="read"&&tn["descriptor"]["access"]=="public-source-read"{return Err("E_SCOPE: public network inputs remain explicit owner supplied; no result-derived public request".into());}
 if let Some(policy)=e.get("bindingPolicy"){if !matches!(policy.as_str(),Some("exact-path"|"unique-same-field-type"))||policy=="unique-same-field-type"&&!matches!(sn["kind"].as_str(),Some("read"|"conditional-read")){return Err("E_SCOPE: adaptive field repair must be explicitly opted in for a read observation".into());}}
 let t=target_shape(tn,to)?.ok_or("E_TYPE: unknown or internally produced workflow input port")?;
 if sn["kind"]=="native"{let s=source_schemas(sn,from)?.ok_or("E_TYPE: unknown native output port")?;if kind(s)!=kind(t)&&!(kind(s)==Some("integer")&&kind(t)==Some("number")){return Err("E_TYPE: incompatible typed workflow edge".into());}}
 if sn["kind"]=="foreach"{let prefix="/projections/";let projection=from.strip_prefix(prefix).ok_or("E_SCOPE: native collection bindings require declared result projection")?;let p=sn["resultProjections"].as_array().into_iter().flatten().find(|r|r["name"]==projection).ok_or("E_TYPE: declared collection result projection")?;let source_native=json!({"kind":"native","capsule":sn["capsule"]});let shape=source_schemas(&source_native,field(p,"path")?)?.ok_or("E_TYPE: native mapped result shape")?;if kind(t)!=Some("array")||kind(&t["item"])!=kind(shape){return Err("E_TYPE: typed collection projection and reducer input differ".into());}}
 if tn["inputs"].pointer(to).is_some(){return Err("E_SCOPE: workflow edge collides with explicit input".into());}
 }Ok(())
}
fn seal(domain:&str,body:Value)->Result<Value,String>{Ok(json!({"body":body,"digest":pin(domain,&body)?}))}
fn verify<'a>(domain:&str,v:&'a Value)->Result<&'a Value,String>{if v["digest"]!=pin(domain,&v["body"])?{return Err("E_INTEGRITY: hybrid workflow identity changed".into());}Ok(&v["body"])}
pub(crate) fn compile(q:&Value,cancel:&AtomicBool)->Result<Value,String>{
 stop(cancel)?;bound(q,memory(q))?;let objective=field(q,"objective")?;let cat=&q["catalog"];
 // Reuse the native catalog verifier; metadata alone never grants invocation.
 integration::compose_catalog(&json!({"worker":cat,"partners":[]}))?;
 let rows=cat["descriptors"].as_array().ok_or("E_TYPE: live catalog")?;
 let mut nodes=Vec::new();for n in q["nodes"].as_array().ok_or("E_TYPE: requested hybrid workflow nodes")?{stop(cancel)?;let name=field(n,"id")?;let inputs=n.get("inputs").cloned().unwrap_or(json!({}));let after=n.get("after").cloned().unwrap_or(json!([]));if !after.is_array(){return Err("E_TYPE: hybrid explicit ordering dependency list".into());}match n["kind"].as_str(){
 Some("native")=>{native_skill::validate_capsule(&n["capsule"])?;nodes.push(json!({"id":name,"kind":"native","capsule":n["capsule"],"inputs":inputs,"after":after}));},
 Some("read")=>{let selected=if let Some(cap)=n["capability"].as_str(){cap.to_owned()}else{
 let original=field(n,"objective")?;let e=integration::execute(&json!({"catalog":cat,"objective":original,"grant":q["grant"]}),cancel)?;let mut opts=e["options"].as_array().cloned().unwrap_or_default();opts.retain(|v|matches!(v["access"].as_str(),Some("local-read"|"public-source-read")));opts.sort_by(|a,b|b["score"].as_f64().unwrap_or(0.).total_cmp(&a["score"].as_f64().unwrap_or(0.)));
 let Some(best)=opts.first()else{return Ok(json!({"state":"workflow-capability-unresolved","clause":original,"alternatives":e,"externalEffectsAuthorized":false}));};if opts.get(1).is_some_and(|v|(best["score"].as_f64().unwrap_or(0.)-v["score"].as_f64().unwrap_or(0.)).abs()<0.1){return Ok(json!({"state":"workflow-capability-ambiguous","clause":original,"alternatives":e,"externalEffectsAuthorized":false}));}field(best,"capability")?.to_owned()
 };let d=rows.iter().find(|v|v["id"]==selected).ok_or("E_SCOPE: read capability absent from exact catalog")?;
 nodes.push(json!({"id":name,"kind":"read","descriptor":d,"inputs":inputs,"after":after,"selectionEvidence":n.get("objective").unwrap_or(&Value::Null)}));},
 Some("conditional-read")=>{
  let mut branches=json!({});for label in ["then","otherwise"]{let requested=&n["branches"][label];let cap=field(requested,"capability")?;let d=rows.iter().find(|r|r["id"]==cap).ok_or("E_SCOPE: conditional branch capability absent from current exact catalog")?;
   branches[label]=json!({"descriptor":d,"inputs":requested.get("inputs").cloned().unwrap_or(json!({}))});
  }
  nodes.push(json!({"id":name,"kind":"conditional-read","condition":n["condition"],"branches":branches,"inputs":{},"after":after}));
 },
 Some("reviewed-proposal")=>{let cap=field(n,"capability")?;let d=rows.iter().find(|r|r["id"]==cap&&r["access"]=="reviewed-action").ok_or("E_SCOPE: exact currently advertised reviewed action absent")?;nodes.push(json!({"id":name,"kind":"reviewed-proposal","descriptor":d,"objective":field(n,"objective")?,"payloadTemplate":n["payloadTemplate"],"inputs":{},"after":after}));},
 Some("foreach")=>{native_skill::validate_capsule(&n["capsule"])?;nodes.push(json!({"id":name,"kind":"foreach","capsule":n["capsule"],"sourceNode":n["sourceNode"],"collectionPath":n["collectionPath"],"maximumItems":n["maximumItems"],"itemBindings":n["itemBindings"],"resultProjections":n.get("resultProjections").cloned().unwrap_or(json!([])),"inputs":inputs,"after":after}));},
 Some("research-analysis")=>nodes.push(json!({"id":name,"kind":"research-analysis","objective":field(n,"objective")?,"sourceNodes":n["sourceNodes"],"inputs":{},"after":after})),
 Some("report")=>nodes.push(json!({"id":name,"kind":"report","objective":field(n,"objective")?,"sourceNodes":n["sourceNodes"],"analysisNodes":n.get("analysisNodes").cloned().unwrap_or(json!([])),"inputs":{},"after":after})),
 _=>return Err("E_SCOPE: unsupported workflow node".into())}}
 let links=q.get("links").cloned().unwrap_or(json!([]));let edge_rows=links.as_array().ok_or("E_TYPE: hybrid links")?;
 let (nodes,frontiers)=hybrid_workflow_scheduling::schedule(nodes,edge_rows)?;
 let body=json!({"schema":SCHEMA,"objective":objective,"catalogRevision":cat["catalogRevision"],"nodes":nodes,"links":links,"executionFrontiers":frontiers,"bindingEvidenceVersion":1,"hostAuthorityGranted":false,"externalEffectsAuthorized":false});checked_graph(&body)?;
 let definition=seal("control.hybrid-workflow.definition",body)?;Ok(json!({"state":"hybrid-workflow-constructed","definition":definition,"noConnectorExecuted":true,"externalEffectsAuthorized":false}))
}
fn input_with_bindings(body:&Value,outputs:&Value,node:&Value)->Result<(Value,Value),String>{
 let mut inputs=node["inputs"].clone();let mut witnesses=Vec::new();
 for e in body["links"].as_array().unwrap().iter().filter(|e|e["toNode"]==node["id"]){
  let source=field(e,"fromNode")?;let to=e["toPath"].as_str().unwrap();let output=outputs.get(source).ok_or("E_EVIDENCE: producer output unavailable")?;
  let target=target_shape(node,to)?.ok_or("E_TYPE: target shape unavailable")?;let source_node=find(body,source)?;
  let (value,witness)=hybrid_workflow_adaptation::resolve(e,source_node,output,target)?;insert(&mut inputs,&parts(to)?,&value)?;witnesses.push(witness);
 }Ok((inputs,json!(witnesses)))
}
fn input(body:&Value,outputs:&Value,node:&Value)->Result<Value,String>{Ok(input_with_bindings(body,outputs,node)?.0)}
fn request_id(run:&str,node:&str,inputs:&Value)->Result<String,String>{Ok(format!("hybrid-{}",&pin("control.hybrid-workflow.request",&json!({"run":run,"node":node,"inputs":inputs}))?[..40]))}
fn planned_read(run:&str,node:&Value,inputs:Value)->Result<Value,String>{if !accepts(&inputs,&node["descriptor"]["inputSchema"]){return Err("E_TYPE: complete read inputs violate live descriptor".into());}Ok(json!({"request_id":request_id(run,field(node,"id")?,&inputs)?,"capability":node["descriptor"]["id"],"access":node["descriptor"]["access"],"revision":node["descriptor"]["revision"],"inputs":inputs,"externalEffectsAuthorized":false,"hostAuthorityRequired":true}))}
fn valid_read(plan:&Value,r:&Value)->Result<Value,String>{let raw=field(r,"payloadJson")?;if r["schema"]!="asterion.control.integration-observation/1"||r["requestId"]!=plan["request_id"]||r["capability"]!=plan["capability"]||r["revision"]!=plan["revision"]||r["access"]!=plan["access"]||r["observedOnly"]!=true||r["externalEffectsAuthorized"]!=false||r["generalTruthEstablished"]!=false||r["payloadSha256"]!=asterion_store::persistence::hash(raw.as_bytes()){return Err("E_EVIDENCE: actual connector receipt does not match precise pending read".into());}let payload:Value=serde_json::from_str(raw).map_err(|_|"E_TYPE: actual tool payload")?;if r["payload"]!=payload{return Err("E_INTEGRITY: tool payload changed".into());}Ok(payload)}
fn checkpoint(v:Value)->Result<Value,String>{seal("control.hybrid-workflow.cursor",v)}
fn completed(v:&mut Value,node:&Value,inputs:&Value,output:Value,receipt:Value)->Result<(),String>{
 let key=field(node,"id")?;let mut evidence=json!({"node":key,"kind":node["kind"],"inputDigest":pin("control.hybrid-workflow.node-input",inputs)?,"outputDigest":pin("control.hybrid-workflow.node-output",&output)?,"receipt":receipt});
 if v["definition"]["body"]["bindingEvidenceVersion"]==1{let (actual,bindings)=input_with_bindings(&v["definition"]["body"],&v["outputs"],node)?;if actual!=*inputs{return Err("E_INTEGRITY: workflow binding inputs changed".into());}evidence["resultBindings"]=bindings;}
 v["outputs"][key]=output;v["receipts"].as_array_mut().ok_or("E_INVARIANT: execution receipts")?.push(evidence);v["next"]=json!(v["next"].as_u64().unwrap()+1);v["pending"]=Value::Null;v["nativeCursor"]=Value::Null;v["researchCursor"]=Value::Null;v["reportCursor"]=Value::Null;v["foreachCursor"]=Value::Null;v["awaitingCollectionChoice"]=Value::Null;v["foreachClarification"]=Value::Null;Ok(())
}
pub(crate) fn start(q:&Value,cancel:&AtomicBool)->Result<Value,String>{
 stop(cancel)?;bound(q,memory(q))?;let body=verify("control.hybrid-workflow.definition",&q["definition"])?;checked_graph(body)?;let run=field(q,"requestId")?;if !id(run){return Err("E_TYPE: hybrid request identity".into());}
 let v=json!({"definition":q["definition"],"run":run,"next":0,"outputs":{},"receipts":[],"pending":null,"nativeCursor":null,"researchCursor":null,"reportCursor":null,"foreachCursor":null,"awaitingCollectionChoice":null,"foreachClarification":null,"totalNativeWork":0});
 Ok(json!({"state":"suspended","checkpoint":checkpoint(v)?,"externalEffectsAuthorized":false}))
}
fn validate_cursor(v:&Value)->Result<(),String>{
 let b=verify("control.hybrid-workflow.definition",&v["definition"])?;checked_graph(b)?;let ns=nodes(b)?;let at=v["next"].as_u64().ok_or("E_TYPE: workflow execution position")? as usize;let receipts=v["receipts"].as_array().ok_or("E_TYPE: workflow receipts")?;let outs=v["outputs"].as_object().ok_or("E_TYPE: workflow outputs")?;
 if !v["nativeBatch"].is_null()&&(!v["nativeCursor"].is_null()||!v["pending"].is_null()||ns.get(at).is_none_or(|n|n["kind"]!="native")){return Err("E_INTEGRITY: independent native work cannot overlap another source stage".into());}
 if at>ns.len()||receipts.len()!=at||outs.len()!=at{return Err("E_INTEGRITY: hybrid workflow execution position changed".into());}
 if !v["reportCursor"].is_null(){
    let Some(node)=ns.get(at).filter(|n|n["kind"]=="report")else{return Err("E_INTEGRITY: retained document plan outside original report stage".into());};
    let row=&v["reportCursor"];
    if row["node"]!=node["id"]||row["nodeDigest"]!=pin("control.hybrid-workflow.report-node",node)?||row["run"]!=v["run"]||
       !v["nativeCursor"].is_null()||!v["pending"].is_null()||!v["researchCursor"].is_null()||!v["foreachCursor"].is_null()||
       verify("control.source-evidence-document-plan",&row["plan"])?["schema"]!="asterion.control.source-evidence-document-plan/1"{return Err("E_INTEGRITY: retained original report plan lineage changed".into());}
 }
 for (i,n) in ns.iter().take(at).enumerate(){let key=field(n,"id")?;let out=outs.get(key).ok_or("E_EVIDENCE: prior workflow output unavailable")?;let (inputs,bindings)=input_with_bindings(b,&v["outputs"],n)?;let r=&receipts[i];if r["node"]!=key||r["kind"]!=n["kind"]||r["inputDigest"]!=pin("control.hybrid-workflow.node-input",&inputs)?||r["outputDigest"]!=pin("control.hybrid-workflow.node-output",out)?||b["bindingEvidenceVersion"]==1&&r["resultBindings"]!=bindings{return Err("E_INTEGRITY: workflow result lineage changed".into());}
 if n["kind"]=="read"{field(&r["receipt"],"sourceRoot")?;let plan=planned_read(field(v,"run")?,n,inputs)?;if valid_read(&plan,&r["receipt"]["observation"])?!=*out{return Err("E_INTEGRITY: retained workflow tool result changed".into());}}
 else if n["kind"]=="conditional-read"{hybrid_conditional::verify_completed(field(v,"run")?,n,&v["outputs"],&r["receipt"],out)?;}
 else if n["kind"]=="reviewed-proposal"{hybrid_reviewed_proposal::verify_completed(n,&v["outputs"],out)?;if r["receipt"]["draftDigest"]!=out["digest"]||r["receipt"]["providerInvoked"]!=false{return Err("E_INTEGRITY: retained review draft lineage changed".into());}}
 else if n["kind"]=="foreach"{hybrid_foreach::verify_completed(n,&v["outputs"],field(v,"run")?,out)?;if r["receipt"]["foreachDigest"]!=pin("control.hybrid-workflow.foreach",out)?{return Err("E_INTEGRITY: retained collection execution changed".into());}}
 else if n["kind"]=="research-analysis"{let actual=hybrid_report::actual_sources(n,v)?;hybrid_research::validate_result(out,&actual)?;if !out["originalObjective"].is_null()&&out["originalObjective"]!=n["objective"]{return Err("E_INTEGRITY: retained original research objective changed".into());}if r["receipt"]["researchDigest"]!=pin("control.hybrid-workflow.research",out)?{return Err("E_INTEGRITY: retained research analysis changed".into());}}
 else if n["kind"]=="report"{hybrid_report::validate(n,v,out,&r["receipt"])?;}
 else if r["receipt"]["state"]!="completed"||r["receipt"]["results"]!=*out||r["receipt"]["skillDigest"]!=n["capsule"]["digest"]||r["receipt"]["executionEstablished"]!=true||r["receipt"]["requestId"]!=request_id(field(v,"run")?,key,&inputs)?{return Err("E_INTEGRITY: retained workflow native execution changed".into());}}
 Ok(())
}
/// Reopen an actual blocked pure-only graph at the exact failed stage.
/// Caller must establish the replacement's live owner-retained independent
/// predecessor comparison. Completed prefix nodes, actual input pins and
/// receipts remain unchanged; no connector/activity can be recovered here.
pub(super) fn recover_original_pure_graph(old:&Value,blocked:&Value,replacement:&Value,authority:&Value,grant:&Value,cancel:&AtomicBool)->Result<Option<Value>,String>{
 stop(cancel)?;let mut v=verify("control.hybrid-workflow.cursor",old)?.clone();validate_cursor(&v)?;
 if authority["schema"]!="asterion.control.current-qualified-incumbent-recovery-binding/1"||authority["externalEffectsAuthorized"]!=false||
    authority["exactCurrentOwnerRetainedSourceScope"]!=true||authority["actualFreshIndependentPredecessorImprovement"]!=true{return Ok(None);}
 let mut body=v["definition"]["body"].clone();let ns=nodes(&body)?;let at=v["next"].as_u64().unwrap_or(u64::MAX)as usize;
 let Some(failed)=ns.get(at)else{return Ok(None);};let node=field(failed,"id")?.to_owned();let old_digest=field(&failed["capsule"],"digest")?.to_owned();
 if ns.iter().any(|n|n["kind"]!="native")||failed["kind"]!="native"||authority["exactPredecessorCapsuleDigest"]!=old_digest||
    blocked["state"]!="blocked"||blocked["node"]!=node||blocked["externalEffectsAuthorized"]!=false||blocked["completedReceipts"]!=v["receipts"]||
    blocked["actualNativeBlocker"]["state"]!="blocked"||blocked["actualNativeBlocker"]["executionEstablished"]!=false||blocked["actualNativeBlocker"]["externalEffectsAuthorized"]!=false||
    blocked["actualNativeBlocker"]["skillDigest"]!=old_digest{return Ok(None);}
 let inputs=input(&body,&v["outputs"],failed)?;
 if blocked["actualNativeBlocker"]["requestId"]!=request_id(field(&v,"run")?,&node,&inputs)?{return Err("E_INTEGRITY: actual blocked native stage input identity changed".into());}
 native_skill::validate_capsule(replacement)?;
 if replacement["digest"]!=authority["exactCurrentSuccessorCapsuleDigest"]||replacement["digest"]==old_digest||
    replacement["body"]["externalInputShape"]!=failed["capsule"]["body"]["externalInputShape"]||replacement["body"]["outputShape"]!=failed["capsule"]["body"]["outputShape"]{return Ok(None);}
 let mut history=v["actualPureRecoveryHistory"].as_array().cloned().unwrap_or_default();
 if history.iter().any(|r|r["replacementCapsuleDigest"]==replacement["digest"]||r["failedCapsuleDigest"]==replacement["digest"]){return Ok(None);}
 let mut changed=Vec::new();for n in body["nodes"].as_array_mut().ok_or("E_INTEGRITY: original pure recovery nodes")?.iter_mut().skip(at){
  if n["capsule"]["digest"]==old_digest{changed.push(n["id"].clone());n["capsule"]=replacement.clone();}
 }
 if changed.is_empty(){return Ok(None);}
 let recovery=json!({"schema":"asterion.control.actual-pure-graph-incumbent-recovery/1","originalFailedDefinitionDigest":v["definition"]["digest"],
  "actualBlockedNode":node,"failedCapsuleDigest":old_digest,"replacementCapsuleDigest":replacement["digest"],"recoveredRemainingNodeIds":changed,
  "actualBlockedReceiptDigest":pin("control.hybrid-workflow.actual-blocked-native-receipt",blocked)?,"actualCurrentBlockedInputDigest":pin("control.hybrid-workflow.node-input",&inputs)?,
  "unchangedCompletedPrefixReceiptDigest":pin("control.hybrid-workflow.recovery-prefix",&v["receipts"])?,"unchangedCompletedPrefixCount":at,
  "liveReplacementQualification":authority,"historicalSourceValuesUsedAsDefaults":false,"freshObjectiveOutcomeEstablished":false,"externalEffectsAuthorized":false});
 history.push(recovery.clone());body["actualPureRecoveryHistory"]=json!(history);checked_graph(&body)?;
 let definition=seal("control.hybrid-workflow.definition",body)?;
 let prior_native_frontier=v["nativeBatch"].clone();let blocked_already_counted=blocked["actualBlockedWorkAlreadyAccountedInCheckpoint"]==true&&prior_native_frontier["children"][0]["result"]==blocked["actualNativeBlocker"];
 v["definition"]=definition;v["nativeCursor"]=Value::Null;v["pending"]=Value::Null;native_frontier::recover_frontier(&mut v,&prior_native_frontier)?;v["actualPureRecoveryHistory"]=json!(history);
 let used=blocked["actualNativeBlocker"]["stepsThisGrant"].as_u64().unwrap_or(0);
 if !blocked_already_counted&&used>grant["work"].as_u64().or_else(||grant["steps"].as_u64()).unwrap_or(10000){return Err("E_RESOURCE: actual failed native stage work exceeded grant".into());}
 if !blocked_already_counted{v["totalNativeWork"]=json!(v["totalNativeWork"].as_u64().unwrap_or(0).saturating_add(used));}
 validate_cursor(&v)?;
 let checkpoint=checkpoint(v)?;bound(&checkpoint,memory(&json!({"grant":grant})))?;
 Ok(Some(json!({"state":"suspended","checkpoint":checkpoint,"actualPureRecovery":recovery,"failedNativeWorkThisGrant":used,
  "externalEffectsAuthorized":false})))
}
pub(crate) fn advance(q:&Value,cancel:&AtomicBool)->Result<Value,String>{
 stop(cancel)?;let m=memory(q);bound(q,m)?;let mut v=verify("control.hybrid-workflow.cursor",&q["checkpoint"])?.clone();validate_cursor(&v)?;
 let body=v["definition"]["body"].clone();let ns=nodes(&body)?;let at=v["next"].as_u64().unwrap()as usize;if at==ns.len(){if !q["observation"].is_null()||!q["observations"].is_null(){return Err("E_SCOPE: no pending connector request".into());}return Ok(json!({"state":"completed","workflowDigest":v["definition"]["digest"],"requestId":v["run"],"outputs":v["outputs"],"receipts":v["receipts"],"totalNativeWork":v["totalNativeWork"],"actualPureRecoveryHistory":v["actualPureRecoveryHistory"],"externalEffectsAuthorized":false,"worldTruthIndependentlyEstablished":false}));}
 let node=&ns[at];if !q["collectionClarification"].is_null()&&node["kind"]!="foreach"{return Err("E_SCOPE: collection clarification cannot enter other workflow stage".into());}let inputs=input(&body,&v["outputs"],node)?;let run=field(&v,"run")?.to_owned();
 if node["kind"]=="read"&&body.get("executionFrontiers").is_some(){
  let ready=hybrid_workflow_scheduling::ready_reads(ns,body["links"].as_array().unwrap(),at,&v["outputs"])?;
  if ready.len()>1||v["pending"]["kind"]=="read-batch"{
   if !q["observation"].is_null()||!v["nativeCursor"].is_null(){return Err("E_SCOPE: branch frontier requires named actual receipt list".into());}
   let mut requests=Vec::new();for n in &ready{requests.push(json!({"nodeId":n["id"],"request":planned_read(&run,n,input(&body,&v["outputs"],n)?)?}));}
   if v["pending"].is_null(){if !q["observations"].is_null(){return Err("E_SCOPE: no pending frontier for read receipts".into());}v["pending"]=json!({"kind":"read-batch","requests":requests,"accepted":{}});}
   if v["pending"]["kind"]!="read-batch"||v["pending"]["requests"]!=json!(requests){return Err("E_INTEGRITY: branch frontier request identity changed".into());}
   let mut accepted=v["pending"]["accepted"].as_object().cloned().ok_or("E_TYPE: admitted branch observations")?;
   for (rid,entry) in &accepted{let request=requests.iter().find(|r|r["request"]["request_id"]==rid.as_str()).ok_or("E_INTEGRITY: unexpected admitted branch observation")?;field(entry,"sourceRoot")?;valid_read(&request["request"],&entry["receipt"])?;}
   if !q["observations"].is_null(){for entry in q["observations"].as_array().ok_or("E_TYPE: actual branch receipt list")?{
     let receipt=&entry["receipt"];let rid=field(receipt,"requestId")?;field(entry,"sourceRoot")?;
     let request=requests.iter().find(|r|r["request"]["request_id"]==rid).ok_or("E_EVIDENCE: branch observation is not a ready request")?;
     valid_read(&request["request"],receipt)?;if accepted.insert(rid.into(),entry.clone()).is_some(){return Err("E_SCOPE: repeated completed branch observation".into());}
   }}
   let remaining=requests.iter().filter(|r|!accepted.contains_key(r["request"]["request_id"].as_str().unwrap())).cloned().collect::<Vec<_>>();
   if !remaining.is_empty(){v["pending"]["accepted"]=json!(accepted);return Ok(json!({"state":"awaiting-reads","requests":remaining,"completedReadCount":accepted.len(),"checkpoint":checkpoint(v)?,"externalEffectsAuthorized":false}));}
   // All independent receipts are now pinned. Commit them in the deterministic
   // order of the dependency frontier, not the order of host arrival.
   for (n,r) in ready.iter().zip(requests.iter()){let rid=field(&r["request"],"request_id")?;let e=accepted.get(rid).ok_or("E_INVARIANT: branch receipt disappeared")?;let inputs=input(&body,&v["outputs"],n)?;let output=valid_read(&r["request"],&e["receipt"])?;
    completed(&mut v,n,&inputs,output,json!({"sourceRoot":e["sourceRoot"],"observation":e["receipt"]}))?;
   }
   return Ok(json!({"state":"suspended","checkpoint":checkpoint(v)?,"externalEffectsAuthorized":false}));
  }
 }
 if !q["observations"].is_null(){return Err("E_SCOPE: no pending branch frontier".into());}
 if node["kind"]=="read"{
 let plan=planned_read(&run,node,inputs.clone())?;
 if !v["nativeCursor"].is_null(){return Err("E_INTEGRITY: native cursor at read node".into());}
 if v["pending"].is_null(){if !q["observation"].is_null(){return Err("E_SCOPE: no pending read to admit".into());}v["pending"]=plan.clone();}
 if v["pending"]!=plan{return Err("E_INTEGRITY: pending read plan changed".into());}
 if q["observation"].is_null(){return Ok(json!({"state":"awaiting-read","request":plan,"checkpoint":checkpoint(v)?,"externalEffectsAuthorized":false}));}
 let source=field(q,"sourceRoot")?;let out=valid_read(&plan,&q["observation"])?;completed(&mut v,node,&inputs,out,json!({"sourceRoot":source,"observation":q["observation"]}))?;
 }else if node["kind"]=="conditional-read"{
  if !v["nativeCursor"].is_null(){return Err("E_INTEGRITY: native cursor at conditional read".into());}
  let (plan,decision)=hybrid_conditional::request(&run,node,&v["outputs"])?;
  if v["pending"].is_null(){if !q["observation"].is_null(){return Err("E_SCOPE: no pending conditional read to admit".into());}v["pending"]=plan.clone();}
  if v["pending"]!=plan{return Err("E_INTEGRITY: selected conditional read plan changed".into());}
  if q["observation"].is_null(){return Ok(json!({"state":"awaiting-read","request":plan,"decisionEvidence":decision,"checkpoint":checkpoint(v)?,"externalEffectsAuthorized":false}));}
  let source=field(q,"sourceRoot")?;let out=valid_read(&plan,&q["observation"])?;
  completed(&mut v,node,&inputs,out,json!({"sourceRoot":source,"observation":q["observation"],"decisionEvidence":decision}))?;
 }else if node["kind"]=="reviewed-proposal"{
  if !q["observation"].is_null()||!v["pending"].is_null()||!v["nativeCursor"].is_null(){return Err("E_SCOPE: reviewed action draft only consumes prior exact result evidence".into());}
  let draft=hybrid_reviewed_proposal::create(node,&v["outputs"])?;let receipt=json!({"draftDigest":draft["digest"],"providerInvoked":false,"worldEffectsExecuted":false,"separateSingleUseActionReviewRequired":true});completed(&mut v,node,&inputs,draft,receipt)?;
 }else if node["kind"]=="foreach"{
  if !q["observation"].is_null()||!v["pending"].is_null()||!v["nativeCursor"].is_null(){return Err("E_SCOPE: foreach only consumes prior exact result collection".into());}
  let held=engineering::resident_bytes(&v)?.saturating_mul(2);let available=m.checked_sub(held).filter(|n|*n>0).ok_or("E_RESOURCE: native collection child memory")?;let work=q["grant"]["steps"].as_u64().or_else(||q["grant"]["work"].as_u64()).unwrap_or(10000);
  if !q["collectionClarification"].is_null(){if v["awaitingCollectionChoice"]["kind"]!="owner-collection-clarification"||!v["foreachClarification"].is_null(){return Err("E_SCOPE: no actual original collection ambiguity awaits clarification".into());}let output=v["outputs"].get(field(node,"sourceNode")?).ok_or("E_EVIDENCE: exact retained collection source missing")?;hybrid_collection_clarification::select(node,output,&q["collectionClarification"])?;v["foreachClarification"]=q["collectionClarification"].clone();v["awaitingCollectionChoice"]=Value::Null;}
  let result=hybrid_foreach::advance(node,&v["outputs"],&run,&v["foreachCursor"],&v["foreachClarification"],&json!({"memoryBytes":available,"steps":work}),cancel)?;let used=result["stepsThisGrant"].as_u64().unwrap_or(0);if used>work{return Err("E_RESOURCE: native collection child exceeded grant".into());}v["totalNativeWork"]=json!(v["totalNativeWork"].as_u64().unwrap_or(0).saturating_add(used));
  match result["state"].as_str(){Some("completed")=>{hybrid_foreach::verify_completed(node,&v["outputs"],&run,&result)?;let receipt=json!({"foreachDigest":pin("control.hybrid-workflow.foreach",&result)?,"sourceNode":result["sourceNode"],"collectionDigest":result["collectionDigest"],"selectionEvidence":result["selectionEvidence"],"itemCount":result["itemCount"],"actualEveryItemExecuted":true});completed(&mut v,node,&inputs,result,receipt)?;},Some("suspended")=>{v["foreachCursor"]=result["checkpoint"].clone();return Ok(json!({"state":"suspended","checkpoint":checkpoint(v)?,"blocker":result["blocker"],"externalEffectsAuthorized":false}));},Some("awaiting-clarification")=>{let mut blocker=result["actualStructuralBlocker"].clone();blocker["kind"]=json!("owner-collection-clarification");blocker["originalNodeDigest"]=json!(pin("control.hybrid-foreach.node",node)?);blocker["sourceOutputDigest"]=json!(pin("control.hybrid-workflow.node-output",&v["outputs"][field(node,"sourceNode")?])?);v["awaitingCollectionChoice"]=blocker.clone();v["foreachClarification"]=Value::Null;return Ok(json!({"state":"suspended","checkpoint":checkpoint(v)?,"blocker":blocker,"externalEffectsAuthorized":false}));},Some("blocked")=>return Ok(json!({"state":"blocked","node":node["id"],"actualNativeBlocker":result,"completedReceipts":v["receipts"],"externalEffectsAuthorized":false})),_=>return Err("E_INVARIANT: unknown collection execution state".into())}
 }else if node["kind"]=="research-analysis"{
  if !q["observation"].is_null()||!v["pending"].is_null()||!v["nativeCursor"].is_null(){return Err("E_SCOPE: research analysis consumes only prior actual source observations".into());}
  let actual=hybrid_report::actual_sources(node,&v)?;let held=engineering::resident_bytes(&v)?.saturating_mul(2);let available=m.checked_sub(held).filter(|n|*n>0).ok_or("E_RESOURCE: native research child memory")?;let work=q["grant"]["primitiveWork"].as_u64().or_else(||q["grant"]["work"].as_u64()).unwrap_or(20000);
  if v["researchCursor"].is_null(){let result=hybrid_research::start(&json!({"observations":actual,"objective":node["objective"]}),cancel)?;v["researchCursor"]=result["checkpoint"].clone();}
  let result=hybrid_research::advance(&json!({"checkpoint":v["researchCursor"],"grant":{"memoryBytes":available,"work":work}}),cancel)?;let used=result["workThisGrant"].as_u64().unwrap_or(0);if used>work{return Err("E_RESOURCE: native research child exceeded work grant".into());}v["totalNativeWork"]=json!(v["totalNativeWork"].as_u64().unwrap_or(0).saturating_add(used));
  if result["state"]=="completed"{hybrid_research::validate_result(&result,&actual)?;let receipt=json!({"researchDigest":pin("control.hybrid-workflow.research",&result)?,"sourceReceiptDigests":result["sourceReceiptDigests"],"actualSourceWork":result["actualSourceWork"]});completed(&mut v,node,&inputs,result,receipt)?;}else{v["researchCursor"]=result["checkpoint"].clone();return Ok(json!({"state":"suspended","checkpoint":checkpoint(v)?,"blocker":result["blocker"],"externalEffectsAuthorized":false}));}
 }else if node["kind"]=="report"{
  if !q["observation"].is_null()||!v["pending"].is_null()||!v["nativeCursor"].is_null(){return Err("E_SCOPE: report creation cannot receive an unrelated observation".into());}
  let held=engineering::resident_bytes(&v)?.saturating_mul(2);let available=m.checked_sub(held).filter(|n|*n>0).ok_or("E_RESOURCE: workflow document child grant")?;
  let grant=json!({"memoryBytes":available,"work":q["grant"]["primitiveWork"].as_u64().or_else(||q["grant"]["work"].as_u64()).unwrap_or(20000)});
  match hybrid_report::create(node,&v,&grant,cancel){
   Ok((document,mut receipt)) if document.is_null()=>{
    if let Some(plan)=receipt.as_object_mut().and_then(|row|row.remove("nativeReportCursor")){v["reportCursor"]=plan;}
    return Ok(json!({"state":"suspended","checkpoint":checkpoint(v)?,"blocker":receipt,"externalEffectsAuthorized":false}));},
   Ok((document,receipt))=>completed(&mut v,node,&inputs,document,receipt)?,
   Err(e) if e.starts_with("E_RESOURCE")=>return Ok(json!({"state":"suspended","checkpoint":checkpoint(v)?,"blocker":{"kind":"document-resource","detail":e},"externalEffectsAuthorized":false})),
   Err(e)=>return Err(e)
  }
 }else{
 if let Some(result)=native_frontier::advance(q,&mut v,&body,ns,at,m,cancel)?{return Ok(result);}
 if !q["observation"].is_null()||!v["pending"].is_null(){return Err("E_SCOPE: connector observation cannot enter native execution stage".into());}
 let work=q["grant"]["steps"].as_u64().or_else(||q["grant"]["work"].as_u64()).unwrap_or(10000);let held=engineering::resident_bytes(&v)?.saturating_mul(2);let available=m.checked_sub(held).filter(|n|*n>0).ok_or("E_RESOURCE: workflow native child grant")?;
 if v["nativeCursor"].is_null(){let start=native_skill::start(&json!({"capsule":node["capsule"],"inputs":inputs,"requestId":request_id(&run,field(node,"id")?,&inputs)?,"grant":{"memoryBytes":available}}),cancel)?;v["nativeCursor"]=start["checkpoint"].clone();}
 let result=native_skill::resume(&json!({"checkpoint":v["nativeCursor"],"grant":{"steps":work,"memoryBytes":available}}),cancel)?;
 let used=result["stepsThisGrant"].as_u64().unwrap_or(0);if used>work{return Err("E_RESOURCE: native workflow child exceeded work grant".into());}v["totalNativeWork"]=json!(v["totalNativeWork"].as_u64().unwrap_or(0).saturating_add(used));
 match result["state"].as_str(){Some("completed")=>completed(&mut v,node,&inputs,result["results"].clone(),result)?,Some("suspended")=>v["nativeCursor"]=result["checkpoint"].clone(),Some("blocked")=>return Ok(json!({"state":"blocked","node":node["id"],"actualNativeBlocker":result,"completedReceipts":v["receipts"],"externalEffectsAuthorized":false})),_=>return Err("E_INVARIANT: native workflow child returned unknown state".into())}
 }
 Ok(json!({"state":"suspended","checkpoint":checkpoint(v)?,"externalEffectsAuthorized":false}))
}
pub(crate) fn prepare_collection_clarification(checkpoint:&Value,source:&str,collection:&str,fields:Value)->Result<Value,String>{hybrid_collection_clarification::from_owner(checkpoint,source,collection,fields)}
pub(crate) fn formulate(q:&Value,cancel:&AtomicBool)->Result<Value,String>{
 let initial=hybrid_objective::formulate(q,cancel)?;
 if initial["state"]=="workflow-objective-needs-sequenced-clauses"||
    initial["state"]=="workflow-objective-inputs-unresolved"&&initial["unresolvedClauses"].as_array().is_some_and(|a|!a.is_empty()){
  let discovered=super::goal_workflow_adapter::discover(q,cancel,true)?;
  if discovered["state"]!="workflow-competence-unresolved"&&discovered["state"]!="workflow-target-ambiguous"{return Ok(discovered);}
 }
 Ok(initial)
}
pub(crate) fn complete_objective(q:&Value,cancel:&AtomicBool)->Result<Value,String>{hybrid_objective::complete(q,cancel)}
pub(crate) fn execute(q:&Value,cancel:&AtomicBool)->Result<Value,String>{match q["operation"].as_str(){Some("cognition.integration.hybrid_workflow.scoped_research_step")=>hybrid_research::incremental::step(q,cancel),Some("cognition.integration.hybrid_workflow.private_study_start")=>hybrid_research::start_private(q,cancel),Some("cognition.integration.hybrid_workflow.private_study_check")=>hybrid_research::original_scope_question::begin(q,cancel),Some("cognition.integration.hybrid_workflow.private_study_question")=>hybrid_research::original_scope_question::step(q,cancel),Some("cognition.integration.hybrid_workflow.compare_archived_sources")=>hybrid_research::revision::step(q,cancel),Some("cognition.integration.hybrid_workflow.research_start")=>hybrid_research::start(q,cancel),Some("cognition.integration.hybrid_workflow.research_advance")=>hybrid_research::advance(q,cancel),Some("cognition.integration.hybrid_workflow.formulate")=>formulate(q,cancel),Some("cognition.integration.hybrid_workflow.discover_objective")=>super::goal_workflow_adapter::discover(q,cancel,false),Some("cognition.integration.hybrid_workflow.acquire_composite_skill")=>super::goal_composite_skill::acquire(q,cancel),Some("cognition.integration.hybrid_workflow.unified_goal_learning_study")=>super::goal_learning_cycle::study(q,cancel),Some("cognition.integration.hybrid_workflow.cross_project_learning_study")=>super::cross_project_learning::study(q,cancel),Some("cognition.integration.hybrid_workflow.acquire_competence")=>super::goal_competence_acquisition::acquire(q,cancel),Some("cognition.integration.hybrid_workflow.review_discovered_read")=>super::goal_source_discovery::review(q,cancel),Some("cognition.integration.hybrid_workflow.improve_knowledge_mechanism")=>super::knowledge_improvement::improve(q,cancel),Some("cognition.integration.hybrid_workflow.revise_knowledge")=>super::knowledge_revision::revise(q,cancel),Some("cognition.integration.hybrid_workflow.reconcile_original_evidence")=>super::research_evidence_graph::study(q,cancel),Some("cognition.integration.hybrid_workflow.explanatory_research")=>super::research_explanatory_agenda::study(q,cancel),Some("cognition.integration.hybrid_workflow.source_synthesis")=>super::workspace::source_synthesis_work(q,cancel),Some("cognition.integration.hybrid_workflow.next_discovery")=>super::next_discovery_supervisor::propose(q,cancel),Some("cognition.integration.hybrid_workflow.advance_next_discovery")=>super::next_discovery_supervisor::advance(q,cancel),Some("cognition.integration.hybrid_workflow.complete_objective")=>complete_objective(q,cancel),Some("cognition.integration.hybrid_workflow.compile")=>compile(q,cancel),Some("cognition.integration.hybrid_workflow.start")=>start(q,cancel),Some("cognition.integration.hybrid_workflow.advance")=>advance(q,cancel),_=>Err("E_INPUT: hybrid workflow operation".into())}}
