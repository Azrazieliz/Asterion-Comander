//! A candidate semantic operator returns a certificate, never authority.
//! Every accepted invocation must execute its body and independently replay
//! the certificate against the exact admitted input facts/rules/goal/time.
use super::*;
use crate::cognition::semantic::{self,Atom,Belief};

const PROFILE:&str="semantic.proof/1";
const DOMAIN:&str="control.development.semantic-consumer";
pub(super) fn applies(m:&Value)->bool{m["schema"]==MECHANISM&&m["contract"]["consumerProfile"]==PROFILE}
pub(super) fn validate_contract(c:&Value)->Result<(),String>{
    if c["consumerProfile"]==PROFILE&&(c["inputTypes"]!=json!({"/facts":"array","/rules":"array","/goal":"object","/time":"integer"})||c["outputType"]!="object"){
        return Err("E_TYPE: semantic proof profile requires exact facts/rules/goal/time and object certificate contract".into());
    }
    Ok(())
}
fn seal(s:&Value)->Result<Value,String>{Ok(json!({"digest":digest(DOMAIN,s)?,"state":s}))}
fn decode<T:serde::de::DeserializeOwned>(v:&Value)->Result<T,String>{
    serde_json::from_value(v.clone()).map_err(|e|format!("E_PROOF: {e}"))
}
fn selected(result:&Value,input:&Value)->Result<Belief,String>{
    let obj=result.as_object().ok_or("E_PROOF: certificate object")?;
    if obj.len()!=2||!obj.contains_key("beliefs")||!obj.contains_key("conclusionIndex"){return Err("E_PROOF: exact certificate shape".into());}
    let index=usize::try_from(result["conclusionIndex"].as_u64().ok_or("E_PROOF: conclusion index")?).map_err(|_|"E_PROOF: index extent")?;
    let b:Belief=decode(result["beliefs"].as_array().and_then(|a|a.get(index)).ok_or("E_PROOF: absent conclusion")?)?;
    let goal:Atom=decode(&input["goal"])?;goal.validate(true)?;
    let time=input["time"].as_i64().ok_or("E_PROOF: exact signed time")?;
    if b.atom!=goal||!b.valid.contains(Some(time)){return Err("E_PROOF: conclusion does not establish exact requested goal at requested time".into());}
    Ok(b)
}
fn add(a:u64,b:u64)->Result<u64,String>{a.checked_add(b).ok_or_else(||"E_RESOURCE: proof receipt overflow".into())}
pub(super) fn run(q:&Value,cancel:&AtomicBool)->Result<Value,String>{
    let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(64<<20);
    let steps=q["grant"]["steps"].as_u64().unwrap_or(512);
    let work=q["grant"]["primitiveWork"].as_u64().unwrap_or(1_000_000);
    if memory==0||steps==0||work==0{return Err("E_RESOURCE: positive proof consumer grants".into());}
    admit_request(q,memory)?;
    let mut s=if let Some(cp)=q.get("checkpoint"){
        if q.get("mechanism").is_some()||q.get("input").is_some()||cp["digest"]!=digest(DOMAIN,&cp["state"])?{
            return Err("E_REVISION: semantic consumer checkpoint or frozen inputs changed".into());
        }
        cp["state"].clone()
    }else{json!({"mechanism":q["mechanism"],"input":q["input"],"phase":"execute","child":null,"certificate":null,
        "proof":null,"verification":null,"transitions":0,"primitiveWork":0,"blocker":null})};
    validate_mechanism(&s["mechanism"])?;verify_input(&s["mechanism"],&s["input"])?;
    if !applies(&s["mechanism"]){return Err("E_PROFILE: semantic consumer mechanism".into());}
    let before=s["transitions"].as_u64().ok_or("E_PROOF: transition counter")?;
    let prior_work=s["primitiveWork"].as_u64().ok_or("E_PROOF: primitive counter")?;
    let mut used_steps=0;let mut used_work=0;
    let reserve=engineering::resident_bytes(&s)?.saturating_mul(4);
    if reserve>=memory{s["blocker"]=json!({"kind":"memory","minimumMemoryBytes":reserve.saturating_add(1)});}
    else if cancel.load(Ordering::Acquire){s["blocker"]=json!({"kind":"interrupted"});}
    else if s["phase"]=="execute"{
        let mut r=if s["child"].is_null(){json!({"mechanism":s["mechanism"],"input":s["input"]})}else{json!({"checkpoint":s["child"]})};
        r["grant"]=json!({"steps":steps,"primitiveWork":work,"memoryBytes":memory-reserve});
        let out=execute_raw_mechanism(&r,cancel)?;
        used_steps=out["receipt"]["nativeStepsThisGrant"].as_u64().ok_or("E_PROOF: execution receipt")?;
        used_work=out["receipt"]["primitiveWorkThisGrant"].as_u64().ok_or("E_PROOF: execution work")?;
        s["child"]=out["checkpoint"].clone();s["blocker"]=out["blocker"].clone();
        if out["state"]=="completed"&&out["outputTypeSatisfied"]==true{
            match selected(&out["result"],&s["input"]){
                Ok(_)=>{s["certificate"]=out["result"].clone();s["phase"]=json!("verify");s["child"]=Value::Null;s["blocker"]=Value::Null;},
                Err(e)=>{s["phase"]=json!("failed");s["blocker"]=json!({"kind":"invalid-certificate","detail":e});},
            }
        }else if out["state"]!="suspended"{s["phase"]=json!("failed");}
    }else if s["phase"]=="verify"{
        // Replay admission units conservatively account for source scanning,
        // term comparison and certificate construction. No phone measurement.
        let unit=engineering::resident_bytes(&s["input"])?.saturating_add(engineering::resident_bytes(&s["certificate"])?).saturating_mul(16).max(1);
        let limit=steps.min(work/unit);
        if limit==0{s["blocker"]=json!({"kind":"primitive-grant","requestedPrimitiveWork":unit});}
        else{
            let mut r=if s["proof"].is_null(){json!({"facts":s["input"]["facts"],"rules":s["input"]["rules"],"beliefs":s["certificate"]["beliefs"]})}
                else{json!({"checkpoint":s["proof"]})};
            r["operation"]=json!("cognition.semantic.verify");r["workGrant"]=json!(limit);r["memoryBytes"]=json!(memory-reserve);
            match semantic::execute_cancelable(&r,cancel){
                Ok(out)=>{
                    used_steps=out["progress"]["workThisGrant"].as_u64().ok_or("E_PROOF: replay receipt")?;
                    used_work=used_steps.checked_mul(unit).ok_or("E_RESOURCE: replay cost")?;
                    s["proof"]=out["checkpoint"].clone();s["blocker"]=out["blocker"].clone();
                    if out["verified"]==true{
                        let b=selected(&s["certificate"],&s["input"])?;
                        s["verification"]=json!({"profile":PROFILE,"proofReplayVerified":true,"conclusion":b.atom,"sources":b.sources,
                            "epistemic":b.epistemic,"conditional":b.epistemic.conditional(),"valid":b.valid,
                            "sourceTruthIndependentlyEstablished":false,"contradictionCompletenessEstablished":false});
                        s["phase"]=json!("done");s["proof"]=Value::Null;s["blocker"]=Value::Null;
                    }else if out["state"]=="blocked"{s["phase"]=json!("failed");}
                },
                Err(e) if e.starts_with("E_RESOURCE")||e.starts_with("E_CANCELLED")=>{s["blocker"]=json!({"kind":"proof-resource","detail":e});},
                Err(e)=>{s["phase"]=json!("failed");s["blocker"]=json!({"kind":"invalid-proof","detail":e});},
            }
        }
    }else if s["phase"]!="done"&&s["phase"]!="failed"{return Err("E_PROOF: unknown continuation phase".into());}
    if used_steps>steps||used_work>work{return Err("E_RESOURCE: proof consumer exceeded grant".into());}
    s["transitions"]=json!(add(before,used_steps)?);s["primitiveWork"]=json!(add(prior_work,used_work)?);
    let cp=seal(&s)?;
    if engineering::resident_bytes(&cp)?.saturating_mul(4)>memory{return Err("E_RESOURCE: proof consumer cursor residency".into());}
    let done=s["phase"]=="done";let failed=s["phase"]=="failed";
    Ok(json!({"schema":"asterion.control.mechanism-observation/1","state":if done{"completed"}else if failed{"contract-failed"}else{"suspended"},
        "complete":done||failed,"objectiveComplete":false,"computationComplete":done||failed,"outputTypeSatisfied":done,
        "mechanismRevision":s["mechanism"]["revision"],"programDigest":s["mechanism"]["programDigest"],
        "inputDigest":digest("control.development.input",&s["input"])?,"result":if done{s["certificate"].clone()}else{Value::Null},
        "verification":s["verification"],"checkpoint":cp,"blocker":s["blocker"],
        "progress":{"zeroProgress":used_steps==0&&used_work==0&&!done&&!failed,"phase":s["phase"]},
        "receipt":{"nativeStepsThisGrant":used_steps,"nativeStepsTotal":s["transitions"],"primitiveWorkThisGrant":used_work,"primitiveWorkTotal":s["primitiveWork"],
            "resourceScope":"actual WP09 transitions and proof replay count; conservative admission units, no physical measurement"},
        "independentQualification":false,"activationAuthorized":false}))
}

