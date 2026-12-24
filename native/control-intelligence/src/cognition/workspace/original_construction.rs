//! Native constructive objectives are a normal conversational capability,
//! not a separate user-selected domain mode. The same source-derived
//! engineering candidate and its resumable prospectively checked program
//! are retained in the ordinary Chat task result.
use super::*;
pub(super) fn begin(s:&mut Interaction,cancel:&AtomicBool)->Result<bool,String>{
    if cancel.load(std::sync::atomic::Ordering::Acquire)||!s.objective_analysis_authorized||!s.meaning.is_null()||
        !s.source.strip_prefix("utterance:").or_else(||s.source.strip_prefix("transient:")).is_some_and(|id|id.len()==64&&id.bytes().all(|c|c.is_ascii_hexdigit())){return Ok(false);}
    let Some(probe)=crate::cognition::engineering::probe_original_construction(&s.text,&s.source)?else{return Ok(false);};
    s.meaning=json!({"act":"construct-original-native-mechanism","utteranceSource":s.source,"originalObjectiveSha256":asterion_store::persistence::hash(s.text.as_bytes()),"contractDigest":digest("control.conversation.original-construction-contract",&probe["contract"])?});
    s.answers=json!({"status":"original-native-construction-admitted","contract":probe["contract"],"operation":probe["operation"],"publicationAuthorized":false,"externalEffectsAuthorized":false});
    s.responses.clear();s.response_meanings.clear();s.response_index=0;s.blocker=Value::Null;s.pending=None;
    if probe["contract"]["complete"]!=true{
        s.answers["status"]=json!("original-native-construction-unresolved");s.phase="done".into();
        s.responses.push(json!({"text":"I identified the original engineering objective, but its source-bound computational contract is incomplete or inconsistent. I have not generated a replacement for the unresolved requirements."}));
    }else{s.phase="original-native-construction".into();}
    experience(s,"engineering.original-construction-contract",1,None,Value::Null);Ok(true)
}
pub(super) fn advance(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<(),String>{
    let held=crate::cognition::engineering::resident_bytes(&encode(s)?)?.saturating_mul(2);
    let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);
    let Some(available)=memory.checked_sub(held).filter(|v|*v>0)else{s.blocker=json!({"kind":"memory","minimumMemoryBytes":held.saturating_add(1)});return Ok(());};
    let mut request=json!({"operation":"cognition.engineering.mechanism.invent","objective":s.text,"sourceRoot":s.source,
        "grant":{"memoryBytes":available,"steps":grant["work"].as_u64().unwrap_or(1),"executionSteps":grant["work"].as_u64().unwrap_or(1)}});
    if let Some(cp)=&s.pending{request["checkpoint"]=cp.clone();}
    let result=crate::cognition::engineering::execute_cancelable(&request,cancel)?;
    experience(s,"engineering.original-construction-continuation",1,None,Value::Null);
    if result["state"]=="suspended"{
        s.pending=Some(result["checkpoint"].clone());s.blocker=result["blocker"].clone();
        crate::cognition::engineering::include_parent_memory(&mut s.blocker,held);return Ok(());
    }
    s.pending=None;s.blocker=Value::Null;
    let known=matches!(result["state"].as_str(),Some("native-incremental-graph-source-proposed"|"native-lifecycle-source-proposed"));
    let validated=known&&result["complete"]==true&&result["publicationAuthorized"]==false&&result["externalEffectsAuthorized"]==false&&
        result["originalObjective"]==s.text&&result["sourceRoot"]==s.source&&result["contract"]==s.answers["contract"]&&
        result["generatedFiles"].as_array().is_some_and(|rows|!rows.is_empty());
    if !validated{
        s.answers=json!({"status":"original-native-construction-unresolved","candidate":result,"publicationAuthorized":false,"externalEffectsAuthorized":false});
        s.responses.push(json!({"text":"The native construction did not establish a complete source candidate for the exact original objective. I retained the observed result without claiming completion."}));
        s.phase="done".into();return Ok(());
    }
    let count=result["generatedFiles"].as_array().unwrap().len();
    let interface=result["interfaceCandidate"]["androidCandidate"]["generatedFiles"].as_array().map_or(0,Vec::len);
    s.answers=json!({"status":"original-native-source-constructed","candidate":result,"publicationAuthorized":false,"externalEffectsAuthorized":false,"objectiveComplete":false});
    s.responses.push(json!({"text":format!("I derived the original executable mechanism and constructed {count} isolated source files{} after prospective native behavior evaluation. The source candidate is retained in this Work result. Independent compilation, actual application execution and final product qualification remain separate.",if interface==0{String::new()}else{format!(" plus {interface} Android workspace source files")})}));
    s.discourse["lastOriginalConstruction"]=json!({"sourceRoot":s.source,"taskId":s.id,"mechanismDigest":s.answers["candidate"]["mechanismDigest"],"candidateDigest":digest("control.conversation.original-construction-candidate",&s.answers["candidate"])?,"publicationAuthorized":false});
    s.phase="done".into();Ok(())
}
