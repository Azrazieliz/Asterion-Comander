//! Evidence-driven self-improvement for the owned portable native program
//! layer: formulate a missing behavior obligation from an actual disputed
//! source/affected stage; construct a new pure candidate from fresh source
//! examples; execute the old stage against exactly the same fresh assessment.
//! This is an actual differential candidate cycle, not an activation grant.
use serde_json::{json,Value};
use std::collections::BTreeSet;
use std::sync::atomic::{AtomicBool,Ordering};
type R<T>=Result<T,String>;
fn sha(s:&str)->String{asterion_store::persistence::hash(s.as_bytes())}
fn st<'a>(v:&'a Value,k:&str)->R<&'a str>{v[k].as_str().filter(|s|!s.is_empty()).ok_or_else(||format!("E_TYPE: knowledge improvement {k}"))}
fn seal(v:&Value)->Value{json!({"body":v,"digest":sha(&v.to_string())})}
fn cancelled(c:&AtomicBool)->R<()>{if c.load(Ordering::Acquire){Err("E_CANCELLED: original competence improvement".into())}else{Ok(())}}
fn ports(shape:&Value,path:&str,out:&mut Vec<(String,Value)>){
    if shape["optional"]==true||shape["nullable"]==true{return;}
    if let Some(fields)=shape["fields"].as_object(){for(k,v)in fields{ports(v,&format!("{path}/{}",k.replace('~',"~0").replace('/',"~1")),out);}}
    else if matches!(shape["kind"].as_str(),Some("integer"|"number"|"boolean"|"string"))&&!path.is_empty(){out.push((path.into(),shape.clone()));}
}
pub(super) fn proposals(q:&Value,dependencies:&Value,c:&AtomicBool)->R<Vec<Value>>{
    let mut result=Vec::new();
    for affected in dependencies["affectedSkills"].as_array().into_iter().flatten(){
        cancelled(c)?;
        let name=st(affected,"skillName")?;
        let cap=q["skills"].get(name).ok_or("E_SCOPE: affected original skill unavailable")?;
        super::native_skill::validate_capsule(cap)?;
        if cap["digest"]!=affected["skillDigest"]{return Err("E_INTEGRITY: affected original skill changed".into());}
        // Target exact diagnosed stage when source support identified it;
        // otherwise keep all stages as candidates, never invent a culprit.
        let stages: BTreeSet<_>=affected["revalidationReasons"].as_array().into_iter().flatten().filter_map(|r|r["stageId"].as_str()).collect();
        for stage in cap["body"]["stages"].as_array().into_iter().flatten(){
            if !stages.is_empty()&&!stages.contains(st(stage,"id")?){continue;}
            let mut fields=Vec::new();ports(&stage["outputShape"],"",&mut fields);
            for (path,shape) in fields{
                let role=path.rsplit('/').next().unwrap().replace("~1","/").replace("~0","~");
                let objective=format!("Re-establish {} for {}. Original capability objective: {}. Preserve the existing typed input contract and compare the old and revised source mechanism on separately observed fresh outcomes.",
                    role,name,st(stage,"sourceObjective")?);
                let mut contract=json!({"schema":"asterion.control.knowledge-improvement-contract/1","originalObjective":q["objective"],
                    "revisedConstructionObjective":objective,"baselineSkillName":name,"baselineSkillDigest":cap["digest"],
                    "baselineStageId":stage["id"],"baselineProgramDigest":stage["programDigest"],"baselineInputShape":stage["inputShape"],
                    "baselineOutputPath":path,"requiredOutputShape":shape,"logicalRole":role,
                    "actualSourceRevalidationReasons":affected["revalidationReasons"],"sourceDefectAlreadyEstablished":false,
                    "requiresOriginalConstructionAndFreshIndependentAssessment":true,"requiresDifferentialBaselineExecution":true,
                    "activationAuthorized":false,"externalEffectsAuthorized":false,"publicationAuthorized":false});
                contract["improvementDigest"]=json!(sha(&contract.to_string()));result.push(contract);
                if result.len()>64{return Ok(result);}
            }
        }
    }
    Ok(result)
}
pub(super) fn improve(q:&Value,c:&AtomicBool)->R<Value>{
    cancelled(c)?;
    let revision=&q["knowledgeRevision"];let b=&revision["body"];
    if revision["digest"]!=sha(&b.to_string())||b["schema"]!="asterion.control.knowledge-competence-revision/1"||
        b["originalObjective"]!=q["objective"]||b["externalEffectsAuthorized"]!=false{return Err("E_SCOPE: exact current original knowledge revision required".into());}
    let contract=b["improvementContracts"].as_array().into_iter().flatten().find(|r|r["improvementDigest"]==q["selectedImprovementDigest"])
        .ok_or("E_SCOPE: exact selected original improvement contract required")?;
    let name=st(contract,"baselineSkillName")?;let cap=q["skills"].get(name).ok_or("E_SCOPE: original baseline skill unavailable")?;
    super::native_skill::validate_capsule(cap)?;
    if cap["digest"]!=contract["baselineSkillDigest"]{return Err("E_SCOPE: original baseline skill changed".into());}
    let stage=cap["body"]["stages"].as_array().unwrap().iter().find(|s|s["id"]==contract["baselineStageId"]&&s["programDigest"]==contract["baselineProgramDigest"])
        .ok_or("E_SCOPE: exact original baseline stage changed")?;
    for r in q["sourceObservations"].as_array().into_iter().flatten(){
        if !q["evaluationSourceIds"].as_array().into_iter().flatten().any(|id|id==&r["sourceId"]){continue;}
        if stage["originalEvidenceSources"].as_array().into_iter().flatten().any(|s|s["sourceId"]==r["sourceId"]||s["sourceSha256"]==r["sourceSha256"]){
            return Err("E_SCOPE: revised candidate assessment must use sources separate from original baseline construction and qualification".into());
        }
    }
    let role=st(contract,"logicalRole")?;
    // The logical role is not arbitrarily invented: it is the actual old
    // output port. Reacquire from original examples, not the disputed output.
    let goal=seal(&json!({"schema":"asterion.control.goal-backward-workflow-draft/1","originalObjective":contract["revisedConstructionObjective"],
        "status":"workflow-competence-unresolved","missingEvidence":[{"node":"revised-stage","inputPath":contract["baselineOutputPath"],
            "logicalRole":role,"requiredShape":contract["requiredOutputShape"],"reason":"no established producer or original observation"}],
        "originalRevisionContract":contract,"externalEffectsAuthorized":false}));
    let mut child=q.clone();child["goalDraft"]=goal;child["selectedGap"]=json!({"node":"revised-stage","inputPath":contract["baselineOutputPath"]});
    // Do not feed the previous defective implementation as a complete
    // answer. Other retained mechanisms and exact selected source code
    // remain available to the owned grammar search.
    if let Some(skills)=child["skills"].as_object_mut(){skills.remove(name);}
    if !q["checkpoint"].is_null(){child["checkpoint"]=q["checkpoint"].clone();}
    let mut state=if q["differentialCheckpoint"].is_null(){Value::Null}else{
        let d=&q["differentialCheckpoint"];if d["digest"]!=sha(&d["body"].to_string()){return Err("E_INTEGRITY: differential improvement cursor".into());}
        d["body"].clone()
    };
    if state.is_null(){
        let result=super::goal_competence_acquisition::acquire(&child,c)?;
        if result["state"]!="acquired-source-derived-workflow-competence"{
            return Ok(json!({"state":"continue-original-knowledge-improvement-construction","selectedImprovement":contract,
                "construction":result,"activationAuthorized":false,"externalEffectsAuthorized":false}));
        }
        let cases=super::goal_competence_acquisition::original_assessment_cases(&child,c)?;
        state=json!({"schema":"asterion.control.differential-knowledge-improvement-cursor/1","contractDigest":contract["improvementDigest"],
            "candidateReceipt":result,"originalAssessmentCasesDigest":sha(&json!(cases).to_string()),"at":0,"child":null,"baselineReceipts":[]});
    }
    let cases=super::goal_competence_acquisition::original_assessment_cases(&child,c)?;
    if cases.iter().any(|r|stage["sourceExamples"].as_array().into_iter().flatten().any(|s|s["input"]==r["input"])){
        return Err("E_EVIDENCE: revised assessment repeats baseline construction inputs".into());
    }
    if state["contractDigest"]!=contract["improvementDigest"]||state["originalAssessmentCasesDigest"]!=sha(&json!(cases).to_string()){
        return Err("E_SCOPE: exact current original differential assessment changed".into());
    }
    super::native_skill::validate_capsule(&state["candidateReceipt"]["capsule"])?;
    if state["candidateReceipt"]["sourceDisjointEvaluationPassed"]!=true{return Err("E_EVIDENCE: original revised candidate assessment missing".into());}
    let at=state["at"].as_u64().ok_or("E_TYPE: differential assessment row")? as usize;
    if at>cases.len()||state["baselineReceipts"].as_array().is_none_or(|r|r.len()!=at){return Err("E_INTEGRITY: differential assessment continuation position".into());}
    if at==cases.len(){
        let receipts=state["baselineReceipts"].as_array().unwrap();
        let mismatches=receipts.iter().filter(|r|r["matchesIndependentOriginalOutcome"]==false).count();
        return Ok(json!({"state":if mismatches>0{"revised-native-mechanism-differential-improvement-established"}else{"revised-native-mechanism-no-observed-improvement"},
            "selectedImprovement":contract,"oldBaseline":cap,"revisedCandidate":state["candidateReceipt"],"baselineDifferentialReceipts":receipts,
            "originalBaselineMismatchCount":mismatches,"freshIndependentCandidateMatchedAllObservedOutcomes":true,
            "actualDifferentialImprovementEstablished":mismatches>0,"actualImprovementScope":"selected-owned-native-stage-output-on-fresh-original-assessment","fullSkillGraphRegressionEvaluationStillRequired":true,
            "reversibleActivationCandidateOnly":true,"rollbackBaselineDigest":cap["digest"],"activationAuthorized":false,"externalEffectsAuthorized":false}));
    }
    let row=&cases[at];let original_input=&row["input"];
    // Only compare like-for-like: exact existing stage input field shape.
    // If the original role is nested or renamed, a separately reviewed
    // semantic interface adapter is required instead of assuming equivalence.
    let fields=stage["inputShape"]["fields"].as_object().ok_or("E_SCOPE: baseline requires a separately reviewed input adapter")?;
    let actual=original_input.as_object().ok_or("E_TYPE: original assessment inputs")?;
    if fields.keys().any(|k|!actual.contains_key(k))||actual.keys().any(|k|!fields.contains_key(k)){
        return Ok(json!({"state":"review-baseline-input-role-correspondence","baselineInputShape":stage["inputShape"],
            "selectedOriginalInputRoles":actual.keys().collect::<Vec<_>>(),"revisedCandidate":state["candidateReceipt"],
            "differentialCheckpoint":seal(&state),"activationAuthorized":false,"externalEffectsAuthorized":false}));
    }
    if state["child"].is_null(){state["child"]=super::continuation::start(&stage["program"],original_input)?;}
    let actual=super::continuation::resume(&state["child"],&q["grant"],c)?;
    if actual["state"]=="suspended"{state["child"]=actual["checkpoint"].clone();}
    else if actual["state"]=="completed"{
        let value=actual["result"].pointer(st(contract,"baselineOutputPath")?).ok_or("E_EVIDENCE: baseline output role was not produced")?;
        state["baselineReceipts"].as_array_mut().unwrap().push(json!({"originalCaseId":row["id"],"originalInputSha256":sha(&original_input.to_string()),
            "expectedOutcomeSha256":sha(&row["output"].to_string()),"actualBaselineOutcomeSha256":sha(&value.to_string()),
            "matchesIndependentOriginalOutcome":value==&row["output"],"actualBaselineExecutionReceipt":actual["receipt"]}));
        state["at"]=json!(at+1);state["child"]=Value::Null;
    }else{return Ok(json!({"state":"baseline-differential-execution-blocked","actualBaselineExecution":actual,"activationAuthorized":false,"externalEffectsAuthorized":false}));}
    Ok(json!({"state":"continue-original-knowledge-improvement-differential","differentialCheckpoint":seal(&state),
        "completedBaselineComparisonCount":state["at"],"activationAuthorized":false,"externalEffectsAuthorized":false}))
}
