//! Isolated ordinary-source question investigation: existing chart, inference,
//! independent proof replay, conjunctive queries. Assertions stay conditional.
use super::*;
use crate::cognition::{semantic,workspace};

use super::super::scoped_question::{KIND,DOMAIN};
const FIELDS:&[&str]=&["sourceRoot","sourceRevision","sourceSha256","sourceText","language","model","question","questionLanguage","questionSource","time"];

fn initial(q:&Value)->Result<Value,String>{
    let question=text(q,"question")?;
    let question_source=text(q,"questionSource")?;
    if question_source==text(q,"sourceRoot")?{return Err("E_DOCUMENT: question and source identities must differ".into());}
    if q.get("time").is_some_and(|v|!v.is_null()&&v.as_i64().is_none()){return Err("E_TYPE: exact question time".into());}
    let mut source=json!({});
    for k in &FIELDS[..6]{if let Some(v)=q.get(*k){source[*k]=v.clone();}}
    let pins=FIELDS.iter().filter_map(|field|q.get(*field).map(|value|(*field,value))).map(|(field,value)|
        Ok((field.to_owned(),digest("control-document-question-input",value)?)))
        .collect::<Result<std::collections::BTreeMap<_,_>,String>>()?;
    Ok(json!({"schema":KIND,"inputPins":pins,"source":source,"question":question,"questionSource":question_source,
        "questionLanguage":q["questionLanguage"],"time":q["time"],"phase":"acquire","pending":null,
        "document":null,"knowledge":null,"meaning":null,"interpretations":null,"answer":null,"work":0,"blocker":null}))
}
fn block(s:&mut Value,kind:&str,detail:&Value){s["phase"]=json!("blocked");s["blocker"]=json!({"kind":kind,"detail":detail});}
fn step(s:&mut Value,work:u64,memory:u64,cancel:&AtomicBool)->Result<u64,String>{
    let grant=json!({"work":work,"memoryBytes":memory});
    let (out,receipt)=match s["phase"].as_str().ok_or("E_DOCUMENT: phase")?{
        "acquire"=>{
            let mut r=if s["pending"].is_null(){s["source"].clone()}else{json!({"checkpoint":s["pending"]})};
            r["grant"]=grant;
            let out=acquire(&r,cancel)?;
            if out["complete"]==true{
                let state=load(&json!({"checkpoint":out["checkpoint"]}),cancel)?;
                s["document"]=json!({"sourceRoot":state.source_root,"sourceRevision":state.source_revision,"sourceSha256":state.source_sha256,
                    "records":out["records"],"sourceRoots":out["sourceRoots"],"model":state.model});
                s["knowledge"]=out["knowledge"].clone();s["source"]=Value::Null;s["pending"]=Value::Null;s["phase"]=json!("interpret");s["blocker"]=Value::Null;
            }else{
                s["pending"]=out["checkpoint"].clone();s["blocker"]=out["blocker"].clone();
                // The sealed child already retains the exact source and
                // acquired model. Keep only the original source coordinates
                // here; the outer input pins still enforce caller identity.
                if let Some(source)=s["source"].as_object_mut(){source.remove("sourceText");source.remove("model");}
            }
            (out,"/progress/workThisGrant")
        },
        "interpret"=>{
            let mut r=json!({"model":s["document"]["model"],"text":s["question"],"grant":grant});
            if !s["questionLanguage"].is_null(){r["language"]=s["questionLanguage"].clone();}
            if !s["pending"].is_null(){r["checkpoint"]=s["pending"].clone();}
            let retry=!s["retainedQuestionChart"].is_null();let mut foreign_charge=None;let mut out=if retry{s["retainedQuestionChart"].clone()}else{parse(&r,cancel)?};s["interpretations"]=out["interpretations"].clone();
            let interpretation=&out["interpretations"][0];
            if out["state"]=="suspended"{
                s["pending"]=out["checkpoint"].clone();s["blocker"]=json!({"kind":out["suspension"],"policyBoundary":out["policyBoundary"]});
            }else if out["state"]=="understood"&&out["completeSearch"]==true&&interpretation["surfaceReplayed"]==true&&
                interpretation["meaning"]["act"]=="query"&&interpretation["meaning"].as_object().is_some_and(|object|
                    object.keys().all(|key|matches!(key.as_str(),"act"|"atoms"))){
                let atoms:Vec<Atom>=typed(&interpretation["meaning"]["atoms"])?;
                for a in &atoms{a.validate(false)?;}
                if atoms.is_empty(){block(s,"empty-query",&out);}
                else{s["meaning"]=interpretation["meaning"].clone();s["pending"]=Value::Null;s["phase"]=json!("reason");s["blocker"]=Value::Null;}
            }else{
                let question=s["question"].as_str().ok_or("E_DOCUMENT: original question")?;
                let source=s["questionSource"].as_str().ok_or("E_DOCUMENT: original question source")?;
                let declared=s["questionLanguage"].as_str().unwrap_or("en");
                let native_language=if matches!(declared,"fr"|"de"|"ja"){declared.to_owned()}else{let id=control_language_structure::language_id_runtime::identify(question,memory/4).unwrap_or(Value::Null);id["bestCandidate"].as_str().filter(|l|matches!(*l,"fr"|"de"|"ja")&&id["sourceEvidenceQualified"]==true&&id["relativeSourceEvidenceQualified"]==true).unwrap_or("en").to_owned()};
                if native_language!="en"{
                    let chart_charge=if retry{0}else{out["progress"]["grantWork"].as_u64().unwrap_or(0)};
                    let foreign_grant=work.saturating_sub(chart_charge);
                    if foreign_grant==0{s["retainedQuestionChart"]=out.clone();s["pending"]=Value::Null;s["blocker"]=json!({"kind":"work-grant","scope":"original multilingual source question interpretation"});foreign_charge=Some(chart_charge);}
                    else{
                        let foreign=workspace::original_foreign_document_query(&json!({"question":question,"source":source,"language":native_language,"model":s["document"]["model"],"knowledge":s["knowledge"],"cursor":s["foreignScopedQuestionCursor"],"grant":{"work":foreign_grant,"memoryBytes":memory}}),cancel)?;
                        foreign_charge=Some(chart_charge.saturating_add(foreign["actualWorkThisGrant"].as_u64().unwrap_or(0)));
                        match foreign["state"].as_str(){
                            Some("completed")=>{let reading=&foreign["reading"];s["meaning"]=reading["meaning"].clone();s["interpretations"]=json!([reading]);s["pending"]=Value::Null;s["phase"]=json!("reason");s["blocker"]=Value::Null;s.as_object_mut().unwrap().remove("foreignScopedQuestionCursor");}
                            Some("suspended")=>{s["foreignScopedQuestionCursor"]=foreign["cursor"].clone();s["retainedQuestionChart"]=out.clone();s["pending"]=Value::Null;s["blocker"]=if foreign["blocker"].is_null(){json!({"kind":"work-grant","scope":"original multilingual scoped native source question"})}else{foreign["blocker"].clone()};}
                            _=>{s.as_object_mut().unwrap().remove("foreignScopedQuestionCursor");block(s,"unresolved-or-nonquery-meaning",&foreign);}
                        }
                    }
                }else{match workspace::document_open_reading(question,source,&s["document"]["model"],Some(&s["knowledge"]),true,memory,cancel){
                    Ok(Some(reading))=>{s["meaning"]=reading["meaning"].clone();s["interpretations"]=json!([reading]);s["pending"]=Value::Null;s["phase"]=json!("reason");s["blocker"]=Value::Null;},
                    Ok(None)=>block(s,"unresolved-or-nonquery-meaning",&out),
                    Err(error)if structural_memory_needed(&error).is_some()=>{s["retainedQuestionChart"]=out.clone();s["pending"]=Value::Null;s["blocker"]=json!({"kind":"memory","minimumMemoryBytes":structural_memory_needed(&error).unwrap(),"chartReceiptRetained":true,"detail":error,"scope":"shared original document question structural reader"});},
                    Err(error)=>return Err(error),
                }}

            }
            if s["phase"]!="interpret"||s["blocker"]["kind"]!="memory"&&s["foreignScopedQuestionCursor"].is_null()&&foreign_charge.is_none(){s.as_object_mut().unwrap().remove("retainedQuestionChart");}
            if let Some(charged)=foreign_charge{out["progress"]["grantWork"]=json!(charged);}else if retry{out["progress"]["grantWork"]=json!(if s["phase"]=="interpret"{0u64}else{1u64});}
            (out,"/progress/grantWork")
        },
        "reason"=>{
            let out=semantic::execute_cancelable(&json!({"operation":"cognition.semantic.reason","checkpoint":s["knowledge"],"workGrant":work,"memoryBytes":memory}),cancel)?;
            s["knowledge"]=out["checkpoint"].clone();
            if out["state"]=="blocked"{block(s,"semantic-inference",&out);}
            else if out["complete"]==true{s["phase"]=json!("verify");s["pending"]=Value::Null;s["blocker"]=Value::Null;}
            else{s["blocker"]=out["suspensionReason"].clone();}
            (out,"/progress/workThisGrant")
        },
        "verify"=>{
            let k:ReasonState=typed(&s["knowledge"])?;k.validate_resume()?;
            let mut r=if s["pending"].is_null(){json!({"facts":k.bases,"rules":k.rules,"beliefs":k.beliefs})}else{json!({"checkpoint":s["pending"]})};
            r["operation"]=json!("cognition.semantic.verify");r["workGrant"]=json!(work);r["memoryBytes"]=json!(memory);
            let out=semantic::execute_cancelable(&r,cancel)?;
            if out["state"]=="blocked"{block(s,"proof-replay",&out);}
            else if out["verified"]==true{s["phase"]=json!("query");s["pending"]=Value::Null;s["blocker"]=Value::Null;}
            else{s["pending"]=out["checkpoint"].clone();s["blocker"]=out["blocker"].clone();}
            (out,"/progress/workThisGrant")
        },
        "query"=>{
            let k:ReasonState=typed(&s["knowledge"])?;k.validate_resume()?;
            let atoms:Vec<Atom>=typed(&s["meaning"]["atoms"])?;
            let cp=(!s["pending"].is_null()).then_some(&s["pending"]);
            let out=workspace::query::execute(&k,&atoms,s["time"].as_i64(),cp,&grant,
                workspace::query::Projection::SourceConditional,s["meaning"].get("excludedBinding").filter(|v|!v.is_null()),cancel)?;
            if out["complete"]==true{
                let mut answer=out["answer"].clone();
                // Document facts deliberately remain hypotheses. A grounded
                // conditional receipt is useful evidence but never a world
                // fact or permission. The native join returns conditional
                // bindings separately and preserves contrary source evidence.
                if answer["status"]=="unknown"&&answer["conjuncts"].as_array().is_some_and(|rows|
                    !rows.is_empty()&&rows.iter().all(|row|matches!(row["status"].as_str(),Some("conditional"|"supported")))&&
                    rows.iter().any(|row|row["status"]=="conditional")){
                    answer["status"]=json!("conditional");
                }
                answer["sourceTruthIndependentlyEstablished"]=json!(false);
                s["answer"]=answer;s["pending"]=Value::Null;s["phase"]=json!("done");s["blocker"]=Value::Null;
            }
            else{s["pending"]=out["checkpoint"].clone();s["blocker"]=out["blocker"].clone();}
            (out,"/progress/workThisGrant")
        },
        "done"|"blocked"=>return Ok(0),
        _=>return Err("E_DOCUMENT: unknown investigation phase".into()),
    };
    let used=out.pointer(receipt).and_then(Value::as_u64).ok_or("E_DOCUMENT: child receipt missing")?;
    if used>work{return Err("E_RESOURCE: document question child exceeded grant".into());}Ok(used)
}
pub(in crate::cognition::language) fn execute(q:&Value,cancel:&AtomicBool)->Result<Value,String>{
    cancelled(cancel)?;
    let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(64<<20);
    let work=q["grant"]["work"].as_u64().unwrap_or(10000);
    if memory==0||work==0{return Err("E_RESOURCE: positive question grants".into());}
    let resident=|v:&Value|->Result<u64,String>{Ok((serde_json::to_vec(v).map_err(|e|e.to_string())?.len() as u64).saturating_mul(4))};
    if resident(q)?>memory{return Err("E_RESOURCE: question input residency".into());}
    let mut s=if let Some(cp)=q.get("checkpoint"){
        if cp["schema"]!=KIND||cp["digest"]!=digest(DOMAIN,&cp["state"])?{
            return Err("E_REVISION: document question scope or continuation changed".into());
        }
        for field in FIELDS{
            if let Some(value)=q.get(*field){
                if cp["state"]["inputPins"][*field]!=digest("control-document-question-input",value)?{
                    return Err("E_REVISION: document question input changed".into());
                }
            }
        }
        cp["state"].clone()
    }else{initial(q)?};
    if s["schema"]!=KIND{return Err("E_DOCUMENT: cursor schema".into());}
    let before=digest(DOMAIN,&s)?;let retained=resident(&s)?;
    let used=if retained>=memory{s["blocker"]=json!({"kind":"memory","minimumMemoryBytes":retained.saturating_add(1)});0}
        else{let used=step(&mut s,work,memory-retained,cancel)?;if let Some(n)=s["blocker"]["minimumMemoryBytes"].as_u64(){s["blocker"]["minimumMemoryBytes"]=json!(n.saturating_add(retained));}used};
    s["work"]=json!(s["work"].as_u64().ok_or("E_DOCUMENT: work counter")?.checked_add(used).ok_or("E_RESOURCE: work counter overflow")?);
    let pin=digest(DOMAIN,&s)?;
    let done=s["phase"]=="done";let blocked=s["phase"]=="blocked";
    let checkpoint=json!({"schema":KIND,"digest":pin,"state":s});
    if resident(&checkpoint)?>memory{return Err("E_RESOURCE: question continuation residency".into());}
    let mut source_roots=BTreeSet::from([text(&s,"questionSource")?.to_owned()]);
    for field in ["/source/sourceRoot","/document/sourceRoot"]{if let Some(root)=s.pointer(field).and_then(Value::as_str){source_roots.insert(root.into());}}
    if let Some(roots)=s["document"]["sourceRoots"].as_array(){source_roots.extend(roots.iter().filter_map(Value::as_str).map(str::to_owned));}
    let mut document=if done||blocked{s["document"].clone()}else{Value::Null};
    if let Some(d)=document.as_object_mut(){d.remove("model");d.remove("context");}
    Ok(json!({"state":if done{"completed"}else if blocked{"blocked"}else{"suspended"},"complete":done,
        "phase":s["phase"],"objectiveComplete":false,"checkpoint":checkpoint,"answer":s["answer"],"meaning":s["meaning"],
        "document":document,"interpretations":s["interpretations"],"sourceRoots":source_roots,
        "blocker":s["blocker"],"progress":{"workThisGrant":used,"workTotal":s["work"],"zeroProgress":!done&&!blocked&&used==0&&before==pin},
        "proofReplayCompleted":done,"sourceTruthIndependentlyEstablished":false,"externalEffectsAuthorized":false,"independentQualification":false}))
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn ordinary_question_has_only_conditional_evidence(){
        let c=AtomicBool::new(false);let source="Nexus uses memory.";
        let mut r=execute(&json!({"sourceRoot":"authored-document","sourceRevision":"1","sourceText":source,
            "sourceSha256":asterion_store::persistence::hash(source.as_bytes()),"language":"en",
            "question":"Does Nexus use memory?","questionLanguage":"en","questionSource":"authored-question",
            "grant":{"work":100000,"memoryBytes":268435456u64}}),&c).unwrap();
        for _ in 0..128{if r["state"]!="suspended"{break;}r=execute(&json!({"checkpoint":r["checkpoint"],
            "grant":{"work":100000,"memoryBytes":268435456u64}}),&c).unwrap();}
        assert_eq!(r["state"],"completed","{r}");assert_eq!(r["answer"]["status"],"conditional");
        assert_eq!(r["proofReplayCompleted"],true);assert_eq!(r["sourceTruthIndependentlyEstablished"],false);
    }
}
