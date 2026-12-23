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
fn name_terms(name:&str)->BTreeSet<String>{
    let mut terms=BTreeSet::new();let mut part=String::new();let mut previous_lower=false;
    for ch in name.chars(){if !ch.is_alphanumeric()||previous_lower&&ch.is_uppercase(){
        if !part.is_empty(){terms.insert(std::mem::take(&mut part));}
    }if ch.is_alphanumeric(){part.extend(ch.to_lowercase());}previous_lower=ch.is_lowercase();}
    if !part.is_empty(){terms.insert(part);}terms
}
fn observation(case:&Value,part:&str)->Value{json!({"id":case["id"],"sourceRoot":case["sourceRoot"],"partition":part,"input":case["input"],"output":case["output"]})}
fn original_contract_partition(cases:&[Value],reserved:&BTreeMap<String,String>,cancel:&AtomicBool)->Result<Option<(Vec<Value>,Vec<Value>,Vec<Value>,Vec<Value>)>,String>{
    let mut groups=BTreeMap::<String,Vec<&Value>>::new();
    for row in cases{groups.entry(nonempty(row,"sourceRoot")?).or_default().push(row);}
    let allowed=|root:&str,part:&str|reserved.get(root).is_none_or(|old|old==part);
    // Keep independently authored source units separate even when several
    // assertions live in each file. Reserve untouched selection and final
    // groups first, then identify two distinct fitting inputs.
    for (select_root,samples) in &groups{if !allowed(select_root,"selection"){continue;}
        for (final_root,held) in &groups{if final_root==select_root||!allowed(final_root,"final"){continue;}
            if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: original product contract partition".into());}
            for selection in samples{for evaluation in held{
                if selection["input"]==evaluation["input"]{continue;}
                let mut fit=vec![];let mut witness:Vec<Value>=vec![(*selection).clone(),(*evaluation).clone()];
                let mut inputs=vec![selection["input"].clone(),evaluation["input"].clone()];
                for (root,rows) in &groups{if root==select_root||root==final_root||!allowed(root,"fit"){continue;}
                    for row in rows{if inputs.contains(&row["input"]){continue;}inputs.push(row["input"].clone());fit.push(observation(row,"fit"));witness.push((*row).clone());if fit.len()>=2{break;}}
                    if fit.len()>=2{break;}
                }
                if fit.len()>=2{let protected=witness.into_iter().map(|row|{
                    // Keep the original assertion identity, never held input
                    // or expected output inside the generated declaration.
                    json!({"id":row["id"],"sourceRoot":row["sourceRoot"],"sourcePath":row["sourcePath"],"sourceSha256":row["sourceSha256"],"assertionSha256":row["assertionSha256"],"startByte":row["startByte"],"endByte":row["endByte"]})
                }).collect();
                return Ok(Some((fit,vec![observation(selection,"evaluation")],vec![observation(evaluation,"evaluation")],protected)));}
            }}
        }
    }
    Ok(None)
}
/// A new reviewed architecture may borrow behavior from exact pre-existing
/// tests. This is a proposed transfer of requirements, not an assertion that
/// the new product has the same purpose. Ambiguous source owners are not
/// selected automatically; untouched source-authored assessments stay held.
fn source_authored_behavior(snapshot:&Value,catalog:&crate::reasoning::source::kotlin::RepositoryCatalog<'_>,candidates:&[Value],component:&Value,reserved:&BTreeMap<String,String>,memory:u64,cancel:&AtomicBool)->Result<Option<Value>,String>{
    let name=nonempty(component,"candidateName")?;let mut terms=name_terms(&name);if let Some(requirements)=component["originalRequirementText"].as_str(){terms.extend(name_terms(requirements));}
    let mut sources=vec![];
    for candidate in candidates{
        if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: original product contract discovery".into());}
        let symbol=nonempty(&candidate["entry"],"symbol")?;let symbol_terms=name_terms(&symbol);
        if symbol_terms.is_empty()||!symbol_terms.is_subset(&terms)||symbol_terms.len()==1&&symbol.len()<5&&!symbol.eq_ignore_ascii_case(&name){continue;}
        let linked=match catalog.link(&candidate["entry"],cancel){
            Ok(row)=>row,Err(error)if error.starts_with("E_RESOURCE")||error.starts_with("E_CANCELLED")=>return Err(error),_=>continue,
        };
        if linked["declarationBindings"].as_array().into_iter().flatten().all(|row|row["path"]!=candidate["entry"]["path"]||row["symbol"]!=candidate["entry"]["symbol"]||row["parameterTypes"]!=candidate["entry"]["parameterTypes"]||row["private"]!=false){continue;}
        let mut cases=vec![];
        for file in snapshot["files"].as_array().into_iter().flatten(){
            if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: original product source contracts".into());}
            let path=nonempty(file,"path")?;if !path.ends_with(".kt")||file["path"]==candidate["entry"]["path"]{continue;}
            let text=file["source"].as_str().ok_or("E_SOURCE: original product contract bytes")?;
            if symbol.is_ascii()&&text.is_ascii()&&!text.contains(&symbol){continue;}
            match crate::reasoning::source::kotlin::contract_cases(text,&path,&candidate["entry"],&linked["originalEntryBinding"],&linked["declarationBindings"],memory,cancel){
                Ok(found)=>cases.extend(found),
                Err(error)if error.starts_with("E_RESOURCE")||error.starts_with("E_CANCELLED")=>return Err(error),
                _=>(),
            }
        }
        let Some((fit,selection,evaluation,witnesses))=original_contract_partition(&cases,reserved,cancel)?else{continue;};
        let name=component["candidateName"].as_str().filter(|n|!n.is_empty()).unwrap_or("productBehavior").chars().filter(|ch|ch.is_alphanumeric()||*ch=='_').collect::<String>();
        let upper=name.chars().next().map(|ch|ch.to_uppercase().collect::<String>()+&name[ch.len_utf8()..]).unwrap_or_else(||"Component".into());
        let declaration=crate::reasoning::source::kotlin::infer_new_declaration(&format!("src/main/kotlin/proposed/product/{upper}.kt"),"proposed.product",&name,&fit)?;
        sources.push(json!({"entry":candidate["entry"],"declaration":declaration,"fit":fit,"selection":selection,"evaluation":evaluation,
            "originalAssertions":witnesses,"sourceClosureDigest":linked["closureDigest"],"sourceProgramDigest":linked["programDigest"],
            "behaviorTransferEstablished":false,"ownerReviewRequired":true}));
        if sources.len()>1{return Ok(None);}
    }
    Ok(sources.pop())
}
/// Propose a build-owned destination from exact retained Gradle settings,
/// module plugin declarations, and an original relevant Kotlin source set.
/// A proposal is not compiler binding, build execution or repository write.
fn module_destination(index:&Value,candidate:&Value,filename:&str)->Result<Option<Value>,String>{
    let source=nonempty(&candidate["entry"],"path")?;
    let Some((module,tail))=source.split_once("/src/main/").or_else(||source.strip_prefix("src/main/").map(|tail|("",tail)))else{return Ok(None);};
    let Some((language,rest))=tail.split_once('/')else{return Ok(None);};if !matches!(language,"kotlin"|"java")||!rest.ends_with(".kt"){return Ok(None);}
    let prefix=if module.is_empty(){String::new()}else{format!("{module}/")};
    let build_paths=[format!("{prefix}build.gradle.kts"),format!("{prefix}build.gradle")];
    let builds=index["units"].as_array().into_iter().flatten().filter(|row|row["status"]=="indexed"&&row["path"].as_str().is_some_and(|p|build_paths.iter().any(|b|p==b))).collect::<Vec<_>>();
    if builds.len()!=1{return Ok(None);}let build=builds[0];let Some(declarations)=build["file"]["gradleStructure"]["declarations"].as_array()else{return Ok(None);};
    let plugin_ids=declarations.iter().filter(|row|row["kind"]=="plugin"&&row["apply"]["value"]!=false).filter_map(|row|row["plugin"]["id"].as_str()).collect::<BTreeSet<_>>();
    if !plugin_ids.iter().any(|id|matches!(*id,"org.jetbrains.kotlin.android"|"org.jetbrains.kotlin.jvm"|"com.android.application"|"com.android.library")){return Ok(None);}
    let(settings,module_id)=if module.is_empty(){
        let rows=index["units"].as_array().into_iter().flatten().filter(|u|matches!(u["path"].as_str(),Some("settings.gradle"|"settings.gradle.kts"))&&u["status"]=="indexed").collect::<Vec<_>>();
        if rows.len()!=1{return Ok(None);}(rows[0]["path"].clone(),json!(":"))
    }else{
        let rows=index["links"].as_array().into_iter().flatten().filter(|r|r["kind"]=="gradle-project-link"&&r["sourceDeclarationKind"]=="included-project"&&r["resolution"]=="declared-project-source-candidate"&&r["declaredProjectDirectory"]==module&&r["candidateSourcePaths"].as_array().is_some_and(|paths|paths.len()==1&&paths[0]==build["path"])).collect::<Vec<_>>();
        if rows.len()!=1{return Ok(None);}(rows[0]["settingsSourcePath"].clone(),rows[0]["target"].clone())
    };
    let namespaces=declarations.iter().filter(|r|r["kind"]=="android-setting"&&r["name"]=="namespace").filter_map(|r|r["value"]["value"].as_str()).collect::<BTreeSet<_>>();
    let original_package=candidate["signature"]["package"].as_str().unwrap_or("");
    let namespace=if namespaces.len()==1{*namespaces.first().unwrap()}else if namespaces.is_empty(){original_package}else{return Ok(None);};
    if namespace.is_empty(){return Ok(None);}
    let package=if namespace.ends_with(".product"){namespace.to_owned()}else{format!("{namespace}.product")};
    let path=format!("{prefix}src/main/{language}/{}/{}",package.replace('.',"/"),filename);
    Ok(Some(json!({"path":path,"package":package,"moduleDirectory":module,"sourceSet":format!("{prefix}src/main/{language}"),
        "originalSourceEntry":candidate["entry"],"originalSourceSha256":candidate["sourceSha256"],"buildSource":build["path"],"buildSourceSha256":build["sourceSha256"],"settingsSource":settings,"moduleId":module_id,"settingsSourceSha256":index["units"].as_array().into_iter().flatten().find(|row|row["path"]==settings).map(|row|row["sourceSha256"].clone()).unwrap_or_default(),
        "originalNamespace":namespace,"pluginIds":plugin_ids,"compilerBindingEstablished":false,"buildExecutionObserved":false,"ownerReviewRequired":true})))
}
/// A greenfield Android module may have no Kotlin files yet. A unique
/// explicit module/namespace/plugin declaration is enough to propose its
/// conventional source directory, but never to certify compiler binding.
fn greenfield_destination(index:&Value,filename:&str)->Result<Option<Value>,String>{
    let mut locations=BTreeMap::<String,Value>::new();
    for link in index["links"].as_array().into_iter().flatten(){
        if link["kind"]!="gradle-project-link"||link["sourceDeclarationKind"]!="included-project"||link["resolution"]!="declared-project-source-candidate"{continue;}
        let Some(paths)=link["candidateSourcePaths"].as_array().filter(|paths|paths.len()==1)else{continue;};
        let Some(module)=link["declaredProjectDirectory"].as_str()else{continue;};
        let Some(build)=index["units"].as_array().into_iter().flatten().find(|row|row["status"]=="indexed"&&row["path"]==paths[0])else{continue;};
        let Some(declarations)=build["file"]["gradleStructure"]["declarations"].as_array()else{continue;};
        // A declared alternate source set requires its own mapping; do not
        // guess the conventional directory when an override was observed.
        if declarations.iter().any(|row|row["scope"].as_array().is_some_and(|scope|scope.iter().any(|name|name=="sourceSets"))){continue;}
        let plugins=declarations.iter().filter(|row|row["kind"]=="plugin"&&row["apply"]["value"]!=false).filter_map(|row|row["plugin"]["id"].as_str()).collect::<BTreeSet<_>>();
        if !plugins.contains("org.jetbrains.kotlin.android")||!plugins.iter().any(|id|matches!(*id,"com.android.application"|"com.android.library")){continue;}
        let namespaces=declarations.iter().filter(|r|r["kind"]=="android-setting"&&r["name"]=="namespace").filter_map(|r|r["value"]["value"].as_str()).collect::<BTreeSet<_>>();
        if namespaces.len()!=1{continue;}let namespace=*namespaces.first().unwrap();
        if namespace.is_empty()||namespace.split('.').any(|part|part.is_empty()||!part.chars().enumerate().all(|(i,ch)|if i==0{ch=='_'||ch.is_alphabetic()}else{ch=='_'||ch.is_alphanumeric()})){continue;}
        let Some(settings)=index["units"].as_array().into_iter().flatten().find(|row|row["path"]==link["settingsSourcePath"]&&row["status"]=="indexed")else{continue;};
        let prefix=if module.is_empty(){String::new()}else{format!("{module}/")};
        let package=if namespace.ends_with(".product"){namespace.to_owned()}else{format!("{namespace}.product")};
        let source_set=format!("{prefix}src/main/kotlin");let path=format!("{source_set}/{}/{}",package.replace('.',"/"),filename);
        locations.insert(path.clone(),json!({"path":path,"package":package,"moduleDirectory":module,"sourceSet":source_set,
            "originalSourceEntry":Value::Null,"originalSourceSha256":Value::Null,"conventionalSourceSetCandidate":true,
            "buildSource":build["path"],"buildSourceSha256":build["sourceSha256"],"settingsSource":settings["path"],"settingsSourceSha256":settings["sourceSha256"],"moduleId":link["target"],
            "originalNamespace":namespace,"pluginIds":plugins,"compilerBindingEstablished":false,"buildExecutionObserved":false,"ownerReviewRequired":true}));
    }
    if locations.len()!=1{return Ok(None);}Ok(locations.into_values().next())
}
fn placement(index:&Value,candidates:&[Value],scope:&Value,source_proposal:Option<&Value>,declaration:&Value)->Result<Option<Value>,String>{
    let filename=nonempty(declaration,"path")?.rsplit('/').next().unwrap_or("").to_owned();
    let mut terms=name_terms(scope["candidateName"].as_str().unwrap_or(""));
    if let Some(text)=scope["originalRequirementText"].as_str(){terms.extend(name_terms(text));}
    let mut locations=BTreeMap::<String,Value>::new();
    for candidate in candidates{
        let selected=source_proposal.is_some_and(|p|p["entry"]==candidate["entry"]);
        if source_proposal.is_some()&&!selected{continue;}
        if !selected{
            if terms.is_disjoint(&name_terms(candidate["entry"]["symbol"].as_str().unwrap_or(""))){continue;}
            let available=inputs(declaration).unwrap_or_default().into_iter().collect::<BTreeSet<_>>();
            if !candidate["entry"]["parameterTypes"].as_array().is_some_and(|types|types.iter().all(|t|t.as_str().is_some_and(|name|available.contains(name)))){continue;}
        }
        if let Some(location)=module_destination(index,candidate,&filename)?{
            let key=nonempty(&location,"path")?;locations.entry(key).or_insert(location);
        }
    }
    if locations.is_empty()&&source_proposal.is_none(){return greenfield_destination(index,&filename);}
    if locations.len()!=1{return Ok(None);}Ok(locations.into_values().next())
}
fn system_workshop(q:&Value,index:&Value,body:&Value,original:&str,grant:&Value,cancel:&AtomicBool)->Result<Value,String>{
    let chosen=&body["decision"]["selected"]["systemContract"];let root=nonempty(body,"originalSource")?;
    let initial=super::system_contract::design(&json!({"idea":original,"sourceRoot":root,"grant":grant}),cancel)?;
    if initial["state"]=="suspended"{return Ok(initial);}
    if initial["state"]!="executable-system-contract-proposed"||initial["designDigest"]!=chosen["designDigest"]{return Err("E_REVISION: original complete system contract changed".into());}
    let snapshot=&q["snapshot"];let files=snapshot["files"].as_array().ok_or("E_PRODUCT: original platform source files")?;
    let mut profiles=vec![];
    for app in files{
        let path=app["path"].as_str().unwrap_or("");let source=app["source"].as_str().unwrap_or("");
        if !(path.ends_with("/build.gradle")||path.ends_with("/build.gradle.kts"))||!source.contains("com.android.application")||!source.contains("compileSdk"){continue;}
        let Some((module,_))=path.rsplit_once('/')else{continue;};
        let prefix=module.rsplit_once('/').map_or("",|(parent,_)|parent);
        let root_path=if prefix.is_empty(){"build.gradle".into()}else{format!("{prefix}/build.gradle")};
        let root_kts=format!("{root_path}.kts");
        for root_file in files.iter().filter(|f|f["path"]==root_path||f["path"]==root_kts){
            let profile=json!({"sourceRoot":format!("repository:{}:{}",snapshot["repositoryId"].as_str().unwrap_or("source"),snapshot["revision"].as_str().unwrap_or("exact")),"rootBuild":root_file,"appBuild":app});
            if super::system_source::platform(Some(&profile)).is_ok(){profiles.push(profile);}
        }
    }
    if profiles.len()!=1{return Ok(json!({"state":"system-workshop-platform-unresolved","originalWorkshopDigest":q["workshop"]["digest"],"sourceIndexDigest":index["snapshotDigest"],"candidatePlatforms":profiles.len(),"complete":false,"ownerReviewRequired":true,"publicationAuthorized":false,"externalEffectsAuthorized":false}));}
    let design=super::system_contract::design(&json!({"idea":original,"sourceRoot":root,"grant":grant,"platformSource":profiles.pop().unwrap()}),cancel)?;
    if design["state"]=="suspended"{return Ok(design);}
    if design["state"]!="executable-system-contract-proposed"||design["body"]["platform"]["state"]!="original-platform-source-derived"{return Err("E_PRODUCT: complete system platform source not established".into());}
    let architecture=json!({"state":"architecture-proposed","designDigest":design["designDigest"],"systemContract":true,"components":design["body"]["architecture"]["components"],"dependencyGraph":design["body"]["architecture"]["dependencyGraph"],"engineeringAssumptions":design["body"]["architecture"]["engineeringAssumptions"],"scenarios":design["body"]["scenarioSuite"].as_array().map_or(0,Vec::len),"externalEffectsAuthorized":false});
    let design_request=json!({"originalObjective":original,"requirements":body["outline"]["requirements"],"components":architecture["components"],"systemDesign":design});
    Ok(json!({"state":"workshop-design-proposed","architecture":architecture,"designRequest":design_request,"originalWorkshopDigest":q["workshop"]["digest"],"sourceIndexDigest":index["snapshotDigest"],"complete":true,"objectiveComplete":false,"ownerReviewRequired":true,"externalEffectsAuthorized":false,"publicationAuthorized":false}))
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
    if body["decision"]["selected"]["systemContract"].is_object(){
        let mut result=system_workshop(q,&index,body,&original,&grant,cancel)?;
        if result["state"]=="suspended"{super::include_parent_memory(&mut result["blocker"],reserved);}
        return Ok(result);
    }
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
    let mut plan=vec![];let mut earlier=Vec::<Value>::new();let mut linked=BTreeMap::<String,Option<Value>>::new();let mut reserved_contract_sources=BTreeMap::<String,String>::new();
    let mut evidence=vec![];
    for (i,c) in components.iter().enumerate(){
        if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: product workshop source selection".into());}
        let key=(i+1).to_string();
        let mut original_declaration=body["inferredDeclarations"][&key].clone();
        let authored=body["behaviorExamples"][&key].as_array().filter(|rows|!rows.is_empty());
        let mut scope=c.clone();
        let texts=body["outline"]["requirements"].as_array().into_iter().flatten().filter(|row|c["responsibilities"].as_array().is_some_and(|ids|ids.contains(&row["id"]))).filter_map(|row|row["text"].as_str()).collect::<Vec<_>>().join(" ");
        scope["originalRequirementText"]=json!(texts);
        let source_proposal=if authored.is_none(){source_authored_behavior(snapshot,&source_catalog,&candidates,&scope,&reserved_contract_sources,local,cancel)?}else{None};
        let(fit,selection,evaluation)=if let Some(source)=&source_proposal{
            original_declaration=source["declaration"].clone();
            let arr=|field:&str|source[field].as_array().cloned().ok_or("E_PRODUCT: original source contract partition".to_owned());
            (arr("fit")?,arr("selection")?,arr("evaluation")?)
        }else if let Some(rows)=authored{
            (behavior_partition(rows,"fit")?,behavior_partition(rows,"candidate-selection")?,behavior_partition(rows,"final-evaluation")?)
        }else{return Ok(json!({"state":"source-authored-product-behavior-unresolved","component":key,"originalRequirementsRetained":true,"complete":true,"objectiveComplete":false,"ownerReviewRequired":true,"externalEffectsAuthorized":false}));};
        if original_declaration["schema"]!="asterion.control.kotlin-new-value-declaration/1"{return Err("E_EVIDENCE: proposed component needs original typed behavior".into());}
        let original_path=nonempty(&original_declaration,"path")?;let original_package=original_declaration["package"].as_str().ok_or("E_PRODUCT: proposed namespace")?;let name=nonempty(&original_declaration,"name")?;
        let checked=crate::reasoning::source::kotlin::infer_new_declaration(&original_path,original_package,&name,&fit)?;
        if original_declaration!=checked{return Err("E_REVISION: inferred workshop interface changed".into());}
        for(part,rows)in [("fit",&fit),("selection",&selection),("final",&evaluation)]{
            for row in rows{let root=nonempty(row,"sourceRoot")?;if reserved_contract_sources.get(&root).is_some_and(|prior|prior!=part){return Err("E_SCOPE: original product contract partition conflict".into());}
                reserved_contract_sources.insert(root,part.to_owned());}
        }
        let mut declaration=original_declaration.clone();
        if let Some(destination)=placement(&index,&candidates,&scope,source_proposal.as_ref(),&original_declaration)?{
            let path=nonempty(&destination,"path")?;let package=nonempty(&destination,"package")?;
            if !snapshot["files"].as_array().into_iter().flatten().any(|row|row["path"]==path){
                declaration=crate::reasoning::source::kotlin::infer_new_declaration(&path,&package,&name,&fit)?;
                declaration["sourceModulePlacement"]=destination.clone();
                evidence.push(json!({"component":key,"sourceModulePlacement":destination}));
            }
        }
        let path=nonempty(&declaration,"path")?;let package=declaration["package"].as_str().ok_or("E_PRODUCT: source module namespace")?.to_owned();
        let mut selected_refs=BTreeMap::<String,Value>::new();let mut shared_contracts=vec![];
        if let Some(proposal)=&source_proposal{
            declaration["sourceAuthoredBehavior"]=json!({"entry":proposal["entry"],"sourceClosureDigest":proposal["sourceClosureDigest"],"sourceProgramDigest":proposal["sourceProgramDigest"],"originalAssertions":proposal["originalAssertions"],"behaviorTransferEstablished":false,"ownerReviewRequired":true});
            evidence.push(json!({"component":key,"sourceAuthoredBehavior":declaration["sourceAuthoredBehavior"]}));
        }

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
        if let Some(proposal)=&source_proposal{
            let id=digest("control.product.reference-candidate",&proposal["entry"])?;
            selected_refs.entry(id).or_insert_with(||json!({"scope":"base","entry":proposal["entry"]}));
        }
        let mut refs=selected_refs.into_values().collect::<Vec<_>>();
        let mut source_terms=name_terms(scope["candidateName"].as_str().unwrap_or(""));
        if let Some(text)=scope["originalRequirementText"].as_str(){source_terms.extend(name_terms(text));}
        // A lexical match orders source admission, not source exclusion.
        // Every approved reference remains eligible. The exact native search
        // frontier widens append-only if these original mechanisms are
        // insufficient; protected final evidence never selects the order.
        for reference in &mut refs{
            let symbol=reference["entry"]["symbol"].as_str().unwrap_or("");
            let contract_owner=declaration["sharedValueContracts"].as_array().into_iter().flatten().any(|row|row["producerEntry"]==reference["entry"]);
            let original_behavior=source_proposal.as_ref().is_some_and(|row|row["entry"]==reference["entry"]);
            let original_overlap=!source_terms.is_disjoint(&name_terms(symbol));
            reference["tier"]=json!(if contract_owner||original_behavior||original_overlap{0}else{1});
        }
        if refs.iter().all(|row|row["tier"]==1){for row in &mut refs{row["tier"]=json!(0);}}
        refs.sort_by_key(|row|row["tier"].as_u64().unwrap_or(0));
        if refs.is_empty(){evidence.push(json!({"component":key,"availableTypes":available,"basis":"no reusable project source; acquire original pure Kotlin language grammar instead","sourceIndependentConstructionCandidate":true,"originalRequirementsRetained":true}));}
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
