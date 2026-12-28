//! Autonomous source evolution from actual whole-workflow observations.
//! The existing qualified native graph is the baseline, not a template for
//! an invented answer. Diagnose failures on selected ORIGINAL CONSTRUCTION
//! cases, then search a true stage-local source rewrite against the entire
//! terminal objective. Internal desired values are never supplied or guessed.
//! Freeze one native candidate before any independent outcome assessment.
//! Existing full graph qualification and reviewed retention remain unchanged.
use super::{sha,st,stop,seal,hex,old_support,ports,consumed_output,tables,leaf_values,leaf,canon,assign,replace,qualify_reviewed,upstream,R};
use crate::cognition::{engineering,native_skill,continuation};
use serde_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet};
use std::sync::atomic::AtomicBool;

const SCHEMA:&str="asterion.control.autonomous-workflow-evolution-cursor/1";
fn esc(s:&str)->String{s.replace('~',"~0").replace('/',"~1")}
fn variable(stage:&str)->Value{json!({"op":"var","name":format!("graph_{stage}")})}
fn select(value:Value,p:&str)->Value{if p.is_empty(){value}else{json!({"op":"get","value":value,"path":p})}}
#[path="goal_graph_link_overlay.rs"] mod link_overlay;
#[path="workflow_causal_diagnosis.rs"] mod causal_diagnosis;
fn c(v:Value)->Value{json!({"op":"const","value":v})}
fn var(n:&str)->Value{json!({"op":"var","name":n})}
fn letv(name:&str,value:Value,body:Value)->Value{json!({"op":"let","bindings":[{"name":name,"value":value}],"body":body})}
fn choose(condition:Value,yes:Value,no:Value)->Value{json!({"op":"if","condition":condition,"then":yes,"else":no})}
fn contains_key(key:&str)->Value{
    json!({"op":"fold","value":{"op":"keys","value":{"op":"input","path":""}},"initial":c(json!(false)),"itemName":"evolution_external_key","accumulatorName":"evolution_external_present","indexName":"evolution_external_index",
      "body":{"op":"or","items":[var("evolution_external_present"),select(json!({"op":"match","value":var("evolution_external_key"),"pattern":key}),"/matched")]}})
}
fn source_ids(q:&Value,key:&str)->R<BTreeSet<String>>{
    let rows=q[key].as_array().filter(|a|!a.is_empty()).ok_or("E_SCOPE: explicitly selected original evolution source partition required")?;
    let set=rows.iter().map(|r|r.as_str().filter(|s|!s.is_empty()).map(str::to_owned).ok_or("E_SCOPE: original evolution source identity".to_owned())).collect::<R<BTreeSet<_>>>()?;
    if set.len()!=rows.len(){return Err("E_SCOPE: duplicate original evolution source identity".into());}Ok(set)
}
struct OriginalSources{fit:Vec<Value>,fit_support:Vec<Value>,fit_pins:BTreeSet<String>,held_pins:BTreeSet<String>,basis:Value}
/// Held source identity/lineage is admitted before construction, but its
/// output labels never get parsed or passed to the source rewrite search.
fn sources(q:&Value,baseline:&Value,cancel:&AtomicBool)->R<OriginalSources>{
    let fit_ids=source_ids(q,"wholeWorkflowConstructionSourceIds")?;let held_ids=source_ids(q,"wholeWorkflowAssessmentSourceIds")?;
    if !fit_ids.is_disjoint(&held_ids){return Err("E_SCOPE: workflow construction and independent assessment source identities overlap".into());}
    let(old_ids,old_pins,_)=old_support(baseline);let mut fit=Vec::new();let mut fit_support=Vec::new();let mut fit_pins=BTreeSet::new();let mut held_pins=BTreeSet::new();let mut seen=BTreeSet::new();let mut identities=Vec::new();
    for row in q["sourceObservations"].as_array().into_iter().flatten(){
        stop(cancel)?;let id=st(row,"sourceId")?;let is_fit=fit_ids.contains(id);if !is_fit&&!held_ids.contains(id){continue;}
        let pin=st(row,"sourceSha256")?;let scope=st(row,"sourceScopeDigest")?;let raw=st(row,"sourceJson")?;
        let mut lineage=upstream(row)?;lineage.insert(pin.into());
        if !seen.insert(id.to_owned())||!hex(pin)||!hex(scope)||sha(raw)!=pin||row["originalSourceSelected"]!=true||row["externalEffectsAuthorized"]!=false||
            row["providerReportedOnly"]==true||row["originalSourceOperatorOnly"]==true||row["sourceKind"]=="reviewed-partner-outcome-observation"||
            old_ids.contains(id)||!old_pins.is_disjoint(&lineage)||!q["sourceScopes"].as_array().into_iter().flatten().any(|s|s["sourceId"]==id&&s["scopeDigest"]==scope&&s["ownerSelected"]==true&&s["externalEffectsAuthorized"]==false){
            return Err("E_SCOPE: exact separately selected original workflow sources required".into());
        }
        let target=if is_fit{&mut fit_pins}else{&mut held_pins};target.extend(lineage);
        identities.push(json!([id,pin,scope,row["selectedPointers"],if is_fit{"fit"}else{"held"}]));
        if is_fit{
            fit.push(row.clone());fit_support.push(json!({"sourceId":id,"sourceSha256":pin,"sourceScopeDigest":scope,"originalIndependentWitnessSha256s":upstream(row)?,"supportKind":"construction"}));
        }
    }
    let all=fit_ids.union(&held_ids).cloned().collect::<BTreeSet<_>>();
    if seen!=all||fit_pins.is_empty()||held_pins.is_empty()||!fit_pins.is_disjoint(&held_pins){return Err("E_SCOPE: original evolution source partitions incomplete or overlap".into());}
    Ok(OriginalSources{fit,fit_support,fit_pins,held_pins,basis:json!(identities)})
}
fn variable_shape(shape:&Value)->bool{
    shape["optional"]==true||shape["nullable"]==true||shape["kind"]=="union"||
        shape["fields"].as_object().is_some_and(|o|o.values().any(variable_shape))||shape.get("item").is_some_and(variable_shape)
}
fn optional_unconsumed(shape:&Value,path:&str,links:&[Value])->bool{
    if links.iter().any(|l|consumed_output(path,l)){return false;}
    if shape["optional"]==true{return true;}
    shape["fields"].as_object().is_some_and(|o|o.iter().any(|(k,v)|optional_unconsumed(v,&format!("{path}/{}",esc(k)),links)))
}
pub(super) fn external_terminal_ports(baseline:&Value)->R<(Vec<(String,Value)>,Vec<(String,Value)>)>{
    let mut inputs=Vec::new();let mut outputs=Vec::new();
    fn external_variable(shape:&Value)->bool{
        if shape["kind"]=="supplied-by-upstream"{return false;}
        shape["optional"]==true||shape["nullable"]==true||shape["kind"]=="union"||shape["fields"].as_object().is_some_and(|o|o.values().any(external_variable))||shape.get("item").is_some_and(external_variable)
    }
    let external=baseline["body"]["externalInputShape"]["fields"].as_object().ok_or("E_INTEGRITY: original native workflow external stage roles")?;
    for (id,shape) in external{
        let path=format!("/{}",esc(id));
        if external_variable(shape){inputs.push((path,shape.clone()));}
        else{ports(shape,&path,&mut inputs);}
    }
    let links=baseline["body"]["links"].as_array().ok_or("E_INTEGRITY: original native workflow links")?;
    for stage in baseline["body"]["stages"].as_array().ok_or("E_INTEGRITY: original native workflow stages")?{
        let id=st(stage,"id")?;let path=format!("/{}",esc(id));let shape=&stage["outputShape"];
        let has_consumers=links.iter().any(|l|l["fromStage"]==id);
        if !has_consumers&&variable_shape(shape){
            // Exact whole terminal record compares optional absence and
            // variant representation, not only mandatory leaf values.
            outputs.push((path,shape.clone()));continue;
        }
        if has_consumers&&optional_unconsumed(shape,&path,links){return Err("E_SCOPE: original partially consumed stage has an optional unconsumed outcome; explicitly observe its complete original output presence before qualifying the whole graph".into());}
        let mut stage_ports=Vec::new();ports(shape,&path,&mut stage_ports);
        outputs.extend(stage_ports.into_iter().filter(|(p,_)|!links.iter().any(|l|consumed_output(p,l))));
    }
    if outputs.is_empty(){return Err("E_SCOPE: original whole-workflow observable terminal interface required".into());}
    Ok((inputs,outputs))
}
fn valid_value(v:&Value,s:&Value)->bool{native_skill::validate_observed_value(v,s,"original autonomous evolution observed role").is_ok()}
/// An explicit whole original input and expected output record, or a
/// uniquely evidenced exact named source-field correspondence. Mere type
/// similarity cannot choose independent requirements or ambiguous roles.
pub(super) fn input_output(row:&Value,inputs:&[(String,Value)],outputs:&[(String,Value)])->R<Option<(Value,Value)>>{
    if let(Some(input),Some(expected))=(row.get("input").filter(|v|v.is_object()),row.get("expected").filter(|v|v.is_object())){
        if inputs.iter().all(|(p,s)|input.pointer(p).map_or_else(||p.matches('/').count()==1&&s["kind"]=="record"&&valid_value(&json!({}),s),|v|valid_value(v,s))){
            let mut out=BTreeMap::new();for(p,s)in outputs{
                let Some(value)=expected.get(p).or_else(||expected.pointer(p)).filter(|v|valid_value(v,s))else{return Ok(None);};
                out.insert(p.clone(),value.clone());
            }
            return Ok(Some((input.clone(),json!(out))));
        }
    }
    let mut paths=Vec::new();leaf_values(row,"",&mut paths,0);
    let mut used=BTreeSet::new();let mut input=json!({});let mut expected=BTreeMap::new();
    for (port,shape,is_output)in inputs.iter().map(|(p,s)|(p,s,false)).chain(outputs.iter().map(|(p,s)|(p,s,true))){
        let matches=paths.iter().filter(|p|row.pointer(p).is_some_and(|v|valid_value(v,shape))&&canon(&leaf(p))==canon(&leaf(port))).collect::<Vec<_>>();
        let exact=matches.iter().filter(|p|p.ends_with(port.as_str())).copied().collect::<Vec<_>>();
        let selected=if exact.len()==1{Some(exact[0])}else if exact.is_empty()&&matches.len()==1{Some(matches[0])}else{None};
        let Some(path)=selected else{return Ok(None);};
        if !used.insert(path.clone()){return Ok(None);}
        let value=row.pointer(path).ok_or("E_INTEGRITY: original selected evolution field")?.clone();
        if is_output{expected.insert(port.clone(),value);}else{assign(&mut input,port,value)?;}
    }
    Ok(Some((input,json!(expected))))
}
fn subset_observed(current:&Value,original:&Value)->bool{
    if let Some(fields)=current.as_object(){original.as_object().is_some_and(|o|fields.iter().all(|(k,v)|o.get(k).is_some_and(|prior|subset_observed(v,prior))))}
    else{current==original}
}
pub(super) fn repeats_known_graph_inputs(baseline:&Value,candidate:Option<&Value>,input:&Value)->bool{
    let Some(fields)=input.as_object().filter(|o|!o.is_empty())else{return false;};
    fields.iter().all(|(id,value)|std::iter::once(baseline).chain(candidate).any(|cap|{
        cap["body"]["stages"].as_array().into_iter().flatten().find(|r|r["id"]==id.as_str()).is_some_and(|stage|
            stage["sourceExamples"].as_array().into_iter().flatten().any(|row|subset_observed(value,&row["input"])))
    }))
}
fn construction_cases(source:&OriginalSources,baseline:&Value,cancel:&AtomicBool)->R<Value>{
    let(inputs,outputs)=external_terminal_ports(baseline)?;let mut examples=Vec::new();let mut seen=BTreeMap::<String,Value>::new();
    for row in &source.fit{
        stop(cancel)?;let raw=st(row,"sourceJson")?;let id=st(row,"sourceId")?;let pin=st(row,"sourceSha256")?;
        let doc:Value=serde_json::from_str(raw).map_err(|_|"E_TYPE: original whole construction observation")?;
        let mut collections=Vec::new();
        if let Some(paths)=row.get("selectedPointers"){for p in paths.as_array().ok_or("E_SCOPE: exact original evolution source pointer list")?{let p=p.as_str().ok_or("E_SCOPE: original evolution source pointer")?;tables(doc.pointer(p).ok_or("E_SCOPE: selected original evolution table missing")?,p,&mut collections,0,cancel)?;}}
        else{tables(&doc,"",&mut collections,0,cancel)?;}
        let mut usable=Vec::new();for(path,rows)in collections{
            let mut cases=Vec::new();let mut complete=true;for(i,r)in rows.iter().enumerate(){stop(cancel)?;let Some((input,output))=input_output(r,&inputs,&outputs)?else{complete=false;break;};
                if repeats_known_graph_inputs(baseline,None,&input){continue;}
                cases.push(json!({"id":sha(&json!([id,pin,path,i]).to_string()),"sourceRoot":id,"input":input,"output":output,"partition":"fit"}));
            }
            if complete&&!cases.is_empty(){usable.push(cases);}
        }
        // Never pick the best-performing source collection or role map by
        // evaluating outcome labels. Requiring unique actual source
        // correspondence preserves the objective on ambiguous evidence.
        if usable.len()!=1{return Ok(json!({"state":"review-autonomous-workflow-construction-correspondence","originalSourceId":id,"actualUniquelyMappedCollectionCount":usable.len(),"actualOriginalInputPorts":inputs,"actualOriginalOutputPorts":outputs,"unresolvedOriginalConstructionRoleBinding":true,"externalEffectsAuthorized":false}));}
        for case in usable.pop().unwrap(){let key=sha(&case["input"].to_string());if let Some(previous)=seen.insert(key.clone(),case["output"].clone()){
            if previous!=case["output"]{return Err("E_EVIDENCE: contradictory original construction outcomes for identical whole input".into());}continue;
        }examples.push(case);}
    }
    if examples.len()<2{return Ok(json!({"state":"autonomous-workflow-insufficient-fresh-construction-cases","actualFreshConstructionCaseCount":examples.len(),"externalEffectsAuthorized":false}));}
    Ok(json!({"state":"actual-original-whole-construction-cases","cases":examples,"actualTerminalPorts":outputs,"actualFreshInputIdentityCount":seen.len(),"externalEffectsAuthorized":false}))
}
fn terminal_value(results:&Value,ports:&Value)->R<Value>{
    let mut out=BTreeMap::new();for pair in ports.as_array().ok_or("E_INTEGRITY: original terminal workflow ports")?{
        let p=pair[0].as_str().ok_or("E_INTEGRITY: original terminal workflow path")?;
        out.insert(p.to_owned(),results.pointer(p).ok_or("E_EVIDENCE: native workflow did not produce original terminal role")?.clone());
    }Ok(json!(out))
}
fn target_stage_ids(baseline:&Value,failed:&BTreeSet<String>)->Vec<String>{
    let stages=baseline["body"]["stages"].as_array().unwrap();let links=baseline["body"]["links"].as_array().unwrap();
    let mut impacted=failed.clone();loop{let before=impacted.len();for l in links{if l["toStage"].as_str().is_some_and(|id|impacted.contains(id)){if let Some(from)=l["fromStage"].as_str(){impacted.insert(from.into());}}}if before==impacted.len(){break;}}
    // Try direct observed affected stages first, then all actual upstream
    // dependency explanations; a terminal mismatch is not a causal proof.
    let mut ids=stages.iter().filter_map(|s|s["id"].as_str()).filter(|id|impacted.contains(*id)).map(str::to_owned).collect::<Vec<_>>();
    ids.sort_by_key(|id|!failed.contains(id));ids
}
/// Locate a real call expression, never JSON inside a literal or match
/// pattern; the actual guarded original stage wrapper is not repairable.
fn call_paths(v:&Value,p:&str,name:&str,out:&mut Vec<String>){
    if v["op"]=="const"{return;}if v["op"]=="call"&&v["name"]==name{out.push(p.into());}
    match v{Value::Object(o)=>{for(k,x)in o{if !(v["op"]=="match"&&k=="pattern"){call_paths(x,&format!("{p}/{}",esc(k)),name,out);}}},Value::Array(a)=>{for(i,x)in a.iter().enumerate(){call_paths(x,&format!("{p}/{i}"),name,out);}},_=>{}}
}
/// Inline exactly one original stage computation under the existing
/// source contract guard. Other stages and all original links stay intact.
/// Search edits are restricted to its inline source body, not the wrapper.
fn lower(baseline:&Value,target:&str,ports:&Value)->R<Value>{
    let stages=baseline["body"]["stages"].as_array().ok_or("E_INTEGRITY: original workflow stages")?;let links=baseline["body"]["links"].as_array().ok_or("E_INTEGRITY: original workflow links")?;
    let scope=sha(&json!([baseline["digest"],target]).to_string());let mut functions=BTreeMap::new();let mut lets=Vec::new();let mut repair_scope=String::new();let mut parameter=String::new();
    for(i,stage)in stages.iter().enumerate(){
        let id=st(stage,"id")?;let(f,entry)=engineering::link_pure_mechanism(&stage["program"],&format!("autonomous-evolution:{scope}:{id}"))?;
        let supplied=link_overlay::stage_argument(id,Some(json!({"op":"input","path":format!("/{}",esc(id))})),links,&scope)?;
        let no_links=!links.iter().any(|l|l["toStage"]==id);
        let absent=if no_links&&stage["inputShape"]["kind"]=="record"{c(json!({}))}else{link_overlay::stage_argument(id,None,links,&scope)?};
        let input=choose(contains_key(id),supplied,absent);
        let mut guarded=engineering::guard_original_native_stage_call(stage,&entry,input)?;
        if id==target{
            let root=f.get(&entry).ok_or("E_INTEGRITY: exact native stage callable root")?;
            parameter=root["parameters"].as_array().filter(|a|a.len()==1).and_then(|a|a[0].as_str()).ok_or("E_INTEGRITY: linked original stage input role")?.to_owned();
            let mut paths=Vec::new();call_paths(&guarded,"",&entry,&mut paths);
            if paths.len()!=1{return Err("E_INTEGRITY: uniquely guarded original stage source call required".into());}
            let path=&paths[0];let call=guarded.pointer_mut(path).ok_or("E_INTEGRITY: exact guarded stage body path")?;
            let actual_arg=call["args"].as_array().filter(|a|a.len()==1).ok_or("E_INTEGRITY: original guarded stage input argument")?[0].clone();
            *call=letv(&parameter,actual_arg,root["body"].clone());
            repair_scope=format!("/body/bindings/{i}/value{path}/body");
        }
        for(k,v)in f{if functions.insert(k,v).is_some(){return Err("E_INTEGRITY: distinct native stage function namespaces collided".into());}}
        lets.push(json!({"name":format!("graph_{id}"),"value":guarded}));
    }
    if repair_scope.is_empty(){return Err("E_SCOPE: implicated native stage unavailable".into());}
    let mut fields=BTreeMap::new();for pair in ports.as_array().ok_or("E_INTEGRITY: native terminal roles")?{
        let p=pair[0].as_str().ok_or("E_INTEGRITY: terminal role")?;let tail=p.strip_prefix('/').ok_or("E_INTEGRITY: terminal pointer")?;
        let(id,path)=tail.split_once('/').unwrap_or((tail,""));let path=if path.is_empty(){String::new()}else{format!("/{path}")};
        fields.insert(p.to_owned(),select(variable(id),&path));
    }
    let program=engineering::program(json!({"op":"let","bindings":lets,"body":{"op":"record","fields":fields}}),&functions);
    engineering::validate_owned_execution(&program)?;
    Ok(json!({"program":program,"repairScope":repair_scope,"stageInputVariable":parameter,"originalSelectedStageId":target,"actualExactWholeWorkflowLinksPreserved":true}))
}
/// Reuse original source mechanisms only. Held content is excluded from
/// the entire grammar exposure (including retained donor lineage).
fn corpus(q:&Value,baseline:&Value,lowered:&Value,held:&BTreeSet<String>)->R<(Vec<Value>,Vec<Value>,BTreeSet<String>)>{
    let mut result=Vec::new();let mut support=Vec::new();let mut content=BTreeSet::new();
    let target=st(lowered,"originalSelectedStageId")?;
    let stage=baseline["body"]["stages"].as_array().unwrap().iter().find(|r|r["id"]==target).ok_or("E_SCOPE: selected original stage")?;
    let local=engineering::program(letv(st(lowered,"stageInputVariable")?,json!({"op":"input","path":""}),lowered["program"].pointer(st(lowered,"repairScope")?).ok_or("E_INTEGRITY: original selected stage source")?.clone()),
      &lowered["program"]["functions"].as_object().ok_or("E_INTEGRITY: linked native source functions")?.iter().map(|(k,v)|(k.clone(),v.clone())).collect());
    result.push(json!({"sourceRoot":format!("exact-original-stage-lift:{}",stage["programDigest"].as_str().unwrap_or("")),"sourceLineage":[stage["sourceRoot"]],"program":local}));
    let mut candidates=vec![baseline];candidates.extend(q["sourceOperatorCapsules"].as_array().into_iter().flatten());
    let mut seen=BTreeSet::new();
    for cap in candidates{
        native_skill::validate_capsule(cap)?;let(_,pins,_)=old_support(cap);if !pins.is_disjoint(held){return Err("E_SCOPE: source repair grammar donor overlaps independent assessment".into());}
        content.extend(pins);for s in cap["body"]["stages"].as_array().unwrap(){
            let pin=st(s,"programDigest")?;if !seen.insert(pin.to_owned()){continue;}
            let(f,entry)=engineering::link_pure_mechanism(&s["program"],&format!("evolution-source-donor:{pin}"))?;
            let program=engineering::program(json!({"op":"call","name":entry,"args":[{"op":"input","path":""}]}),&f);
            result.push(json!({"sourceRoot":format!("exact-original-evolution-donor:{pin}"),"sourceLineage":[s["sourceRoot"]],"program":program}));
            for row in s["originalEvidenceSources"].as_array().into_iter().flatten(){let mut row=row.clone();row["supportKind"]=json!("source-operator");support.push(row);}
        }
    }
    support.sort_by_key(Value::to_string);support.dedup();Ok((result,support,content))
}
fn role_types(shape:&Value,path:&str,out:&mut BTreeMap<String,String>){
    let kind=if shape["nullable"]==true{"any"}else{match shape["kind"].as_str(){Some("record")=>"object",Some("union"|"unobserved"|"supplied-by-upstream")=>"any",Some(k)=>k,None=>"any"}};
    out.insert(path.into(),kind.into());if let Some(fields)=shape["fields"].as_object(){for(k,v)in fields{role_types(v,&format!("{path}/{}",esc(k)),out);}}
}
fn augment(grammar:&Value,baseline:&Value,lowered:&Value,fit:&OriginalSources)->R<Value>{
    let id=st(lowered,"originalSelectedStageId")?;let stage=baseline["body"]["stages"].as_array().unwrap().iter().find(|s|s["id"]==id).ok_or("E_SCOPE: original native repair stage")?;
    let first=fit.fit_support.first().ok_or("E_SCOPE: original fit source")?;
    let mapping=json!({"inputRoles":[{"role":"entire-original-stage-input","shape":stage["inputShape"]}],"outputShape":stage["outputShape"],"fitTable":{"sourceId":first["sourceId"],"sourceSha256":first["sourceSha256"]}});
    let mut g=crate::cognition::intrinsic_grammar::augment(grammar,&mapping)?;
    let param=st(lowered,"stageInputVariable")?;let mut types=BTreeMap::new();role_types(&stage["inputShape"],"",&mut types);let root_type=types.get("").cloned().unwrap_or_else(||"any".into());
    let productions=g["productions"].as_array_mut().ok_or("E_INTEGRITY: source-derived original repair grammar")?;
    for (path,kind) in types{let body=if path.is_empty(){var(param)}else{select(var(param),&path)};
        let requires=BTreeMap::from([(param.to_owned(),root_type.clone())]);
        let id=sha(&json!([kind,body,requires,stage["programDigest"]]).to_string());
        productions.push(json!({"id":format!("original-stage-local-role-{id}"),"resultType":kind,"template":body,"requires":requires,"sourceRoots":[stage["sourceRoot"]]}));
    }
    Ok(g)
}
fn calls(v:&Value,out:&mut BTreeSet<String>,direct_input:&mut bool){
    if v["op"]=="const"{return;}if v["op"]=="input"{*direct_input=true;}if v["op"]=="call"{if let Some(n)=v["name"].as_str(){out.insert(n.into());}}
    match v{Value::Object(o)=>for(k,x)in o{if !(v["op"]=="match"&&k=="pattern"){calls(x,out,direct_input);}},Value::Array(a)=>for x in a{calls(x,out,direct_input);},_=>{}}
}
/// Recover an independently executable stage mechanism from the combined
/// repair. Cross-stage lexical dependencies or global workflow inputs are
/// forbidden in the extracted stage; new helpers must remain stage-local.
fn extracted(lowered:&Value,candidate:&Value)->R<Option<Value>>{
    let original=&lowered["program"];let program=&candidate["program"];let repair=st(lowered,"repairScope")?;
    let proposal=&candidate["sourceProposal"];let patch=&proposal["patch"];let path=patch["path"].as_str().unwrap_or("");
    if proposal["nativeAuthoredReplacement"]!=true||proposal["publicationAuthorized"]!=false||
        !(path==repair||path.strip_prefix(repair).is_some_and(|r|r.starts_with('/')))||
        patch["operation"]!="replace"||original.pointer(path)!=Some(&patch["before"])||program.pointer(path)!=Some(&patch["after"]){return Ok(None);}
    let mut reconstructed=original["body"].clone();let Some(p)=path.strip_prefix("/body")else{return Ok(None);};let Some(slot)=reconstructed.pointer_mut(p)else{return Ok(None);};*slot=patch["after"].clone();
    if reconstructed!=program["body"]||original["functions"].as_object().into_iter().flatten().any(|(k,v)|program["functions"].get(k)!=Some(v)){return Ok(None);}
    let body=program.pointer(repair).ok_or("E_INTEGRITY: revised original stage expression missing")?.clone();
    let mut open=BTreeSet::new();let mut direct=false;calls(&body,&mut open,&mut direct);if direct{return Ok(None);}
    let mut functions=BTreeMap::new();while let Some(name)=open.pop_first(){
        if functions.contains_key(&name){continue;}let Some(f)=program["functions"].get(&name)else{return Ok(None);};
        calls(&f["body"],&mut open,&mut direct);if direct{return Ok(None);}functions.insert(name,f.clone());
    }
    let standalone=engineering::program(letv(st(lowered,"stageInputVariable")?,json!({"op":"input","path":""}),body),&functions);
    if engineering::validate_owned_execution(&standalone).is_err(){return Ok(None);}
    Ok(Some(standalone))
}
fn baseline_lift_matches(candidate:&Value,observations:&Value)->bool{
    let Some(rows)=candidate["sourceProposal"]["baselineObservation"]["outputs"].as_array()else{return false;};
    let Some(original)=observations.as_array().filter(|v|v.len()==rows.len())else{return false;};
    let mut matched=BTreeSet::new();for row in rows{
        let Some(id)=row["observation"].as_str()else{return false;};
        let Some(before)=original.iter().find(|r|r["originalCaseId"]==id)else{return false;};
        if !matched.insert(id)||row["matched"]!=before["actualOriginalFitMatched"]{return false;}
        if before["actualOriginalBaselineProgramBlocked"]==true{
            if row.get("actual").is_some()||row.get("executionError").is_none(){return false;}
        }else if row.get("actual").is_none_or(|v|before["actualOriginalBaselineTerminalOutcomeDigest"]!=sha(&v.to_string())){return false;}
    }
    matched.len()==original.len()
}
fn diagnostic_program(program:&Value,baseline:&Value)->R<Value>{
    let mut result=program.clone();let fields=baseline["body"]["stages"].as_array().ok_or("E_INTEGRITY: original stage list")?.iter().map(|s|Ok((st(s,"id")?.to_owned(),variable(st(s,"id")?)))).collect::<R<BTreeMap<_,_>>>()?;
    result["body"]["body"]=json!({"op":"record","fields":fields});engineering::validate_owned_execution(&result)?;Ok(result)
}
fn fit_grant(q:&Value,state:&Value)->R<Value>{
    let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(128<<20);
    let held=(state.to_string().len()as u64).saturating_add(q.to_string().len().saturating_sub(q["autonomousWorkflowCheckpoint"].to_string().len().max(q["wholeWorkflowCheckpoint"].to_string().len()))as u64).saturating_mul(3).saturating_add(65536);
    Ok(json!({"memoryBytes":memory.checked_sub(held).filter(|m|*m>0).ok_or("E_RESOURCE: autonomous evolution parent state grant")?,"steps":q["grant"]["steps"].as_u64().or_else(||q["grant"]["work"].as_u64()).unwrap_or(12000)}))
}
fn suspended(state:&Value,blocker:Value)->Value{json!({"state":"continue-autonomous-whole-workflow-evolution","wholeWorkflowCheckpoint":seal(state),"actualAutonomousWorkflowCheckpointSchema":SCHEMA,"actualEvolutionPhase":state["phase"],"actualOriginalFailureStageHypotheses":state["targets"],"blocker":blocker,"activationAuthorized":false,"externalEffectsAuthorized":false})}
fn retry_stage(state:&mut Value,reason:Value){
    state["lastRejectedSourceCandidate"]=reason;state["candidate"]=Value::Null;state["standalone"]=Value::Null;state["traceAt"]=json!(0);state["child"]=Value::Null;state["traceExamples"]=json!([]);state["replacement"]=Value::Null;state["fitCap"]=Value::Null;state["fitReceipts"]=json!([]);state["phase"]=json!("search");
}
fn next_stage(state:&mut Value){
    state["targetAt"]=json!(state["targetAt"].as_u64().unwrap_or(0)+1);state["phase"]=json!("prepare");state["lowered"]=Value::Null;state["child"]=Value::Null;state["search"]=Value::Null;state["candidate"]=Value::Null;state["standalone"]=Value::Null;state["traceExamples"]=json!([]);
}
pub(super) fn evolve(q:&Value,cancel:&AtomicBool)->R<Value>{
    stop(cancel)?;let baseline=&q["baselineCapsule"];native_skill::validate_capsule(baseline)?;
    let source=sources(q,baseline,cancel)?;
    let construction=construction_cases(&source,baseline,cancel)?;
    if construction["state"]!="actual-original-whole-construction-cases"{return Ok(construction);}
    let cases=construction["cases"].as_array().ok_or("E_INTEGRITY: original whole fit cases")?;let terminal=&construction["actualTerminalPorts"];
    let mut donor_identity=Vec::new();for cap in q["sourceOperatorCapsules"].as_array().into_iter().flatten(){native_skill::validate_capsule(cap)?;let(_,pins,_)=old_support(cap);if !pins.is_disjoint(&source.held_pins){return Err("E_SCOPE: original retained donor overlaps independent assessment".into());}donor_identity.push(json!([cap["digest"],sha(&cap.to_string())]));}
    let cursor=if q["autonomousWorkflowCheckpoint"].is_null(){&q["wholeWorkflowCheckpoint"]}else{&q["autonomousWorkflowCheckpoint"]};
    let expected_profiles=cursor["body"]["actualReviewedCausalProfileDigests"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect::<BTreeSet<_>>();
    let excluded=source.fit_pins.union(&source.held_pins).cloned().collect::<BTreeSet<_>>();
    let mut profiles=if q["actualHostCausalDiagnosisProfilesRevalidated"]==true{q["actualHostReviewedCausalDiagnosisProfiles"].as_array().into_iter().flatten().filter(|r|r["artifactDigest"].as_str().is_some_and(hex)&&r["originResultPin"].as_str().is_some_and(hex)&&r["currentProjectArtifactPin"]["artifactDigest"]==r["artifactDigest"]&&r["currentProjectArtifactPin"]["originResultPin"]==r["originResultPin"]&&r["profile"]["digest"]==sha(&r["profile"]["body"].to_string())&&r["profile"]["body"]["actualConstructionSourceContentPins"].as_array().is_some_and(|p|!p.is_empty()&&p.iter().all(|v|v.as_str().is_some_and(|p|hex(p)&&!excluded.contains(p))))).map(|r|r["profile"].clone()).collect::<Vec<_>>()}else{vec![]};
    profiles.sort_by_key(|r|r["digest"].to_string());profiles.dedup();
    if !cursor.is_null(){profiles.retain(|p|p["digest"].as_str().is_some_and(|d|expected_profiles.contains(d)));}
    let profile_digests=profiles.iter().filter_map(|p|p["digest"].as_str()).map(str::to_owned).collect::<BTreeSet<_>>();
    if !cursor.is_null()&&profile_digests!=expected_profiles{return Err("E_SCOPE: originally admitted project causal profile no longer current".into());}
    let mut revision_basis=json!([baseline["digest"],source.basis,source.fit_pins,source.held_pins,construction,donor_identity]);
    if !profiles.is_empty(){revision_basis.as_array_mut().unwrap().push(json!(profiles));}
    let revision=sha(&revision_basis.to_string());
    let mut s=if cursor.is_null(){
        json!({"schema":SCHEMA,"revision":revision,"phase":"diagnose","actualReviewedCausalProfileDigests":profile_digests,"baselineAt":0,"failedStages":[],"baselineComparisons":[],"baselineTraces":[],"causalDiagnosis":null,"actualBaselineTraceResourceDeferredCount":0,"targets":[],"targetAt":0,"child":null,"search":null,"traceAt":0,"traceExamples":[],"candidate":null,"standalone":null,"lowered":null,"replacement":null})
    }else{
        let cp=cursor;if cp["digest"]!=sha(&cp["body"].to_string())||cp["body"]["schema"]!=SCHEMA||cp["body"]["revision"]!=revision{return Err("E_INTEGRITY: autonomous workflow evolution original frontier changed".into());}cp["body"].clone()
    };
    let grant=fit_grant(q,&s)?;
    match s["phase"].as_str().unwrap_or(""){
        "diagnose"=>{
            let at=s["baselineAt"].as_u64().unwrap_or(0)as usize;
            if at>=cases.len(){let failed=s["failedStages"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect::<BTreeSet<_>>();
                let targets=target_stage_ids(baseline,&failed);if targets.is_empty(){return Ok(json!({"state":"autonomous-workflow-no-original-fit-failure-reproduced","actualBaselineFitComparisons":s["baselineComparisons"],"actualImprovementEstablished":false,"externalEffectsAuthorized":false}));}
                s["targets"]=json!(targets);
                if s["baselineTraces"].as_array().is_some_and(|a|a.len()==cases.len()){
                    let budget=grant["memoryBytes"].as_u64().unwrap_or(64<<20)/4;
                    s["causalDiagnosis"]=causal_diagnosis::start(baseline,cases,&s["baselineTraces"],&source.fit_support,terminal,&targets,budget,cancel)?;
                    s["phase"]=json!("causal-diagnose");
                }else{s["actualCausalDiagnosisReceipt"]=json!({"actualOriginalCausalDiagnosisNotEstablished":true,"actualLegacyOriginalTraceScopeIncomplete":true});s["phase"]=json!("prepare");}
                return Ok(suspended(&s,Value::Null));
            }
            let row=&cases[at];if s["child"].is_null(){let start=native_skill::start(&json!({"capsule":baseline,"inputs":row["input"],"requestId":format!("evolution-original-fit-{at}"),"grant":grant}),cancel)?;s["child"]=start["checkpoint"].clone();}
            let actual=native_skill::resume(&json!({"checkpoint":s["child"],"grant":grant}),cancel)?;
            if actual["state"]=="suspended"{s["child"]=actual["checkpoint"].clone();return Ok(suspended(&s,actual["blocker"].clone()));}
            let mut failed=BTreeSet::new();let mut original_terminal_digest=Value::Null;
            if actual["state"]=="completed"&&actual["skillDigest"]==baseline["digest"]{
                let observed=terminal_value(&actual["results"],terminal)?;
                original_terminal_digest=json!(sha(&observed.to_string()));
                for(p,expected)in row["output"].as_object().unwrap(){if observed.get(p)!=Some(expected){if let Some(id)=p.strip_prefix('/').and_then(|r|r.split('/').next()){failed.insert(id.to_owned());}}}
            }else if actual["state"]=="blocked"&&actual["skillDigest"]==baseline["digest"]&&actual["blocker"]["kind"]=="program"{failed.insert(st(&actual,"stageId")?.to_owned());}
            else{return Ok(json!({"state":"autonomous-workflow-original-diagnostic-unresolved","actualNativeBlocker":actual,"externalEffectsAuthorized":false}));}
            if s["baselineTraces"].is_array(){
                let mut trace=causal_diagnosis::baseline_trace(&actual,row,terminal)?;
                let budget=q["grant"]["memoryBytes"].as_u64().unwrap_or(128<<20)/8;
                if (s["baselineTraces"].to_string().len()+trace.to_string().len())as u64>budget{
                    trace["actualOriginalBaselineResults"]=Value::Null;trace["actualPrivateStageTraceResourceDeferred"]=json!(true);
                    s["actualBaselineTraceResourceDeferredCount"]=json!(s["actualBaselineTraceResourceDeferredCount"].as_u64().unwrap_or(0)+1);
                }
                s["baselineTraces"].as_array_mut().unwrap().push(trace);
            }
            s["failedStages"].as_array_mut().unwrap().extend(failed.iter().map(|x|json!(x)));
            s["baselineComparisons"].as_array_mut().unwrap().push(json!({"originalCaseId":row["id"],"actualBaselineExecutionReceiptDigest":sha(&actual.to_string()),"actualOriginalBaselineTerminalOutcomeDigest":original_terminal_digest,"actualOriginalBaselineProgramBlocked":actual["state"]=="blocked","exactFailedOrBlockedStageRoles":failed,"actualOriginalFitMatched":failed.is_empty()}));
            s["baselineAt"]=json!(at+1);s["child"]=Value::Null;
        },
        "causal-diagnose"=>{
            let r=causal_diagnosis::advance(baseline,cases,&s["baselineTraces"],terminal,&s["causalDiagnosis"],&grant,cancel)?;
            s["causalDiagnosis"]=r["checkpoint"].clone();
            if r["state"]!="completed"{return Ok(suspended(&s,r["blocker"].clone()));}
            let raw=s["targets"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect::<Vec<_>>();
            let (prioritized,receipt)=causal_diagnosis::summarize(&s["causalDiagnosis"],&raw,baseline,cases,&s["baselineTraces"],&source.fit_support,&source.held_pins,&json!(profiles));
            s["targets"]=json!(prioritized);s["actualCausalDiagnosisReceipt"]=receipt;s["causalDiagnosis"]=Value::Null;s["baselineTraces"]=Value::Null;s["phase"]=json!("prepare");
        },
        "prepare"=>{
            let at=s["targetAt"].as_u64().unwrap_or(0)as usize;
            let Some(target)=s["targets"].as_array().and_then(|r|r.get(at)).and_then(Value::as_str).map(str::to_owned)else{return Ok(json!({"state":"autonomous-workflow-source-rewrite-frontier-exhausted","actualBaselineFitComparisons":s["baselineComparisons"],"actualOriginalImplicatedStageHypotheses":s["targets"],"actualOriginalNativeCausalDiagnosis":s["actualCausalDiagnosisReceipt"],"lastRejectedSourceCandidate":s["lastRejectedSourceCandidate"],"actualImprovementEstablished":false,"externalEffectsAuthorized":false}));};
            match lower(baseline,&target,terminal){Ok(v)=>s["lowered"]=v,Err(e)=>{s["lastRejectedSourceCandidate"]=json!({"stage":target,"actualOriginalLoweringBlocker":e});next_stage(&mut s);return Ok(suspended(&s,Value::Null));}}
            s["phase"]=json!("grammar");
        },
        "grammar"=>{
            let(rows,support,pins)=corpus(q,baseline,&s["lowered"],&source.held_pins)?;
            let mut request=json!({"corpus":rows,"start":"object","retainWholePrograms":false,"retainClosedSubplans":true,"grant":grant});if !s["child"].is_null(){request["checkpoint"]=s["child"].clone();}
            let acquired=engineering::acquire_grammar(&request,cancel)?;
            if acquired["state"]=="acquired"{
                let grammar=augment(&acquired["grammar"],baseline,&s["lowered"],&source)?;
                let mut types=BTreeMap::new();role_types(&baseline["body"]["externalInputShape"],"",&mut types);
                s["search"]=engineering::start_search(&json!({"program":s["lowered"]["program"],"repairScope":[s["lowered"]["repairScope"]],"grammar":grammar,"observations":cases,"inputTypes":types}),true)?;
                s["donorSupport"]=json!(support);s["donorContentPins"]=json!(pins);s["child"]=Value::Null;s["phase"]=json!("search");
            }else if acquired["state"]=="suspended"{s["child"]=acquired["checkpoint"].clone();return Ok(suspended(&s,acquired["blocker"].clone()));}
            else{return Err("E_EVIDENCE: original native evolution grammar unavailable".into());}
        },
        "search"=>{
            let actual=engineering::resume_search(&s["search"],&grant,cancel)?;
            if actual["checkpoint"].is_object(){s["search"]=actual["checkpoint"].clone();}
            if actual["candidate"].is_object(){let candidate=&actual["candidate"];
                if !baseline_lift_matches(candidate,&s["baselineComparisons"]){s["lastRejectedSourceCandidate"]=json!({"actualOriginalGraphLiftMatchedBaselineFit":false,"actualStageSourceSearchNotQualified":true});next_stage(&mut s);return Ok(suspended(&s,Value::Null));}
                if let Some(program)=extracted(&s["lowered"],candidate)?{s["candidate"]=candidate.clone();s["standalone"]=program;s["traceAt"]=json!(0);s["traceExamples"]=json!([]);s["child"]=Value::Null;s["phase"]=json!("trace");}
                else{s["lastRejectedSourceCandidate"]=json!({"candidate":candidate["programDigest"],"actualStageLocalDependencyClosureEstablished":false});}
            }else if matches!(actual["state"].as_str(),Some("grammar-exhausted"|"already-satisfies-evidence"|"blocked"|"exhausted"|"complete")){
                s["lastRejectedSourceCandidate"]=json!({"actualNativeStageSearchDisposition":actual["state"],"actualNativeStageSearchBlocker":actual["reason"],"actualObjectiveComplete":false});next_stage(&mut s);
            }
            else{return Ok(suspended(&s,actual["reason"].clone()));}
        },
        "trace"=>{
            let at=s["traceAt"].as_u64().unwrap_or(0)as usize;
            if at>=cases.len(){s["phase"]=json!("create");return Ok(suspended(&s,Value::Null));}
            let row=&cases[at];let target=st(&s["lowered"],"originalSelectedStageId")?.to_owned();
            if s["child"].is_null(){let diagnostic=diagnostic_program(&s["candidate"]["program"],baseline)?;s["child"]=continuation::start(&diagnostic,&row["input"])?;}
            let actual=continuation::resume(&s["child"],&grant,cancel)?;
            if actual["state"]=="suspended"{s["child"]=actual["checkpoint"].clone();return Ok(suspended(&s,actual["blocker"].clone()));}
            if actual["state"]!="completed"||terminal_value(&actual["result"],terminal).ok().as_ref()!=Some(&row["output"]){retry_stage(&mut s,json!({"actualWholeConstructionTraceFailed":true,"originalCase":row["id"]}));return Ok(suspended(&s,Value::Null));}
            let index=baseline["body"]["stages"].as_array().unwrap().iter().position(|r|r["id"]==target).ok_or("E_INTEGRITY: selected original stage identity")?;
            let input=native_skill::stage_input(&baseline["body"],&row["input"],&actual["result"],index)?;
            let output=actual["result"].get(&target).ok_or("E_INTEGRITY: actual revised stage output absent")?;
            s["traceExamples"].as_array_mut().unwrap().push(json!({"input":input,"expected":output,"actual":output,"matched":true,"sourceRowId":row["id"],"evidenceKind":"source-executable-prediction-replay","actualWholeOriginalObjectiveConstructionMatched":true}));
            s["child"]=Value::Null;s["traceAt"]=json!(at+1);
        },
        "create"=>{
            let target=st(&s["lowered"],"originalSelectedStageId")?.to_owned();
            let stage=baseline["body"]["stages"].as_array().unwrap().iter().find(|r|r["id"]==target).ok_or("E_INTEGRITY: exact incumbent stage absent")?;
            let mut examples=s["traceExamples"].as_array().cloned().unwrap_or_default();
            // Preserve prior actual source behavior as a construction
            // regression obligation. Historical labels never count as a
            // new independent gain.
            examples.extend(stage["sourceExamples"].as_array().into_iter().flatten().map(|r|json!({"input":r["input"],"expected":r["output"],"actual":r["output"],"matched":true,"evidenceKind":"source-executable-prediction-replay","actualHistoricalConstructionRetentionOnly":true})));
            let mut support=source.fit_support.clone();support.extend(s["donorSupport"].as_array().into_iter().flatten().cloned());support.sort_by_key(Value::to_string);support.dedup();
            let mut pins=source.fit_pins.clone();pins.extend(s["donorContentPins"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));
            if !pins.is_disjoint(&source.held_pins){return Err("E_SCOPE: frozen candidate source lineage overlaps independent qualification".into());}
            let origin=format!("autonomous-stage-source:{}",sha(&json!([baseline["digest"],target,s["candidate"]["programDigest"]]).to_string()));
            let proposal=json!({"complete":true,"externalEffectsAuthorized":false,"publicationAuthorized":false,"sourceRoot":origin,"originalObjective":stage["sourceObjective"],"program":s["standalone"],"prospectiveEvaluation":examples,"sourceExamplesAreExecutablePredictions":true,"originalEvidenceSources":support,"originalSourceContentPins":pins});
            let created=match native_skill::create(&json!({"name":format!("evolved-stage-{}",&revision[..16]),"objective":stage["sourceObjective"],"sourceRoot":origin,"candidates":[proposal],"grant":grant}),cancel){
                Ok(v)=>v,Err(e)if e.contains("source support extent")=>return Ok(json!({"state":"autonomous-workflow-source-support-transport-insufficient","actualSourceScopePreserved":true,"actualOriginalCandidateFrozen":true,"actualResourceBlocker":e,"externalEffectsAuthorized":false})),
                Err(e)if e.starts_with("E_RESOURCE")=>return Ok(suspended(&s,json!({"kind":"memory-or-work","detail":e}))),
                Err(e)=>{retry_stage(&mut s,json!({"actualOriginalStageRegressionOrExtractionFailed":e}));return Ok(suspended(&s,Value::Null));}
            };
            let cap=&created["capsule"];let Some(new)=cap["body"]["stages"].as_array().and_then(|r|r.first())else{return Err("E_INTEGRITY: actual standalone revised source stage unavailable".into());};
            let row=json!({"baselineStageId":target,"baselineCapsuleDigest":baseline["digest"],"baselineProgramDigest":stage["programDigest"],"candidateCapsule":cap,"candidateCapsuleDigest":cap["digest"],"candidateStageId":new["id"],"candidateProgramDigest":new["programDigest"]});
            let replacement=match replace(&json!({"baselineCapsule":baseline,"reviewedReplacements":[row]}),cancel){
                Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")||e.starts_with("E_CANCELLED")=>return Err(e),
                Err(e)=>{retry_stage(&mut s,json!({"actualRevisedStageInterfaceValidationFailed":e}));return Ok(suspended(&s,Value::Null));}
            };
            if replacement["state"]!="whole-workflow-replacement-candidate"{retry_stage(&mut s,replacement);return Ok(suspended(&s,Value::Null));}
            s["replacement"]=row;s["fitCap"]=replacement["candidateCapsule"].clone();s["fitAt"]=json!(0);s["fitReceipts"]=json!([]);s["child"]=Value::Null;s["phase"]=json!("replay-extracted-graph");
        },
        "replay-extracted-graph"=>{
            let at=s["fitAt"].as_u64().unwrap_or(0)as usize;
            if at>=cases.len(){s["phase"]=json!("independent-qualification");s["child"]=Value::Null;return Ok(suspended(&s,Value::Null));}
            let row=&cases[at];if s["child"].is_null(){let started=native_skill::start(&json!({"capsule":s["fitCap"],"inputs":row["input"],"requestId":format!("evolution-reconstructed-fit-{at}"),"grant":grant}),cancel)?;s["child"]=started["checkpoint"].clone();}
            let actual=native_skill::resume(&json!({"checkpoint":s["child"],"grant":grant}),cancel)?;
            if actual["state"]=="suspended"{s["child"]=actual["checkpoint"].clone();return Ok(suspended(&s,actual["blocker"].clone()));}
            if actual["state"]!="completed"||terminal_value(&actual["results"],terminal).ok().as_ref()!=Some(&row["output"]){retry_stage(&mut s,json!({"actualExtractedWholeWorkflowFitFailed":true,"originalCase":row["id"]}));return Ok(suspended(&s,Value::Null));}
            s["fitReceipts"].as_array_mut().unwrap().push(json!({"originalCaseId":row["id"],"actualCompleteNativeGraphExecutionDigest":sha(&actual.to_string()),"actualAllOriginalFitTerminalRolesMatched":true}));
            s["fitAt"]=json!(at+1);s["child"]=Value::Null;
        },
        "independent-qualification"=>{
            // A failed independent assessment never selects a second
            // candidate from the same construction frontier.
            let mut child=q.clone();child["autonomousWorkflowEvolution"]=json!(false);child["actualAutonomousCompleteTerminalProjectionRequired"]=json!(true);child["reviewedReplacements"]=json!([s["replacement"]]);child["wholeWorkflowCheckpoint"]=s["child"].clone();
            let original=qualify_reviewed(&child,cancel)?;
            if original["state"]=="review-whole-workflow-independent-regression-mapping"{
                let mut result=original;result["wholeWorkflowCheckpoint"]=seal(&s);result["actualAutonomousWorkflowCheckpointSchema"]=json!(SCHEMA);result["actualAutonomousStageSourceFrozenBeforeIndependentAssessment"]=json!(true);return Ok(result);
            }
            if original.get("wholeWorkflowCheckpoint").is_some(){s["child"]=original["wholeWorkflowCheckpoint"].clone();return Ok(suspended(&s,original["blocker"].clone()));}
            if original.get("checkpoint").is_some(){s["child"]=original["checkpoint"].clone();return Ok(suspended(&s,original["blocker"].clone()));}
            let mut result=original;
            if result["actualEvaluatedCandidateCapsuleDigest"].is_string()&&result["actualEvaluatedCandidateCapsuleDigest"]!=s["fitCap"]["digest"]{return Err("E_INTEGRITY: independently evaluated whole workflow differs from frozen native repair".into());}
            let prior_stage=baseline["body"]["stages"].as_array().unwrap().iter().find(|r|r["id"]==s["lowered"]["originalSelectedStageId"]).ok_or("E_INTEGRITY: exact predecessor source stage missing")?;
            let historical_independent_scope=baseline["body"]["wholeGraphIndependentAssessmentSource"].is_object()||baseline["body"]["actualIndependentObservedGraphQualification"].is_object()||
                prior_stage["originalEvidenceSources"].as_array().into_iter().flatten().any(|r|r["supportKind"]=="independent-assessment")||prior_stage["actualIndependentObservedInterfaceExpansion"].is_object()||prior_stage["actualQualifiedReusableAbstractionManifest"].is_object()||prior_stage["actualHistoricalQualifiedAbstractionCarrier"].is_object();
            // Fresh improvement proves the selected whole workflow scope,
            // not unobserved earlier independent behavior. Retain the
            // qualified challenger separately whenever known validated
            // predecessor coverage has not been independently replayed.
            if historical_independent_scope&&result["actualWholeWorkflowImprovementEstablished"]==true{
                result["recommendedRetention"]=json!("retain-qualified-challenger-with-exact-predecessor-pending-historical-regression");
                result["historicalRegressionRequiredBeforeReplacingIncumbent"]=json!(true);
            }
            let proposal=&s["candidate"]["sourceProposal"];
            let patch=&proposal["patch"];
            let source_repair_receipt=json!({"actualNativeSourceRepairProposalDigest":sha(&proposal.to_string()),"actualOriginalGraphSourceDigest":proposal["beforeDigest"],"actualRevisedGraphSourceDigest":proposal["afterDigest"],"actualRevisedStageLocalExpressionPath":patch["path"],"actualExactSourcePatchDigest":sha(&patch.to_string()),"actualNativeAuthorReplacement":proposal["nativeAuthoredReplacement"]});
            let all_assessed=q["wholeWorkflowAssessmentSourceIds"].as_array().is_some_and(|a|a.len()==1)&&result["originalOutcomeAssessment"].is_object();
            result["actualAutonomousStageSourceEvolution"]=json!({"actualOriginalBaselineFitDiagnosis":s["baselineComparisons"],"actualOriginalNativeCausalDiagnosis":s["actualCausalDiagnosisReceipt"],"actualAllCandidateTerminalFitRolesMatched":true,"actualExactReconstructedGraphFitReceipts":s["fitReceipts"],"actualImplicatedStageHypotheses":s["targets"],"actualSelectedStage":s["lowered"]["originalSelectedStageId"],"actualNativeSourceRepairProposal":source_repair_receipt,"actualFrozenStandaloneProgramDigest":s["replacement"]["candidateProgramDigest"],"actualFrozenWholeWorkflowDigest":s["fitCap"]["digest"],"actualNoInternalDesiredValuesInvented":true,"actualFreshIndependentSourceScopeIsSelectedMappingOnly":true,"actualAllSelectedIndependentSourcesAssessed":all_assessed,"actualIndependentOutcomeLabelsUsedInConstruction":false,"actualStageLocalSemanticDependencyClosureEstablished":true,"actualOriginalStageConstructionBehaviorRetained":true,"actualKnownPriorIndependentScopeRequiresHistoricalReplay":historical_independent_scope,"actualKnownPriorIndependentScopeReplayed":false,"actualCanReplaceIncumbentWithoutLosingKnownIndependentCoverage":!historical_independent_scope,"automaticActivationAuthorized":false});
            return Ok(result);
        },
        _=>return Err("E_INTEGRITY: unknown autonomous workflow evolution phase".into())
    }
    Ok(suspended(&s,Value::Null))
}
