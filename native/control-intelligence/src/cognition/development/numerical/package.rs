//! An export is an executable candidate only. Decisions, domain, signed
//! evidence, source pins and policy are independently checked by the host.
use super::*;
const FAMILY:&str="asterion.control.numerical-mechanism/1";
const CURSOR:&str="control.development.numerical-consumer";
pub(in crate::cognition::development) fn applies(v:&Value)->bool{v["schema"]==FAMILY}

fn build(id:&str,m:&Model,consumer:&Value)->Result<Value,String>{
    if id.trim().is_empty(){return Err("E_TYPE: mechanism id".into());}
    let mut sources=m.source_roots.clone();
    let mut output=json!("array");
    let mut dependencies=json!([]);
    if !consumer.is_null(){
        let analysis=validate_mechanism(consumer)?;
        if consumer["contract"]["numericInputPorts"]!=encode(&m.output_ports)? ||
            consumer["contract"]["inputTypes"]["/numeric"]!="array" ||
            !analysis["inputPaths"].as_array().is_some_and(|p|p.iter().any(|v|
                v.as_str().is_some_and(|s|s=="/numeric"||s.starts_with("/numeric/")))){
            return Err("E_INCOMPATIBLE: pure consumer must read the exact typed producer".into());
        }
        sources.extend(roots(&consumer["sourceRoots"])?);
        dependencies=consumer["dependencies"].clone();
        output=consumer["contract"]["outputType"].clone();
    }
    // Preserve binary64 round trips across Android JSON's number reformatting.
    let encoded=serde_json::to_string(m).map_err(|e|e.to_string())?;
    let program=json!({"modelJson":encoded,"consumer":consumer});
    let mut out=json!({"schema":FAMILY,"id":id,"programDigest":digest("control.numerical.executable",&program)?,
        "program":program,"contract":{"inputTypes":{"":"array"},"numericInputPorts":m.input_ports,
        "numericOutputPorts":m.output_ports,"outputType":output,"consumerContract":consumer["contract"],
        "representation":"ordered-finite-binary64/1"},"sourceRoots":sources,
        "dependencies":dependencies,"predecessor":m.predecessor});
    out["revision"]=json!(digest("control.numerical.mechanism",&out)?);
    Ok(out)
}
fn unpack(body:&Value,limit:u64,cancel:&AtomicBool)->Result<Model,String>{
    let s=body["program"]["modelJson"].as_str().ok_or("E_SCHEMA: numerical tape")?;
    if (s.len()as u64).saturating_mul(32)>limit{return Err("E_RESOURCE: encoded model working set".into());}
    let m:Model=serde_json::from_str(s).map_err(|e|format!("E_SCHEMA: numerical tape {e}"))?;
    validate(&m,cancel)?;
    if resident_bytes(&encode(&m)?)?.saturating_mul(8)>limit{return Err("E_RESOURCE: decoded model working set".into());}
    if build(body["id"].as_str().ok_or("E_TYPE: mechanism id")?,&m,&body["program"]["consumer"])?!=*body{
        return Err("E_INTEGRITY: numerical mechanism body or identity changed".into());
    }
    Ok(m)
}
pub(super) fn prepare(q:&Value,cancel:&AtomicBool)->Result<Value,String>{
    let body=if let Some(v)=q.get("mechanism"){unpack(v,memory(q),cancel)?;v.clone()}else{
        let m=open_model(&q["model"],cancel)?;
        build(q["id"].as_str().ok_or("E_TYPE: mechanism id")?,&m,&q["consumer"])?
    };
    if resident_bytes(&body)?.saturating_mul(8)>memory(q){return Err("E_RESOURCE: candidate package residency".into());}
    Ok(json!({"state":"prepared","mechanism":body,"objectiveComplete":false,
        "independentQualification":false,"activationAuthorized":false}))
}
pub(in crate::cognition::development) fn run(q:&Value,cancel:&AtomicBool)->Result<Value,String>{
    admit(q)?;stop(cancel)?;
    let mut grant=q.get("grant").cloned().unwrap_or(json!({}));
    let steps=grant["steps"].as_u64().unwrap_or(512);
    let mut state:Value;
    let mut request:Value;
    if let Some(cp)=q.get("checkpoint"){
        if q.get("input").is_some()||q.get("mechanism").is_some(){return Err("E_REVISION: frozen invocation".into());}
        state=unseal(CURSOR,cp)?;
        let m=unpack(&state["mechanism"],memory(q),cancel)?;
        if steps==0||work(q)==0{return Err("E_RESOURCE: empty hybrid grant".into());}
        let inner:Value=serde_json::from_str(state["childJson"].as_str().ok_or("E_SCHEMA: missing child tape")?)
            .map_err(|_|"E_SCHEMA: invalid child tape")?;
        if resident_bytes(&inner)?.saturating_mul(4)>memory(q){return Err("E_RESOURCE: decoded WP09 cursor".into());}
        let child=&inner["state"];
        let input:Vec<f64>=decode(&state["input"])?;
        let output:Vec<f64>=decode(&child["input"]["numeric"])?;
        let input_digest=digest("control.development.input",&state["input"])?;
        if !input_valid(&input,m.input_ports.len())||!input_valid(&output,m.output_ports.len())||
            state.get("inputDigest").is_some_and(|v|v!=&json!(input_digest))||
            child["input"]["numericalRevision"]!=sealed(MODEL_DOMAIN,&m)?["digest"]||
            child["input"]["sourceRoots"]!=state["mechanism"]["sourceRoots"]||
            child["mechanism"]!=state["mechanism"]["program"]["consumer"]||
            state["producerDigest"]!=digest("control.development.input",&child["input"])?||state["cost"]!=cost(&m)||
            child["transitions"].as_u64().and_then(|n|n.checked_add(1))!=state["transitions"].as_u64()||
            child["primitiveWork"].as_u64().and_then(|n|n.checked_add(cost(&m)))!=state["primitiveWork"].as_u64(){
            return Err("E_REVISION: child execution changed".into());
        }
        // Upgrade legacy authenticated cursors without changing their child
        // tape or reevaluating/charging the already completed producer.
        state["inputDigest"]=json!(input_digest);
        request=json!({"checkpoint":inner});
    }else{
        let body=&q["mechanism"];
        let m=unpack(body,memory(q),cancel)?;
        let x:Vec<f64>=decode(&q["input"])?;
        let units=cost(&m);
        let consumer=&body["program"]["consumer"];
        let extra=u64::from(!consumer.is_null());
        if steps<=extra||work(q).saturating_sub(extra)<units{return Err("E_RESOURCE: producer plus consumer grant".into());}
        let y=predict(&m,&x,cancel)?;
        if consumer.is_null(){
            stop(cancel)?;
            let result=json!({"schema":"asterion.control.mechanism-observation/1","state":"completed",
                "complete":true,"computationComplete":true,"objectiveComplete":false,"result":y,
                "outputTypeSatisfied":true,"mechanismRevision":body["revision"],"programDigest":body["programDigest"],
                "inputDigest":digest("control.development.input",&q["input"])?,"outputPorts":m.output_ports,
                "sourceRoots":body["sourceRoots"],"blocker":Value::Null,
                "activationAuthorized":false,"independentQualification":false,
                "receipt":{"nativeStepsTotal":1,"nativeStepsThisGrant":1,"primitiveWorkTotal":units,"primitiveWorkThisGrant":units,
                    "primitiveWorkAccounting":"scalar tape admission units; no physical work measurement"}});
            if resident_bytes(&result)?.saturating_mul(4)>memory(q){return Err("E_RESOURCE: numerical invocation residency".into());}
            stop(cancel)?;
            return Ok(result);
        }
        let producer=json!({"numeric":y,"numericalRevision":sealed(MODEL_DOMAIN,&m)?["digest"],"sourceRoots":body["sourceRoots"]});
        request=json!({"mechanism":consumer,"input":producer});
        state=json!({"mechanism":body,"input":q["input"],"inputDigest":digest("control.development.input",&q["input"])?,
            "cost":units,"producerDigest":digest("control.development.input",&producer)?});
        grant["steps"]=json!(steps-1);
        grant["primitiveWork"]=json!(work(q)-units);
    }
    grant["memoryBytes"]=json!(memory(q)/2);
    request["grant"]=grant;
    let mut result=execute_mechanism(&request,cancel)?;
    // Keep the entire inner WP09 cursor in its native number representation.
    // The host independently checks the outer mechanism, input and totals.
    let first=state.get("childJson").is_none();
    let inner=result.as_object_mut().and_then(|o|o.remove("checkpoint")).ok_or("E_INVARIANT: missing consumer tape")?;
    state["childJson"]=json!(serde_json::to_string(&inner).map_err(|e|e.to_string())?);
    let cost=state["cost"].as_u64().ok_or("E_INTEGRITY: producer cost")?;
    for (field,total,local,amount) in [("primitiveWork","primitiveWorkTotal","primitiveWorkThisGrant",cost),
        ("transitions","nativeStepsTotal","nativeStepsThisGrant",1)]{
        for (key,n) in [(total,amount),(local,if first{amount}else{0})]{
            let value=result["receipt"][key].as_u64().and_then(|v|v.checked_add(n)).ok_or("E_RESOURCE: receipt overflow")?;
            result["receipt"][key]=json!(value);
        }
        state[field]=result["receipt"][total].clone();
    }
    result["consumerRevision"]=state["mechanism"]["program"]["consumer"]["revision"].clone();
    for field in ["programDigest","sourceRoots"]{result[field]=state["mechanism"][field].clone();}
    result["mechanismRevision"]=state["mechanism"]["revision"].clone();
    result["inputDigest"]=state["inputDigest"].clone();
    result["checkpoint"]=sealed(CURSOR,&state)?;
    if resident_bytes(&result)?.saturating_mul(4)>memory(q){return Err("E_RESOURCE: numerical invocation residency".into());}
    Ok(result)
}

