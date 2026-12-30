//! An objective's missing typed evidence can itself drive discovery of an
//! unfamiliar connector from an original reviewed OpenAPI definition. Compose
//! actual source dependencies symbolically before asking for concrete inputs;
//! never confuse an interface schema with a measured source observation.
use serde_json::{json,Value};
use std::collections::BTreeSet;
use std::sync::atomic::{AtomicBool,Ordering};
use super::contract_source;
type R<T>=Result<T,String>;
fn sha(s:&str)->String{asterion_store::persistence::hash(s.as_bytes())}
fn st<'a>(v:&'a Value,k:&str)->R<&'a str>{v[k].as_str().filter(|s|!s.is_empty()).ok_or_else(||format!("E_TYPE: discovered source {k}"))}
fn canon(s:&str)->String{s.chars().filter(|c|c.is_alphanumeric()).flat_map(char::to_lowercase).collect()}
fn schema_role(m:&Value)->Option<&str>{m["requiredShape"]["kind"].as_str().or_else(||m["requiredShape"]["type"].as_str())}
fn query(source:&Value,objective:&str,inputs:Value,grant:&Value,selected_server:Option<&str>)->R<Value>{
    let raw=st(source,"sourceJson")?;
    if source["sourceKind"]!="reviewed-original-document"||source["originalSourceSelected"]!=true||
        source["externalEffectsAuthorized"]!=false||source.get("selectedPointers").is_some()||
        sha(raw)!=st(source,"sourceSha256")?{return Err("E_SCOPE: exact entire selected original service contract".into());}
    let doc:Value=serde_json::from_str(raw).map_err(|_|"E_TYPE: original OpenAPI document")?;
    let servers=doc["servers"].as_array().filter(|v|!v.is_empty()).ok_or("E_SCOPE: original declared service servers")?;
    let chosen=if let Some(url)=selected_server{servers.iter().find(|r|r["url"]==url&&r.get("variables").is_none()).ok_or("E_SCOPE: selected exact original server no longer declared")?}else if servers.len()==1{&servers[0]}else{return Err("E_SCOPE: exact original server selection required".into());};
    let url=st(chosen,"url")?;
    let host=url.strip_prefix("https://").and_then(|r|r.split('/').next()).filter(|s|!s.is_empty()).ok_or("E_SCOPE: original literal public HTTPS service")?;
    Ok(json!({"originalContractJson":raw,"contractSha256":source["sourceSha256"],
        "sourceReviewPin":source["sourceScopeDigest"],"objective":objective,
        "publicInputs":inputs,"publicInputsDeclared":true,"reviewedOrigin":format!("https://{host}"),"reviewedServerUrl":if servers.len()>1{json!(url)}else{Value::Null},"grant":grant,"externalEffectsAuthorized":false}))
}
fn compatible(actual:&str,wanted:&str)->bool{wanted=="unestablished"||actual==wanted||actual=="integer"&&wanted=="number"}
pub fn attach(q:&Value,draft:&mut Value,c:&AtomicBool)->R<()>{
    let Some(missing)=draft["body"]["missingEvidence"].as_array_mut()else{return Ok(())};
    // An unresolved original objective, source role, or computation is not
    // necessarily a missing scalar from a reviewed service. Do not make
    // discovery of an interface a required pass over unrelated evidence.
    if !q["sourceObservations"].as_array().into_iter().flatten().any(|r|r["sourceKind"]=="reviewed-original-document"&&r["originalSourceSelected"]==true&&r["externalEffectsAuthorized"]==false){return Ok(());}
    let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(64<<20);
    let mut budget=q["grant"]["primitiveWork"].as_u64().unwrap_or_else(||q["grant"]["work"].as_u64().unwrap_or(50_000).saturating_mul(16));
    let mut retained=0u64;
    for m in missing {
        if c.load(Ordering::Acquire){return Err("E_CANCELLED: objective source interface discovery".into());}
        // The shared goal portfolio also retains unbound structural and
        // semantic obligations. Preserve their exact unresolved evidence;
        // only an actual typed role with its candidate inventory can ask
        // this specialist to search source-declared interfaces.
        let Some(role)=m["logicalRole"].as_str().filter(|v|!v.trim().is_empty()).map(str::to_owned)else{continue;};
        if m["acquisitionCandidates"].as_array().is_none(){continue;}
        let wanted=schema_role(m).unwrap_or("").to_owned();
        if !matches!(wanted.as_str(),"integer"|"number"|"string"|"boolean"|"unestablished"){continue;}
        let objective=format!("Find {role}");
        let mut discovered=Vec::new();let mut deferred=Vec::new();
        for src in q["sourceObservations"].as_array().into_iter().flatten(){
            if src["sourceKind"]!="reviewed-original-document"{continue;}
            if budget==0{deferred.push(json!({"sourceId":src["sourceId"],"reason":"physical dependency search grant exhausted"}));continue;}
            let Some(raw)=src["sourceJson"].as_str()else{continue;};
            let Ok(doc)=serde_json::from_str::<Value>(raw)else{continue;};
            if !doc["openapi"].is_string()||!doc["paths"].is_object(){continue;}
            // Every literal original server is a separate possible source
            // mechanism. An alternative origin or base never inherits any
            // concrete read authority from another original server.
            let mut original_servers=BTreeSet::<String>::new();
            for server in doc["servers"].as_array().into_iter().flatten(){if server.get("variables").is_none(){if let Some(url)=server["url"].as_str().filter(|v|v.starts_with("https://")){original_servers.insert(url.to_owned());}}}
            for server in original_servers{
            let cost=(raw.len() as u64).saturating_add(32)/32;
            let share=budget.min(q["grant"]["work"].as_u64().unwrap_or(50_000));
            if share<cost{deferred.push(json!({"sourceId":src["sourceId"],"reason":"physical source contract inventory grant","requiredSourceInventoryWork":cost}));continue;}
            budget=budget.saturating_sub(share);
            let per_source=json!({"work":share,"memoryBytes":memory.saturating_sub(retained).max(1)});
            let Ok(query)=query(src,&objective,json!({}),&per_source,Some(&server))else{continue;};
            let plans=match contract_source::symbolic_requirements(&query,c){
                Ok(p)=>p,Err(e) if c.load(Ordering::Acquire)=>return Err(e),Err(e) if e.starts_with("E_RESOURCE:")=>{deferred.push(json!({"sourceId":src["sourceId"],"reason":e}));continue;},Err(_)=>continue,
            };
            for symbolic in plans["choices"].as_array().into_iter().flatten(){
                let name=st(&symbolic["output"],"fieldName")?;
                let typ=st(&symbolic["output"],"type")?;
                let exact=canon(name)==canon(&role);
                let related=wanted=="unestablished"&&!contract_source::tokens(name).is_disjoint(&contract_source::tokens(&role));
                if (!exact&&!related)||!compatible(typ,&wanted){continue;}
                let mut candidate=json!({"candidateKind":"source-derived-original-interface",
                    "sourceId":src["sourceId"],"sourceScopeDigest":src["sourceScopeDigest"],"originalContractSha256":src["sourceSha256"],"actualOriginalDeclaredServer":server,
                    "acquisitionObjective":objective,"logicalRole":role,"requiredShape":m["requiredShape"],"exactLogicalRoleName":exact,"semanticEquivalenceEstablished":false,
                    "symbolicRequirements":symbolic,"outputAvailabilityEstablished":false,"observedMeasurementTypeEstablished":false,
                    "requiresSeparateConcreteReadApproval":true,"externalEffectsAuthorized":false});
                candidate["candidateDigest"]=json!(sha(&candidate.to_string()));
                let extent=super::engineering::resident_bytes(&candidate)?.saturating_mul(2);
                if retained.saturating_add(extent)>memory/4{deferred.push(json!({"sourceId":src["sourceId"],"reason":"actual discovered interface retention grant","candidateDigest":candidate["candidateDigest"]}));continue;}
                retained=retained.saturating_add(extent);discovered.push(candidate);
            }}
        }
        let candidates=m["acquisitionCandidates"].as_array_mut().ok_or("E_TYPE: source acquisition candidates")?;
        // Rank exact source-derived read graphs ahead of merely advertised
        // tool names; keep other possible acquisition sources visible.
        discovered.extend(candidates.iter().cloned());
        *candidates=discovered;
        if !deferred.is_empty(){m["actualOriginalInterfaceDiscoveryDeferred"]=json!(deferred);m["actualCompleteSourceInterfaceInventoryEstablished"]=json!(false);}
    }
    draft["digest"]=json!(sha(&draft["body"].to_string()));
    Ok(())
}
/// Recompute the exact symbolic contract from current original source bytes,
/// then derive the concrete definition only after explicitly declared owner
/// public inputs. Matching the symbolic plan never approves its first URI.
pub fn review(q:&Value,c:&AtomicBool)->R<Value>{
    let draft=&q["goalDraft"];
    if draft["digest"]!=sha(&draft["body"].to_string())||draft["body"]["externalEffectsAuthorized"]!=false{
        return Err("E_INTEGRITY: discovered goal draft changed".into());
    }
    let chosen=st(q,"candidateDigest")?;
    let candidate=draft["body"]["missingEvidence"].as_array().into_iter().flatten()
        .flat_map(|m|m["acquisitionCandidates"].as_array().into_iter().flatten())
        .find(|a|a["candidateKind"]=="source-derived-original-interface"&&a["candidateDigest"]==chosen)
        .ok_or("E_SCOPE: unreviewed original interface acquisition")?;
    let source=&q["originalSource"];
    for (a,b) in [("sourceId","sourceId"),("sourceScopeDigest","sourceScopeDigest"),("originalContractSha256","sourceSha256")]{
        if candidate[a]!=source[b]{return Err("E_SCOPE: selected original service source changed".into());}
    }
    let objective=st(candidate,"acquisitionObjective")?;
    let symbolic=&candidate["symbolicRequirements"];
    let server=candidate["actualOriginalDeclaredServer"].as_str().or_else(||symbolic["reviewedServerUrl"].as_str());
    let original=query(source,objective,json!({}),&q["grant"],server)?;
    let recomputed=contract_source::symbolic_requirements(&original,c)?;
    if !recomputed["choices"].as_array().is_some_and(|v|v.iter().any(|a|a==symbolic)){
        return Err("E_INTEGRITY: original symbolic service requirements no longer reconstruct".into());
    }
    if q["publicInputsDeclared"]!=true{return Err("E_SCOPE: explicitly public owner inputs required".into());}
    let supplied=q["publicInputs"].as_object().ok_or("E_TYPE: named public source arguments")?;
    let required=symbolic["requiredOwnerPublicInputs"].as_object().ok_or("E_TYPE: required public source input roles")?;
    if supplied.keys().collect::<BTreeSet<_>>()!=required.keys().collect::<BTreeSet<_>>(){
        return Err("E_SCOPE: supply only the exact required public argument roles".into());
    }
    let concrete_query=query(source,objective,q["publicInputs"].clone(),&q["grant"],server)?;
    let planned=contract_source::step(&concrete_query,c)?;
    let mut expected_steps=symbolic["steps"].clone();
    for step in expected_steps.as_array_mut().ok_or("E_TYPE: symbolic source steps")?{
        for b in step["parameters"].as_object_mut().ok_or("E_TYPE: symbolic source parameters")?.values_mut(){
            if b["source"]=="requiredOwnerPublicInput"{b["source"]=json!("publicInput");}
        }
    }
    let definition=planned["choices"].as_array().into_iter().flatten().find(|r|r["steps"]==expected_steps&&
        r["output"]["pointer"]==symbolic["output"]["pointer"]&&r["output"]["type"]==symbolic["output"]["type"])
        .ok_or("E_SCOPE: exact discovered source graph did not resolve with these public inputs")?;
    Ok(json!({"state":"review-discovered-original-service-definition","sourceId":source["sourceId"],
        "objective":objective,"definition":definition,"requiresSeparateConcreteReadApproval":true,
        "actualNetworkReadAuthorized":false,"externalEffectsAuthorized":false}))
}
