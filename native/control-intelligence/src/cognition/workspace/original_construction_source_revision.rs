//! Only an explicit local source transformation. A retained revision worker
//! is never executed, installed or published from this conversational route.
use super::*;
const MARKER:&str="asterion.control.chat-retained-revision-source/1";
fn select(raw:&str)->Option<&str>{
 let text=raw.strip_prefix("please ").unwrap_or(raw).trim_end_matches(['.','!']).trim();let(verb,rest)=text.split_once(' ')?;
 if !matches!(verb,"turn"|"convert"|"compile"|"transform"|"port"|"rewrite"|"build"|"make"|"create"){return None}
 let endings=[" into an incremental worker"," into an incremental javascript worker"," into a revision-aware worker"," to an incremental worker"," as an incremental worker"];
 for tail in endings{if let Some(r)=rest.strip_suffix(tail){let r=r.trim_start_matches("the ").trim();if !r.is_empty(){return Some(r);}}}
 for head in ["an incremental worker for ","an incremental javascript worker for ","a revision-aware worker for "]{
  if let Some(r)=rest.strip_prefix(head){let r=r.trim_start_matches("the ").trim();if !r.is_empty(){return Some(r);}}
 }None
}
fn checked_program<'a>(s:&'a Interaction,reference:&str)->Result<Option<&'a Value>,String>{
 let Some(b)=super::checked(s,reference)?else{return Ok(None)};
 if b["complete"]!=true||b["externalEffectsAuthorized"]==true||b["publicationAuthorized"]==true{return Err("E_EVIDENCE: completed local owned source required".into());}
 let p=&b["program"];if !p.is_object()||b["mechanismDigest"]!=digest("control.target-source-program",p)?{return Err("E_EVIDENCE: retained original revision project changed".into());}Ok(Some(b))
}
pub(super) fn begin(s:&mut Interaction,_grant:&Value,cancel:&AtomicBool)->Result<bool,String>{
 if !s.objective_analysis_authorized||!s.meaning.is_null()||cancel.load(Ordering::Acquire){return Ok(false);}
 let lower=s.text.trim().to_ascii_lowercase();let Some(reference)=select(&lower)else{return Ok(false);};let Some(b)=checked_program(s,reference)?else{return Ok(false)};
 let pin=b["mechanismDigest"].clone();let root=b["sourceRoot"].clone();
 s.pending=Some(json!({"schema":MARKER,"reference":reference,"originalProgram":pin,"originalSource":root,"utterance":s.source}));
 s.meaning=json!({"act":"derive-incremental-source-worker","reference":reference,"source":s.source,"originalProgram":pin});s.answers=json!({"status":"source-revision-pending","externalEffectsAuthorized":false,"publicationAuthorized":false});s.phase="original-native-program-execution".into();s.blocker=Value::Null;s.responses.clear();s.response_meanings.clear();s.response_index=0;Ok(true)
}
pub(super) fn advance(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{
 let Some(pending)=s.pending.as_ref().filter(|p|p["schema"]==MARKER)else{return Ok(false);};let reference=pending["reference"].as_str().ok_or("E_EVIDENCE: original revision project reference")?;
 if !s.objective_analysis_authorized||pending["utterance"]!=s.source||s.meaning["act"]!="derive-incremental-source-worker"{return Err("E_PERMISSION: original revision objective permission changed".into());}
 let b=checked_program(s,reference)?.ok_or("E_EVIDENCE: retained project no longer present")?;
 if b["mechanismDigest"]!=pending["originalProgram"]||b["sourceRoot"]!=pending["originalSource"]{return Err("E_EVIDENCE: retained revision project replaced".into());}
 let p=&b["program"];let quote=crate::cognition::engineering::quote_revision_source(p,cancel)?;let cost=quote["minimumWork"].as_u64().ok_or("E_EVIDENCE: missing source compilation cost")?;
 if grant["work"].as_u64().unwrap_or(10000)<cost{s.blocker=json!({"kind":"renewable-work","minimumWork":cost,"detail":"one admitted source transformation; old grants are not accumulated"});return Ok(true);}
 let held=crate::cognition::engineering::serialized_resident_bytes(s)?.saturating_mul(2);let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let need=quote["minimumMemoryBytes"].as_u64().ok_or("E_EVIDENCE: missing source emission memory admission")?;
 if held.saturating_add(need)>memory{s.blocker=json!({"kind":"memory","minimumMemoryBytes":held.saturating_add(need)});return Ok(true);}
 let candidate=crate::cognition::engineering::compile_revision_source(&json!({"program":p,"programDigest":pending["originalProgram"],"grant":{"memoryBytes":memory-held}}),cancel)?;
 let files=candidate["generatedFiles"].as_array().ok_or("E_EVIDENCE: generated revision sources missing")?;
 let mut bytes=0u64;for f in files{let src=f["source"].as_str().ok_or("E_EVIDENCE: generated revision source text absent")?;if f["sha256"]!=asterion_store::persistence::hash(src.as_bytes()){return Err("E_EVIDENCE: retained source file mismatch".into())}bytes=bytes.saturating_add(src.len()as u64);}
 if bytes>quote["sourceFileCeilingBytes"].as_u64().unwrap_or(0){return Err("E_RESOURCE: revision generated source exceeds admission".into());}
 let n=candidate["emittedUnits"].as_array().map(Vec::len).unwrap_or(0);
 s.answers=json!({"status":"incremental-worker-source-generated","candidate":candidate,"sourceAdmission":quote,"originalProgramExecuted":false,"externalEffectsAuthorized":false,"publicationAuthorized":false,"physicalDeviceExecuted":false});
 s.responses.push(json!({"text":format!("I generated an incremental JavaScript worker from your retained project. Its {n} source-derived units track which inputs they read, so edits can reuse unaffected results. I did not run, publish or install the worker.")}));
 s.phase="done".into();s.pending=None;s.blocker=Value::Null;experience(s,"engineering.retained-incremental-source-emission",cost,Some(true),Value::Null);Ok(true)
}
