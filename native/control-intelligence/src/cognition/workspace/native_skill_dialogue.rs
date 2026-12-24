//! Ordinary conversation can save previously invented source programs as a
//! portable, executable computation skill and later execute that skill as a
//! distinct retained competency. The capsule is pure; remote service actions
//! still use the existing reviewed integration workflow path.
use super::*;
use crate::cognition::native_skill;
const CATALOG:&str="nativeComputationSkillCatalog";
fn project_label(i:usize)->String{let labels=["first","second","third","fourth","fifth","sixth","seventh","eighth"];labels.get(i).map(|p|format!("{p} project")).unwrap_or_else(||format!("project {}",i+1))}
fn select_projects(s:&Interaction,text:&str)->Result<Option<Vec<Value>>,String>{
 let records=s.discourse["originalConstructionProjectCatalog"].as_array().cloned().unwrap_or_default();let mut chosen=Vec::new();
 for fragment in text.split(" and "){
  let fragment=fragment.trim().trim_start_matches("the ");let mut matches=Vec::new();
  if matches!(fragment,"last project"|"latest project"|"current project"|"this project"){
   let record=&s.discourse["lastOriginalSourceProgram"];if record["digest"]!=digest("control.conversation.last-source-program",&record["body"])?{return Ok(None);}
   matches.push(record["body"].clone());
  }else{for(i,record)in records.iter().enumerate(){if record["digest"]!=digest("control.conversation.original-project",&record["body"])?{return Err("E_INTEGRITY: original native project record changed before skill creation".into());}
    let alias=record["body"]["contract"]["originalDomainLabel"].as_str().map(|name|format!("{} project",name.to_ascii_lowercase()));
    if fragment==project_label(i)||alias.as_deref()==Some(fragment){matches.push(record["body"].clone());}}}
  if matches.len()!=1{return Ok(None);}chosen.push(matches.remove(0));
 }
 Ok((!chosen.is_empty()).then_some(chosen))
}
fn parse_port(text:&str)->Option<(&str,&str)>{let (stage,path)=text.trim().split_once(':')?;if stage.starts_with("step")&&(path.is_empty()||path.starts_with('/')){Some((stage,path))}else{None}}
fn definition(s:&Interaction,name:&str)->Result<Option<Value>,String>{let Some(v)=s.discourse[CATALOG].get(name).cloned()else{return Ok(None);};native_skill::validate_capsule(&v)?;Ok(Some(v))}
fn make(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{
 if !s.objective_analysis_authorized||!s.meaning.is_null(){return Ok(false);}let original=s.text.trim();let lower=original.to_ascii_lowercase();
 let Some(rest)=lower.strip_prefix("create native skill ").or_else(||lower.strip_prefix("create computation skill ")).or_else(||lower.strip_prefix("build native skill "))else{return Ok(false);};
 let Some((name,selection_lower))=rest.split_once(" from ")else{return Ok(false);};let name=name.trim().to_owned();
 let selection_original=&original[lower.len()-selection_lower.len()..];let selection=selection_lower.trim_end_matches(['.','!']);let (project_text,rules)=if let Some(at)=selection.find(" linking "){(&selection[..at],Some(selection_original[at+9..].trim_end_matches(['.','!'])))}else{(selection,None)};
 let infer=project_text.ends_with(" with matching ports");let project_text=project_text.strip_suffix(" with matching ports").unwrap_or(project_text);
 let Some(candidates)=select_projects(s,project_text)?else{return Ok(false);};
 let mut links=Vec::new();if let Some(rules)=rules{for rule in rules.split(" and "){let Some((a,b))=rule.split_once(" to ")else{return Ok(false);};let Some((a,p))=parse_port(a)else{return Ok(false);};let Some((b,q))=parse_port(b)else{return Ok(false);};links.push(json!({"fromStage":a,"fromPath":p,"toStage":b,"toPath":q}));}}
 let result=native_skill::create(&json!({"name":name,"objective":s.text,"sourceRoot":s.source,"candidates":candidates,"links":links,"inferMatchingPorts":infer,"grant":grant}),cancel)?;
 if result["state"]!="native-computation-skill-created"{
  s.meaning=json!({"act":"native-computation-skill-proposal","composition":"portable-native-skill-construction/1","utteranceSource":s.source});s.answers=json!({"status":"native-computation-skill-binding-unresolved","candidate":result,"externalEffectsAuthorized":false});s.responses.push(json!({"text":"I established candidate source programs, but at least one requested link is ambiguous. Choose the exact producer port; no skill has been retained or executed."}));s.phase="done".into();s.blocker=Value::Null;s.pending=None;return Ok(true);
 }
 let cap=result["capsule"].clone();if let Some(old)=definition(s,&name)?{if old["digest"]!=cap["digest"]{return Err("E_REVISION: an existing skill name already identifies a different immutable capsule; choose a different name".into());}}
 if !s.discourse.is_object(){s.discourse=json!({});}if !s.discourse[CATALOG].is_object(){s.discourse[CATALOG]=json!({});}s.discourse[CATALOG][&name]=cap.clone();
 let source=serde_json::to_string_pretty(&cap).map_err(|e|e.to_string())?;let file=json!({"path":format!("native-skill-{name}.json"),"sha256":asterion_store::persistence::hash(source.as_bytes()),"source":source});
 let candidate=json!({"schema":"asterion.control.portable-native-skill-source/1","state":"native-skill-capsule-source-proposed","complete":true,"sourceRoot":s.source,"capsule":cap,"generatedFiles":[file],"externalEffectsAuthorized":false,"publicationAuthorized":false,"actualExecutionEstablished":false});
 let roots=cap["body"]["stages"].as_array().into_iter().flatten().filter_map(|s|s["sourceRoot"].as_str()).collect::<Vec<_>>();
 s.meaning=json!({"act":"construct-original-native-mechanism","composition":"portable-native-skill-construction/1","utteranceSource":s.source,"operandSources":roots,"skillDigest":cap["digest"]});s.answers=json!({"status":"original-native-source-constructed","candidate":candidate,"externalEffectsAuthorized":false,"publicationAuthorized":false});
 s.responses.push(json!({"text":format!("I retained the executable native skill {name} with {} source-program stages and {} typed dataflow links, and produced a portable capsule. Supply fresh inputs with ‘run native skill {name} with {{...}}’. Creation does not establish independent execution or authorize external effects.",cap["body"]["stages"].as_array().map(Vec::len).unwrap_or(0),cap["body"]["links"].as_array().map(Vec::len).unwrap_or(0))}));s.phase="done".into();s.pending=None;s.blocker=Value::Null;experience(s,"integration.native-computation-skill-creation",1,Some(true),Value::Null);Ok(true)
}
fn run(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{
 let original=s.text.trim();let lower=original.to_ascii_lowercase();let Some(rest)=lower.strip_prefix("run native skill ").or_else(||lower.strip_prefix("execute native skill ")).or_else(||lower.strip_prefix("run computation skill "))else{return Ok(false);};
 let Some(at)=rest.find(" with ")else{return Ok(false);};let name=rest[..at].trim().to_owned();let raw=original[lower.len()-rest.len()+at+6..].trim();let input:Value=serde_json::from_str(raw).map_err(|_|"E_TYPE: fresh native skill JSON inputs")?;
 let Some(cap)=definition(s,&name)?else{return Ok(false);};let id=digest("control.conversation.native-skill-request",&json!({"source":s.source,"capsule":cap["digest"],"inputs":input}))?;
 let request=format!("native-{}",&id[..32]);let r=native_skill::start(&json!({"requestId":request,"capsule":cap,"inputs":input,"grant":grant}),cancel)?;
 let roots=cap["body"]["stages"].as_array().into_iter().flatten().filter_map(|s|s["sourceRoot"].as_str()).chain(cap["body"]["creationSource"].as_str()).collect::<Vec<_>>();
 s.meaning=json!({"act":"run-native-computation-skill","composition":"portable-native-skill-execution/1","source":s.source,"utteranceSource":s.source,"skillDigest":cap["digest"],"operandSources":roots});s.answers=json!({"status":"native-computation-skill-running","skillName":name,"skillDigest":cap["digest"],"requestId":request,"externalEffectsAuthorized":false});s.pending=Some(r["checkpoint"].clone());s.phase="native-computation-skill-execution".into();s.blocker=Value::Null;s.responses.clear();s.response_meanings.clear();s.response_index=0;Ok(true)
}
pub(super) fn begin(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{if !s.meaning.is_null(){return Ok(false);}if run(s,grant,cancel)?{return Ok(true);}make(s,grant,cancel)}
pub(super) fn advance(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<(),String>{
 let held=crate::cognition::engineering::resident_bytes(&encode(s)?)?.saturating_mul(2);let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let Some(available)=memory.checked_sub(held).filter(|n|*n>0)else{s.blocker=json!({"kind":"memory","minimumMemoryBytes":held.saturating_add(1)});return Ok(());};
 let work=grant["work"].as_u64().unwrap_or(10000);let child=native_skill::resume(&json!({"checkpoint":s.pending.as_ref().ok_or("E_CONTINUATION: native skill cursor absent")?,"grant":{"steps":work.max(1),"memoryBytes":available}}),cancel)?;
 let used=child["stepsThisGrant"].as_u64().unwrap_or(0);if used>work.max(1){return Err("E_RESOURCE: native skill execution exceeded interaction grant".into());}experience(s,"integration.native-computation-skill-execution",used,match child["state"].as_str(){Some("completed")=>Some(true),Some("blocked")=>Some(false),_=>None},child["blocker"].clone());
 match child["state"].as_str(){Some("suspended")=>{s.pending=Some(child["checkpoint"].clone());s.blocker=child["blocker"].clone();crate::cognition::engineering::include_parent_memory(&mut s.blocker,held);},
 Some("completed")=>{s.answers["status"]=json!("native-computation-skill-executed");s.answers["execution"]=child.clone();let result=serde_json::to_string(&child["results"]).map_err(|e|e.to_string())?;let display=result.chars().take(12000).collect::<String>();s.responses.push(json!({"text":format!("I executed the exact retained native skill through all {} stages on the new inputs. Results: {}{}",child["stageReceipts"].as_array().map(Vec::len).unwrap_or(0),display,if result.chars().count()>12000{" … (the complete receipt is retained)"}else{""})}));s.phase="done".into();s.pending=None;s.blocker=Value::Null;},
 Some("blocked")=>{s.answers["status"]=json!("native-computation-skill-blocked");s.answers["execution"]=child;s.responses.push(json!({"text":"The native skill did not complete. Its actual stage blocker and completed stage receipts are retained; no result was fabricated."}));s.phase="done".into();s.pending=None;s.blocker=Value::Null;},_=>return Err("E_INVARIANT: native computation skill execution state".into())}Ok(())
}
pub(super) fn roots(s:&Interaction)->impl Iterator<Item=&str>{s.discourse[CATALOG].as_object().into_iter().flat_map(|m|m.values()).flat_map(|cap|cap["body"]["creationSource"].as_str().into_iter().chain(cap["body"]["stages"].as_array().into_iter().flatten().filter_map(|s|s["sourceRoot"].as_str())))}
pub(super) fn retract(s:&mut Interaction,removed:&BTreeSet<String>){if let Some(m)=s.discourse[CATALOG].as_object_mut(){m.retain(|_,cap|!cap["body"]["creationSource"].as_str().is_some_and(|p|removed.contains(p))&&!cap["body"]["stages"].as_array().into_iter().flatten().filter_map(|v|v["sourceRoot"].as_str()).any(|p|removed.contains(p)));}}
