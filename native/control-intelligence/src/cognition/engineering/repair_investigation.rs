//! Autonomous, bounded source repair investigation. This orchestrates the
//! original typed WP09 repair frontier and independent comparator; it does not
//! implement a second interpreter, mutate a checkout, or choose host effects.
use super::{comparison,digest,encode,evaluation,nonempty,observations,resident_bytes,search,Grammar};
use serde::{Deserialize,Serialize};
use serde_json::{json,Value};
use std::collections::BTreeSet;
use std::sync::atomic::{AtomicBool,Ordering};

const DOMAIN:&str="control.engineering.repair-investigation";
const SCHEMA:&str="asterion.control.engineering.repair-investigation/1";
#[derive(Serialize,Deserialize)]
#[serde(rename_all="camelCase")]
struct Investigation{
    schema:String,source_root:String,source_revision:String,source_sha256:String,
    original:Value,original_digest:String,fit_roots:BTreeSet<String>,cases:Value,
    assessment_pin:String,search:Value,comparison:Option<Value>,candidate:Option<Value>,
    final_result:Option<Value>,phase:String,rounds:u64,
}
fn seal(s:&Investigation)->Result<Value,String>{
    let state=encode(s)?;
    Ok(json!({"state":state,"digest":digest(DOMAIN,&state)?}))
}
fn start(q:&Value)->Result<Investigation,String>{
    let source_root=nonempty(q,"sourceRoot")?;
    let source_revision=nonempty(q,"sourceRevision")?;
    let source=nonempty(q,"sourceText")?;
    let source_sha256=asterion_store::persistence::hash(source.as_bytes());
    if q["sourceSha256"]!=source_sha256{return Err("E_REVISION: repair source SHA-256".into());}
    let original:Value=serde_json::from_str(&source).map_err(|e|format!("E_SOURCE_PROFILE: exact WP09 program JSON required: {e}"))?;
    if original["schema"]!="asterion.program/1"{return Err("E_SOURCE_PROFILE: admitted pure WP09 program only".into());}
    let grammar=Grammar::read(&q["grammar"])?;
    let mut fit_roots=BTreeSet::from([source_root.clone()]);
    fit_roots.extend(grammar.productions.iter().flat_map(|p|p.source_roots.iter().cloned()));
    fit_roots.extend(grammar.source_digests.keys().cloned());
    let fit=observations(&q["observations"],true)?;
    fit_roots.extend(fit.iter().map(|o|o.source_root.clone()));
    let cases=observations(&q["cases"],false)?;
    if !cases.iter().any(|c|c.partition=="evaluation")||!cases.iter().any(|c|c.partition=="retention")||
       cases.iter().any(|c|c.partition=="fit"||fit_roots.contains(&c.source_root)){
        return Err("E_SCOPE: disjoint developmental evaluation and retention required".into());
    }
    // Validate the assessment contract before search, without exposing its
    // inputs or expected outputs to the search engine.
    evaluation::start_evaluation(&json!({"program":original,"trainingRoots":fit_roots,"cases":q["cases"]}))?;
    let mut request=json!({"program":original,"grammar":q["grammar"],"observations":q["observations"]});
    for field in ["inputTypes","repairScope","absoluteTolerances"]{
        if let Some(v)=q.get(field){request[field]=v.clone();}
    }
    let frontier=search::start_search(&request,true)?;
    Ok(Investigation{schema:SCHEMA.into(),source_root,source_revision,source_sha256,
        original_digest:digest("control.engineering.source",&original)?,original,fit_roots,cases:q["cases"].clone(),
        assessment_pin:digest("control.engineering.repair-assessment",&q["cases"])?,search:frontier,
        comparison:None,candidate:None,final_result:None,phase:"search".into(),rounds:0})
}
fn open(cp:&Value)->Result<Investigation,String>{
    if cp["digest"]!=digest(DOMAIN,&cp["state"])?{return Err("E_INTEGRITY: repair investigation checkpoint".into());}
    let s:Investigation=serde_json::from_value(cp["state"].clone()).map_err(|e|e.to_string())?;
    if s.schema!=SCHEMA||s.original_digest!=digest("control.engineering.source",&s.original)?||
        s.assessment_pin!=digest("control.engineering.repair-assessment",&s.cases)?||
        !matches!(s.phase.as_str(),"search"|"compare"|"done")||
        (s.phase=="compare"&&s.candidate.is_none())||(s.phase=="done"&&s.final_result.is_none()){
        return Err("E_REVISION: invalid repair investigation state".into());
    }
    Ok(s)
}
fn compare_request(s:&Investigation)->Result<Value,String>{
    let c=s.candidate.as_ref().ok_or("E_INVARIANT: missing frozen candidate")?;
    Ok(json!({"baseline":"retained-original","candidates":[
        {"id":"retained-original","program":s.original,"trainingRoots":s.fit_roots},
        {"id":"frozen-repair","program":c["program"],"trainingRoots":c["trainingRoots"],"origin":c["sourceProposal"]}],
        "cases":s.cases}))
}
pub(super) fn execute(q:&Value,cancel:&AtomicBool)->Result<Value,String>{
    let mut s=if let Some(cp)=q.get("checkpoint"){
        if ["sourceRoot","sourceRevision","sourceSha256","sourceText","grammar","observations","cases","inputTypes","repairScope","absoluteTolerances"]
            .iter().any(|k|q.get(*k).is_some()){
            return Err("E_REVISION: frozen investigation inputs cannot be replaced on resume".into());
        }
        open(cp)?
    }else{start(q)?};
    let mut grant=q.get("grant").cloned().unwrap_or(json!({}));
    if !grant.is_object(){return Err("E_TYPE: investigation grant".into());}
    let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);
    let reserved=resident_bytes(&encode(&s)?)?.saturating_mul(2);
    let mut blocker=Value::Null;let mut progressed=false;let mut receipt=Value::Null;
    if s.phase!="done"{
        if cancel.load(Ordering::Acquire){blocker=json!({"kind":"interrupted"});}
        else if reserved>=memory{blocker=json!({"kind":"memory","minimumMemoryBytes":reserved.saturating_add(1)});}
        else{
            grant["memoryBytes"]=json!(memory-reserved);
            match s.phase.as_str(){
                "search"=>{
                    let result=search::resume_search(&s.search,&grant,cancel)?;
                    receipt=result["receipt"].clone();
                    s.search=result["checkpoint"].clone();
                    progressed=receipt["schedulingStepsThisGrant"].as_u64().unwrap_or(0)>0||
                        receipt["nativeStepsThisGrant"].as_u64().unwrap_or(0)>0;
                    match result["state"].as_str(){
                        Some("candidate")=>{
                            let mut c=result["candidate"].clone();
                            if c["sourceProposal"]["beforeDigest"]!=s.original_digest||
                                c["sourceProposal"]["replacementProgram"]!=c["program"]||
                                c["programDigest"]!=digest("control.engineering.source",&c["program"])?{
                                return Err("E_INVARIANT: repair source provenance mismatch".into());
                            }
                            let mut roots:BTreeSet<String>=serde_json::from_value(c["trainingRoots"].clone()).map_err(|e|e.to_string())?;
                            roots.extend(s.fit_roots.iter().cloned());c["trainingRoots"]=json!(roots);
                            s.candidate=Some(c);s.phase="compare".into();progressed=true;
                        },
                        Some("grammar-exhausted")=>{
                            s.phase="done".into();s.final_result=Some(json!({"outcome":"no-assessed-repair","reason":result["reason"],"receipt":receipt}));
                            progressed=true;
                        },
                        Some("suspended"|"blocked")=>{blocker=result["reason"].clone();},
                        _=>return Err("E_INVARIANT: unknown repair search state".into()),
                    }
                },
                "compare"=>{
                    let mut request=if let Some(cp)=&s.comparison{json!({"checkpoint":cp})}else{compare_request(&s)?};
                    request["grant"]=grant;
                    let result=comparison::execute(&request,cancel)?;
                    receipt=result["receipt"].clone();
                    progressed=receipt["nativeStepsThisGrant"].as_u64().unwrap_or(0)>0||
                        s.comparison.as_ref().map(|c|&c["state"]["candidateIndex"])!=Some(&result["checkpoint"]["state"]["candidateIndex"]);
                    s.comparison=Some(result["checkpoint"].clone());
                    if result["complete"]==true{
                        let recommended=result["assessment"]["recommendedForReview"]=="frozen-repair";
                        let all_passed=result["assessment"]["alternatives"].as_array().is_some_and(|rows|
                            rows.iter().any(|r|r["id"]=="frozen-repair"&&r["allRequiredCasesPassed"]==true));
                        let mut final_result=result;final_result.as_object_mut().unwrap().remove("checkpoint");
                        s.final_result=Some(json!({"outcome":if recommended&&all_passed{"reviewable-developmental-repair"}else{"repair-not-supported"},
                            "comparison":final_result,"candidateFrozenBeforeAssessment":true}));
                        s.phase="done".into();progressed=true;
                    }else{blocker=result["blocker"].clone();}
                },
                _=>unreachable!(),
            }
        }
    }
    if progressed{s.rounds=s.rounds.checked_add(1).ok_or("E_RESOURCE: repair investigation counter")?;}
    let complete=s.phase=="done";
    Ok(json!({"state":if complete{"completed"}else{"suspended"},"complete":complete,
        "objectiveComplete":false,"checkpoint":seal(&s)?,"phase":s.phase,
        "sourceRoot":s.source_root,"sourceRevision":s.source_revision,"sourceSha256":s.source_sha256,
        "originalProgramDigest":s.original_digest,"assessmentPin":s.assessment_pin,
        "candidate":s.candidate,"result":s.final_result,"blocker":blocker,"receipt":receipt,
        "progress":{"rounds":s.rounds,"zeroProgress":!progressed&&!complete,"retainedEstimateBytes":reserved},
        "assessmentScope":"source-disjoint caller-supplied developmental cases; no protected evaluation",
        "qualificationAuthorized":false,"activationAuthorized":false,"publicationAuthorized":false,"hostEffectsExecuted":false}))
}

