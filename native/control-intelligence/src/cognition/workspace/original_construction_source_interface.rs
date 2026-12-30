//! An explicit request to turn an exact retained project into a local browser
//! workspace. Construction observes original pure code; no host publication,
//! arbitrary engineering operation, device install or external effect here.
use super::*;
#[path="original_construction_source_revision.rs"]mod revision;
const MARKER:&str="asterion.control.chat-retained-source-interface/1";
fn select(text:&str)->Option<(String,bool)>{
 let lower=text.trim().to_ascii_lowercase();let(_,pos)=[" when "," once "," until "," goal:"," goal is "].iter().filter_map(|m|lower.find(m).map(|p|(*m,p))).min_by_key(|(_,p)|*p)?;
 let mut head=lower[..pos].trim().trim_end_matches(['.',';',',']).trim().to_owned();
 for s in ["finish","stop","complete it","the goal is met","it is complete","it is done"]{
  if head.ends_with(s){let at=head.len()-s.len();if head[..at].chars().next_back().is_some_and(|c|c.is_whitespace()||c=='.'||c==';'){head=head[..at].trim().trim_end_matches(['.',';',',']).trim().to_owned();break;}}
 }
 let mut use_sample=false;
 for tag in [" using its first recorded starting state"," using the first recorded starting state"," using its first recorded example"]{
  if let Some(prefix)=head.strip_suffix(tag){use_sample=true;head=prefix.trim_end_matches([',',';','.']).trim().into();break;}
 }
 let h=head.strip_prefix("please ").unwrap_or(&head);let (verb,rest)=h.split_once(' ')?;
 if !matches!(verb,"make"|"create"|"build"|"design"|"turn"|"convert"){return None;}
 let rest=rest.trim();
 let terms=["visual workspace","browser workspace","web workspace","visual interface","browser interface","web interface","interactive interface"];
 for t in terms{
  for pre in [format!("a {t} for "),format!("an {t} for "),format!("a {t} from "),format!("an {t} from ")]{if let Some(reference)=rest.strip_prefix(&pre){return Some((reference.trim_start_matches("the ").trim().to_owned(),use_sample));}}
  for post in [format!(" into a {t}"),format!(" into an {t}"),format!(" as a {t}"),format!(" as an {t}")]{if let Some(reference)=rest.strip_suffix(&post){return Some((reference.trim_start_matches("the ").trim().to_owned(),use_sample));}}
 }None
}
fn checked<'a>(s:&'a Interaction,reference:&str)->Result<Option<&'a Value>,String>{
 if matches!(reference,"this project"|"last project"|"current project"|"latest project"|"it"){
  if let Some(r)=s.discourse.get(LAST_PROGRAM).filter(|r|r.is_object()){
   if r["digest"]!=digest("control.conversation.last-source-program",&r["body"])?{return Err("E_EVIDENCE: current source project changed".into());}return Ok(Some(&r["body"]))
  }
 }
 let mut found=None;
 for(i,r)in s.discourse[PROJECT_CATALOG].as_array().into_iter().flatten().enumerate(){
  let b=&r["body"];let label=ordinal_project(i);let alias=b["contract"]["originalDomainLabel"].as_str().map(|s|format!("{} project",s.to_lowercase()));
  if label==reference||alias.as_deref()==Some(reference){
   if r["digest"]!=digest("control.conversation.original-project",b)?{return Err("E_EVIDENCE: referenced source project changed".into());}
   if found.is_some(){return Ok(None)}found=Some(b);
  }
 }Ok(found)
}
fn source(b:&Value)->Result<Value,String>{
 let p=&b["program"];let eval=b["prospectiveEvaluation"].as_array().filter(|x|x.len()>=2).ok_or("E_EVIDENCE: retained project lacks original event-source observations")?;
 if !p.is_object()||b["mechanismDigest"]!=digest("control.target-source-program",p)?{return Err("E_EVIDENCE: retained original program pin changed".into());}
 let rows=eval.iter().take(6).map(|r|json!({"input":r["input"],"actual":r["actual"],"matched":r.get("matched").cloned().unwrap_or(Value::Null)})).collect::<Vec<_>>();
 Ok(json!({"sourceRoot":b["sourceRoot"],"mechanismDigest":b["mechanismDigest"],"program":p,"prospectiveEvaluation":rows}))
}
pub(super) fn begin(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{
 if !s.objective_analysis_authorized||cancel.load(Ordering::Acquire){return Ok(false);}
 if revision::begin(s,grant,cancel)?{return Ok(true);}
 let Some((reference,example))=select(&s.text)else{return Ok(false)};
 let Some(prior)=checked(s,&reference)?else{return Ok(false);};let project=source(prior)?;let pin=digest("control.chat.interface.original-source-selection",&project)?;
 let mem=grant["memoryBytes"].as_u64().unwrap_or(64<<20).min(256<<20);
 s.pending=Some(json!({"schema":MARKER,"reference":reference,"selectionPin":pin,"utteranceSource":s.source,"exampleExplicitlySelected":example,"initialMemoryLimit":mem/2,"journal":null}));
 s.meaning=json!({"act":"construct-retained-source-interface","utteranceSource":s.source,"originalProgramSource":project["sourceRoot"],"mechanismDigest":project["mechanismDigest"],"reference":reference});
 s.answers=json!({"status":"source-interface-construction-pending","publicationAuthorized":false,"externalEffectsAuthorized":false});s.phase="original-native-program-execution".into();s.blocker=Value::Null;s.responses.clear();s.response_meanings.clear();s.response_index=0;Ok(true)
}
pub(super) fn advance(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{
 if revision::advance(s,grant,cancel)?{return Ok(true);}
 let Some(pending)=s.pending.as_ref().filter(|p|p["schema"]==MARKER)else{return Ok(false)};
 if !s.objective_analysis_authorized||pending["utteranceSource"]!=s.source||s.meaning["act"]!="construct-retained-source-interface"{return Err("E_PERMISSION: original interface objective authority changed".into());}
 let reference=pending["reference"].as_str().ok_or("E_EVIDENCE: original project reference missing")?;
 let Some(prior)=checked(s,reference)?else{return Err("E_EVIDENCE: the original selected source is no longer available".into());};
 let project=source(prior)?;let pin=digest("control.chat.interface.original-source-selection",&project)?;if pending["selectionPin"]!=pin{return Err("E_EVIDENCE: selected project or source observations changed during construction".into());}
 let mut req=json!({"sourceRoot":s.source,"title":format!("{reference} workspace"),"objective":s.text,"project":project,"grant":{"states":12,"calls":1024,"stepsPerCall":24000,"workPerCall":300000,"replayStepsPerCall":200000,"replayWorkPerCall":3000000,"aggregateSteps":4000000,"aggregatePrimitiveWork":64000000,"memoryBytes":pending["initialMemoryLimit"]}});
 if pending["exampleExplicitlySelected"]==true{req["initialStateSelection"]=json!("first-recorded-demonstration");}
 let held=crate::cognition::engineering::serialized_resident_bytes(s)?.saturating_mul(2);let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);
 let Some(available)=memory.checked_sub(held).filter(|v|*v>0)else{s.blocker=json!({"kind":"memory","minimumMemoryBytes":held.saturating_add(1)});return Ok(true)};
 let pinned=pending["initialMemoryLimit"].as_u64().ok_or("E_EVIDENCE: missing original memory admission")?;if available<pinned{s.blocker=json!({"kind":"memory","minimumMemoryBytes":held.saturating_add(pinned)});return Ok(true);}
 let mut renewable=grant.clone();renewable["memoryBytes"]=json!(available);
 let out=crate::cognition::engineering::advance_source_interface(&req,&pending["journal"],&renewable,cancel)?;
 let spent=out["work"].as_u64().ok_or("E_EVIDENCE: interface work receipt missing")?;if spent>grant["work"].as_u64().unwrap_or(20000){return Err("E_RESOURCE: conversation source grant exceeded".into())}
 experience(s,"engineering.retained-source-interface",spent,None,Value::Null);
 if out["state"]=="suspended"{
  s.pending.as_mut().unwrap()["journal"]=out["journal"].clone();s.blocker=out["blocker"].clone();crate::cognition::engineering::include_parent_memory(&mut s.blocker,held);return Ok(true)
 }
 let c=&out["result"];let(artifact,message,status)=if out["state"]=="completed"&&c["schema"]=="asterion.control.reachable-interface/1"&&c["externalEffectsAuthorized"]==false{
  let files=c["generatedFiles"].as_array().ok_or("E_EVIDENCE: interface candidate source files missing")?;
  for f in files{let bytes=f["source"].as_str().ok_or("E_EVIDENCE: interface source missing")?;if f["sha256"]!=asterion_store::persistence::hash(bytes.as_bytes()){return Err("E_EVIDENCE: generated interface source changed".into());}}
  (c.clone(),format!("I generated a local web workspace with {} source files from the retained project. Its completion condition comes from your request. I have not installed or tested this candidate on your device.",files.len()),"retained-source-interface-constructed")
 }else if out["state"]=="completed"&&c["state"]=="initial-state-unresolved"{
  (c.clone(),"The retained examples begin in different states. Which should the workspace use? You can specify the first recorded starting state for a demonstration. I haven’t generated the interface.".into(),"retained-source-interface-needs-initial-state")
 }else if out["state"]=="completed"{(c.clone(),format!("I couldn’t establish the full completion condition: {}. No interface was generated.",c["reason"].as_str().unwrap_or("the state evidence is insufficient")),"retained-source-interface-needs-goal")}
 else{(Value::Null,format!("The retained source could not establish this interface: {}. No finished application is claimed.",out["blocker"]["detail"].as_str().unwrap_or("insufficient source evidence")),"retained-source-interface-unresolved")};
 s.answers=json!({"status":status,"candidate":artifact,"executionReceipt":out["receipt"],"publicationAuthorized":false,"externalEffectsAuthorized":false,"physicalDeviceExecuted":false});s.responses.push(json!({"text":message}));s.pending=None;s.blocker=Value::Null;s.phase="done".into();Ok(true)
}
