//! Translate reviewed native product workshop evidence to a real engineering
//! design. The existing source index and constructor own source discovery,
//! typed lowering and synthesis; the bridge does not invent source files or
//! behavioral observations.
use super::{digest,nonempty,repository,resident_bytes};
use serde_json::{json,Value};
use std::{collections::{BTreeMap,BTreeSet},sync::atomic::{AtomicBool,Ordering}};

fn original_hash(s:&str)->String{asterion_store::persistence::hash(s.as_bytes())}
fn inputs(row:&Value)->Option<Vec<String>>{Some(row["parameters"].as_array()?.iter().map(|p|p["type"].as_str().map(str::to_owned)).collect::<Option<Vec<_>>>()?)}
fn source_candidates(index:&Value)->Vec<Value>{
    let mut result=vec![];
    for unit in index["units"].as_array().into_iter().flatten(){
        if unit["language"]!="kotlin"||unit["status"]!="indexed"{continue;}
        for symbol in unit["file"]["symbols"].as_array().into_iter().flatten(){
            let sig=&symbol["kotlinValueSignature"];
            if symbol["kind"]!="function"||symbol["kotlinTopLevel"]!=true||sig["topLevel"]!=true||!sig["parameterTypes"].is_array(){continue;}
            result.push(json!({"entry":{"language":"kotlin","path":unit["path"],"symbol":symbol["name"],"parameterTypes":sig["parameterTypes"]},
                "signature":sig,"sourceSha256":unit["sourceSha256"],"sourceSymbol":symbol["id"],"scope":"base"}));
        }
    }
    result
}
fn behavior_partition(rows:&[Value],kind:&str)->Result<Vec<Value>,String>{
    let mut out=vec![];
    for row in rows.iter().filter(|v|v["partition"]==kind){
        let text=nonempty(row,"originalText")?;let root=nonempty(row,"sourceRoot")?;
        if row["originalSha256"]!=original_hash(&text)||row["id"]!=root||!row["input"].is_object()||row.get("output").is_none(){return Err("E_EVIDENCE: original workshop observation identity".into());}
        out.push(json!({"id":root,"sourceRoot":root,"partition":if kind=="fit"{"fit"}else{"evaluation"},"input":row["input"],"output":row["output"]}));
    }
    if out.is_empty(){return Err(format!("E_EVIDENCE: workshop needs original {kind} observations"));}
    Ok(out)
}
pub(super) fn propose(q:&Value,cancel:&AtomicBool)->Result<Value,String>{
    let record=&q["workshop"];let body=&record["body"];
    if body["schema"]!="asterion.control.product-definition-dialogue/1"||record["digest"]!=digest("control.product-dialogue",body)?||!body["decision"]["selected"].is_object(){return Err("E_SCOPE: reviewed product workshop identity and architecture direction".into());}
    let original=nonempty(&body["outline"],"originalIdea")?;
    if body["originalTextSha256"]!=original_hash(&original){return Err("E_REVISION: original product idea changed".into());}
    let snapshot=&q["snapshot"];let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(256<<20);
    let reserved=resident_bytes(q)?.saturating_mul(2);
    let local=memory.checked_sub(reserved).filter(|v|*v>0).ok_or("E_RESOURCE: product workshop source snapshot")?;
    let mut grant=q.get("grant").cloned().unwrap_or_else(||json!({}));grant["memoryBytes"]=json!(local);
    let mut request=json!({"snapshot":snapshot,"grant":grant});
    if let Some(cp)=q.get("checkpoint"){request["checkpoint"]=cp.clone();}
    let index=if let Some(index)=q.get("reviewedSourceIndex"){
        repository::validate_completed_index(snapshot,index,cancel)?;
        index.clone()
    }else{repository::index(&request,cancel)?};
    if index["complete"]!=true{return Ok(json!({"state":"suspended","checkpoint":index["checkpoint"],"blocker":index["blocker"],"progress":index["progress"],"externalEffectsAuthorized":false}));}
    let candidates=source_candidates(&index);
    let source_catalog=crate::reasoning::source::kotlin::RepositoryCatalog::new(snapshot,local,cancel)?;
    // Source discovery must remain tied to the exact approved index, when
    // called from a retained repository task rather than a standalone fixture.
    if q.get("retainedIndexDigest").is_some_and(|pin|pin!=&index["snapshotDigest"]){return Err("E_REVISION: product workshop reviewed source index changed".into());}
    let selected=&body["decision"]["selected"];
    let components=if let Some(rows)=selected["components"].as_array(){rows.clone()}else{
        let req=body["outline"]["requirements"].as_array().into_iter().flatten().filter(|r|r["kind"]=="responsibility").map(|r|r["id"].clone()).collect::<Vec<_>>();
        vec![json!({"component":1,"candidateName":"productBehavior","responsibilities":req})]
    };
    let mut plan=vec![];let mut earlier=Vec::<Value>::new();let mut linked=BTreeMap::<String,Option<Value>>::new();
    let mut evidence=vec![];
    for (i,c) in components.iter().enumerate(){
        if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: product workshop source selection".into());}
        let key=(i+1).to_string();
        let original_declaration=&body["inferredDeclarations"][&key];if original_declaration["schema"]!="asterion.control.kotlin-new-value-declaration/1"{return Err("E_EVIDENCE: proposed component needs original typed behavior".into());}
        let rows=body["behaviorExamples"][&key].as_array().ok_or("E_EVIDENCE: original product workshop behaviors")?;
        let fit=behavior_partition(rows,"fit")?;let selection=behavior_partition(rows,"candidate-selection")?;let evaluation=behavior_partition(rows,"final-evaluation")?;
        let path=nonempty(original_declaration,"path")?;let package=original_declaration["package"].as_str().ok_or("E_PRODUCT: proposed namespace")?;let name=nonempty(original_declaration,"name")?;
        let checked=crate::reasoning::source::kotlin::infer_new_declaration(&path,package,&name,&fit)?;
        if *original_declaration!=checked{return Err("E_REVISION: inferred workshop interface changed".into());}
        let mut declaration=original_declaration.clone();
        let mut selected_refs=BTreeMap::<String,Value>::new();let mut shared_contracts=vec![];
        // Earlier source units may own a nominal record used by a later
        // responsibility. Require at least two separate original fitting
        // value witnesses, and exactly one plausible owner. Independent
        // selection/final evidence never enters this inference.
        for field in original_declaration["parameters"].as_array().into_iter().flatten(){
            let param=nonempty(field,"name")?;let mut alternatives=vec![];
            for prior in &earlier{
                let Some(producer_fit)=prior["fit"].as_array()else{continue;};
                let mut values=BTreeSet::new();let mut witnesses=vec![];
                for consumer in &fit{if let Some(value)=consumer["input"].get(&param){
                    for producer in producer_fit{if producer["output"]==*value&&value.is_object(){
                        let pin=digest("control.product.value-contract-witness",value)?;
                        if values.insert(pin){witnesses.push(json!({"producerSource":producer["sourceRoot"],"consumerSource":consumer["sourceRoot"]}));}
                    }}
                }}
                if witnesses.len()<2{continue;}
                if let Some(updated)=crate::reasoning::source::kotlin::unify_product_input_contract(&declaration,&param,&prior["signature"])?{
                    alternatives.push((prior,updated,witnesses));
                }
            }
            if alternatives.len()==1{
                let(prior,updated,witnesses)=alternatives.pop().unwrap();
                declaration=updated;
                let id=digest("control.product.reference-candidate",&prior["entry"])?;
                selected_refs.insert(id,json!({"scope":"draft","entry":prior["entry"]}));
                shared_contracts.push(json!({"consumerParameter":param,"producerComponent":prior["component"],"producerEntry":prior["entry"],"sharedType":prior["signature"]["returnType"],"fitSourceWitnesses":witnesses,"runtimeDataflowEstablished":false,"ownerReviewRequired":true}));
            }
        }
        if !shared_contracts.is_empty(){
            declaration["sharedValueContracts"]=json!(shared_contracts);
            evidence.push(json!({"component":key,"inferredSharedValueContracts":shared_contracts,"basis":"two distinct original fitting value witnesses and exact structural agreement; nominal source ownership proposal"}));
        }
        // A type-reachability search discovers original mechanisms from
        // actual available values rather than requiring exact name matches.
        // Unknown result types are retained as unqualified possibilities and
        // must be lowered from exact source before the construction stage.
        let mut available=inputs(&declaration).ok_or("E_PRODUCT: proposed input shape")?.into_iter().collect::<BTreeSet<_>>();
        let pool=candidates.iter().chain(earlier.iter()).collect::<Vec<_>>();
        loop{let mut changed=false;
            for r in &pool{
                let Some(parameters)=r["entry"]["parameterTypes"].as_array()else{continue;};
                if !parameters.iter().all(|ty|ty.as_str().is_some_and(|ty|available.contains(ty))){continue;}
                let id=digest("control.product.reference-candidate",&r["entry"])?;
                if selected_refs.contains_key(&id){continue;}
                let signature=if r["scope"]=="base"{
                    if !linked.contains_key(&id){
                        // No native search over opaque or inaccessible declarations: require
                        // the existing owning linker to establish actual source value semantics.
                        let candidate=match source_catalog.discover(&r["entry"],cancel){
                            Ok(actual)if actual["state"]=="linked"=>Some(actual),
                            Err(error)if error.starts_with("E_RESOURCE")||error.starts_with("E_CANCELLED")=>return Err(error),
                            _=>None,
                        };linked.insert(id.clone(),candidate);
                    }
                    let Some(signature)=linked.get(&id).and_then(Option::as_ref)else{continue;};signature
                }else{&r["signature"]};
                selected_refs.insert(id,json!({"scope":r["scope"],"entry":r["entry"]}));
                if let Some(ty)=signature["returnType"].as_str(){changed|=available.insert(ty.to_owned());}
                evidence.push(json!({"component":key,"scope":r["scope"],"source":r["entry"],"sourceSha256":r["sourceSha256"],"sourceSymbol":r["sourceSymbol"],"sourceClosure":signature["closureDigest"],"programDigest":signature["programDigest"],"bindingEstablished":r["scope"]=="base","basis":"actual original or proposed component parameter types reachable from original fitting value interface"}));
            }
            if !changed{break;}
        }
        let refs=selected_refs.into_values().collect::<Vec<_>>();
        if refs.is_empty(){return Ok(json!({"state":"source-mechanisms-unresolved","component":key,"availableTypes":available,"originalRequirementsRetained":true,"complete":true,"objectiveComplete":false,"externalEffectsAuthorized":false}));}
        let signature=declaration.clone();
        let param_types=inputs(&declaration).ok_or("E_PRODUCT: component types")?;
        earlier.push(json!({"scope":"draft","entry":{"language":"kotlin","path":path,"symbol":name,"parameterTypes":param_types},"signature":signature,"component":key,"fit":fit}));
        plan.push(json!({"id":key,"path":path,"package":package,"name":name,"requirementIds":c["responsibilities"],"declaration":declaration,"fit":fit,"selection":selection,"evaluation":evaluation,"references":refs}));
    }
    let mut design_request=json!({"operation":"cognition.engineering.product.design","originalObjective":original,"snapshot":snapshot,
        "requirements":body["outline"]["requirements"],"components":plan});
    let design=super::repository_components::design(&design_request,cancel)?;
    design_request.as_object_mut().unwrap().remove("snapshot");
    Ok(json!({"state":"workshop-design-proposed","architecture":design,"designRequest":design_request,"originalWorkshopDigest":record["digest"],
        "sourceIndexDigest":index["snapshotDigest"],"candidateDiscoveryEvidence":evidence,"complete":true,"objectiveComplete":false,"ownerReviewRequired":true,"externalEffectsAuthorized":false,"publicationAuthorized":false}))
}