#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn actual_repair_then_disjoint_regression(){
        let c=AtomicBool::new(false);
        let source=json!({"schema":"asterion.program/1","numericPolicy":"strict-reference-v1","functions":{},
            "body":{"op":"integer","operator":"add","args":[{"op":"input","path":"/x"},{"op":"const","value":1}]}});
        let text=serde_json::to_string(&source).unwrap();
        let q=json!({"sourceRoot":"inert-source","sourceRevision":"1","sourceSha256":asterion_store::persistence::hash(text.as_bytes()),"sourceText":text,
            "grammar":{"schema":"asterion.control.program-productions/1","start":"integer","functions":{},"sourceDigests":{},
                "productions":[{"id":"twice","resultType":"integer","template":{"op":"integer","operator":"mul","args":[{"op":"input","path":"/x"},{"op":"const","value":2}]},
                    "requires":{},"sourceRoots":["inert-grammar"]}]},
            "inputTypes":{"/x":"integer"},"observations":[
                {"id":"a","sourceRoot":"fit-a","partition":"fit","input":{"x":2},"output":4},
                {"id":"b","sourceRoot":"fit-b","partition":"fit","input":{"x":3},"output":6}],
            "cases":[{"id":"new","sourceRoot":"eval-new","partition":"evaluation","input":{"x":5},"output":10},
                {"id":"retain","sourceRoot":"retain-old","partition":"retention","input":{"x":1},"output":2}],
            "grant":{"steps":128,"executionSteps":128,"primitiveWork":1000000,"memoryBytes":268435456u64}});
        let mut r=execute(&q,&c).unwrap();
        for _ in 0..256{
            if r["complete"]==true{break;}
            r=execute(&json!({"checkpoint":r["checkpoint"],"grant":q["grant"]}),&c).unwrap();
        }
        assert_eq!(r["result"]["outcome"],"reviewable-developmental-repair","{r}");
        assert_eq!(r["result"]["candidateFrozenBeforeAssessment"],true);
        assert_eq!(r["publicationAuthorized"],false);
        assert!(execute(&json!({"checkpoint":r["checkpoint"],"cases":[]}),&c).is_err());
        let mut collision=q;collision["cases"][0]["sourceRoot"]=json!("fit-a");
        assert!(execute(&collision,&c).is_err());
    }
}
