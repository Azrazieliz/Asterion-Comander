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
    let operation=s.answers["operation"].as_str().filter(|op|*op=="cognition.engineering.mechanism.compose").unwrap_or("cognition.engineering.mechanism.invent");
    let mut request=json!({"operation":operation,"objective":s.text,"sourceRoot":s.source,
        "grant":{"memoryBytes":available,"steps":grant["work"].as_u64().unwrap_or(1),"executionSteps":grant["work"].as_u64().unwrap_or(1)}});
    if let Some(cp)=&s.pending{request["checkpoint"]=cp.clone();}
    let result=crate::cognition::engineering::execute_cancelable(&request,cancel)?;
    experience(s,"engineering.original-construction-continuation",1,None,Value::Null);
    if result["state"]=="suspended"{
        s.pending=Some(result["checkpoint"].clone());s.blocker=result["blocker"].clone();
        crate::cognition::engineering::include_parent_memory(&mut s.blocker,held);return Ok(());
    }
    s.pending=None;s.blocker=Value::Null;
    let known=matches!(result["state"].as_str(),Some("native-incremental-graph-source-proposed"|"native-lifecycle-source-proposed"|"native-indexed-catalog-source-proposed"|"native-replica-algebra-source-proposed"|"native-composite-mechanism-source-proposed"));
    let validated=known&&result["complete"]==true&&result["publicationAuthorized"]==false&&result["externalEffectsAuthorized"]==false&&
        result["originalObjective"]==s.text&&result["sourceRoot"]==s.source&&result["contract"]==s.answers["contract"]&&
        result["generatedFiles"].as_array().is_some_and(|rows|!rows.is_empty());
    if !validated{
        s.answers=json!({"status":"original-native-construction-unresolved","candidate":result,"publicationAuthorized":false,"externalEffectsAuthorized":false});
        s.responses.push(json!({"text":"The native construction did not establish a complete source candidate for the exact original objective. I retained the observed result without claiming completion."}));
        s.phase="done".into();return Ok(());
    }
    let count=result["generatedFiles"].as_array().unwrap().len();
    let index_candidate=result["state"]=="native-indexed-catalog-source-proposed";
    let replica_candidate=result["state"]=="native-replica-algebra-source-proposed";
    let interface=if index_candidate||replica_candidate{result["androidCandidate"]["generatedFiles"].as_array().map_or(0,Vec::len)}else{result["interfaceCandidate"]["androidCandidate"]["generatedFiles"].as_array().map_or(0,Vec::len)};
    s.answers=json!({"status":"original-native-source-constructed","candidate":result,"publicationAuthorized":false,"externalEffectsAuthorized":false,"objectiveComplete":false});
    s.responses.push(json!({"text":format!("I derived the original executable mechanism and constructed {count} isolated source files{} after prospective native behavior evaluation. The source candidate is retained in this Work result. Independent compilation, actual application execution and final product qualification remain separate.",if interface==0{String::new()}else{format!(" plus {interface} Android workspace source files")})}));
    s.discourse["lastOriginalConstruction"]=json!({"sourceRoot":s.source,"taskId":s.id,"mechanismDigest":s.answers["candidate"]["mechanismDigest"],"candidateDigest":digest("control.conversation.original-construction-candidate",&s.answers["candidate"])?,"publicationAuthorized":false});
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
    s.discourse[ACQUISITION]["body"]["sourceDependencies"].as_array().into_iter().flatten().filter_map(Value::as_str)
}
pub(super) fn retract(s:&mut Interaction,removed:&BTreeSet<String>){
    if roots(s).any(|root|removed.contains(root)){if let Some(row)=s.discourse.as_object_mut(){row.remove(ACQUISITION);}}
}
fn learning_unresolved(s:&mut Interaction,detail:Value){
    s.pending=None;s.blocker=Value::Null;s.phase="done".into();
    s.answers["selfLearning"]=json!({"state":"unresolved","detail":detail,"activationAuthorized":false});
    s.responses.push(json!({"text":"Source construction succeeded; reusable mechanism acquisition remains unresolved."}));
}
pub(super) fn advance_acquisition(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<(),String>{
    let held=crate::cognition::engineering::resident_bytes(&encode(s)?)?.saturating_mul(2);
    let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);
    let Some(available)=memory.checked_sub(held).filter(|v|*v>0)else{s.blocker=json!({"kind":"memory","minimumMemoryBytes":held.saturating_add(1)});return Ok(());};
    let candidate=&s.answers["candidate"];
    if s.answers["status"]!="original-native-source-constructed"||candidate["sourceRoot"]!=s.source||!candidate["program"].is_object(){
        learning_unresolved(s,json!("exact owned generated program unavailable"));return Ok(());
    }
    let mut row=json!({"sourceRoot":s.source,"program":candidate["program"]});
    if candidate["contract"]["schema"]=="asterion.control.original-dependency-recurrence/1"{row["inputTypes"]=json!({"/problem/local":"integer","/problem/dependencyValues":"array"});}
    let mut request=json!({"operation":"cognition.engineering.acquire","corpus":[row],"start":"any","retainClosedSubplans":true,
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
