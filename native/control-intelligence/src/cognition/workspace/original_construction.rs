//! Native constructive objectives are a normal conversational capability,
//! not a separate user-selected domain mode. The same source-derived
//! engineering candidate and its resumable prospectively checked program
//! are retained in the ordinary Chat task result.
use super::*;
const PROJECT_CATALOG:&str="originalConstructionProjectCatalog";
fn ordinal_project(i:usize)->String{let labels=["first project","second project","third project","fourth project","fifth project","sixth project","seventh project","eighth project"];labels.get(i).map(|v|v.to_string()).unwrap_or_else(||format!("project {}",i+1))}
fn projects(s:&Interaction)->Result<Value,String>{
 let mut rows=vec![];for (i,record) in s.discourse[PROJECT_CATALOG].as_array().into_iter().flatten().enumerate(){
  if record["digest"]!=digest("control.conversation.original-project",&record["body"])?{return Err("E_EVIDENCE: retained original construction project changed".into());}
  rows.push(json!({"label":ordinal_project(i),"candidate":record["body"]}));
 }Ok(json!(rows))
}
fn retain_project(s:&mut Interaction)->Result<(),String>{
 let c=&s.answers["candidate"];if c["schema"]!="asterion.control.composed-mechanisms/1"{return Ok(());}
 let mut body=c.clone();if let Some(row)=body.as_object_mut(){for k in ["generatedFiles","interfaceCandidate","durableProject","architecture","prospectiveEvaluation"]{if matches!(k,"architecture"|"prospectiveEvaluation"){continue;}row.remove(k);}}
 let pin=digest("control.conversation.original-project",&body)?;
 if !s.discourse[PROJECT_CATALOG].is_array(){s.discourse[PROJECT_CATALOG]=json!([]);}
 let rows=s.discourse[PROJECT_CATALOG].as_array_mut().unwrap();
 if rows.iter().any(|r|r["body"]["sourceRoot"]==body["sourceRoot"]){return Ok(());}
 if rows.len()>=8{return Ok(());}rows.push(json!({"body":body,"digest":pin}));Ok(())
}
pub(super) fn begin(s:&mut Interaction,cancel:&AtomicBool)->Result<bool,String>{
    if cancel.load(std::sync::atomic::Ordering::Acquire)||!s.objective_analysis_authorized||!s.meaning.is_null()||
        !s.source.strip_prefix("utterance:").or_else(||s.source.strip_prefix("transient:")).is_some_and(|id|id.len()==64&&id.bytes().all(|c|c.is_ascii_hexdigit())){return Ok(false);}
    let record=&s.discourse[ACQUISITION];
    let grammar=if record.is_object()&&record["digest"]==digest("control.conversation.original-construction-acquisition",&record["body"])?{&record["body"]["grammar"]}else{&Value::Null};
    let catalog=projects(s)?;
    let conditional=if grammar.is_object()&&catalog.as_array().is_some_and(|v|v.len()>=2){crate::cognition::engineering::probe_conditional_project(&s.text,&s.source,&catalog,grammar)?}else{None};
    let probe=if let Some(contract)=conditional{json!({"operation":"cognition.engineering.mechanism.conditional_project","contract":contract})}else{let Some(probe)=crate::cognition::engineering::probe_original_construction(&s.text,&s.source)?else{return Ok(false);};probe};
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
    let operation=s.answers["operation"].as_str().filter(|op|matches!(*op,"cognition.engineering.mechanism.compose"|"cognition.engineering.mechanism.conditional_project")).unwrap_or("cognition.engineering.mechanism.invent");
    let mut request=json!({"operation":operation,"objective":s.text,"sourceRoot":s.source,
        "grant":{"memoryBytes":available,"steps":grant["work"].as_u64().unwrap_or(1),"executionSteps":grant["work"].as_u64().unwrap_or(1)}});
    if operation=="cognition.engineering.mechanism.conditional_project"{let record=&s.discourse[ACQUISITION];if record["digest"]!=digest("control.conversation.original-construction-acquisition",&record["body"])?{return Err("E_EVIDENCE: original project acquisition changed".into());}request["projects"]=projects(s)?;request["grammar"]=record["body"]["grammar"].clone();}
    if let Some(cp)=&s.pending{request["checkpoint"]=cp.clone();}
    let result=crate::cognition::engineering::execute_cancelable(&request,cancel)?;
    experience(s,"engineering.original-construction-continuation",1,None,Value::Null);
    if result["state"]=="suspended"{
        s.pending=Some(result["checkpoint"].clone());s.blocker=result["blocker"].clone();
        crate::cognition::engineering::include_parent_memory(&mut s.blocker,held);return Ok(());
    }
    s.pending=None;s.blocker=Value::Null;
    let known=matches!(result["state"].as_str(),Some("native-incremental-graph-source-proposed"|"native-lifecycle-source-proposed"|"native-indexed-catalog-source-proposed"|"native-replica-algebra-source-proposed"|"native-composite-mechanism-source-proposed"|"native-source-conditional-project-proposed"));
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
    retain_project(s)?;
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
    s.discourse[ACQUISITION]["body"]["sourceDependencies"].as_array().into_iter().flatten().filter_map(Value::as_str).chain(s.discourse[PROJECT_CATALOG].as_array().into_iter().flatten().filter_map(|row|row["body"]["sourceRoot"].as_str()))
}
pub(super) fn retract(s:&mut Interaction,removed:&BTreeSet<String>){
    if roots(s).any(|root|removed.contains(root)){if let Some(row)=s.discourse.as_object_mut(){row.remove(ACQUISITION);}}
    if let Some(rows)=s.discourse[PROJECT_CATALOG].as_array_mut(){rows.retain(|row|row["body"]["sourceRoot"].as_str().is_some_and(|root|!removed.contains(root)));}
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
