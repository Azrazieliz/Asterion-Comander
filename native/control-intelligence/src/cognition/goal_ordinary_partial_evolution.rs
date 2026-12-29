//! A failed complete objective may still contain useful owned computation.
//! Discover exact, dependency-minimal lexical cuts of its frozen native graph,
//! observe actual current FIT results, and introduce productive representations
//! into the common native grammar. The cuts are not qualified skills. Only a
//! complete newly constructed carrier may acquire independently held evidence.
use super::{engineering,native_skill,grammar_type,esc,sha,stop,R};
use crate::cognition::continuation;
use serde_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet};
use std::sync::atomic::AtomicBool;

fn var(name:&str)->Value{json!({"op":"var","name":name})}
fn input()->Value{json!({"op":"input","path":""})}
fn pin(v:&Value)->String{sha(&v.to_string())}
fn scope(parent:&Value,fit:&Value)->R<String>{
    let s=&parent["scope"];let b=&s["body"];let p=&parent["prior"]["program"];
    if s["digest"]!=pin(b)||b["actualOriginalSourceOutcomeWasNotHeldQualification"]!=true||b["priorIndependentOutcomeValuesIncluded"]!=false||b["externalEffectsAuthorized"]!=false
        ||parent["prior"]["programDigest"]!=engineering::digest("control.engineering.source",p)?||parent["actualFrozenBeforeIndependentOutcomeEvaluation"]!=true{return Err("E_INTEGRITY: ordinary partial evolution parent changed".into());}
    let rows=fit.as_array().filter(|v|v.len()>=2&&v.iter().all(|r|r["partition"]=="fit")).ok_or("E_SCOPE: partial evolution requires original fit only")?;
    if rows.iter().filter_map(|r|r["id"].as_str()).collect::<BTreeSet<_>>().len()!=rows.len(){return Err("E_SCOPE: distinct partial evolution fit identities".into());}
    Ok(pin(&json!([s["digest"],parent["prior"]["programDigest"],fit])))
}
// The ordinary lowerer produces a sequential lexical dependency graph. Its
// exact role-transport wrapper may link that body behind one existing owned
// callable. In either case preserve the original lexical binding identities.
fn frame(p:&Value)->Option<(String,Option<String>)>{
    if p["body"]["op"]=="let"{return Some(("/body".into(),None));}
    let name=p["body"]["name"].as_str()?;
    if p["body"]["op"]!="call"||p["body"]["args"].as_array().is_none_or(|a|a.len()!=1){return None;}
    let path=format!("/functions/{}/body",esc(name));
    if p.pointer(&path).is_some_and(|v|v["op"]=="let"){Some((path,Some(name.into())))}else{None}
}
fn calls(v:&Value,out:&mut BTreeSet<String>){
    if v["op"]=="const"{return;}
    if v["op"]=="call"{if let Some(n)=v["name"].as_str(){out.insert(n.into());}}
    match v{Value::Array(a)=>for x in a{calls(x,out)},Value::Object(o)=>for(k,x)in o{if k!="pattern"{calls(x,out);}},_=>{}}
}
fn reachable(body:&Value,functions:&BTreeMap<String,Value>)->R<BTreeMap<String,Value>>{
    let mut names=BTreeSet::new();calls(body,&mut names);let mut pending=names.into_iter().collect::<Vec<_>>();let mut result=BTreeMap::new();
    while let Some(n)=pending.pop(){if result.contains_key(&n){continue;}let f=functions.get(&n).ok_or("E_SCOPE: original partial source callable unavailable")?;let mut next=BTreeSet::new();calls(&f["body"],&mut next);pending.extend(next);result.insert(n,f.clone());}Ok(result)
}
// Reuse a single source-wide lexical analysis for every cut in the current
// immutable frame. An edge points to the exact earlier definition path, so
// nested shadowing and recurrent callable bodies cannot be confused by name.
fn inventory(p:&Value,path:&str,entry:Option<&str>,n:usize)->R<Vec<BTreeSet<usize>>>{
    let report=engineering::analyze_program(p,None)?;
    if report["pure"]!=true||report["lexicallyClosed"]!=true||report["callsWellBound"]!=true{return Err("E_SCOPE: original partial source dependency analysis is not complete".into());}
    let prefix=format!("{path}/bindings/");
    let mut result=vec![BTreeSet::new();n];
    let parameter_prefix=entry.map(|e|format!("/functions/{}/parameters/",esc(e)));
    for node in report["nodes"].as_array().into_iter().flatten().filter(|x|x["operation"]=="var"){
        let Some(location)=node["path"].as_str()else{continue;};
        let Some(tail)=location.strip_prefix(prefix.as_str())else{continue;};
        let Some((i,rest))=tail.split_once('/')else{continue;};
        let Some(i)=i.parse::<usize>().ok().filter(|i|*i<n)else{return Err("E_INTEGRITY: original native lexical occurrence".into());};
        if rest!="value"&&!rest.starts_with("value/"){continue;}
        let name=p.pointer(location).and_then(|v|v["name"].as_str()).ok_or("E_INTEGRITY: original native lexical occurrence name")?;
        let definition=node["lexicalDefinitions"].get(name).and_then(Value::as_str).ok_or("E_INTEGRITY: original native lexical definition")?;
        let local=format!("{prefix}{i}/value");
        if definition==local||definition.strip_prefix(local.as_str()).is_some_and(|p|p.starts_with('/'))||parameter_prefix.as_ref().is_some_and(|p|definition.starts_with(p.as_str())){continue;}
        let Some(prior)=definition.strip_prefix(prefix.as_str()).and_then(|t|t.strip_suffix("/value")).and_then(|i|i.parse::<usize>().ok()).filter(|j|*j<i)else{return Err("E_SCOPE: original partial binding has an unrepresented lexical dependency".into());};
        result[i].insert(prior);
    }
    Ok(result)
}
fn dependencies(at:usize,inventory:&[BTreeSet<usize>])->R<BTreeSet<usize>>{
    let mut need=BTreeSet::new();let mut pending=vec![at];
    while let Some(i)=pending.pop(){if !need.insert(i){continue;}let row=inventory.get(i).ok_or("E_INTEGRITY: original lexical dependency binding index")?;if row.iter().any(|j|*j>=i){return Err("E_INTEGRITY: original sequential dependency order changed".into());}pending.extend(row.iter().copied());}
    Ok(need)
}
fn cut(p:&Value,path:&str,entry:Option<&str>,at:usize,inventory:&[BTreeSet<usize>])->R<Option<(Value,Value)>>{
    let original=p.pointer(path).ok_or("E_INTEGRITY: exact ordinary lexical frame")?;
    let bindings=original["bindings"].as_array().ok_or("E_TYPE: exact original lexical bindings")?;
    let selected=bindings.get(at).ok_or("E_INTEGRITY: selected original partial binding")?;
    let name=selected["name"].as_str().ok_or("E_TYPE: original partial binding identity")?;
    let mut functions=p["functions"].as_object().into_iter().flatten().map(|(k,v)|(k.clone(),v.clone())).collect::<BTreeMap<_,_>>();
    if inventory.len()!=bindings.len(){return Err("E_INTEGRITY: original lexical dependency inventory changed".into());}
    let need=dependencies(at,inventory)?;
    let kept=need.iter().map(|i|bindings[*i].clone()).collect::<Vec<_>>();
    let paths=need.iter().map(|i|format!("{path}/bindings/{i}/value")).collect::<Vec<_>>();
    let body=json!({"op":"let","bindings":kept,"body":var(name)});
    let body=if let Some(n)=entry{functions.get_mut(n).ok_or("E_INTEGRITY: linked ordinary root")?["body"]=body;p["body"].clone()}else{body};
    let sliced=engineering::program(body.clone(),&reachable(&body,&functions)?);
    if sliced==*p{return Ok(None);}
    let report=engineering::analyze_program(&sliced,None)?;
    if report["pure"]!=true||report["lexicallyClosed"]!=true||report["callsWellBound"]!=true{return Ok(None);}
    if report["inputPaths"].as_array().is_none_or(|a|a.is_empty()){return Ok(None);}
    let receipt=json!({"actualOriginalLexicalFramePointer":path,"actualSelectedOriginalBindingPointer":format!("{path}/bindings/{at}"),"actualSelectedOriginalBindingDigest":pin(selected),"actualRetainedExactOriginalDependencyPointers":paths,"actualSectionProgramDigest":engineering::digest("control.engineering.source",&sliced)?,"actualSectionContentSha256":pin(&sliced),"actualOriginalPureSourceDependencySlice":true,"unconditionalWholePreviousProgramEquivalenceClaimed":false,"actualOriginalFailedTerminalOutputUsed":false,"externalEffectsAuthorized":false});
    Ok(Some((sliced,receipt)))
}
fn shape_paths(s:&Value,p:&str,out:&mut BTreeMap<String,String>){
    if s["optional"]==true||s["kind"]=="unobserved"{return;}
    if let Some(t)=grammar_type(s){out.insert(p.into(),t.into());}
    if let Some(fields)=s["fields"].as_object(){for(k,v)in fields{shape_paths(v,&format!("{p}/{}",esc(k)),out);}}
}
// Record projections are admitted only from every actual current computed
// result. No value is inserted into a production, and no fit output label
// enters the partial representation search itself.
fn export(parent:&Value,slice:&Value,proof:&Value,actual:&[Value],fit:&[Value])->R<Option<Value>>{
    if actual.len()!=fit.len()||actual.iter().any(|x|x["actualExecutionReceipt"].is_null()){return Ok(None);}
    let values=actual.iter().map(|r|&r["value"]).collect::<Vec<_>>();
    let Ok(shape)=native_skill::shape(&values)else{return Ok(None);};
    let mut paths=BTreeMap::new();shape_paths(&shape,"",&mut paths);
    paths.retain(|p,_|{
        let Some(v)=values.iter().map(|r|r.pointer(p)).collect::<Option<Vec<_>>>()else{return false;};
        v.iter().map(|x|pin(x)).collect::<BTreeSet<_>>().len()>1&&!v.iter().zip(fit).all(|(value,row)|*value==&row["input"])
    });
    if paths.is_empty(){return Ok(None);}
    let identity=pin(&json!([parent["scope"]["digest"],proof["actualSectionContentSha256"],shape]));
    let namespace=format!("ordinary-observed-partial:{identity}");
    let(functions,entry)=engineering::link_pure_mechanism(slice,&namespace)?;
    let root=format!("ordinary-derived-partial:{identity}");
    let sources=parent["scope"]["body"]["actualConstructionSourceEvidence"].as_array().ok_or("E_SCOPE: original partial source roots")?;
    let mut source_digests=BTreeMap::new();
    for r in sources{let(Some(id),Some(d))=(r["sourceId"].as_str(),r["sourceSha256"].as_str())else{return Err("E_SCOPE: original partial witness identity".into());};if source_digests.insert(id.to_owned(),d.to_owned()).is_some_and(|old|old!=d){return Err("E_INTEGRITY: original partial witness changed".into());}}
    source_digests.insert(root.clone(),pin(slice));let source_roots=source_digests.keys().cloned().collect::<BTreeSet<_>>();
    let mut productions=vec![];
    for(path,t) in paths{
        let body=json!({"op":"call","name":entry,"args":[input()]});
        let template=if path.is_empty(){body}else{json!({"op":"get","value":body,"path":path})};
        let id=engineering::digest("control.engineering.production",&json!({"type":t,"template":template,"requires":{}}))?;
        productions.push(json!({"id":id,"resultType":t,"template":template,"requires":{},"sourceRoots":source_roots}));
    }
    let witness=actual.iter().zip(fit).map(|(a,r)|json!({"actualOriginalFitIdentity":r["id"],"actualOriginalSourceRoot":r["sourceRoot"],"actualOriginalFitInputDigest":pin(&r["input"]),"actualComputedPartialValueDigest":pin(&a["value"]),"actualNativePartialExecutionReceiptDigest":pin(&a["actualExecutionReceipt"])})).collect::<Vec<_>>();
    Ok(Some(json!({"actualOrdinaryFailedPredecessorDigest":parent["prior"]["programDigest"],"actualOriginalFailureWitnessDigest":parent["actualPriorOrdinaryFailureWitnessDigest"],"actualOriginalDependencySlice":proof,"actualCurrentComputedRepresentationShape":shape,"actualCompleteOriginalFitPartialComputations":witness,"actualNativeCallableEntry":entry,"actualNativeCallableDigest":pin(&json!(functions)),"functions":functions,"productions":productions,"sourceDigests":source_digests,"actualHistoricalTerminalResultReused":false,"independentOutcomeLabelsConsulted":false,"standaloneIndependentCompetenceEstablished":false,"externalEffectsAuthorized":false})))
}
fn suspended(v:&Value,blocker:Value)->Value{json!({"state":"suspended","checkpoint":v,"blocker":blocker})}
pub(super) fn advance(parent:&Value,fit:&Value,checkpoint:&Value,grant:&Value,c:&AtomicBool)->R<Value>{
    stop(c)?;let scope=scope(parent,fit)?;let p=&parent["prior"]["program"];
    let Some((frame,entry))=frame(p)else{return Ok(json!({"state":"completed","study":{"actualScopeDigest":scope,"actualPartialRepresentations":[],"actualOwnedLexicalDependencyFrameAvailable":false}}));};
    let n=p.pointer(&frame).and_then(|v|v["bindings"].as_array()).map_or(0,Vec::len);
    let mut s=if checkpoint.is_null(){let graph=inventory(p,&frame,entry.as_deref(),n)?;json!({"schema":"asterion.native.ordinary-partial-evolution/1","scope":scope,"actualExactLexicalDependencies":graph,"actualLexicalDependencyDigest":pin(&json!(graph)),"at":0,"fitAt":0,"actual":[],"slice":null,"proof":null,"vm":null,"representations":[],"attempted":[],"blockedBindings":{}})}else{checkpoint.clone()};
    if s["schema"]!="asterion.native.ordinary-partial-evolution/1"||s["scope"]!=scope||s["actualLexicalDependencyDigest"]!=pin(&s["actualExactLexicalDependencies"]){return Err("E_INTEGRITY: native partial evolution source/fit changed".into());}
    let graph:Vec<BTreeSet<usize>>=serde_json::from_value(s["actualExactLexicalDependencies"].clone()).map_err(|_|"E_INTEGRITY: original lexical dependency frontier")?;
    if graph.len()!=n||graph.iter().enumerate().any(|(i,row)|row.iter().any(|j|*j>=i)){return Err("E_INTEGRITY: original lexical dependency topology changed".into());}
    let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let mut steps=grant["steps"].as_u64().unwrap_or(4096);
    let rows=fit.as_array().unwrap();let mut at=s["at"].as_u64().unwrap_or(u64::MAX)as usize;
    if at>n{return Err("E_INTEGRITY: exact ordinary partial binding frontier".into());}
    while at<n&&steps>0{
        stop(c)?;let occupied=engineering::resident_bytes(&s)?.saturating_mul(2);
        if occupied>=memory{return Ok(suspended(&s,json!({"kind":"memory","minimumMemoryBytes":occupied.saturating_add(65536)})));}
        if s["slice"].is_null(){
            steps-=1;
            let dependency=dependencies(at,&graph)?;
            if let Some((j,previous))=dependency.iter().filter(|j|**j!=at).find_map(|j|s["blockedBindings"].get(j.to_string()).map(|r|(*j,r.clone()))){
                // The exact eager lexical dependency already blocked on a
                // current original fit input. No second VM run can make this
                // same dependency cut total on that fit partition.
                let witness=json!({"actualOriginalPartialBindingIndex":at,"actualPreviouslyBlockedRetainedDependencyIndex":j,"actualReusedExactOriginalDependencyBlocker":previous,"actualCompleteComputedRepresentationAvailable":false});
                s["attempted"].as_array_mut().unwrap().push(witness);advance_binding(&mut s,&mut at);continue;
            }
            match cut(p,&frame,entry.as_deref(),at,&graph){
                Ok(Some((program,proof)))=>{s["slice"]=program;s["proof"]=proof;},
                Ok(None)=>{advance_binding(&mut s,&mut at);continue;},
                Err(e) if e.starts_with("E_TYPE")||e.starts_with("E_SCOPE")||e.starts_with("E_UNSUPPORTED")||e.starts_with("E_DEPENDENCY")=>{advance_binding(&mut s,&mut at);continue;},
                Err(e)=>return Err(e),
            }
        }
        let mut i=s["fitAt"].as_u64().unwrap_or(u64::MAX)as usize;
        if i>rows.len()||s["actual"].as_array().is_none_or(|a|a.len()!=i)||s["proof"]["actualSectionContentSha256"]!=pin(&s["slice"]){return Err("E_INTEGRITY: original partial execution checkpoint".into());}
        let mut failed=false;
        while i<rows.len()&&steps>0{
            stop(c)?;let occupied=engineering::resident_bytes(&s)?.saturating_mul(2);
            if occupied>=memory{return Ok(suspended(&s,json!({"kind":"memory","minimumMemoryBytes":occupied.saturating_add(65536)})));}
            if s["vm"].is_null(){s["vm"]=continuation::start(&s["slice"],&rows[i]["input"])?;}
            if s["vm"]["state"]["program"]!=s["slice"]||s["vm"]["state"]["input"]!=rows[i]["input"]{return Err("E_INTEGRITY: resumed original partial native computation changed".into());}
            let mut g=grant.clone();g["steps"]=json!(steps.min(512));g["memoryBytes"]=json!(memory-occupied);
            let actual=continuation::resume(&s["vm"],&g,c)?;
            let used=actual["receipt"]["stepsThisGrant"].as_u64().ok_or("E_EVIDENCE: actual partial computation work")?;
            if used>steps{return Err("E_RESOURCE: native partial source work exceeded grant".into());}steps-=used.max(1);
            if actual["state"]=="suspended"{s["vm"]=actual["checkpoint"].clone();return Ok(suspended(&s,actual["blocker"].clone()));}
            stop(c)?;
            if actual["state"]!="completed"{
                if actual["state"]!="blocked"{return Err("E_INTEGRITY: unknown native partial execution disposition".into());}
                if actual["blocker"]["detail"].as_str().is_some_and(|s|s.starts_with("E_RESOURCE")||s.starts_with("E_CANCELLED")){
                    return Ok(suspended(&s,actual["blocker"].clone()));
                }
                failed=true;let witness=json!({"actualOriginalDependencySliceDigest":s["proof"]["actualSectionContentSha256"],"actualBlockedOriginalFitIdentity":rows[i]["id"],"actualNativeBlockerDigest":pin(&actual["blocker"]),"actualCompleteComputedRepresentationAvailable":false});s["blockedBindings"][at.to_string()]=witness.clone();s["attempted"].as_array_mut().unwrap().push(witness);break;}
            s["actual"].as_array_mut().unwrap().push(json!({"value":actual["result"],"actualExecutionReceipt":actual["receipt"]}));s["vm"]=Value::Null;i+=1;s["fitAt"]=json!(i);
        }
        if failed{advance_binding(&mut s,&mut at);continue;}
        if i<rows.len(){return Ok(suspended(&s,json!({"kind":"work-grant"})));}
        if let Some(representation)=export(parent,&s["slice"],&s["proof"],s["actual"].as_array().unwrap(),rows)?{
            let size=engineering::resident_bytes(&representation)?.saturating_mul(2);
            if engineering::resident_bytes(&s["representations"])?.saturating_mul(2).saturating_add(size)>memory/2{return Ok(suspended(&s,json!({"kind":"memory","minimumMemoryBytes":engineering::resident_bytes(&s)?.saturating_mul(2).saturating_add(size.saturating_mul(2))})));}
            s["representations"].as_array_mut().unwrap().push(representation);
        }
        advance_binding(&mut s,&mut at);
    }
    if at<n{return Ok(suspended(&s,json!({"kind":"work-grant"})));}
    let study=json!({"schema":"asterion.native.ordinary-partial-representation-study/1","actualScopeDigest":scope,"actualOriginalPredecessorProgramDigest":parent["prior"]["programDigest"],"actualOriginalFitDigest":pin(fit),"actualPartialRepresentations":s["representations"],"actualBlockedOriginalPartialComputations":s["attempted"],"actualCompleteOriginalLexicalBindingInventoryExamined":true,"historicalValuesRetained":false,"standaloneIndependentCompetenceEstablished":false,"independentOutcomeLabelsConsulted":false,"externalEffectsAuthorized":false});
    Ok(json!({"state":"completed","study":study}))
}
fn advance_binding(s:&mut Value,at:&mut usize){*at+=1;s["at"]=json!(*at);s["fitAt"]=json!(0);s["actual"]=json!([]);s["slice"]=Value::Null;s["proof"]=Value::Null;s["vm"]=Value::Null;}
pub(super) fn augment(grammar:&Value,study:&Value,parent:&Value,fit:&Value)->R<Value>{
    if study["actualScopeDigest"]!=scope(parent,fit)?{return Err("E_INTEGRITY: native partial representation study scope changed".into());}
    let mut out=grammar.clone();
    for r in study["actualPartialRepresentations"].as_array().into_iter().flatten(){
        if r["actualNativeCallableDigest"]!=pin(&r["functions"])||r["actualOrdinaryFailedPredecessorDigest"]!=parent["prior"]["programDigest"]||r["independentOutcomeLabelsConsulted"]!=false||r["standaloneIndependentCompetenceEstablished"]!=false{return Err("E_INTEGRITY: native partial representation source changed".into());}
        for(k,v)in r["functions"].as_object().into_iter().flatten(){
            if out["functions"].get(k).is_some_and(|old|old!=v){return Err("E_INTEGRITY: native partial callable collision".into());}
            out["functions"][k]=v.clone();
        }
        for(k,v)in r["sourceDigests"].as_object().into_iter().flatten(){
            if out["sourceDigests"].get(k).is_some_and(|old|old!=v){return Err("E_INTEGRITY: native partial source lineage collision".into());}
            out["sourceDigests"][k]=v.clone();
        }
        let productions=out["productions"].as_array_mut().ok_or("E_INTEGRITY: actual ordinary native grammar productions")?;
        for p in r["productions"].as_array().into_iter().flatten(){if !productions.iter().any(|x|x["id"]==p["id"]){productions.push(p.clone());}}
    }Ok(out)
}
pub(super) fn selected(study:&Value,candidate:&mut Value,parent:&Value)->R<Value>{
    let program=&candidate["program"];let functions=program["functions"].as_object().into_iter().flatten().map(|(k,v)|(k.clone(),v.clone())).collect::<BTreeMap<_,_>>();
    let reachable=reachable(&program["body"],&functions)?;let mut used=vec![];
    for r in study["actualPartialRepresentations"].as_array().into_iter().flatten(){
        let Some(entry)=r["actualNativeCallableEntry"].as_str()else{continue;};
        if !reachable.contains_key(entry){continue;}
        if r["functions"].as_object().is_none_or(|m|m.iter().any(|(k,v)|reachable.get(k)!=Some(v))){return Err("E_INTEGRITY: selected original partial callable closure changed".into());}
        used.push(json!({"actualOriginalPartialDependencySlice":r["actualOriginalDependencySlice"],"actualCompleteOriginalFitPartialComputations":r["actualCompleteOriginalFitPartialComputations"],"actualCurrentComputedRepresentationShape":r["actualCurrentComputedRepresentationShape"],"actualSelectedCallableEntry":entry,"actualSelectedCallableDigest":r["actualNativeCallableDigest"],"actualSelectedCandidateProgramDigest":candidate["programDigest"],"actualWholeIndependentComparisonStillRequired":true,"standaloneIndependentCompetenceEstablished":false}));
    }
    if !used.is_empty(){
        let mut roots=candidate["trainingRoots"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect::<BTreeSet<_>>();
        roots.extend(parent["prior"]["trainingRoots"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));candidate["trainingRoots"]=json!(roots);
    }
    Ok(json!(used))
}