#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn pure_candidate_must_replay_exact_conclusion(){
        let c=AtomicBool::new(false);
        let facts=json!([{"id":"f","atom":{"predicate":"ready","arguments":["a"]},"epistemic":"hypothesis","sources":["fixture"]}]);
        let k=semantic::ReasonState::new(decode(&facts).unwrap(),vec![]).unwrap();
        let certificate=json!({"beliefs":k.beliefs,"conclusionIndex":0});
        let mechanism=make_mechanism(&json!({"id":"fixture","program":{"schema":"asterion.program/1","numericPolicy":"strict-reference-v1","body":{"op":"const","value":certificate}},
            "contract":{"consumerProfile":PROFILE,"inputTypes":{"/facts":"array","/rules":"array","/goal":"object","/time":"integer"},"outputType":"object"},
            "sourceRoots":["fixture"]})).unwrap();
        let input=json!({"facts":facts,"rules":[],"goal":{"predicate":"ready","arguments":["a"]},"time":0});
        let mut r=run(&json!({"mechanism":mechanism,"input":input,"grant":{"steps":1}}),&c).unwrap();
        for _ in 0..64{if r["state"]!="suspended"{break;}r=run(&json!({"checkpoint":r["checkpoint"],"grant":{"steps":1}}),&c).unwrap();}
        assert_eq!(r["state"],"completed","{r}");assert_eq!(r["verification"]["proofReplayVerified"],true);
        assert_eq!(r["verification"]["conditional"],true);assert_eq!(r["verification"]["sourceTruthIndependentlyEstablished"],false);
        let mut wrong=input;wrong["goal"]["arguments"]=json!(["b"]);
        let mut r=run(&json!({"mechanism":mechanism,"input":wrong}),&c).unwrap();
        for _ in 0..64{if r["state"]!="suspended"{break;}r=run(&json!({"checkpoint":r["checkpoint"]}),&c).unwrap();}
        assert_eq!(r["state"],"contract-failed");assert_eq!(r["outputTypeSatisfied"],false);
    }
}