#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn pure_package_binds_exact_input_program_and_resource_receipt(){
        let c=AtomicBool::new(false);
        let mut m=super::super::tests::sample();
        m.parameters[0].value=3.;
        let body=build("pure",&m,&Value::Null).unwrap();
        let input=json!([4]);
        let grant=json!({"steps":1,"primitiveWork":cost(&m)});
        let result=run(&json!({"mechanism":body,"input":input,"grant":grant}),&c).unwrap();
        assert_eq!(result["result"],json!([12.0]));
        assert_eq!(result["programDigest"],body["programDigest"]);
        assert_eq!(result["inputDigest"],digest("control.development.input",&input).unwrap());
        assert_eq!(result["receipt"]["nativeStepsThisGrant"],1);
        assert_eq!(result["receipt"]["primitiveWorkThisGrant"],cost(&m));
        assert!(run(&json!({"mechanism":body,"input":input,
            "grant":{"steps":1,"primitiveWork":cost(&m)-1}}),&c).is_err());
        c.store(true,Ordering::Release);
        assert!(run(&json!({"mechanism":body,"input":input,"grant":grant}),&c).is_err());
    }
    #[test]
    fn hybrid_sliced_and_uninterrupted_have_identical_result_and_totals(){
        let c=AtomicBool::new(false);
        let mut m=super::super::tests::sample();
        m.parameters[0].value=3.;
        let mut consumer=json!({"id":"route","program":{"schema":"asterion.program/1","numericPolicy":"strict-reference-v1",
            "body":{"op":"if","condition":{"op":"const","value":true},"then":{"op":"input","path":"/numeric"},
                    "else":{"op":"const","value":[]}}},
            "contract":{"numericInputPorts":m.output_ports,"inputTypes":{"/numeric":"array"},"outputType":"array"},
            "sourceRoots":["downstream"]});
        let admit=crate::cognition::development::make_mechanism;
        let body=build("hybrid",&m,&admit(&consumer).unwrap()).unwrap();
        let direct=run(&json!({"mechanism":body,"input":[4]}),&c).unwrap();
        assert_eq!(direct["result"],json!([12.0]));
        let first=run(&json!({"mechanism":body,"input":[4],"grant":{"steps":2}}),&c).unwrap();
        assert_eq!(first["state"],"suspended");
        let mut corrupted=first["checkpoint"].clone();
        corrupted["state"]["transitions"]=json!(0);
        assert!(run(&json!({"checkpoint":corrupted}),&c).is_err());
        let saved:Value=unseal(CURSOR,&first["checkpoint"]).unwrap();
        for input in [json!([4,5]),json!([5]),json!(["4"])]{
            let mut bad=saved.clone();bad["input"]=input;
            assert!(run(&json!({"checkpoint":sealed(CURSOR,&bad).unwrap()}),&c).is_err());
        }
        // A pre-upgrade cursor remains resumable and receives the new input
        // pin on the next authenticated execution, without replaying producer.
        let mut legacy=saved.clone();legacy.as_object_mut().unwrap().remove("inputDigest");
        let migrated=run(&json!({"checkpoint":sealed(CURSOR,&legacy).unwrap()}),&c).unwrap();
        assert_eq!(migrated["inputDigest"],direct["inputDigest"]);
        let next=run(&json!({"checkpoint":first["checkpoint"]}),&c).unwrap();
        assert_eq!(next["state"],"completed");
        assert_eq!(direct["result"],next["result"]);
        for k in ["nativeStepsTotal","primitiveWorkTotal"]{assert_eq!(direct["receipt"][k],next["receipt"][k]);}
        consumer["contract"]["numericInputPorts"][0]["meaning"]=json!("unrelated");
        assert!(build("hybrid",&m,&admit(&consumer).unwrap()).is_err());
    }
}
