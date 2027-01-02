//! Native constructive objectives are a normal conversational capability,
//! not a separate user-selected domain mode. The same source-derived
//! engineering candidate and its resumable prospectively checked program
//! are retained in the ordinary Chat task result.
use super::*;
#[path="original_construction_source_interface.rs"] mod source_interface;
const PROJECT_CATALOG:&str="originalConstructionProjectCatalog";
fn ordinal_project(i:usize)->String{let labels=["first project","second project","third project","fourth project","fifth project","sixth project","seventh project","eighth project"];labels.get(i).map(|v|v.to_string()).unwrap_or_else(||format!("project {}",i+1))}
fn projects(s:&Interaction)->Result<Value,String>{
 let mut rows=vec![];for (i,record) in s.discourse[PROJECT_CATALOG].as_array().into_iter().flatten().enumerate(){
  if record["digest"]!=digest("control.conversation.original-project",&record["body"])?{return Err("E_EVIDENCE: retained original construction project changed".into());}
  let aliases=record["body"]["contract"]["originalDomainLabel"].as_str().map(|s|vec![format!("{} project",s.to_lowercase())]).unwrap_or_default();
  rows.push(json!({"label":ordinal_project(i),"aliases":aliases,"candidate":record["body"]}));
 }Ok(json!(rows))
}
fn retain_project(s:&mut Interaction)->Result<(),String>{
 let c=&s.answers["candidate"];if c["complete"]!=true||!c["program"].is_object()||!c["prospectiveEvaluation"].is_array(){return Ok(());}
 let mut body=c.clone();if let Some(row)=body.as_object_mut(){for k in ["generatedFiles","interfaceCandidate","durableProject","architecture","prospectiveEvaluation"]{if matches!(k,"architecture"|"prospectiveEvaluation"){continue;}row.remove(k);}}
 let pin=digest("control.conversation.original-project",&body)?;
 if !s.discourse[PROJECT_CATALOG].is_array(){s.discourse[PROJECT_CATALOG]=json!([]);}
 let rows=s.discourse[PROJECT_CATALOG].as_array_mut().unwrap();
 if rows.iter().any(|r|r["body"]["sourceRoot"]==body["sourceRoot"]){return Ok(());}
 rows.push(json!({"body":body,"digest":pin}));Ok(())
}
const LAST_PROGRAM:&str="lastOriginalSourceProgram";
/// Resolve explicit source-target requests against the exact retained project,
/// not a language-specific task generator. Every target shares the same
/// native program and original behavior evidence; no code is executed here.
fn retarget(s:&mut Interaction,catalog:&Value,cancel:&AtomicBool)->Result<bool,String>{
 let text=s.text.trim().trim_end_matches(['.','!']).to_ascii_lowercase();
 let text=text.strip_prefix("please ").unwrap_or(&text);
 let Some((verb,rest))=text.split_once(' ')else{return Ok(false);};
 if !matches!(verb,"convert"|"port"|"emit"|"generate"|"rewrite"|"implement"|"code"|"write"){return Ok(false);}
 let Some((reference,suffix))=rest.rsplit_once(" to ").or_else(||rest.rsplit_once(" in ")).or_else(||rest.rsplit_once(" using "))else{return Ok(false);};
 let reference=reference.strip_prefix("the ").unwrap_or(reference).trim();
 let targets=if matches!(suffix,"all supported languages"|"all available languages"){crate::cognition::engineering::source_targets().to_vec()}
    else{let normalized=suffix.replace(", and ",",").replace(" and ",",");let mut out=vec![];
        for name in normalized.split(','){let Some(target)=crate::cognition::engineering::source_target(name)else{return Ok(false);};if !out.contains(&target){out.push(target);}}
        out};
 if targets.is_empty(){return Ok(false);}
 let last=s.discourse.get(LAST_PROGRAM).filter(|r|r.is_object());
 let prior=if matches!(reference,"last project"|"latest project"|"this project"|"it"|"current project"){
    if let Some(record)=last{
        if record["digest"]!=digest("control.conversation.last-source-program",&record["body"])?{return Err("E_EVIDENCE: last source program changed".into());}
        &record["body"]
    }else{
        let root=&s.discourse["lastOriginalConstruction"]["sourceRoot"];
        let Some(row)=catalog.as_array().into_iter().flatten().find(|r|r["candidate"]["sourceRoot"]==*root)else{return Ok(false);};&row["candidate"]
    }
 }else{
    let owned=catalog.as_array().into_iter().flatten().filter(|r|r["label"]==reference||r["aliases"].as_array().is_some_and(|a|a.iter().any(|v|v==reference))).collect::<Vec<_>>();let [row]=owned.as_slice()else{return Ok(false);};&row["candidate"]
 };
 if prior["complete"]!=true||prior["publicationAuthorized"]!=false||prior["externalEffectsAuthorized"]!=false||!prior["program"].is_object(){return Ok(false);}
 let original_root=prior["sourceRoot"].clone();let original_mechanism=prior["mechanismDigest"].clone();let program=prior["program"].clone();
 let mut files=vec![];
 for target in &targets{
    if cancel.load(std::sync::atomic::Ordering::Acquire){return Err("E_CANCELLED: native source target emission".into());}
    let result=crate::cognition::engineering::execute_cancelable(&json!({"operation":"cognition.engineering.mechanism.emit","program":program,"language":target}),cancel)?;
    if result["nativeSourceLowered"]!=true||result["actualCompilationEstablished"]!=false||result["externalEffectsAuthorized"]!=false||result["publicationAuthorized"]!=false||result["programDigest"]!=digest("control.target-source-program",&program)?{return Err("E_EVIDENCE: native target emission mismatched original program".into());}
    for f in result["generatedFiles"].as_array().ok_or("E_ENGINEERING: native target output absent")?{
        let mut f=f.clone();let path=f["path"].as_str().ok_or("E_ENGINEERING: target path")?;
        if f["sha256"]!=asterion_store::persistence::hash(f["source"].as_str().ok_or("E_ENGINEERING: target source")?.as_bytes()){return Err("E_EVIDENCE: target source bytes changed".into());}
        f["path"]=json!(format!("{target}/{path}"));f["language"]=json!(target);files.push(f);
    }
 }
 let candidate=json!({"schema":"asterion.control.native-target-project/1","state":"native-target-project-source-proposed","complete":true,
    "originalObjective":s.text,"sourceRoot":s.source,"originalProgramSource":original_root,"originalMechanismDigest":original_mechanism,
    "mechanismDigest":digest("control.target-source-program",&program)?,"program":program,"targets":targets,"generatedFiles":files,
    "actualCompilationEstablished":false,"actualExecutionEstablished":false,"publicationAuthorized":false,"externalEffectsAuthorized":false});
 s.meaning=json!({"act":"construct-original-native-mechanism","composition":"retarget-exact-owned-program","utteranceSource":s.source,"originalProgramSource":original_root});
 s.answers=json!({"status":"original-native-source-constructed","candidate":candidate,"publicationAuthorized":false,"externalEffectsAuthorized":false,"objectiveComplete":false});
 s.responses.push(json!({"text":format!("I generated {} source files in {} from the exact retained project. Its original computational behavior is preserved in the source program; these new target files still require independent compilation and execution.",files.len(),targets.join(", "))}));
 s.phase="done".into();s.blocker=Value::Null;s.pending=None;
 experience(s,"engineering.original-program-retarget",targets.len()as u64,Some(true),Value::Null);Ok(true)
}
/// A surface can be constructed for any retained closed program with
/// original behavioral input evidence. Ordinary conversational project
/// references identify the exact owned program, not a per-domain template.
fn application(s:&mut Interaction,catalog:&Value,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{
 let text=s.text.trim().trim_end_matches(['.','!']).to_ascii_lowercase();
 let text=text.strip_prefix("please ").unwrap_or(&text);
 let Some((verb,rest))=text.split_once(' ')else{return Ok(false);};
 if !matches!(verb,"turn"|"convert"|"build"|"make"|"create"|"implement"|"generate"|"port"){return Ok(false);}
 let suffixes=[" into an android application"," into an android app"," as an android application"," as an android app"," to android"];
 let Some(reference)=suffixes.iter().find_map(|suffix|rest.strip_suffix(suffix))else{return Ok(false);};
 let reference=reference.strip_prefix("the ").unwrap_or(reference).trim();
 let prior=if matches!(reference,"last project"|"latest project"|"current project"|"this project"|"it"){
  let Some(record)=s.discourse.get(LAST_PROGRAM)else{return Ok(false);};
  if record["digest"]!=digest("control.conversation.last-source-program",&record["body"])?{return Err("E_EVIDENCE: last source program changed".into());}
  &record["body"]
 }else{
  let owned=catalog.as_array().into_iter().flatten().filter(|r|r["label"]==reference||r["aliases"].as_array().is_some_and(|a|a.iter().any(|v|v==reference))).collect::<Vec<_>>();let [row]=owned.as_slice()else{return Ok(false);};&row["candidate"]
 };
 if prior["complete"]!=true||!prior["program"].is_object(){return Ok(false);}
 if !prior["prospectiveEvaluation"].is_array(){return Ok(false);}
 let mut result=crate::cognition::engineering::execute_cancelable(&json!({"operation":"cognition.engineering.program.application","candidate":prior,
    "programDigest":digest("control.target-source-program",&prior["program"])?,"grant":grant}),cancel)?;
 result["sourceRoot"]=json!(s.source);
 s.meaning=json!({"act":"construct-original-native-mechanism","composition":"compile-original-native-program-application","utteranceSource":s.source,"originalProgramSource":prior["sourceRoot"]});
 let source_ready=result["state"]=="native-program-android-source-proposed"&&result["complete"]==true;
 s.answers=json!({"status":if source_ready{"original-native-source-constructed"}else{"original-native-construction-unresolved"},"candidate":result,"publicationAuthorized":false,"externalEffectsAuthorized":false,"objectiveComplete":false});
 s.responses.push(json!({"text":if source_ready{format!("I generated an Android application around the exact original program, with {} source-inferred input sections, local persistence and background evaluation. Its source is ready for independent Android compilation and execution.",s.answers["candidate"]["interfacePlan"]["sections"].as_array().map_or(0,Vec::len))}else{"I could not establish the complete application source within the available resources.".into()}}));
 s.phase="done".into();s.blocker=Value::Null;s.pending=None;
 experience(s,"engineering.original-program-application",1,Some(source_ready),Value::Null);Ok(true)
}
/// Derive a reusable service around the exact owned program and its own
/// source input evidence, including background jobs and durable receipts.
fn service(s:&mut Interaction,catalog:&Value,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{
 let text=s.text.trim().trim_end_matches(['.','!']).to_ascii_lowercase();let Some((verb,rest))=text.split_once(' ')else{return Ok(false);};
 if !matches!(verb,"turn"|"convert"|"build"|"make"|"create"|"implement"|"generate"|"port"){return Ok(false);}
 let suffixes=[" into a network service"," into an http service"," into a web service"," as a network service"," as an http service"," as a web service"," into an asynchronous service"," as an asynchronous service"];
 let Some(reference)=suffixes.iter().find_map(|suffix|rest.strip_suffix(suffix))else{return Ok(false);};let reference=reference.strip_prefix("the ").unwrap_or(reference).trim();
 let prior=if matches!(reference,"last project"|"latest project"|"current project"|"this project"|"it"){
  let Some(record)=s.discourse.get(LAST_PROGRAM)else{return Ok(false);};if record["digest"]!=digest("control.conversation.last-source-program",&record["body"])?{return Err("E_EVIDENCE: last source program changed".into());}&record["body"]
 }else{let rows=catalog.as_array().into_iter().flatten().filter(|r|r["label"]==reference||r["aliases"].as_array().is_some_and(|a|a.iter().any(|v|v==reference))).collect::<Vec<_>>();let [row]=rows.as_slice()else{return Ok(false);}; &row["candidate"]};
 if prior["complete"]!=true||!prior["program"].is_object()||!prior["prospectiveEvaluation"].is_array(){return Ok(false);}
 let mut candidate=crate::cognition::engineering::execute_cancelable(&json!({"operation":"cognition.engineering.program.service","candidate":prior,"programDigest":digest("control.target-source-program",&prior["program"])?,"grant":grant}),cancel)?;candidate["sourceRoot"]=json!(s.source);
 s.meaning=json!({"act":"construct-original-native-mechanism","composition":"compile-original-native-program-service","utteranceSource":s.source,"originalProgramSource":prior["sourceRoot"]});let complete=candidate["state"]=="native-program-service-source-proposed"&&candidate["complete"]==true;
 s.answers=json!({"status":if complete{"original-native-source-constructed"}else{"original-native-construction-unresolved"},"candidate":candidate,"publicationAuthorized":false,"externalEffectsAuthorized":false,"objectiveComplete":false});
 s.responses.push(json!({"text":if complete{"I generated a local network service around the exact retained project, including a derived input contract, asynchronous job execution and persistent request receipts. The generated source still requires independent execution verification; nothing was deployed."}else{"I could not complete a source-verified network service for this exact retained project."}}));s.phase="done".into();s.blocker=Value::Null;s.pending=None;experience(s,"engineering.original-program-network-service",1,Some(complete),Value::Null);Ok(true)
}

/// Execute the exact previously constructed project with new user-supplied
/// typed input. This is native resumable computation, not a shell launch,
/// publication, external action or replay of a prospective example.
fn run_owned(s:&mut Interaction,catalog:&Value,cancel:&AtomicBool)->Result<bool,String>{
 let original=s.text.trim();let lower=original.to_ascii_lowercase();let Some(rest)=lower.strip_prefix("run ").or_else(||lower.strip_prefix("execute ")).or_else(||lower.strip_prefix("calculate using "))else{return Ok(false);};
 let Some(at)=rest.find(" with ")else{return Ok(false);};let reference=rest[..at].trim().strip_prefix("the ").unwrap_or(rest[..at].trim());
 let raw=&original[lower.len()-rest.len()+at+6..];let input:Value=match serde_json::from_str(raw.trim()){Ok(v)=>v,Err(_)=>return Ok(false)};
 let prior=if matches!(reference,"last project"|"latest project"|"current project"|"this project"|"it"){
  let Some(record)=s.discourse.get(LAST_PROGRAM)else{return Ok(false);};if record["digest"]!=digest("control.conversation.last-source-program",&record["body"])?{return Err("E_EVIDENCE: last source program changed".into());}&record["body"]
 }else{let rows=catalog.as_array().into_iter().flatten().filter(|r|r["label"]==reference||r["aliases"].as_array().is_some_and(|a|a.iter().any(|v|v==reference))).collect::<Vec<_>>();let [row]=rows.as_slice()else{return Ok(false);}; &row["candidate"]};
 if cancel.load(std::sync::atomic::Ordering::Acquire){return Err("E_CANCELLED: native project execution".into());}
 if prior["complete"]!=true||!prior["program"].is_object()||!prior["prospectiveEvaluation"].is_array(){return Ok(false);}
 crate::cognition::engineering::validate_owned_execution(&prior["program"])?;
 let source=prior["sourceRoot"].clone();let program=prior["program"].clone();let pd=digest("control.target-source-program",&program)?;let input_pin=digest("control.conversation.execution-input",&input)?;
 let checkpoint=crate::cognition::continuation::start(&program,&input)?;
 s.meaning=json!({"act":"run-owned-native-program","composition":"exact-retained-program-execution/1","utteranceSource":s.source,"originalProgramSource":source,"programDigest":pd,"inputDigest":input_pin});
 s.answers=json!({"status":"owned-program-running","schema":"asterion.control.owned-program-execution/1","programSource":source,"programDigest":pd,"inputDigest":input_pin,"newOriginalInput":input,"sourceProjectReference":reference,"externalEffectsAuthorized":false,"publicationAuthorized":false});
 s.pending=Some(checkpoint);s.blocker=Value::Null;s.phase="original-native-program-execution".into();s.responses.clear();s.response_meanings.clear();s.response_index=0;Ok(true)
}
pub(super) fn advance_run(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<(),String>{
 if source_interface::advance(s,grant,cancel)?{return Ok(());}
 let held=crate::cognition::engineering::serialized_resident_bytes(s)?.saturating_mul(2);let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);
 let Some(available)=memory.checked_sub(held).filter(|v|*v>0)else{s.blocker=json!({"kind":"memory","minimumMemoryBytes":held.saturating_add(1)});return Ok(());};
 let cp=s.pending.as_ref().ok_or("E_CONTINUATION: owned program execution checkpoint absent")?;
 let work=grant["work"].as_u64().unwrap_or(10000);let child=crate::cognition::continuation::resume(cp,&json!({"steps":work.max(1),"memoryBytes":available}),cancel)?;
 let used=child["receipt"]["stepsThisGrant"].as_u64().ok_or("E_EVIDENCE: owned program execution work receipt")?;if used>work.max(1){return Err("E_RESOURCE: native execution exceeded grant".into());}
 experience(s,"engineering.owned-project-actual-execution",used,match child["state"].as_str(){Some("completed")=>Some(true),Some("blocked")=>Some(false),_=>None},child["blocker"].clone());
 match child["state"].as_str(){
  Some("suspended")=>{s.pending=Some(child["checkpoint"].clone());s.blocker=child["blocker"].clone();crate::cognition::engineering::include_parent_memory(&mut s.blocker,held);},
  Some("completed")=>{
   s.answers["status"]=json!("owned-program-executed");s.answers["actualResult"]=child["result"].clone();s.answers["nativeExecutionReceipt"]=child["receipt"].clone();s.answers["actualExecutionEstablished"]=json!(true);
   let result=serde_json::to_string(&child["result"]).map_err(|e|e.to_string())?;let display=if result.chars().count()>12000{let shortened=result.chars().take(12000).collect::<String>();format!("{shortened}… (Full native result retained in the execution receipt.)")}else{result};
   s.responses.push(json!({"text":format!("I ran the exact retained project on your new input. Result: {display}")}));s.phase="done".into();s.pending=None;s.blocker=Value::Null;
  },
  Some("blocked")=>{s.answers["status"]=json!("owned-program-execution-unresolved");s.answers["nativeExecutionReceipt"]=child["receipt"].clone();s.answers["executionBlocker"]=child["blocker"].clone();s.answers["actualExecutionEstablished"]=json!(false);s.responses.push(json!({"text":"The exact retained program could not complete on that input. Its execution blocker is retained; no result was invented."}));s.phase="done".into();s.pending=None;s.blocker=Value::Null;},
  _=>return Err("E_INVARIANT: owned program computation state".into())
 }Ok(())
}

pub(super) fn begin(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{
    if cancel.load(std::sync::atomic::Ordering::Acquire)||!s.objective_analysis_authorized||!s.meaning.is_null()||
        !s.source.strip_prefix("utterance:").or_else(||s.source.strip_prefix("transient:")).is_some_and(|id|id.len()==64&&id.bytes().all(|c|c.is_ascii_hexdigit())){return Ok(false);}
    let catalog=projects(s)?;
    if source_interface::begin(s,grant,cancel)?{return Ok(true);}
    if run_owned(s,&catalog,cancel)?{return Ok(true);}
    if service(s,&catalog,grant,cancel)?{return Ok(true);}
    if application(s,&catalog,grant,cancel)?{return Ok(true);}
    if retarget(s,&catalog,cancel)?{return Ok(true);}
    let record=&s.discourse[ACQUISITION];
    let grammar=if record.is_object()&&record["digest"]==digest("control.conversation.original-construction-acquisition",&record["body"])?{&record["body"]["grammar"]}else{&Value::Null};
    let conditional=if grammar.is_object()&&catalog.as_array().is_some_and(|v|v.len()>=2){crate::cognition::engineering::probe_conditional_project(&s.text,&s.source,&catalog,grammar)?}else{None};
    let protocol_planning=crate::cognition::engineering::probe_protocol_goal_planning(&s.text,&s.source,&catalog)?;
    let multi_skill_planning=crate::cognition::engineering::probe_multi_skill_planning(&s.text,&s.source,&catalog)?;
    let learned_state_planning=crate::cognition::engineering::probe_learned_state_planning(&s.text,&s.source,&catalog)?;
    let network_application=crate::cognition::engineering::probe_network_application(&s.text,&s.source,&catalog)?;
    let event_workspace=crate::cognition::engineering::probe_event_workspace(&s.text,&s.source,&catalog)?;
    let events=crate::cognition::engineering::probe_event_project(&s.text,&s.source,&catalog)?;
    let flow=crate::cognition::engineering::probe_project_dataflow(&s.text,&s.source,&catalog)?;
    // Existing source mechanisms contribute competing original contracts,
    // instead of the first matching branch ending construction discovery.
    let mut candidates=vec![];
    for (operation,contract) in [
        ("cognition.engineering.project.protocol-goal-planning",protocol_planning),
        ("cognition.engineering.project.multi-skill-goal-planning",multi_skill_planning),
        ("cognition.engineering.project.learned-state-goal-planning",learned_state_planning),
        ("cognition.engineering.project.network-application",network_application),
        ("cognition.engineering.project.event-workspace",event_workspace),
        ("cognition.engineering.project.events",events),
        ("cognition.engineering.project.dataflow",flow),
        ("cognition.engineering.mechanism.conditional_project",conditional),
    ]{if let Some(contract)=contract{candidates.push(json!({"operation":operation,"contract":contract}));}}
    if !candidates.iter().any(|r|r["contract"]["complete"]==true){
        if let Some(probe)=crate::cognition::engineering::probe_original_construction(&s.text,&s.source,grant["memoryBytes"].as_u64().unwrap_or(64<<20),cancel)?{candidates.push(probe);}
    }
    let mut admitted=candidates.iter().position(|v|v["contract"]["complete"]==true);
    if admitted.is_none(){
        let proposal=crate::cognition::engineering::probe_whole_project_intent_from_owned_contract(&s.text,&s.source,grant["memoryBytes"].as_u64().unwrap_or(64<<20),super::source_requested_operation::cached_contract_for_current_grant(s,grant["memoryBytes"].as_u64().unwrap_or(64<<20)),cancel)?;
        if let Some(proposal)=proposal{
            s.meaning=json!({"act":"construct-original-whole-project","utteranceSource":s.source,"originalObjectiveSha256":proposal["originalObjectiveSha256"],"originalObligationContract":proposal["originalObligationContract"]});
            s.answers=json!({"status":"original-whole-project-intent-review","wholeProjectIntent":proposal,"actualIncompleteOriginalConstructionCandidates":candidates,"publicationAuthorized":false,"externalEffectsAuthorized":false,"objectiveComplete":false});
            // A new, isolated source-only preview needs no repository or
            // device authority. Continue the exact original pure goal now;
            // preserve the separately reviewed Work route for source access,
            // host execution, publication, persistent artifact changes and
            // any effect or existing project inputs. Do not manufacture a
            // completed review or any independently authored acceptance.
            if s.evidence.is_empty()&&s.source_text_origin_offset==0&&proposal["sourceRoot"]==s.source&&proposal["directedConstructionSignal"]==true&&proposal["originalObjectiveSha256"]==asterion_store::persistence::hash(s.text.as_bytes()){
                s.answers["status"]=json!("original-whole-project-source-preview-in-progress");
                s.answers["operation"]=json!("cognition.engineering.project.solve_original_goal");
                s.phase="original-native-construction".into();s.blocker=Value::Null;s.pending=None;
                s.responses.clear();s.response_meanings.clear();s.response_index=0;
                experience(s,"engineering.original-whole-project-goal-intent",1,None,Value::Null);return Ok(true)
            }
            s.responses.push(json!({"text":"I identified an original software development objective. Review the exact project sources and operational scope to continue construction; nothing has been installed or published."}));
            s.phase="done".into();s.blocker=Value::Null;s.pending=None;
            experience(s,"engineering.original-whole-project-goal-intent",1,None,Value::Null);return Ok(true)
        }
        if candidates.is_empty(){return Ok(false);}admitted=Some(0);
    }
    let probe=candidates.remove(admitted.unwrap());
    let other_candidates=candidates.into_iter().filter(|v|v["contract"]["complete"]==true&&v["operation"]!=probe["operation"]).collect::<Vec<_>>();
    s.meaning=json!({"act":"construct-original-native-mechanism","utteranceSource":s.source,"originalObjectiveSha256":asterion_store::persistence::hash(s.text.as_bytes()),"contractDigest":digest("control.conversation.original-construction-contract",&probe["contract"])?});
    let candidate_frontier=json!({"originalSource":s.source,"originalObjectiveSha256":asterion_store::persistence::hash(s.text.as_bytes()),
        "alternatives":other_candidates,"attempts":[],"activeOperation":probe["operation"],"externalEffectsAuthorized":false});
    s.answers=json!({"status":"original-native-construction-admitted","contract":probe["contract"],"operation":probe["operation"],
        "actualOriginalConstructionFrontier":candidate_frontier,"publicationAuthorized":false,"externalEffectsAuthorized":false});
    s.responses.clear();s.response_meanings.clear();s.response_index=0;s.blocker=Value::Null;s.pending=None;
    if probe["contract"]["complete"]!=true{
        s.answers["status"]=json!("original-native-construction-unresolved");s.phase="done".into();
        s.responses.push(json!({"text":"I identified the original engineering objective, but its source-bound computational contract is incomplete or inconsistent. I have not generated a replacement for the unresolved requirements."}));
    }else{s.phase="original-native-construction".into();}
    experience(s,"engineering.original-construction-contract",1,None,Value::Null);Ok(true)
}
/// Re-open the alternative construction mechanism discovery using a new
/// physical quantum. A failed geometry/algorithm family must not be rerun
/// merely because discovering another family also needs a resource grant.
fn advance_alternative_discovery(s:&mut Interaction,grant:&Value,available:u64,cancel:&AtomicBool)->Result<(),String>{
 let frontier=&s.answers["actualOriginalConstructionFrontier"];
 if frontier["originalSource"]!=s.source||frontier["originalObjectiveSha256"]!=asterion_store::persistence::hash(s.text.as_bytes())||frontier["externalEffectsAuthorized"]!=false{return Err("E_INTEGRITY: original construction alternative scope changed".into());}
 let tried=frontier["attempts"].as_array().into_iter().flatten().filter_map(|r|r["operation"].as_str()).map(str::to_owned).collect::<BTreeSet<_>>();
 if tried.is_empty(){return Err("E_INTEGRITY: native alternative lacks original failed mechanism".into());}
 let next=match crate::cognition::engineering::probe_original_construction_excluding(&s.text,&s.source,available,cancel,&tried){
  Ok(candidate)=>candidate.filter(|r|r["contract"]["complete"]==true&&r["operation"].as_str().is_some_and(|op|!tried.contains(op))),
  Err(error)if error.starts_with("E_RESOURCE")=>{s.blocker=json!({"kind":"resource","detail":error,"actualOriginalFailedConstructionNotReexecuted":true});return Ok(());},
  Err(error)=>return Err(error),
 };
 let reserved=grant["work"].as_u64().unwrap_or(1).max(1);
 s.total_work=s.total_work.saturating_add(reserved);
 let mut frontier=std::mem::take(&mut s.answers["actualOriginalConstructionFrontier"]);
 let prior=std::mem::take(&mut s.answers["actualPriorIncompleteConstructionCandidate"]);
 frontier["actualAlternativeDiscoveryPhysicalWorkReserved"]=json!(reserved);
 if let Some(next)=next{
  frontier["activeOperation"]=next["operation"].clone();
  s.meaning["contractDigest"]=json!(digest("control.conversation.original-construction-contract",&next["contract"])?);
  s.answers=json!({"status":"original-native-construction-admitted","contract":next["contract"],"operation":next["operation"],"actualOriginalConstructionFrontier":frontier,"actualPriorIncompleteConstructionCandidate":prior,"publicationAuthorized":false,"externalEffectsAuthorized":false});
  s.blocker=Value::Null;s.pending=None;return Ok(());
 }
 s.answers=json!({"status":"original-native-construction-unresolved","candidate":prior,"actualOriginalConstructionFrontier":frontier,"publicationAuthorized":false,"externalEffectsAuthorized":false});
 s.responses.push(json!({"text":"No remaining distinct source construction mechanism established a complete contract for the original objective. I retained the earlier attempt and its unresolved scope."}));
 s.phase="done".into();s.blocker=Value::Null;Ok(())
}
/// Admit original learned source material into the existing whole-project
/// candidate portfolio. The numerical model originates the content; this
/// adapter only preserves exact code spans, source identity and transport
/// paths. There is no predetermined application family or operation grammar.
/// No code is executed here and no learned statement is requirement proof.
pub(super) fn learned_project_source_candidates(s:&Interaction,result:&Value,memory:u64,cancel:&AtomicBool)->Result<BTreeMap<String,Value>,String>{
 let intent=&s.answers["wholeProjectIntent"];let owner_sha=asterion_store::persistence::hash(s.text.as_bytes());let mut portfolio=BTreeMap::new();
 if !s.objective_analysis_authorized||intent["sourceRoot"]!=s.source||intent["originalObjective"]!=s.text||intent["originalObjectiveSha256"]!=owner_sha||intent["externalEffectsAuthorized"]!=false||intent["publicationAuthorized"]!=false||intent["productionActivationAuthorized"]!=false||result["candidateDecodingComplete"]!=true||result["frozenCheckpointSha256"]!=s.learned_dialogue["checkpointSha256"]||result["externalEffectsAuthorized"]!=false{return Ok(portfolio);}
 let ext=|language:&str|match language.to_ascii_lowercase().as_str(){"python"|"py"=>"py".into(),"rust"|"rs"=>"rs".into(),"javascript"|"js"=>"js".into(),"typescript"|"ts"=>"ts".into(),"kotlin"|"kt"=>"kt".into(),"c++"|"cpp"=>"cpp".into(),"c#"|"csharp"=>"cs".into(),"bash"|"shell"|"sh"=>"sh".into(),x if !x.is_empty()&&x.bytes().all(|b|b.is_ascii_alphanumeric())=>x.to_owned(),_=>"txt".into()};
 let safe_path=|path:&str|!path.is_empty()&&!path.starts_with('/')&&!path.contains('\\')&&!path.split('/').any(|p|p.is_empty()||p=="."||p=="..")&&!path.chars().any(|c|c.is_control());
 let mut retained=0u64;for alternative in result["actualCandidateAlternatives"].as_array().into_iter().flatten(){if cancel.load(std::sync::atomic::Ordering::Acquire){return Err("E_CANCELLED: native learned source proposal".into());}let Some(text)=alternative["candidateText"].as_str()else{continue;};if alternative["meaningOrFactualTruthEstablished"]!=false{continue;}let mut active:Option<(usize,String,Option<String>,String)>=None;let mut files=vec![];let mut identities=BTreeMap::new();let mut offset=0usize;
  for line in text.split_inclusive('\n'){let start=offset;offset+=line.len();let raw=line.trim_end_matches(['\r','\n']);let marker=raw.trim_start();
   if let Some((from,language,path,fence))=&active{if marker.trim_end()==fence.as_str(){let source=&text[*from..start];if !source.trim().is_empty(){let path_present=path.is_some();let relative=path.clone().unwrap_or_else(||format!("generated/source-{}.{}",files.len()+1,ext(language)));if !safe_path(&relative)||identities.contains_key(&relative){files.clear();identities.clear();break;}let pin=asterion_store::persistence::hash(source.as_bytes());let actual_extent=source.len()as u64+relative.len()as u64+512;retained=retained.saturating_add(actual_extent);if retained>memory/8{return Err("E_RESOURCE: native learned source candidate extent".into());}
      // Existing native format parsers can inspect exact learned source
      // without running it. Unsupported syntax remains a real unresolved
      // candidate dependency instead of becoming a new bespoke generator.
      let suffix=relative.rsplit('.').next().unwrap_or("");let syntax=match suffix{"py"=>match crate::cognition::engineering::execute_cancelable(&json!({"operation":"cognition.engineering.python.parse","source":source,"grant":{"memoryBytes":memory/4}}),cancel){Ok(v)=>json!({"actualSyntaxParsed":v["state"]=="parsed","actualSourceSha256":v["sourceSha256"],"actualAmbientCodeExecuted":false}),Err(e)if e.starts_with("E_CANCELLED")=>return Err(e),Err(e)=>json!({"actualSyntaxParsed":false,"actualSyntaxDiagnostic":e})},"rs"=>match syn::parse_file(source){Ok(_)=>json!({"actualSyntaxParsed":true,"actualSourceSha256":pin,"actualAmbientCodeExecuted":false}),Err(e)=>json!({"actualSyntaxParsed":false,"actualSyntaxDiagnostic":e.to_string()})},"json"=>match serde_json::from_str::<Value>(source){Ok(_)=>json!({"actualSyntaxParsed":true,"actualSourceSha256":pin,"actualAmbientCodeExecuted":false}),Err(e)=>json!({"actualSyntaxParsed":false,"actualSyntaxDiagnostic":e.to_string()})},_=>json!({"actualSyntaxQualificationNotYetEstablished":true,"actualAmbientCodeExecuted":false})};
      identities.insert(relative.clone(),pin.clone());files.push(json!({"path":relative,"source":source,"sha256":pin,"actualLearnedCandidateByteSpan":[from,start],"actualModelDeclaredLanguage":language,"actualModelDeclaredArtifactPath":path_present,"actualTransportPathNotModelAuthored":!path_present,"actualNativeSourceSyntax":syntax}));}active=None;}continue;}
   let Some(rest)=marker.strip_prefix("```")else{continue;};let ticks=marker.as_bytes().iter().take_while(|&&v|v==b'`').count();if ticks<3{continue;}let header=if ticks==3{rest}else{&marker[ticks..]};let mut fields=header.split_whitespace();let language=fields.next().unwrap_or("").to_owned();let explicit=fields.next().and_then(|v|v.strip_prefix("path=").or_else(||v.strip_prefix("file=")).or(Some(v))).filter(|v|v.contains('.')||v.contains('/')).map(str::to_owned);active=Some((offset,language,explicit,marker[..ticks].to_owned()));
  }
  // Markdown is a transport option, not an intelligence or source admission
  // prerequisite. If the learned response is itself original source, the
  // exact complete native parser can establish a candidate without requiring
  // the model to know the artifact convention. Competing source formats are
  // retained separately, and no inferred language is asserted as meaning.
  if files.is_empty()&&active.is_none()&&!text.trim().is_empty(){let source=text;let pin=asterion_store::persistence::hash(source.as_bytes());let mut raw_candidates=Vec::new();
   match crate::cognition::engineering::execute_cancelable(&json!({"operation":"cognition.engineering.python.parse","source":source,"grant":{"memoryBytes":memory/4}}),cancel){Ok(parsed)if parsed["state"]=="parsed"&&parsed["sourceSha256"]==pin&&parsed["ambientCodeExecuted"]==false&&parsed["syntax"]["body"].as_array().is_some_and(|v|!v.is_empty())=>raw_candidates.push(("python","py")),Err(e)if e.starts_with("E_CANCELLED")=>return Err(e),_=>{}}
   if syn::parse_file(source).is_ok_and(|syntax|!syntax.items.is_empty()){raw_candidates.push(("rust","rs"));}
   for(language,suffix)in raw_candidates{let relative=format!("generated/source-1.{suffix}");let extent=(source.len()+relative.len()+512)as u64;retained=retained.saturating_add(extent);if retained>memory/8{return Err("E_RESOURCE: native learned raw source candidate extent".into());}let raw_identity=BTreeMap::from([(relative.clone(),pin.clone())]);let identity=digest("control.conversation.isolated-project-source-preview",&json!(raw_identity))?;let candidate=json!({"schema":"asterion.control.isolated-original-project-source-preview/1","originalObjective":s.text,"originalObjectiveSha256":owner_sha,"sourceRoot":s.source,"actualSourceArtifactDigest":identity,"generatedFiles":[{"path":relative,"source":source,"sha256":pin,"actualLearnedCandidateByteSpan":[0,source.len()],"actualModelDeclaredLanguage":null,"actualNativeCompilerInferredSourceFormat":language,"actualModelDeclaredArtifactPath":false,"actualTransportPathNotModelAuthored":true,"actualNativeSourceSyntax":{"actualSyntaxParsed":true,"actualSourceSha256":pin,"actualAmbientCodeExecuted":false}}],"actualNativeLearnedProposalSourceSha256":pin,"actualNativeModelCheckpointSha256":result["frozenCheckpointSha256"],"actualOriginalSourceOriginatedByNativeGeneration":true,"actualNativeProjectPreviewOnly":true,"complete":false,"actualIndependentWholeObjectiveFulfillmentEstablished":false,"actualOriginalRequirementsIndependentlyVerified":false,"actualExternalExecutionEstablished":false,"publicationAuthorized":false,"externalEffectsAuthorized":false,"productionActivationAuthorized":false});portfolio.entry(identity).or_insert(candidate);}
  }
  if !files.is_empty(){let identity=digest("control.conversation.isolated-project-source-preview",&json!(identities))?;let candidate=json!({"schema":"asterion.control.isolated-original-project-source-preview/1","originalObjective":s.text,"originalObjectiveSha256":owner_sha,"sourceRoot":s.source,"actualSourceArtifactDigest":identity,"generatedFiles":files,"actualNativeLearnedProposalSourceSha256":asterion_store::persistence::hash(text.as_bytes()),"actualNativeModelCheckpointSha256":result["frozenCheckpointSha256"],"actualOriginalSourceOriginatedByNativeGeneration":true,"actualNativeProjectPreviewOnly":true,"complete":false,"actualIndependentWholeObjectiveFulfillmentEstablished":false,"actualOriginalRequirementsIndependentlyVerified":false,"actualExternalExecutionEstablished":false,"publicationAuthorized":false,"externalEffectsAuthorized":false,"productionActivationAuthorized":false});portfolio.entry(identity).or_insert(candidate);}
 }
 Ok(portfolio)
}
/// Unique typed matching of original actual values to native source formals.
/// Exact names are evidence when available, not a prerequisite. Competing
/// assignments remain visible rather than using source order as semantics.
fn bind_learned_original_input(formals:&Value,projection:&Value,input:&Value,work:&mut u64)->Result<(Option<Value>,Value),String>{
 let Some(formals)=formals.as_array()else{return Ok((None,Value::Null));};let Some(values)=input.as_object()else{return Ok((None,Value::Null));};let n=formals.len();if n!=values.len(){return Ok((None,json!({"actualOriginalInputArityUnresolved":true})));}let keys=values.keys().cloned().collect::<Vec<_>>();let names=formals.iter().map(|v|v.as_str().or_else(||v["name"].as_str()).map(str::to_owned)).collect::<Option<Vec<_>>>().ok_or("E_SCOPE: native learned source formal declaration")?;
 let field_shapes=projection["shape"]["fields"].as_object();let mut edges=Vec::with_capacity(n);
 for name in &names{let shape=field_shapes.and_then(|m|m.get(name));let mut row=vec![];for(i,key)in keys.iter().enumerate(){if *work==0{return Ok((None,json!({"actualOriginalTypedRoleSearchDeferred":true})));}*work-=1;let compatible=if let Some(shape)=shape{control_source_compiler::value_projection::matches_value_shape(shape,&values[key]).unwrap_or(false)}else{true};if compatible{row.push(i);}}if let Some(exact)=row.iter().copied().find(|&i|keys[i]==*name){row=vec![exact];}edges.push(row);}
 fn augment(i:usize,edges:&[Vec<usize>],owners:&mut[Option<usize>],seen:&mut[bool],forbidden:Option<(usize,usize)>,work:&mut u64)->Option<bool>{for &j in &edges[i]{if *work==0{return None;}*work-=1;if forbidden==Some((i,j))||seen[j]{continue;}seen[j]=true;if owners[j].is_none()||augment(owners[j]?,edges,owners,seen,forbidden,work)?{owners[j]=Some(i);return Some(true);}}Some(false)}
 fn matching(edges:&[Vec<usize>],forbidden:Option<(usize,usize)>,work:&mut u64)->Option<Option<Vec<usize>>>{let n=edges.len();let mut owners=vec![None;n];for i in 0..n{if !augment(i,edges,&mut owners,&mut vec![false;n],forbidden,work)?{return Some(None);}}let mut result=vec![0;n];for(j,i)in owners.into_iter().enumerate(){result[i?]=j;}Some(Some(result))}
 let chosen=match matching(&edges,None,work){None=>return Ok((None,json!({"actualOriginalTypedRoleSearchDeferred":true}))),Some(None)=>return Ok((None,json!({"actualOriginalTypedBindingUnresolved":true,"actualOriginalFormalCandidates":names.iter().zip(&edges).map(|(n,e)|json!({"formal":n,"originalInputCandidates":e.iter().map(|&i|&keys[i]).collect::<Vec<_>>() })).collect::<Vec<_>>()}))),Some(Some(chosen))=>chosen};
 for(i,&j)in chosen.iter().enumerate(){match matching(&edges,Some((i,j)),work){Some(None)=>{},Some(Some(_))=>return Ok((None,json!({"actualCompetingTypedInputBindingsRemain":true,"actualOriginalInputRoleBindingEstablished":false}))),None=>return Ok((None,json!({"actualOriginalTypedRoleSearchDeferred":true})))}}
 let mut bound=serde_json::Map::new();let mut bindings=vec![];for(i,&j)in chosen.iter().enumerate(){bound.insert(names[i].clone(),values[&keys[j]].clone());bindings.push(json!({"actualOriginalOwnerInputRole":keys[j],"actualSourceFormalRole":names[i],"actualExactRoleSpellingMatched":keys[j]==names[i]}));}Ok((Some(Value::Object(bound)),json!({"actualUniqueTypedOriginalInputBinding":true,"actualRoleBindings":bindings,"actualMeaningOrOutcomeEstablishedByBinding":false})))
}
/// Reconstruct the exact generated artifact inventory, not a guessed
/// repository from source snippets. Every file's digest and the portfolio
/// artifact digest must match before any closed computation is admitted.
fn learned_artifact_identity(candidate:&Value)->Result<BTreeMap<String,String>,String>{
 let files=candidate["generatedFiles"].as_array().filter(|v|!v.is_empty()).ok_or("E_INTEGRITY: native learned source artifact inventory")?;
 let mut pins=BTreeMap::new();for file in files{
  let path=file["path"].as_str().ok_or("E_INTEGRITY: native learned source file path")?;
  let source=file["source"].as_str().ok_or("E_INTEGRITY: native learned source file bytes")?;
  let pin=asterion_store::persistence::hash(source.as_bytes());
  if file["sha256"]!=pin||pins.insert(path.to_owned(),pin).is_some(){return Err("E_INTEGRITY: native learned source artifact inventory changed".into());}
 }
 if candidate["actualSourceArtifactDigest"]!=digest("control.conversation.isolated-project-source-preview",&json!(pins))?{return Err("E_INTEGRITY: native learned source artifact identity changed".into());}
 Ok(pins)
}
/// A linked result is evidence only for the precise original source units
/// and reached closure. Unknown/missing path declarations are not invented
/// and no compiler, external process or source publication is authorized.
pub(super) fn linked_learned_observation_matches(candidate:&Value,observation:&Value)->bool{
 let Some(link)=observation.get("actualNativeLinkedArtifactEvidence")else{return true;};
 let Ok(pins)=learned_artifact_identity(candidate)else{return false;};
 let Some(units)=link["sourceUnits"].as_array()else{return false;};let Some(closure)=link["sourceClosure"].as_array()else{return false;};
 if link["actualSourceArtifactDigest"]!=candidate["actualSourceArtifactDigest"]||link["ambientModuleCodeExecuted"]!=false||link["publicationAuthorized"]!=false||link["externalEffectsAuthorized"]!=false||!link["snapshotDigest"].is_string()||!link["closureDigest"].is_string()||units.len()!=pins.len()||closure.is_empty(){return false;}
 let matching=|row:&Value|row["path"].as_str().and_then(|path|pins.get(path)).is_some_and(|pin|row["sourceSha256"]==*pin);
 let unit_paths=units.iter().filter_map(|row|row["path"].as_str()).collect::<BTreeSet<_>>();
 let closure_paths=closure.iter().filter_map(|row|row["path"].as_str()).collect::<BTreeSet<_>>();
 if unit_paths.len()!=pins.len()||closure_paths.len()!=closure.len()||!units.iter().all(matching)||!closure.iter().all(matching){return false;}
 // Only real named model-originated files may establish inter-file meaning;
 // synthesized transport names are not evidence of module ownership.
 let Some(files)=candidate["generatedFiles"].as_array()else{return false;};
 closure.iter().all(|row|files.iter().any(|file|file["path"]==row["path"]&&file["actualModelDeclaredArtifactPath"]==true))&&closure.iter().any(|row|row["path"]==observation["actualOriginalSourcePath"]&&row["sourceSha256"]==observation["actualOriginalSourceSha256"])
}
/// Compile an arbitrary model-originated source artifact through the same
/// closed native source compiler and resumable program engine as ordinary
/// computation. Entry alternatives are discovered from syntax, not from an
/// anticipated problem or operation name. Only actual owner-supplied values
/// and existing physical grants can produce an execution observation.
/// Neither a successful import nor a locally returned value proves that the
/// original objective was satisfied. Retain all contrary outcomes for the
/// common executive and later source revision.
fn observe_learned_closed_programs(s:&mut Interaction,candidate:&mut Value,grant:&Value,cancel:&AtomicBool)->Result<Option<Value>,String>{
 let owner_sha=asterion_store::persistence::hash(s.text.as_bytes());if candidate["originalObjectiveSha256"]!=owner_sha||candidate["sourceRoot"]!=s.source||candidate["actualOriginalSourceOriginatedByNativeGeneration"]!=true||candidate["externalEffectsAuthorized"]!=false||candidate["publicationAuthorized"]!=false{return Ok(None);}
 if candidate["actualNativeLearnedClosedProgramObservationComplete"]==true{return Ok(None);}
 let input=crate::cognition::goal_workflow_discovery::original_structured_literal_tail(&s.text).map(|(_,v)|v).filter(Value::is_object);
 let scope=digest("control.learned.original-source-observation-scope",&json!([s.source,owner_sha,candidate["actualSourceArtifactDigest"],input]))?;
 let total=grant["work"].as_u64().unwrap_or(0);let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let mut spent=0u64;
 let mut observations=candidate["actualNativeLearnedClosedProgramObservations"].as_array().cloned().unwrap_or_default();
 let mut cursor=candidate["actualNativeLearnedClosedProgramCursor"].clone();
 if cursor.is_null(){
  // Old serialized interactions may contain an observed result without an
  // exact remaining frontier. Preserve it as predecessor evidence, rather
  // than guessing which declarations or program frames were skipped.
  if !observations.is_empty(){candidate["actualLegacyClosedProgramObservations"]=json!(observations);observations=Vec::new();}
  cursor=json!({"schema":"asterion.control.native-learned-source-observation-cursor/1","scope":scope,"file":0,"entries":null,"entry":0,"pending":null,"vm":null,"bindingMinimumWork":0});
 }
 if cursor["schema"]!="asterion.control.native-learned-source-observation-cursor/1"||cursor["scope"]!=scope{return Err("E_INTEGRITY: exact native learned source observation continuation changed".into());}
 // The physical grant cannot turn a viable candidate into a terminal
 // failure. Persist each admitted source declaration and the exact native
 // execution checkpoint; already completed file/entry observations survive.
 macro_rules! suspend {($blocker:expr)=>{{
  s.total_work=s.total_work.saturating_add(spent);candidate["actualNativeLearnedClosedProgramObservations"]=json!(observations);
  candidate["actualObservedPureProgramWork"]=json!(candidate["actualObservedPureProgramWork"].as_u64().unwrap_or(0).saturating_add(spent));
  candidate["actualOriginalOwnerInputAvailable"]=json!(input.is_some());candidate["actualNativeLearnedClosedProgramCursor"]=cursor;
  candidate["actualNativeLearnedClosedProgramObservationComplete"]=json!(false);return Ok(Some($blocker));
 }};}
 let files=candidate["generatedFiles"].as_array().ok_or("E_INTEGRITY: native learned source artifact inventory")?;
 let artifact_pins=learned_artifact_identity(candidate)?;
 let artifact_extent=files.iter().fold(0u64,|size,f|size.saturating_add(f["source"].as_str().map_or(0,|v|v.len()as u64)));
 loop{
  if cancel.load(std::sync::atomic::Ordering::Acquire){return Err("E_CANCELLED: native learned closed source candidate compilation".into());}
  let at=cursor["file"].as_u64().ok_or("E_INTEGRITY: native learned source file cursor")? as usize;if at>files.len(){return Err("E_INTEGRITY: native learned source file cursor extent".into());}if at==files.len(){break;}
  let file=&files[at];let(Some(path),Some(source),Some(pin))=(file["path"].as_str(),file["source"].as_str(),file["sha256"].as_str())else{return Err("E_INTEGRITY: native learned source file identity".into());};if asterion_store::persistence::hash(source.as_bytes())!=pin{return Err("E_INTEGRITY: native learned source file bytes changed".into());}
  let advance_file=|v:&mut Value|{v["file"]=json!(at+1);v["entries"]=Value::Null;v["entry"]=json!(0);v["pending"]=Value::Null;v["vm"]=Value::Null;v["bindingMinimumWork"]=json!(0);};
  if cursor["entries"].is_null(){
   let parsing_extent=(source.len()as u64).saturating_mul(4).saturating_add(1);if parsing_extent>total.saturating_sub(spent){suspend!(json!({"kind":"renewable-work-grant","minimumWork":parsing_extent,"actualOriginalLearnedSourceFileObservationPending":true}));}spent+=parsing_extent;
   let (operation,entries)=if path.ends_with(".py"){
    let parsed=match crate::cognition::engineering::execute_cancelable(&json!({"operation":"cognition.engineering.python.parse","source":source,"grant":{"memoryBytes":memory/4}}),cancel){Ok(v)=>v,Err(e)if e.starts_with("E_CANCELLED")=>return Err(e),Err(e)if e.starts_with("E_RESOURCE")=>{suspend!(json!({"kind":"resource","detail":e,"actualOriginalLearnedSourceFileObservationPending":true}));},Err(e)=>{observations.push(json!({"actualOriginalSourcePath":path,"actualOriginalSourceSha256":pin,"actualOriginalSourceSyntaxDiagnostic":e,"actualSyntaxDiagnosticIsPhysicalOrRepresentationBoundary":e.starts_with("E_LIMIT")||e.starts_with("E_UNSUPPORTED"),"actualExecutionEstablished":false}));advance_file(&mut cursor);continue;}};
    if parsed["state"]!="parsed"||parsed["sourceSha256"]!=pin||parsed["ambientCodeExecuted"]!=false{return Err("E_INTEGRITY: native learned source parse identity".into());}
    ("cognition.engineering.python.import",parsed["syntax"]["body"].as_array().into_iter().flatten().filter(|v|matches!(v["_type"].as_str(),Some("FunctionDef"|"AsyncFunctionDef"))).filter_map(|v|v["name"].as_str().map(str::to_owned)).collect::<BTreeSet<_>>())
   }else if path.ends_with(".rs"){
    let syntax=match syn::parse_file(source){Ok(v)=>v,Err(e)=>{observations.push(json!({"actualOriginalSourcePath":path,"actualOriginalSourceSha256":pin,"actualOriginalSourceSyntaxDiagnostic":e.to_string(),"actualSyntaxDiagnosticIsPhysicalOrRepresentationBoundary":false,"actualExecutionEstablished":false}));advance_file(&mut cursor);continue;}};
    ("cognition.engineering.rust.import",syntax.items.into_iter().filter_map(|item|if let syn::Item::Fn(f)=item{Some(f.sig.ident.to_string())}else{None}).collect::<BTreeSet<_>>())
   }else{observations.push(json!({"actualOriginalSourcePath":path,"actualOriginalSourceSha256":pin,"actualExternalLanguageCompilerStillRequired":true,"actualExecutionEstablished":false}));advance_file(&mut cursor);continue;};
   if entries.is_empty(){observations.push(json!({"actualOriginalSourcePath":path,"actualOriginalSourceSha256":pin,"actualNoClosedCallableDeclarationFound":true,"actualExecutionEstablished":false}));advance_file(&mut cursor);continue;}
   cursor["entries"]=json!(entries);cursor["operation"]=json!(operation);cursor["entry"]=json!(0);
  }
  let entries=cursor["entries"].as_array().ok_or("E_INTEGRITY: native learned source declarations")?;let index=cursor["entry"].as_u64().ok_or("E_INTEGRITY: native learned declaration cursor")? as usize;
  if index>entries.len(){return Err("E_INTEGRITY: native learned declaration extent".into());}if index==entries.len(){advance_file(&mut cursor);continue;}
  let entry=entries[index].as_str().ok_or("E_INTEGRITY: native learned source declaration")?.to_owned();
  let advance_entry=|v:&mut Value|{v["entry"]=json!(index+1);v["pending"]=Value::Null;v["vm"]=Value::Null;v["bindingMinimumWork"]=json!(0);};
  if cursor["pending"].is_null(){
   let operation=cursor["operation"].as_str().filter(|op|matches!(*op,"cognition.engineering.python.import"|"cognition.engineering.rust.import")).ok_or("E_INTEGRITY: native learned source importer")?;
   // A named entry in a multi-file artifact must see its original peer
   // sources. Previously every function imported in isolation, losing
   // valid imported calls, globals and shared declarations before the
   // ordinary executive could observe or revise the generated artifact.
   let linked=file["actualModelDeclaredArtifactPath"]==true&&files.iter().any(|peer|peer["path"]!=path&&peer["actualModelDeclaredArtifactPath"]==true&&peer["path"].as_str().is_some_and(|p|if operation=="cognition.engineering.python.import"{p.ends_with(".py")||p.ends_with(".pyw")}else{p.ends_with(".rs")}));
   let charge=(if linked{artifact_extent}else{source.len()as u64}).saturating_mul(4).saturating_add(1);if charge>total.saturating_sub(spent){suspend!(json!({"kind":"renewable-work-grant","minimumWork":charge,"actualOriginalLearnedSourceDeclarationPending":true}));}spent+=charge;
   let request=if linked{
    let language=if operation=="cognition.engineering.python.import"{"python"}else{"rust"};
    let source_units=files.iter().map(|f|json!({"path":f["path"],"source":f["source"],"sha256":f["sha256"]})).collect::<Vec<_>>();
    json!({"operation":"cognition.engineering.repository.import","snapshot":{"repositoryId":format!("native-learned-artifact:{}",s.source),"revision":candidate["actualSourceArtifactDigest"],"files":source_units},"entry":{"language":language,"path":path,"symbol":entry},"grant":{"memoryBytes":memory/4}})
   }else{json!({"operation":operation,"source":source,"sourcePath":path,"entry":entry,"grant":{"memoryBytes":memory/4}})};
   let imported=match crate::cognition::engineering::execute_cancelable(&request,cancel){Ok(v)=>v,Err(e)if e.starts_with("E_CANCELLED")=>return Err(e),Err(e)if e.starts_with("E_RESOURCE")=>{suspend!(json!({"kind":"resource","detail":e,"actualOriginalLearnedSourceDeclarationPending":true}));},Err(e)=>{observations.push(json!({"actualOriginalSourcePath":path,"actualOriginalSourceSha256":pin,"actualOriginalCallableName":entry,"actualNativeRepresentationUnresolved":e,"actualNativeLinkedArtifactAttempt":linked,"actualExternalLanguageCompilerStillRequired":true,"actualOriginalSourceDefectNotEstablishedByInternalImport":true,"actualExecutionEstablished":false}));advance_entry(&mut cursor);continue;}};
   if imported["state"]!=(if linked{"linked"}else{"imported"}){observations.push(json!({"actualOriginalSourcePath":path,"actualOriginalSourceSha256":pin,"actualOriginalCallableName":entry,"actualNativeRepresentationUnresolved":imported["state"],"actualNativeLinkedArtifactAttempt":linked,"actualExternalLanguageCompilerStillRequired":true,"actualOriginalSourceDefectNotEstablishedByInternalImport":true,"actualExecutionEstablished":false}));advance_entry(&mut cursor);continue;}
   let binding=if linked{&imported["originalEntryBinding"]}else{&imported["binding"]};
   if binding["sourceSha256"]!=pin||binding["entry"]!=entry||!imported["program"].is_object(){return Err("E_INTEGRITY: native learned source import identity".into());}
   let mut observation=json!({"actualOriginalSourcePath":path,"actualOriginalSourceSha256":pin,"actualOriginalCallableName":entry,"actualSourceDerivedExecutableProgram":imported["program"],"actualNativeSourceBinding":binding,"actualClosedProgramImportEstablished":true,"actualExecutionEstablished":false,"actualOriginalObjectiveFulfillmentEstablished":false,"externalEffectsAuthorized":false});
   if linked{
    if imported["repositoryId"]!=request["snapshot"]["repositoryId"]||imported["revision"]!=candidate["actualSourceArtifactDigest"]||imported["entry"]!=request["entry"]||imported["ambientModuleCodeExecuted"]!=false||imported["publicationAuthorized"]!=false||binding["sourcePath"]!=path||imported["providedSourceUnits"].as_u64()!=Some(artifact_pins.len()as u64){return Err("E_INTEGRITY: native learned linked source receipt changed".into());}
    observation["actualNativeLinkedArtifactEvidence"]=json!({"actualSourceArtifactDigest":candidate["actualSourceArtifactDigest"],"sourceUnits":imported["sourceUnits"],"sourceClosure":imported["sourceClosure"],"snapshotDigest":imported["snapshotDigest"],"closureDigest":imported["closureDigest"],"ambientModuleCodeExecuted":false,"publicationAuthorized":false,"externalEffectsAuthorized":false});
    if imported["sourceClosure"].as_array().is_some_and(|closure|closure.iter().any(|row|files.iter().any(|f|f["path"]==row["path"]&&f["actualModelDeclaredArtifactPath"]!=true))){observations.push(json!({"actualOriginalSourcePath":path,"actualOriginalSourceSha256":pin,"actualOriginalCallableName":entry,"actualNativeRepresentationUnresolved":"original dependency module path was not supplied by native generation","actualNativeLinkedArtifactAttempt":true,"actualExternalLanguageCompilerStillRequired":true,"actualOriginalSourceDefectNotEstablishedByInternalImport":true,"actualExecutionEstablished":false}));advance_entry(&mut cursor);continue;}
    if !linked_learned_observation_matches(candidate,&observation){return Err("E_INTEGRITY: native learned linked source closure changed".into());}
   }
   if let Err(e)=crate::cognition::engineering::validate_owned_execution(&observation["actualSourceDerivedExecutableProgram"]){observation["actualPureExecutionUnresolved"]=json!(e);observations.push(observation);advance_entry(&mut cursor);continue;}
   cursor["pending"]=observation;
  }
  let mut observation=cursor["pending"].clone();if observation["actualOriginalSourceSha256"]!=pin||observation["actualOriginalCallableName"]!=entry||observation["externalEffectsAuthorized"]!=false||!linked_learned_observation_matches(candidate,&observation){return Err("E_INTEGRITY: retained native learned source declaration changed".into());}
  let binding=&observation["actualNativeSourceBinding"];let no_arguments=json!({});let actual_input=input.as_ref().or_else(||binding["parameters"].as_array().is_some_and(Vec::is_empty).then_some(&no_arguments));
  let Some(actual_input)=actual_input else{observations.push(observation);advance_entry(&mut cursor);continue;};
  if cursor["vm"].is_null(){
   let remaining=total.saturating_sub(spent);let minimum=cursor["bindingMinimumWork"].as_u64().unwrap_or(0);if remaining<minimum||remaining==0{suspend!(json!({"kind":"renewable-work-grant","minimumWork":minimum.max(1),"actualOriginalLearnedInputBindingPending":true}));}
   let mut work=remaining;let(bound,roles)=bind_learned_original_input(&binding["parameters"],&binding["inputProjection"],actual_input,&mut work)?;spent=spent.saturating_add(remaining-work);
   if roles["actualOriginalTypedRoleSearchDeferred"]==true{let next=remaining.saturating_mul(2).max(remaining.saturating_add(1));cursor["bindingMinimumWork"]=json!(next);suspend!(json!({"kind":"renewable-work-grant","minimumWork":next,"actualOriginalLearnedInputBindingPending":true}));}
   let zero_arguments=binding["parameters"].as_array().is_some_and(Vec::is_empty);observation["actualOriginalInputRoleAlternatives"]=roles;let Some(bound)=bound else{observations.push(observation);advance_entry(&mut cursor);continue;};
   observation["actualOriginalExecutionInputSha256"]=json!(digest("control.native-learned-owned-source-input",actual_input)?);observation["actualSourceDeclaredZeroArgumentExecution"]=json!(zero_arguments);observation["actualOriginalExplicitOwnerInputUsed"]=json!(!zero_arguments);
   observation["actualNativeBoundInputSha256"]=json!(digest("control.native-learned-owned-bound-input",&bound)?);cursor["vm"]=crate::cognition::continuation::start(&observation["actualSourceDerivedExecutableProgram"],&bound)?;cursor["pending"]=observation.clone();
  }
  let remaining=total.saturating_sub(spent);if remaining==0{suspend!(json!({"kind":"renewable-work-grant","minimumWork":1,"actualOriginalLearnedExecutionPending":true}));}
  let vm=&cursor["vm"];if vm["state"]["program"]!=observation["actualSourceDerivedExecutableProgram"]||observation["actualNativeBoundInputSha256"]!=digest("control.native-learned-owned-bound-input",&vm["state"]["input"])?{return Err("E_INTEGRITY: retained model-originated executable program or original bound input changed".into());}
  let g=json!({"steps":remaining,"primitiveWork":remaining.saturating_mul(32),"memoryBytes":memory/4});
  match crate::cognition::continuation::resume(vm,&g,cancel){
   Ok(outcome)=>{let used=outcome["receipt"]["stepsThisGrant"].as_u64().ok_or("E_EVIDENCE: exact native learned execution work")?;if used>remaining{return Err("E_INTEGRITY: native learned source observation work exceeded grant".into());}spent=spent.saturating_add(used.max(1).min(remaining));
    if outcome["state"]=="suspended"{if !outcome["checkpoint"].is_object(){return Err("E_INTEGRITY: suspended model-originated program continuation absent".into());}cursor["vm"]=outcome["checkpoint"].clone();let mut blocker=outcome["blocker"].clone();if !blocker.is_object(){blocker=json!({"kind":"renewable-work-grant"});}blocker["actualOriginalLearnedExecutionPending"]=json!(true);suspend!(blocker);}
    observation["actualNativeExecutionObservation"]=outcome.clone();observation["actualExecutionEstablished"]=json!(outcome["state"]=="completed");
   },Err(e)if e.starts_with("E_CANCELLED")=>return Err(e),Err(e)if e.starts_with("E_RESOURCE")=>{suspend!(json!({"kind":"resource","detail":e,"actualOriginalLearnedExecutionPending":true}));},Err(e)=>{let limitation=e.starts_with("E_LIMIT")||e.starts_with("E_SCOPE")||e.starts_with("E_PERMISSION")||e.starts_with("E_UNSUPPORTED");observation["actualNativeExecutionUnresolved"]=json!(e);observation["actualNativeExecutionDefectNotEstablishedByLimitation"]=json!(limitation);if !limitation{observation["actualObservedNativeExecutionFailure"]=json!(e);}}
  }
  observations.push(observation);advance_entry(&mut cursor);
 }
 s.total_work=s.total_work.saturating_add(spent);candidate["actualNativeLearnedClosedProgramObservations"]=json!(observations);candidate["actualObservedPureProgramWork"]=json!(candidate["actualObservedPureProgramWork"].as_u64().unwrap_or(0).saturating_add(spent));candidate["actualOriginalOwnerInputAvailable"]=json!(input.is_some());candidate["actualNativeLearnedClosedProgramCursor"]=Value::Null;candidate["actualNativeLearnedClosedProgramObservationComplete"]=json!(true);Ok(None)
}
/// New-source-only construction through the same actual native project
/// portfolio used in reviewed Work, without that Work's source admission
/// or external execution. The original intent receipt stays immutable.
fn advance_whole_project_preview(s:&mut Interaction,grant:&Value,available:u64,held:u64,cancel:&AtomicBool)->Result<(),String>{
 let intent=&s.answers["wholeProjectIntent"];
 if !s.objective_analysis_authorized||!s.evidence.is_empty()||intent["sourceRoot"]!=s.source||intent["originalObjective"]!=s.text||intent["originalObjectiveSha256"]!=asterion_store::persistence::hash(s.text.as_bytes())||intent["externalEffectsAuthorized"]!=false||intent["publicationAuthorized"]!=false||intent["productionActivationAuthorized"]!=false{return Err("E_SCOPE: original isolated source preview intent changed".into());}
 let work=grant["work"].as_u64().unwrap_or(1).max(1);let mut request=json!({"operation":"cognition.engineering.project.solve_original_goal","objective":s.text,"sourceRoot":s.source,"reviewedSourceRepositories":[],"grant":{"memoryBytes":available,"steps":work,"primitiveWork":work.saturating_mul(32),"executionSteps":work}});
 if let Some(cp)=&s.pending{request["checkpoint"]=cp.clone();}
 let result=match crate::cognition::engineering::solve_isolated_whole_project_preview(&request,intent.get("originalObligationContract"),cancel){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")=>{s.blocker=json!({"kind":"resource","detail":e});return Ok(());},Err(e)=>return Err(e)};
 if result["schema"]!="asterion.control.whole-project-original-goal/1"||result["sourceRoot"]!=s.source||result["originalObjective"]!=s.text||result["productionActivationAuthorized"]!=false||result["publicationAuthorized"]!=false||result["externalEffectsAuthorized"]!=false{return Err("E_INTEGRITY: isolated whole-project source preview identity or authority changed".into());}
 let consumed=result["receipt"]["nativeSteps"].as_u64().filter(|n|*n<=work);s.total_work=s.total_work.saturating_add(consumed.unwrap_or(work).max(1));
 if result["state"]=="suspended"{let cp=&result["checkpoint"];if !cp.is_object(){return Err("E_INTEGRITY: isolated whole-project source continuation absent".into());}s.pending=Some(cp.clone());s.blocker=result["blocker"].clone();crate::cognition::engineering::include_parent_memory(&mut s.blocker,held);return Ok(());}
 let mut candidates=BTreeMap::<String,Value>::new();let mut complete=BTreeSet::<String>::new();
 for row in result["nativeEngineeringRouteResults"].as_array().into_iter().flatten(){let candidate=&row["result"];
  if candidate["externalEffectsAuthorized"]==true||candidate["publicationAuthorized"]==true||candidate["productionActivationAuthorized"]==true||candidate["actualSourceRepositoryModified"]==true{continue;}
  let Some(files)=candidate["generatedFiles"].as_array().filter(|v|!v.is_empty())else{continue;};let mut identity=BTreeMap::<String,String>::new();let mut valid=true;
  for f in files{let(Some(path),Some(source),Some(pin))=(f["path"].as_str(),f["source"].as_str(),f["sha256"].as_str())else{valid=false;break;};if path.is_empty()||path.starts_with('/')||path.contains('\\')||path.split('/').any(|p|p.is_empty()||p=="."||p=="..")||asterion_store::persistence::hash(source.as_bytes())!=pin||identity.insert(path.into(),pin.into()).is_some(){valid=false;break;}}
  if !valid{continue;}let id=digest("control.conversation.isolated-project-source-preview",&json!(identity))?;
  let covered=row["sourceCoverage"]["actualAllRequiredBoundarySourceProposalsPresent"]==true&&row["actualOriginalRequirementSourceScope"]["actualEveryOriginalRequirementHasScopedSourceProposal"]==true;
  if covered{complete.insert(id.clone());}
  let preview=json!({"schema":"asterion.control.isolated-original-project-source-preview/1","originalObjective":s.text,"originalObjectiveSha256":asterion_store::persistence::hash(s.text.as_bytes()),"sourceRoot":s.source,"actualSourceArtifactDigest":id,"generatedFiles":files,"actualNativeOriginalRouteCandidate":candidate,"actualOriginalRouteScope":row["actualOriginalRequirementSourceScope"],"actualOriginalRouteBoundaryCoverage":row["sourceCoverage"],"complete":covered,"actualIndependentWholeObjectiveFulfillmentEstablished":false,"publicationAuthorized":false,"externalEffectsAuthorized":false,"productionActivationAuthorized":false,"actualNativeProjectPreviewOnly":true});
  if candidates.get(&id).is_none_or(|old|covered&&old["complete"]!=true){candidates.insert(id,preview);}
 }
 let result_pin=digest("control.conversation.isolated-whole-project-native-portfolio",&result)?;
 let portfolio_receipt=json!({"actualOriginalNativePortfolioDigest":result_pin,"actualOriginalNativePortfolioState":result["state"],"actualOriginalRequirementGraph":result["originalRequirementIntelligenceGraph"],"actualOriginalWholeObjectiveSourcePortfolio":result["actualOriginalWholeObjectiveSourcePortfolio"],"actualOriginalNativeRouteSummary":result["nativeEngineeringRouteResults"].as_array().into_iter().flatten().map(|r|json!({"route":r["route"],"state":r["result"]["state"],"actualCandidateDigest":r["reviewableOriginalSourceCandidateDigest"],"actualOriginalRequirementSourceScope":r["actualOriginalRequirementSourceScope"],"sourceCoverage":r["sourceCoverage"],"actualUnresolvedRoute":r["unresolved"]})).collect::<Vec<_>>(),"actualNativeSourceOnlyWorkReceipt":result["receipt"],"actualIndependentlyQualifiedObjective":false});
 // An incomplete structured construction cannot terminate an admitted
 // learned construction just because the physical grant ended first. Save
 // the already-executed portfolio exactly once and let the same objective
 // continue through model-originated alternatives and observed feedback.
 s.pending=None;s.blocker=Value::Null;
 if complete.is_empty()&&matches!(s.learned_dialogue["state"].as_str(),Some("admitted"|"generating"|"proposed")){
  s.answers["actualWholeProjectPreviewResult"]=portfolio_receipt;
  s.answers["actualIsolatedSourcePreviewAlternatives"]=json!(candidates.values().collect::<Vec<_>>());
  s.answers["status"]=json!("original-whole-project-learned-source-refinement");
  return Ok(());
 }
 finish_whole_project_preview(s,candidates,complete,portfolio_receipt)
}
fn finish_whole_project_preview(s:&mut Interaction,mut candidates:BTreeMap<String,Value>,complete:BTreeSet<String>,portfolio_receipt:Value)->Result<(),String>{
 let actual_observations=candidates.values().flat_map(|candidate|candidate["actualNativeLearnedClosedProgramObservations"].as_array().into_iter().flatten().filter(move |row|linked_learned_observation_matches(candidate,row))).filter(|row|row["actualExecutionEstablished"]==true&&row["actualNativeExecutionObservation"]["state"]=="completed").map(|row|json!({"sourcePath":row["actualOriginalSourcePath"],"sourceSha256":row["actualOriginalSourceSha256"],"callable":row["actualOriginalCallableName"],"actualObservedResult":row["actualNativeExecutionObservation"]["result"],"actualLinkedSourceArtifactDigest":row["actualNativeLinkedArtifactEvidence"]["actualSourceArtifactDigest"],"actualLinkedSourceClosureDigest":row["actualNativeLinkedArtifactEvidence"]["closureDigest"],"actualIndependentObjectiveFulfillmentEstablished":false})).collect::<Vec<_>>();
 s.answers["actualNativeLearnedExecutedCandidateResults"]=json!(actual_observations);let execution_surface=if actual_observations.len()==1{let row=&actual_observations[0];format!(" The isolated native execution of {} returned {}. This is an observed candidate value, not independent proof of the complete objective.",row["callable"].as_str().unwrap_or("the generated callable"),row["actualObservedResult"])}else if actual_observations.len()>1{format!(" {} distinct candidate executions returned results; no independent criterion established a single correct solution.",actual_observations.len())}else{String::new()};
 s.pending=None;s.blocker=Value::Null;s.phase="done".into();
 let chosen=if complete.len()==1{complete.iter().next().cloned()}else if complete.is_empty()&&candidates.len()==1{candidates.keys().next().cloned()}else{None};
 if let Some(id)=chosen{let candidate=candidates.remove(&id).unwrap();let covered=candidate["complete"]==true;let count=candidate["generatedFiles"].as_array().map_or(0,Vec::len);
  s.meaning["act"]=json!("construct-original-native-mechanism");
  s.answers["status"]=json!(if covered{"original-native-source-constructed"}else{"original-native-construction-unresolved"});s.answers["candidate"]=candidate;s.answers["actualOtherOriginalProjectSourceCandidates"]=json!(candidates.values().collect::<Vec<_>>());s.answers["actualWholeProjectPreviewResult"]=portfolio_receipt;
  s.responses.push(json!({"text":if covered{format!("I constructed {count} isolated source files for the original objective. Their source and requirement scope are available for review; independent compilation and behavior verification are still required.{execution_surface}")}else{format!("I constructed {count} isolated source files, but some original requirements remain unresolved. The source candidate is available for inspection; I have not claimed the application is complete.{execution_surface}")}}));
 }else{
  // Preserve all actual candidate material without choosing by source
  // order. If no complete unique source emerged, the existing reviewed
  // project Work pathway is still available for further acquisition.
  s.answers["status"]=json!("original-whole-project-intent-review");s.answers["actualIsolatedSourcePreviewAlternatives"]=json!(candidates.values().collect::<Vec<_>>());s.answers["actualWholeProjectPreviewResult"]=portfolio_receipt;
  s.responses.push(json!({"text":format!("I attempted the original software objective as isolated native source construction. I could not establish a unique complete candidate. The original requirements and any source alternatives are retained for further project Work review; nothing has been installed or published.{execution_surface}")}));
 }
 Ok(())
}
/// Reuse native learned source proposals as genuine alternatives, not
/// terminal prose. Existing qualified source remains untouched, and neither
/// compilation nor a locally observed value is treated as independent proof.
fn advance_learned_source_refinement(s:&mut Interaction,grant:&Value,available:u64,cancel:&AtomicBool)->Result<(),String>{
 let owner_sha=asterion_store::persistence::hash(s.text.as_bytes());let intent=&s.answers["wholeProjectIntent"];
 if !s.objective_analysis_authorized||intent["sourceRoot"]!=s.source||intent["originalObjectiveSha256"]!=owner_sha||intent["externalEffectsAuthorized"]!=false{return Err("E_SCOPE: original learned construction refinement identity".into());}
 let prior=s.answers["actualIsolatedSourcePreviewAlternatives"].as_array().cloned().unwrap_or_default();let mut candidates=BTreeMap::new();for row in prior{if let Some(id)=row["actualSourceArtifactDigest"].as_str(){candidates.insert(id.to_owned(),row.clone());}}
 let portfolio_receipt=s.answers["actualWholeProjectPreviewResult"].clone();let total=grant["work"].as_u64().unwrap_or(0);let before=s.total_work;
 if s.answers["actualPendingLearnedConstructionFeedback"].is_object(){let observation=s.answers["actualPendingLearnedConstructionFeedback"].clone();if total==0{s.blocker=json!({"kind":"renewable-work-grant","actualOriginalLearnedConstructionRevisionPending":true});return Ok(());}let mut g=grant.clone();g["memoryBytes"]=json!(available);if learned_dialogue::revise_common_proposal(s,&observation,&g,cancel)?{s.answers["actualPendingLearnedConstructionFeedback"]=Value::Null;s.blocker=json!({"kind":"renewable-work-grant","actualOriginalLearnedConstructionRevisionPending":true});return Ok(());}s.answers["actualPendingLearnedConstructionFeedback"]=Value::Null;return finish_whole_project_preview(s,candidates,BTreeSet::new(),portfolio_receipt);}

 if learned_dialogue::common_proposal(s).is_none(){learned_dialogue::advance_common_proposal(s,grant,cancel)?;}
 let Some(proposal)=learned_dialogue::common_proposal(s).map(|p|p["actualNativeCandidate"].clone())else{
  if matches!(s.learned_dialogue["state"].as_str(),Some("admitted"|"generating")){s.blocker=if s.learned_dialogue["actualNativeLanguageResourcePending"].is_object(){let mut pending=s.learned_dialogue["actualNativeLanguageResourcePending"].clone();pending["actualOriginalLearnedConstructionPending"]=json!(true);pending}else{let minimum=s.learned_dialogue["actualNextNativeProposalMinimumWork"].as_u64().unwrap_or(0);json!({"kind":"renewable-work-grant","actualOriginalLearnedConstructionPending":true,"actualMinimumNativeNumericalWork":minimum,"minimumWork":minimum.div_ceil(1024)})};return Ok(());}
  if s.learned_dialogue["actualNativeLanguageBlocker"].is_string(){s.answers["actualNativeLearnedConstructionUnresolved"]=s.learned_dialogue["actualNativeLanguageBlocker"].clone();}
  return finish_whole_project_preview(s,candidates,BTreeSet::new(),portfolio_receipt);
 };
 let mut residual=grant.clone();residual["work"]=json!(total.saturating_sub(s.total_work.saturating_sub(before)));residual["memoryBytes"]=json!(available);
 if residual["work"]==0{s.blocker=json!({"kind":"renewable-work-grant","actualOriginalLearnedSourceObservationPending":true});return Ok(());}
 let mut failures=s.answers["actualPendingLearnedConstructionFailures"].as_array().cloned().unwrap_or_default();let mut newly_observed=s.answers["actualNewLearnedConstructionObservationPending"]==true;
 let proposal_pin=digest("control.learned.exact-source-proposal",&proposal)?;
 // A renewal without new numerical output must not rescan and parse the
 // same generated source. Preserve actual existing candidate identities.
 let missing_artifact=if s.answers["actualLastAdmittedLearnedSourceProposalPin"]==proposal_pin{candidates.is_empty()}else{let produced=learned_project_source_candidates(s,&proposal,available,cancel)?;let missing=produced.is_empty()&&candidates.is_empty();for(id,candidate)in produced{candidates.entry(id).or_insert(candidate);}s.answers["actualLastAdmittedLearnedSourceProposalPin"]=json!(proposal_pin);missing};
 let mut pending=None;
 for (id,candidate) in &mut candidates{
  if candidate["actualOriginalSourceOriginatedByNativeGeneration"]!=true||candidate["actualNativeLearnedClosedProgramObservationComplete"]==true{continue;}
  let begin=s.total_work;let outcome=observe_learned_closed_programs(s,candidate,&residual,cancel)?;residual["work"]=json!(residual["work"].as_u64().unwrap_or(0).saturating_sub(s.total_work.saturating_sub(begin)));
  if let Some(blocker)=outcome{pending=Some(blocker);break;}
  newly_observed=true;
  for obs in candidate["actualNativeLearnedClosedProgramObservations"].as_array().into_iter().flatten(){let failure=obs["actualOriginalSourceSyntaxDiagnostic"].as_str().filter(|_|obs["actualSyntaxDiagnosticIsPhysicalOrRepresentationBoundary"]==false).or_else(||obs["actualObservedNativeExecutionFailure"].as_str());if let Some(error)=failure{failures.push(json!({"actualSourceArtifactDigest":id,"actualOriginalSourcePath":obs["actualOriginalSourcePath"],"actualOriginalSourceSha256":obs["actualOriginalSourceSha256"],"actualOriginalCallableName":obs["actualOriginalCallableName"],"actualCompilerOrExecutionFailure":error}));}}
 }
 s.answers["actualIsolatedSourcePreviewAlternatives"]=json!(candidates.values().collect::<Vec<_>>());
 s.answers["actualPendingLearnedConstructionFailures"]=json!(failures);s.answers["actualNewLearnedConstructionObservationPending"]=json!(newly_observed);
 if let Some(mut blocker)=pending{if !blocker.is_object(){blocker=json!({"kind":"renewable-work-grant"});}if let Some(child)=blocker["minimumMemoryBytes"].as_u64(){blocker["minimumMemoryBytes"]=json!(child.saturating_mul(4).saturating_add(grant["memoryBytes"].as_u64().unwrap_or(available).saturating_sub(available)));}blocker["actualOriginalLearnedSourceObservationPending"]=json!(true);s.blocker=blocker;return Ok(());}
 s.answers["actualPendingLearnedConstructionFailures"]=Value::Null;s.answers["actualNewLearnedConstructionObservationPending"]=Value::Null;
 // A complete learned linguistic response is not a completed construction.
 // Actual absence of the requested artifact is itself an observed outcome,
 // even when there is no source to compile. Its stable obligation identity
 // prevents endlessly retrying a changed wording of the same unsuccessful
 // strategy without acquiring a new method or evidence.
 if missing_artifact{
  let obligation=json!({"kind":"required-original-executable-source-not-produced","actualOriginalObjectiveSha256":owner_sha,"actualOriginalSource":s.source,"actualProducedSourceArtifacts":0});
  let identity=digest("control.learned.construction.missing-outcome",&obligation)?;
  let observation=json!({"schema":"asterion.control.common-native-construction-observation/1","originalSource":s.source,"originalObjectiveSha256":owner_sha,"actualObservedCandidateFailure":true,"actualObservedMissingRequiredOutcome":obligation,"actualInformationGainIdentity":identity,"actualOriginalCandidateProposalDigest":digest("control.learned.construction.observed-candidate",&proposal)?,"actualIndependentObjectiveFulfillmentEstablished":false,"externalEffectsAuthorized":false});
  s.answers["actualObservedRequiredArtifactOutcome"]=observation.clone();
  if residual["work"]==0{s.answers["actualPendingLearnedConstructionFeedback"]=observation;s.blocker=json!({"kind":"renewable-work-grant","actualOriginalLearnedConstructionRevisionPending":true});return Ok(());}if learned_dialogue::revise_common_proposal(s,&observation,&residual,cancel)?{s.blocker=json!({"kind":"renewable-work-grant","actualOriginalLearnedConstructionRevisionPending":true});return Ok(());}
  s.answers["actualFurtherCapabilityAcquisitionRequired"]=json!({"actualReason":"no executable source proposal after observed missing outcome","actualOriginalObjectiveRetained":true,"actualRepeatedEquivalentObservationNotNewEvidence":true});
 }
 if newly_observed&&!failures.is_empty(){let observation=json!({"schema":"asterion.control.common-native-construction-observation/1","originalSource":s.source,"originalObjectiveSha256":owner_sha,"actualObservedCandidateFailure":true,"actualImmutableCompilerAndExecutionFailures":failures,"actualIndependentObjectiveFulfillmentEstablished":false,"externalEffectsAuthorized":false});
  if residual["work"]==0{s.answers["actualPendingLearnedConstructionFeedback"]=observation;s.blocker=json!({"kind":"renewable-work-grant","actualOriginalLearnedConstructionRevisionPending":true});return Ok(());}if learned_dialogue::revise_common_proposal(s,&observation,&residual,cancel)?{s.blocker=json!({"kind":"renewable-work-grant","actualOriginalLearnedConstructionRevisionPending":true});return Ok(());}
 }
 finish_whole_project_preview(s,candidates,BTreeSet::new(),portfolio_receipt)
}
pub(super) fn advance(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<(),String>{
    let held=crate::cognition::engineering::serialized_resident_bytes(s)?.saturating_mul(2);
    let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);
    let Some(available)=memory.checked_sub(held).filter(|v|*v>0)else{s.blocker=json!({"kind":"memory","minimumMemoryBytes":held.saturating_add(1)});return Ok(());};
    if s.answers["status"]=="original-whole-project-learned-source-refinement"{return advance_learned_source_refinement(s,grant,available,cancel);}
    if s.answers["status"]=="original-whole-project-source-preview-in-progress"{return advance_whole_project_preview(s,grant,available,held,cancel);}
    if s.answers["status"]=="original-native-construction-alternative-discovery"{return advance_alternative_discovery(s,grant,available,cancel);}
    let operation=s.answers["operation"].as_str().filter(|op|matches!(*op,"cognition.engineering.mechanism.compose"|"cognition.engineering.mechanism.conditional_project"|"cognition.engineering.project.dataflow"|"cognition.engineering.project.events"|"cognition.engineering.project.event-workspace"|"cognition.engineering.project.network-application"|"cognition.engineering.project.relational-fixed-point"|"cognition.engineering.project.declarative-transition"|"cognition.engineering.project.minimum-cost-planning"|"cognition.engineering.project.protocol-goal-planning"|"cognition.engineering.project.learned-state-goal-planning"|"cognition.engineering.project.multi-skill-goal-planning"|"cognition.engineering.project.integrated-product"|"cognition.engineering.project.constrained-scheduler"|"cognition.engineering.project.relational-report" )).unwrap_or("cognition.engineering.mechanism.invent").to_owned();
    let mut request=json!({"operation":operation,"objective":s.text,"sourceRoot":s.source,
        "grant":{"memoryBytes":available,"steps":grant["work"].as_u64().unwrap_or(1),"executionSteps":grant["work"].as_u64().unwrap_or(1)}});
    if matches!(operation.as_str(),"cognition.engineering.project.dataflow"|"cognition.engineering.project.events"|"cognition.engineering.project.event-workspace"|"cognition.engineering.project.network-application"|"cognition.engineering.project.protocol-goal-planning"|"cognition.engineering.project.learned-state-goal-planning"|"cognition.engineering.project.multi-skill-goal-planning"){request["projects"]=projects(s)?;}
    if operation=="cognition.engineering.mechanism.conditional_project"{let record=&s.discourse[ACQUISITION];if record["digest"]!=digest("control.conversation.original-construction-acquisition",&record["body"])?{return Err("E_EVIDENCE: original project acquisition changed".into());}request["projects"]=projects(s)?;request["grammar"]=record["body"]["grammar"].clone();}
    if let Some(cp)=&s.pending{request["checkpoint"]=cp.clone();}
    let result=crate::cognition::engineering::execute_cancelable(&request,cancel)?;
    // A native construction quantum is not one primitive merely because
    // it returns one JSON receipt. Older source producers do not expose
    // exact consumed work, so reserve their whole admitted slice before
    // offering an alternative. Never claim the reservation was measured
    // execution or grant a second candidate the same physical allowance.
    let admitted_work=request["grant"]["steps"].as_u64().unwrap_or(1);
    let measured=result["progress"]["workThisGrant"].as_u64().filter(|v|*v<=admitted_work);
    let charged=measured.unwrap_or(admitted_work).max(1);
    experience(s,"engineering.original-construction-continuation",measured.unwrap_or(0),None,Value::Null);
    s.total_work=s.total_work.saturating_add(charged.saturating_sub(measured.unwrap_or(0)));
    let slice_receipt=json!({"actualAdmittedConstructionWork":admitted_work,"actualMeasuredWorkThisGrant":measured,"actualPhysicalWorkCharged":charged,
        "actualWorkChargeIsReservationNotMeasurement":measured.is_none(),"actualOriginalConstructionOperation":operation});
    s.answers["actualCurrentConstructionResourceCharge"]=slice_receipt.clone();
    if result["state"]=="suspended"{
        s.pending=Some(result["checkpoint"].clone());s.blocker=result["blocker"].clone();
        crate::cognition::engineering::include_parent_memory(&mut s.blocker,held);return Ok(());
    }
    s.pending=None;s.blocker=Value::Null;
    let known=matches!(result["state"].as_str(),Some("constraint-derived-mechanism-source-proposed"|"native-incremental-graph-source-proposed"|"native-lifecycle-source-proposed"|"native-indexed-catalog-source-proposed"|"native-replica-algebra-source-proposed"|"native-composite-mechanism-source-proposed"|"native-source-conditional-project-proposed"|"native-source-project-dataflow-proposed"|"native-event-project-source-proposed"|"native-event-workspace-source-proposed"|"native-network-application-source-proposed"|"native-relational-fixed-point-source-proposed"|"native-declarative-transition-source-proposed"|"native-minimum-cost-planning-source-proposed"|"native-protocol-goal-planning-source-proposed"|"native-learned-state-goal-planning-source-proposed"|"native-multi-skill-goal-planning-source-proposed"|"native-integrated-product-source-proposed"|"native-constrained-scheduler-source-proposed"|"native-relational-report-source-proposed"));
    let validated=known&&result["complete"]==true&&result["publicationAuthorized"]==false&&result["externalEffectsAuthorized"]==false&&
        result["originalObjective"]==s.text&&result["sourceRoot"]==s.source&&result["contract"]==s.answers["contract"]&&
        result["generatedFiles"].as_array().is_some_and(|rows|!rows.is_empty());
    let mut frontier=std::mem::take(&mut s.answers["actualOriginalConstructionFrontier"]);
    if !validated{
        // Only a genuinely distinct original source contract may take the
        // next physical slice. The failed candidate is not qualification,
        // and a suspended candidate above keeps its own exact continuation.
        if frontier["originalSource"]==s.source&&frontier["originalObjectiveSha256"]==asterion_store::persistence::hash(s.text.as_bytes())&&
          frontier["activeOperation"]==operation&&frontier["externalEffectsAuthorized"]==false{
            let attempt=json!({"operation":operation,"contractDigest":digest("control.conversation.original-construction-contract",&s.answers["contract"])?,
                "candidateDigest":digest("control.conversation.original-construction-candidate",&result)?,"actualCandidateState":result["state"],
                "actualSourceCandidateComplete":false,"actualOriginalCandidateFiles":result["generatedFiles"].as_array().map_or(0,Vec::len),"actualOriginalConstructionResourceCharge":slice_receipt,"externalEffectsAuthorized":false});
            if let Some(attempts)=frontier["attempts"].as_array_mut(){attempts.push(attempt);}
            let tried=frontier["attempts"].as_array().into_iter().flatten().filter_map(|r|r["operation"].as_str()).map(str::to_owned).collect::<BTreeSet<_>>();
            let next=if let Some(alternatives)=frontier["alternatives"].as_array_mut(){
                if let Some(i)=alternatives.iter().position(|r|r["contract"]["complete"]==true&&r["operation"].as_str().is_some_and(|op|!tried.contains(op))){Some(alternatives.remove(i))}else{None}
            }else{None};
            let candidate_resident=crate::cognition::engineering::resident_bytes(&result)?.saturating_mul(2);
            let retain=candidate_resident<=available/4;
            if let Some(next)=next{
                frontier["activeOperation"]=next["operation"].clone();
                s.meaning["contractDigest"]=json!(digest("control.conversation.original-construction-contract",&next["contract"])?);
                s.answers=json!({"status":"original-native-construction-admitted","contract":next["contract"],"operation":next["operation"],
                    "actualOriginalConstructionFrontier":frontier,
                    "actualPriorIncompleteConstructionCandidate":if retain{result}else{Value::Null},
                    "actualPreviousAttemptResultRetainedAsDigestOnly":!retain,
                    "externalEffectsAuthorized":false,"publicationAuthorized":false});
                s.pending=None;s.phase="original-native-construction".into();return Ok(());
            }
            // Discovery is actual computation too; it cannot piggyback on
            // the already charged failed construction grant. Persist the
            // exact failed attempt frontier and renew only discovery.
            s.answers=json!({"status":"original-native-construction-alternative-discovery","actualOriginalConstructionFrontier":frontier,
                "actualPriorIncompleteConstructionCandidate":if retain{result}else{Value::Null},
                "actualPreviousAttemptResultRetainedAsDigestOnly":!retain,"actualCurrentConstructionResourceCharge":slice_receipt,
                "externalEffectsAuthorized":false,"publicationAuthorized":false});
            s.pending=None;return Ok(());
        }
        s.answers=json!({"status":"original-native-construction-unresolved","candidate":result,"actualOriginalConstructionFrontier":frontier,"actualCurrentConstructionResourceCharge":slice_receipt,"publicationAuthorized":false,"externalEffectsAuthorized":false});
        s.responses.push(json!({"text":"The native construction did not establish a complete source candidate for the exact original objective. I retained the observed result without claiming completion."}));
        s.phase="done".into();return Ok(());
    }
    let count=result["generatedFiles"].as_array().unwrap().len();
    let index_candidate=result["state"]=="native-indexed-catalog-source-proposed";
    let replica_candidate=result["state"]=="native-replica-algebra-source-proposed";
    let interface=if index_candidate||replica_candidate{result["androidCandidate"]["generatedFiles"].as_array().map_or(0,Vec::len)}else{result["interfaceCandidate"]["androidCandidate"]["generatedFiles"].as_array().map_or(0,Vec::len)};
    s.answers=json!({"status":"original-native-source-constructed","candidate":result,"actualOriginalConstructionFrontier":frontier,"actualCurrentConstructionResourceCharge":slice_receipt,"publicationAuthorized":false,"externalEffectsAuthorized":false,"objectiveComplete":false});
    s.responses.push(json!({"text":format!("I derived the original executable mechanism and constructed {count} isolated source files{} after prospective native behavior evaluation. The source candidate is retained in this Work result. Independent compilation, actual application execution and final product qualification remain separate.",if interface==0{String::new()}else{format!(" plus {interface} Android workspace source files")})}));
    s.discourse["lastOriginalConstruction"]=json!({"sourceRoot":s.source,"taskId":s.id,"mechanismDigest":s.answers["candidate"]["mechanismDigest"],"candidateDigest":digest("control.conversation.original-construction-candidate",&s.answers["candidate"])?,"publicationAuthorized":false});
    retain_project(s)?;
    if s.answers["candidate"]["program"].is_object(){
        let c=&s.answers["candidate"];
        let body=json!({"schema":c["schema"],"complete":c["complete"],"sourceRoot":c["sourceRoot"],"mechanismDigest":c["mechanismDigest"],
            "program":c["program"],"originalObjective":c["originalObjective"],"contract":c["contract"],"prospectiveEvaluation":c["prospectiveEvaluation"],"publicationAuthorized":false,"externalEffectsAuthorized":false});
        s.discourse[LAST_PROGRAM]=json!({"digest":digest("control.conversation.last-source-program",&body)?,"body":body});
    }
    if index_candidate||replica_candidate{
        // This backend-level mechanism has no closed WP09 program yet.
        // Retain the actually observed strategy evidence with its source
        // result, not a purported executable learned subplan or activation.
        s.answers["selfLearning"]=json!({"state":"owned-native-strategy-observation-retained","sourceRoot":s.source,"selectedStrategy":if replica_candidate{s.answers["candidate"]["nativeProspectiveAssessment"]["selectedExpression"].clone()}else{s.answers["candidate"]["nativeProspectiveAssessment"]["selectedStrategy"].clone()},"sourceCandidateDigest":s.discourse["lastOriginalConstruction"]["candidateDigest"],"closedProgramAcquisitionEstablished":false,"activationAuthorized":false});
        s.phase="done".into();return Ok(());
    }
    // Acquire reusable source-derived candidate productions from an actual
    // newly constructed pure native program. This is learning from owned
    // experience, not promotion to independently qualified ability.
    s.answers["selfLearning"]=json!({"state":"acquiring-original-program-subplans","activationAuthorized":false});
    s.phase="original-native-acquisition".into();Ok(())
}
const ACQUISITION:&str="originalConstructionAcquisition";
pub(super) fn roots(s:&Interaction)->impl Iterator<Item=&str>{
    s.discourse[ACQUISITION]["body"]["sourceDependencies"].as_array().into_iter().flatten().filter_map(Value::as_str).chain(s.discourse[PROJECT_CATALOG].as_array().into_iter().flatten().filter_map(|row|row["body"]["sourceRoot"].as_str())).chain(s.discourse[LAST_PROGRAM]["body"]["sourceRoot"].as_str())
}
pub(super) fn retract(s:&mut Interaction,removed:&BTreeSet<String>){
    if roots(s).any(|root|removed.contains(root)){if let Some(row)=s.discourse.as_object_mut(){row.remove(ACQUISITION);}}
    if s.discourse[LAST_PROGRAM]["body"]["sourceRoot"].as_str().is_some_and(|root|removed.contains(root)){if let Some(row)=s.discourse.as_object_mut(){row.remove(LAST_PROGRAM);}}
    if let Some(rows)=s.discourse[PROJECT_CATALOG].as_array_mut(){rows.retain(|row|row["body"]["sourceRoot"].as_str().is_some_and(|root|!removed.contains(root)));}
}
fn learning_unresolved(s:&mut Interaction,detail:Value){
    s.pending=None;s.blocker=Value::Null;s.phase="done".into();
    s.answers["selfLearning"]=json!({"state":"unresolved","detail":detail,"activationAuthorized":false});
    s.responses.push(json!({"text":"Source construction succeeded; reusable mechanism acquisition remains unresolved."}));
}
pub(super) fn advance_acquisition(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<(),String>{
    let held=crate::cognition::engineering::serialized_resident_bytes(s)?.saturating_mul(2);
    let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);
    let Some(available)=memory.checked_sub(held).filter(|v|*v>0)else{s.blocker=json!({"kind":"memory","minimumMemoryBytes":held.saturating_add(1)});return Ok(());};
    let candidate=&s.answers["candidate"];
    if s.answers["status"]!="original-native-source-constructed"||candidate["sourceRoot"]!=s.source||!candidate["program"].is_object(){
        learning_unresolved(s,json!("exact owned generated program unavailable"));return Ok(());
    }
    let mut row=json!({"sourceRoot":s.source,"program":candidate["program"]});
    if candidate["contract"]["schema"]=="asterion.control.original-dependency-recurrence/1"{row["inputTypes"]=json!({"/problem/local":"integer","/problem/dependencyValues":"array"});}
    if let Some(stages)=candidate["architecture"]["stages"].as_array(){
        let mut types=BTreeMap::new();for stage in stages{for port in stage["ports"].as_array().into_iter().flatten(){if let Some(path)=port["externalInput"].as_str(){let kinds=port["types"].as_array().into_iter().flatten().filter_map(Value::as_str).collect::<Vec<_>>();let kind=if !kinds.is_empty()&&kinds.iter().all(|v|v.starts_with("array<")){"array"}else if kinds.len()==1{kinds[0]}else{"any"};types.insert(path.to_owned(),kind.to_owned());}}}if !types.is_empty(){row["inputTypes"]=json!(types);}
    }
    let mut request=json!({"operation":"cognition.engineering.acquire","corpus":[row],"start":"any","retainClosedSubplans":true,"retainWholePrograms":true,
        "grant":{"memoryBytes":available,"steps":grant["work"].as_u64().unwrap_or(1)}});
    let prior=s.discourse.get(ACQUISITION).filter(|value|value["body"]["schema"]=="asterion.control.original-construction-acquisition/1");
    if let Some(prior)=prior{
        if prior["digest"]!=digest("control.conversation.original-construction-acquisition",&prior["body"])?{
            learning_unresolved(s,json!("retained acquisition provenance changed"));return Ok(());
        }
        request["prior"]=prior["body"]["grammar"].clone();
    }
    if let Some(cp)=&s.pending{request["checkpoint"]=cp.clone();}
    let result=match crate::cognition::engineering::execute_cancelable(&request,cancel){
        Ok(value)=>value,Err(error) if error.starts_with("E_RESOURCE")||error.starts_with("E_CANCELLED")=>{s.blocker=json!({"kind":"resource","detail":error});return Ok(());},
        Err(error)=>{learning_unresolved(s,json!(error));return Ok(());}
    };
    experience(s,"engineering.original-construction-acquisition",1,None,Value::Null);
    if result["state"]=="suspended"{
        s.pending=Some(result["checkpoint"].clone());s.blocker=result["blocker"].clone();
        crate::cognition::engineering::include_parent_memory(&mut s.blocker,held);return Ok(());
    }
    if result["state"]!="acquired"||result["independentQualification"]!=false||!result["grammar"].is_object(){
        learning_unresolved(s,json!("native source acquisition not established"));return Ok(());
    }
    let mut dependencies=roots(s).map(str::to_owned).collect::<BTreeSet<_>>();dependencies.insert(s.source.clone());
    let body=json!({"schema":"asterion.control.original-construction-acquisition/1","grammar":result["grammar"],
        "sourceDependencies":dependencies,"newSourceRoot":s.source,"receipt":result["receipt"],"independentQualification":false,"activationAuthorized":false});
    let pin=digest("control.conversation.original-construction-acquisition",&body)?;
    let count=body["grammar"]["productions"].as_array().map_or(0,Vec::len);
    s.discourse[ACQUISITION]=json!({"body":body,"digest":pin});
    s.answers["selfLearning"]=json!({"state":"acquired","sourceDependencies":dependencies,"grammarDigest":pin,"retainedProductionCount":count,
        "closedCompositeSubplansAcquired":result["receipt"]["closedCompositeSubplansAcquired"],"activationAuthorized":false,"independentQualification":false});
    s.responses.push(json!({"text":format!("I also acquired reusable source-derived computational productions from this generated program. The retained candidate grammar now contains {count} productions; independent transfer assessment remains separate.")}));
    s.pending=None;s.blocker=Value::Null;s.phase="done".into();Ok(())
}
