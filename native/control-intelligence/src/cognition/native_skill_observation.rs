//! Bridge reviewed read-service observations into a portable pure native
//! computation skill. The bridge consumes exact observed payload bytes; it
//! neither opens a connector nor grants the skill any external capability.
use serde_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet};
use std::sync::atomic::{AtomicBool,Ordering};
use super::{engineering,native_skill};
fn pin(domain:&str,v:&Value)->Result<String,String>{asterion_store::operative::digest(domain,v).map_err(|e|e.to_string())}
fn field<'a>(v:&'a Value,k:&str)->Result<&'a str,String>{v[k].as_str().filter(|v|!v.is_empty()).ok_or_else(||format!("E_TYPE: observation skill bridge missing {k}"))}
fn parts(p:&str)->Result<Vec<String>,String>{if p.is_empty(){return Ok(vec![]);}if !p.starts_with('/') {return Err("E_TYPE: observation binding requires a JSON pointer".into());}p[1..].split('/').map(|s|{let mut chars=s.chars();let mut result=String::new();while let Some(c)=chars.next(){if c!='~'{result.push(c);continue;}match chars.next(){Some('0')=>result.push('~'),Some('1')=>result.push('/'),_=>return Err("E_TYPE: invalid observation port pointer".into())}}Ok(result)}).collect()}
fn overlap(a:&str,b:&str)->bool{a.is_empty()||b.is_empty()||a==b||a.starts_with(&(b.to_owned()+"/"))||b.starts_with(&(a.to_owned()+"/"))}
fn shape_at<'a>(shape:&'a Value,path:&[String])->Option<&'a Value>{let mut s=shape;for k in path{if s["kind"]!="record"{return None;}s=s["fields"].get(k)?;}Some(s)}
fn check(value:&Value,s:&Value)->bool{
 if value.is_null()&&s["nullable"]==true{return true;}match s["kind"].as_str(){Some("null")=>value.is_null(),Some("boolean")=>value.is_boolean(),Some("integer")=>value.as_i64().is_some(),Some("number")=>value.is_number(),Some("string")=>value.is_string(),Some("array")=>value.as_array().is_some_and(|v|v.iter().all(|v|check(v,&s["item"]))),Some("record")=>value.as_object().is_some_and(|v|s["fields"].as_object().is_some_and(|fields|fields.iter().all(|(k,f)|v.get(k).map(|v|check(v,f)).unwrap_or(f["optional"]==true)))),_=>false}
}
fn insert(dst:&mut Value,path:&[String],value:&Value)->Result<(),String>{
 if path.is_empty(){if dst==value{return Ok(());}return Err("E_INPUT: observation port conflicts with explicitly provided native skill input".into());}
 if dst.is_null(){*dst=json!({});}let target=dst.as_object_mut().ok_or("E_TYPE: observation input port parent is not a record")?;
 if path.len()==1{match target.get(&path[0]){Some(v)if v!=value=>return Err("E_INPUT: observation port conflicts with explicitly provided native skill input".into()),Some(_)=>{},None=>{target.insert(path[0].clone(),value.clone());}}return Ok(());}
 let next=target.entry(path[0].clone()).or_insert_with(||json!({}));insert(next,&path[1..],value)
}
#[derive(Clone)]struct Observed{root:String,capability:String,revision:String,sha:String,payload:Value,partner_paths:Option<BTreeSet<String>>,partner_provenance:Value}
fn verified_observations(q:&Value)->Result<BTreeMap<String,Observed>,String>{
 let mut rows=BTreeMap::new();
 for entry in q["observations"].as_array().into_iter().flatten(){
  let r=&entry["receipt"];let root=field(entry,"sourceRoot")?;let id=field(r,"requestId")?;let capability=field(r,"capability")?;let revision=field(r,"revision")?;let sha=field(r,"payloadSha256")?;let raw=field(r,"payloadJson")?;
  if r["schema"]!="asterion.control.integration-observation/1"||r["observedOnly"]!=true||r["externalEffectsAuthorized"]!=false||r["generalTruthEstablished"]!=false||!matches!(r["access"].as_str(),Some("local-read"|"public-source-read"))||asterion_store::persistence::hash(raw.as_bytes())!=sha{return Err("E_INTEGRITY: connector receipt not an exact read-only observed payload".into());}
  let payload:Value=serde_json::from_str(raw).map_err(|_|"E_TYPE: observed payload JSON")?;if r.get("payload").is_some_and(|v|*v!=payload){return Err("E_INTEGRITY: connector payload differs from original observed bytes".into());}
  let observed=Observed{root:root.into(),capability:capability.into(),revision:revision.into(),sha:sha.into(),payload,partner_paths:None,partner_provenance:Value::Null};
  if rows.insert(id.to_owned(),observed).is_some(){return Err("E_EVIDENCE: duplicate observed request identity".into());}
 }
 for entry in q["typedPartnerObservations"].as_array().into_iter().flatten(){
  let (payload,paths)=super::partner_tool_intelligence::selected_projection(entry)?;
  let id=field(entry,"requestId")?;
  let observed=Observed{root:field(entry,"sourceRoot")?.into(),
    capability:format!("partner:{}:{}",field(entry,"package")?,field(entry,"action")?),
    revision:field(entry,"authorityRevision")?.into(),sha:field(entry,"selectedProjectionSha256")?.into(),payload,
    partner_paths:Some(paths),partner_provenance:json!({"originalProviderReceiptSha256":entry["originalProviderReceiptSha256"],
      "originalTypedResultSha256":entry["originalTypedResultSha256"],"providerReportedOnly":true,"independentOutcomeEvidenceEstablished":false})};
  if rows.insert(id.to_owned(),observed).is_some(){return Err("E_EVIDENCE: duplicate observed request identity".into());}
 }
 if rows.is_empty(){return Err("E_EVIDENCE: selected read or typed provider observations required".into());}
 Ok(rows)
}
// A reviewed connector response is an exact response document embedded as
// bytes-as-text in the worker envelope. It is not the worker's request
// metadata, nor a synthetic receipt. A caller must explicitly select this
// projection rather than treating an arbitrary string as another authority.
fn response_document(observation: &Observed) -> Result<Value, String> {
    let p = &observation.payload;
    if observation.capability != "contract.public_json_read"
        || p["schema"] != "asterion.control.reviewed-get-original/1"
        || p["method"] != "GET" || p["credentialsSent"] != false
        || p["redirectsFollowed"] != false || p["externalEffectsAuthorized"] != false
        || p["furtherReadsAuthorized"] != false || p["observedOnly"] != true {
        return Err("E_SCOPE: explicit original reviewed GET response required".into());
    }
    let raw = field(p, "responseText")?;
    let sha = field(p, "responseSha256")?;
    let url = field(p, "url")?;
    let origin = field(p, "origin")?;
    let request = field(p, "requestSha256")?;
    if raw.len() > 65536 || asterion_store::persistence::hash(raw.as_bytes()) != sha
        || asterion_store::persistence::hash(format!("GET\n{origin}\n{url}").as_bytes()) != request {
        return Err("E_INTEGRITY: original reviewed GET response or request changed".into());
    }
    let value: Value = serde_json::from_str(raw).map_err(|_| "E_TYPE: original GET JSON response")?;
    if !value.is_object() { return Err("E_TYPE: original reviewed GET response object required".into()); }
    Ok(value)
}
/// A source-root label or the digest of caller-provided bytes does not make
/// them trusted world facts. The host supplies admitted receipts, and the
/// bridge only certifies that these exact bytes entered the pure computation.
pub(crate) fn bind(q:&Value,cancel:&AtomicBool)->Result<Value,String>{
 if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: native skill observation bridge".into());}
 let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(64<<20);let held=engineering::resident_bytes(q)?.saturating_mul(2);if held>memory{return Err(format!("E_RESOURCE: native skill observation bridge requires {held} bytes"));}
 let capsule=&q["capsule"];native_skill::validate_capsule(capsule)?;let mut inputs=q["inputs"].clone();if inputs.is_null(){inputs=json!({});}if !inputs.is_object(){return Err("E_TYPE: external native skill inputs must be a record".into());}
 let stages=capsule["body"]["stages"].as_array().unwrap();let internal_links=capsule["body"]["links"].as_array().unwrap();let observations=verified_observations(q)?;
 let bindings=q["observationBindings"].as_array().filter(|v|!v.is_empty()).ok_or("E_INPUT: explicit observed payload to skill port bindings required")?;
 let mut mapped=Vec::new();let mut seen=BTreeSet::<(String,String)>::new();
 for b in bindings{
  if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: native skill observation bridge".into());}
  let request=field(b,"requestId")?;let from=b["payloadPath"].as_str().ok_or("E_TYPE: original payload path")?;parts(from)?;
  let stage=field(b,"stageId")?;let to=b["inputPath"].as_str().ok_or("E_TYPE: native skill input path")?;let path=parts(to)?;
  if seen.iter().any(|(s,p)|s==stage&&overlap(p,to))||internal_links.iter().any(|l|l["toStage"]==stage&&l["toPath"].as_str().is_some_and(|p|overlap(p,to))){return Err("E_SCOPE: observed input overlaps a different dataflow producer".into());}
  let Some(target)=stages.iter().find(|s|s["id"]==stage)else{return Err("E_SCOPE: observed input target stage does not exist".into());};
  if !target["sourceInputPaths"].as_array().into_iter().flatten().filter_map(Value::as_str).any(|p|overlap(p,to)){return Err("E_SCOPE: original native program does not read the observed input port".into());}
  let shape=shape_at(&target["inputShape"],&path).ok_or("E_TYPE: observed input is not a known source-shaped native skill port")?;
  let observation=observations.get(request).ok_or("E_EVIDENCE: no such observed connector request")?;
  let selected_partner=observation.partner_paths.as_ref();
  if selected_partner.is_some()&&b["payloadProjection"]!="reviewed-typed-partner-outcome"{
      return Err("E_SCOPE: explicitly selected typed provider outcome projection required".into());
  }
  let projected = match b["payloadProjection"].as_str() {
      None if b.get("payloadProjection").is_none() => None,
      Some("reviewed-typed-partner-outcome") if selected_partner.is_some_and(|p|p.iter().any(|s|from==s||from.strip_prefix(s).is_some_and(|tail|tail.starts_with('/'))))=>None,
      Some("reviewed-json-response") => Some(response_document(observation)?),
      _ => return Err("E_SCOPE: unknown explicitly selected observation projection".into()),
  };
  let value=projected.as_ref().unwrap_or(&observation.payload).pointer(from).ok_or("E_EVIDENCE: original payload field not observed")?;
  if !check(value,shape){return Err("E_TYPE: observed connector field does not conform to native skill port shape".into());}
  if !inputs.as_object().unwrap().contains_key(stage)&&path.is_empty(){inputs[stage]=value.clone();}else{insert(inputs.as_object_mut().unwrap().entry(stage.to_owned()).or_insert(Value::Null),&path,value)?;}
  seen.insert((stage.to_owned(),to.to_owned()));let mut receipt=json!({"requestId":request,"capability":observation.capability,"originalCapabilityRevision":observation.revision,"sourceRoot":observation.root,"originalReceiptSha256":observation.sha,"payloadPath":from,"stageId":stage,"inputPath":to,"targetShape":shape,"observedValueDigest":pin("control.native-skill.observed-port",value)?});
  if projected.is_some(){receipt["payloadProjection"]=json!("reviewed-json-response");receipt["originalResponseSha256"]=observation.payload["responseSha256"].clone();receipt["originalRequestSha256"]=observation.payload["requestSha256"].clone();}
  if selected_partner.is_some(){receipt["payloadProjection"]=json!("reviewed-typed-partner-outcome");receipt["originalPartnerObservationProvenance"]=observation.partner_provenance.clone();}
  mapped.push(receipt);
 }
 let body=json!({"schema":"asterion.control.native-skill-observation-binding/1","skillDigest":capsule["digest"],"externalInputDigest":pin("control.native-skill.inputs",&inputs)?,"bindings":mapped,"sourceTruthIndependentlyEstablished":false,"hostSourceAuthorityGranted":false,"externalEffectsAuthorized":false});
 let receipt=json!({"body":body,"digest":pin("control.native-skill.observation-binding",&body)?});
 Ok(json!({"state":"native-skill-observed-inputs-bound","inputs":inputs,"bindingReceipt":receipt,"externalEffectsAuthorized":false,"publicationAuthorized":false}))
}
pub(crate) fn start(q:&Value,cancel:&AtomicBool)->Result<Value,String>{let bound=bind(q,cancel)?;let mut start=native_skill::start(&json!({"capsule":q["capsule"],"inputs":bound["inputs"],"requestId":q["requestId"],"grant":q["grant"]}),cancel)?;if start["checkpoint"]["value"]["externalInputDigest"]!=bound["bindingReceipt"]["body"]["externalInputDigest"]{return Err("E_INTEGRITY: observation-bound native skill input changed before execution".into());}start["observationBindingReceipt"]=bound["bindingReceipt"].clone();Ok(start)}
