//! Monotonic candidate integration of new independently assessed linguistic
//! structures. Preserve an exact predecessor until the merged candidate has
//! survived both its original new selection and independently attributed
//! retention evidence. This operation never activates a model.
use super::*;
use std::collections::{BTreeMap,BTreeSet};

fn union_array(target:&mut Value,added:&Value)->Result<(),String>{
    let rows=target.as_array_mut().ok_or("E_LANGUAGE_INTEGRATION: expected original array")?;
    for row in added.as_array().ok_or("E_LANGUAGE_INTEGRATION: expected acquired array")?{
        if !rows.contains(row){rows.push(row.clone());}
    }Ok(())
}
fn same_except(a:&Value,b:&Value,ignored:&[&str])->bool{
    let(Some(a),Some(b))=(a.as_object(),b.as_object())else{return a==b;};
    a.iter().filter(|(k,_)|!ignored.contains(&k.as_str())).all(|(k,v)|b.get(k)==Some(v))&&
        b.keys().filter(|k|!ignored.contains(&k.as_str())).all(|k|a.contains_key(k))
}
fn merge_named(target:&mut Value,added:&Value,lexemes:bool)->Result<(),String>{
    let rows=target.as_array_mut().ok_or("E_LANGUAGE_INTEGRATION: original grammar rows")?;
    let mut existing=BTreeMap::new();for(i,row)in rows.iter().enumerate(){if existing.insert(text(row,"id")?.to_owned(),i).is_some(){return Err("E_LANGUAGE_INTEGRATION: duplicate original grammar identity".into());}}
    for row in added.as_array().ok_or("E_LANGUAGE_INTEGRATION: acquired grammar rows")?{
        let id=text(row,"id")?.to_owned();
        if let Some(&i)=existing.get(&id){
            let former=&mut rows[i];
            if lexemes{
                if !same_except(former,row,&["forms"]){return Err("E_LANGUAGE_INTEGRATION: shared lexical identity has different category, language or lemma".into());}
                merge_named(&mut former["forms"],&row["forms"],false)?;
            }else if !same_except(former,row,&["cost","sourceWorks","sourceCount"]){
                return Err("E_LANGUAGE_INTEGRATION: shared grammar identity has different structure".into());
            }
            // Preserve original exact structural costs and observations.
            // Additional correspondence sources are merged below; do not
            // synthesize a combined empirical count from overlapping work.
        }else{existing.insert(id,rows.len());rows.push(row.clone());}
    }
    Ok(())
}
fn merge_meanings(target:&mut BTreeMap<String,Vec<Correspondence>>,added:BTreeMap<String,Vec<Correspondence>>){
    for (id,rows) in added{
        let values=target.entry(id).or_default();
        for row in rows{
            if let Some(prior)=values.iter_mut().find(|prior|prior.value==row.value&&prior.features==row.features){
                prior.sources.extend(row.sources);prior.sources.sort();prior.sources.dedup();
            }else{values.push(row);}
        }
    }
}
fn merge(mut base:LanguageModel,addition:LanguageModel)->Result<LanguageModel,String>{
    for field in ["categories","evidence"]{union_array(&mut base.grammar[field],&addition.grammar[field])?;}
    merge_named(&mut base.grammar["lexemes"],&addition.grammar["lexemes"],true)?;
    merge_named(&mut base.grammar["rules"],&addition.grammar["rules"],false)?;
    let domains=base.grammar["featureDomains"].as_object_mut().ok_or("E_LANGUAGE_INTEGRATION: original feature domains")?;
    for (key,value) in addition.grammar["featureDomains"].as_object().ok_or("E_LANGUAGE_INTEGRATION: acquired feature domains")?{
        if let Some(old)=domains.get_mut(key){union_array(old,value)?;}else{domains.insert(key.clone(),value.clone());}
    }
    let limits=base.grammar["limits"].as_object_mut().ok_or("E_LANGUAGE_INTEGRATION: original grammar profile")?;
    for (key,value) in addition.grammar["limits"].as_object().ok_or("E_LANGUAGE_INTEGRATION: acquired grammar profile")?{
        if let Some(old)=limits.get_mut(key){
            match(old.as_u64(),value.as_u64()){
                (Some(a),Some(b))=>*old=json!(a.max(b)),
                _ if *old==*value=>{},_=>return Err("E_LANGUAGE_INTEGRATION: incompatible grammar profile".into())
            }
        }else{limits.insert(key.clone(),value.clone());}
    }
    for (key,value) in addition.grammar.as_object().ok_or("E_LANGUAGE_INTEGRATION: grammar")?{
        if matches!(key.as_str(),"revision"|"categories"|"evidence"|"lexemes"|"rules"|"featureDomains"|"limits"|"source"|"independentlyAccepted"){continue;}
        if let Some(old)=base.grammar.get(key){if old!=value{return Err(format!("E_LANGUAGE_INTEGRATION: existing grammar field {key} cannot be replaced"));}}
        else{base.grammar[key]=value.clone();}
    }
    merge_meanings(&mut base.lexical_meanings,addition.lexical_meanings);
    merge_meanings(&mut base.rule_meanings,addition.rule_meanings);
    base.root_categories.extend(addition.root_categories);base.root_categories.sort();base.root_categories.dedup();
    base.evidence.extend(addition.evidence);base.evidence.sort();base.evidence.dedup();
    base.source_works.extend(addition.source_works);base.source_works.sort();base.source_works.dedup();
    for row in addition.attachment_order{
        if let Some(prior)=base.attachment_order.iter_mut().find(|prior|prior.category==row.category&&prior.language==row.language&&prior.path==row.path&&prior.before==row.before&&prior.after==row.after){
            prior.sources.extend(row.sources);prior.sources.sort();prior.sources.dedup();
        }else{base.attachment_order.push(row);}
    }
    base.grammar["independentlyAccepted"]=json!(false);
    let mut grammar=base.grammar.clone();grammar.as_object_mut().ok_or("E_LANGUAGE_INTEGRATION: grammar object")?.remove("revision");
    base.grammar["revision"]=json!(digest("control-integrated-WP09-grammar",&grammar)?);
    seal_model(base)
}
fn input_binding(q:&Value,base:&LanguageModel)->Result<String,String>{
    let mut criteria=q["policy"].clone();
    criteria.as_object_mut().ok_or("E_LANGUAGE_INTEGRATION: actual acquisition policy")?.retain(|key,_|!key.starts_with("maximum")&&key!="grammarLimits");
    digest("control-language-integration-input",&json!({"predecessor":base.revision,"observations":q["observations"],"retention":q["retention"],"criteria":criteria}))
}
fn validate_sources(q:&Value,base:&LanguageModel)->Result<(),String>{
    let mut trained=base.evidence.iter().chain(&base.source_works).cloned().collect::<BTreeSet<_>>();
    let mut selection=BTreeSet::new();let mut original=BTreeSet::new();
    for row in array(q,"observations")?{
        let mut roots=BTreeSet::new();roots.insert(text(row,"sourceWork")?.to_owned());
        for v in array(row,"sourceRoots")?{roots.insert(v.as_str().filter(|v|!v.is_empty()).ok_or("E_LANGUAGE_INTEGRATION: original annotation source root")?.to_owned());}
        original.extend(roots.iter().cloned());
        match text(row,"partition")?{"fit"=>trained.extend(roots),"selection"=>selection.extend(roots),_=>return Err("E_LANGUAGE_INTEGRATION: original fit and selection partitions required".into())}
    }
    if selection.is_empty()||!selection.is_disjoint(&trained){return Err("E_SCOPE: new independent selection overlaps retained or fitting evidence".into());}
    let retention=array(q,"retention")?;let mut ids=BTreeSet::new();
    if retention.is_empty(){return Err("E_LANGUAGE_INTEGRATION: independent retention cases required".into());}
    for row in retention{
        let source=text(row,"sourceRoot")?;let id=text(row,"id")?;text(row,"text")?;text(row,"language")?;
        if !ids.insert(id)||row.get("meaning").is_none_or(Value::is_null)||trained.contains(source)||original.contains(source){
            return Err("E_SCOPE: retention requires independent original source identities and exact expected semantic readings".into());
        }
    }Ok(())
}
// Keep the child parser's actual physical refusal actionable through the
// outer durable objective. A model/profile boundary is not a work grant.
fn query_budget(diagnostic:&str)->Option<((u64,u64),(u64,u64))>{
    let detail=diagnostic.strip_prefix("E_RESOURCE_EXHAUSTED: native query budget (work: used ")?.strip_suffix(')')?;
    let (work,read)=detail.split_once("; read bytes: used ")?;
    let triple=|text:&str|->Option<(u64,u64)>{
        let (used,rest)=text.split_once(", requested ")?;let (requested,limit)=rest.split_once(", limit ")?;
        Some((used.parse::<u64>().ok()?.checked_add(requested.parse::<u64>().ok()?)?,limit.parse().ok()?))
    };
    Some((triple(work)?,triple(read)?))
}
pub(super) fn child_blocker(result:&Value,available:u64,reserve:u64,grant:&Value)->Value{
    let suspension=result["reason"].as_str().or_else(||result["suspension"].as_str()).unwrap_or("renewable-work-grant");
    let detail=result["verificationDiagnostic"].as_str().or_else(||result["diagnostic"].as_str()).unwrap_or("");
    let mut blocker=json!({"kind":suspension,"detail":detail,"policyBoundary":result["policyBoundary"]});
    if !result["policyBoundary"].is_null(){return blocker;}
    if let Some(((work,work_limit),(read,read_limit)))=query_budget(detail){
        if work>work_limit||read>read_limit{
            blocker["kind"]=json!(if work>work_limit{"primitive-grant"}else{"memory"});
            if work>work_limit{blocker["requestedPrimitiveWork"]=json!(work);}
            if read>read_limit{blocker["minimumMemoryBytes"]=json!(reserve.saturating_add(available).saturating_add(read-read_limit));}
            blocker["requestBasis"]=json!("exact retained child native replay work/read shortfall");
            return blocker;
        }
    }
    // Owned realization reports its physical refusals using the shared
    // inference budget, rather than a parser-specific suspension kind.
    // These are exact native resource diagnoses, not profile ceilings.
    if suspension=="memory"||matches!(detail,"E_RESOURCE_EXHAUSTED: retained language state leaves no native workspace"|"E_BUDGET: owned inference memory"){
        let resident=result["progress"]["residentEstimateBytes"].as_u64().unwrap_or(available);
        let requested=result["blocker"]["minimumMemoryBytes"].as_u64().unwrap_or(resident);
        blocker["kind"]=json!("memory");
        blocker["minimumMemoryBytes"]=json!(reserve.saturating_add(requested.max(available.saturating_add((available/2).max(1)))));
    }else if suspension=="primitive-grant"||detail=="E_BUDGET: owned inference work"{
        blocker["kind"]=json!("primitive-grant");
        let primitive=grant["primitiveWork"].as_u64().unwrap_or(1_000_000);
        blocker["requestedPrimitiveWork"]=json!(primitive.saturating_add((primitive/2).max(1)));
    }
    blocker
}
fn suspended(state:&Value,blocker:Value)->Result<Value,String>{
    Ok(json!({"state":"suspended","complete":false,"objectiveComplete":false,"blocker":blocker,
        "checkpoint":{"state":state,"digest":digest("control-language-integration-cursor",state)?},
        "progress":{"grantWork":state["grantWork"],"stage":state["phase"],"index":state["index"],"quanta":state["quanta"],"fragmentProgress":state["fragmentProgress"],"childProgress":state["childProgress"]},
        "activationAuthorized":false,"externalEffectsAuthorized":false}))
}
fn result(base:&LanguageModel,state:&Value,passed:bool,reason:&str)->Value{
    json!({"schema":"asterion.control.language-integration/1","state":if passed{"integrated-within-observations"}else{"integration-rejected"},
        "model":if passed{state["candidate"].clone()}else{json!(base)},"predecessorRevision":base.revision,
        "complete":true,"objectiveComplete":false,"reason":reason,"baselineRetention":state["baselineRetention"],"mergedRetention":state["mergedRetention"],
         "fragmentSelection":state["fragmentSelection"],"fragmentSurfaceSelection":state["fragmentSurfaceSelection"],"fragmentSurfaceSelectionState":state["fragmentSurfaceSelectionState"],
        "fragmentSemanticSelectionExact":state["fragmentSemanticSelectionExact"],"mergedSelection":state["mergedSelection"],"independentRetentionPassed":passed,"independentSelectionPassed":passed,
        "progress":{"grantWork":state["grantWork"],"stage":state["phase"],"quanta":state["quanta"]},"canonicalWrite":false,"activationAuthorized":false,"externalEffectsAuthorized":false,"generalLanguageQualified":false})
}
pub(super) fn integrate(q:&Value,cancel:&AtomicBool)->Result<Value,String>{
    integrate_mode(q,cancel,false)
}
pub(super) fn integrate_source_aligned(q:&Value,cancel:&AtomicBool)->Result<Value,String>{
    integrate_mode(q,cancel,true)
}
fn integrate_mode(q:&Value,cancel:&AtomicBool,source_aligned:bool)->Result<Value,String>{
    let base=read_model(q)?;let binding=input_binding(q,&base)?;
    let mut state=if let Some(cursor)=q.get("checkpoint"){
        let state=&cursor["state"];if cursor["digest"]!=digest("control-language-integration-cursor",state)?||state["binding"]!=binding||
            state["schema"]!="asterion.control.language-integration-cursor/1"||(state["sourceAlignedSelectionReplay"]==true&&!source_aligned){return Err("E_REVISION: language integration source or cursor changed".into());}state.clone()
    }else{
        validate_sources(q,&base)?;
        let mut state=json!({"schema":"asterion.control.language-integration-cursor/1","binding":binding,"phase":"baseline","index":0,"quanta":0,
            "baselineRetention":[],"mergedRetention":[],"fragmentSelection":[],"mergedSelection":[]});
        if source_aligned{state["sourceAlignedSelectionReplay"]=json!(true);}
        state
    };
    state["grantWork"]=json!(0);
    if cancel.load(Ordering::Acquire){return suspended(&state,json!({"kind":"interrupted"}));}
    let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(256<<20);
    let reserve=super::super::engineering::resident_bytes(q)?.saturating_mul(2).saturating_add(super::super::engineering::resident_bytes(&state)?.saturating_mul(2));
    let Some(available)=memory.checked_sub(reserve).filter(|v|*v>0)else{return suspended(&state,json!({"kind":"memory","minimumMemoryBytes":reserve.saturating_add(1)}));};
    let mut grant=q.get("grant").cloned().unwrap_or_else(||json!({}));grant["memoryBytes"]=json!(available);
    state["quanta"]=json!(state["quanta"].as_u64().ok_or("E_CHECKPOINT: language integration quantum")?.checked_add(1).ok_or("E_RESOURCE: language integration work counter")?);
    let phase=state["phase"].as_str().ok_or("E_CHECKPOINT: language integration stage")?.to_owned();
    if phase=="acquire"{
        let mut request=json!({"observations":q["observations"],"policy":q["policy"],"grant":grant});
        if let Some(inner)=state.get("inner"){request["checkpoint"]=inner.clone();}
        let acquired=if state["sourceAlignedSelectionReplay"]==true{super::learning::learn_source_aligned(&request,cancel)?}else{super::learning::learn(&request,cancel)?};state["grantWork"]=acquired["progress"]["grantWork"].clone();
        if acquired["state"]=="suspended"{
            state["inner"]=acquired["checkpoint"].clone();state["fragmentProgress"]=acquired["progress"].clone();
            let blocker=child_blocker(&acquired,available,reserve,&grant);
            return suspended(&state,blocker);
        }
        state["fragmentSelection"]=acquired["semanticSelection"].clone();
        state["fragmentSurfaceSelection"]=acquired["surfaceSelection"].clone();state["fragmentSurfaceSelectionState"]=acquired["surfaceSelectionState"].clone();
        state["fragmentSemanticSelectionExact"]=acquired["semanticSelectionExact"].clone();
        if acquired["state"]!="fitted"||acquired["semanticSelectionExact"]!=true{return Ok(result(&base,&state,false,"New original grammar fragment did not pass independent selection"));}
        let fragment=read_model(&json!({"model":acquired["model"]}))?;
        let merged=match merge(base.clone(),fragment){Ok(model)=>model,Err(reason)=>return Ok(result(&base,&state,false,&reason))};
        state["candidate"]=json!(merged);state.as_object_mut().unwrap().remove("inner");state["phase"]=json!("retention");state["index"]=json!(0);
        return suspended(&state,Value::Null);
    }
    let (rows,output,next,selected)=match phase.as_str(){
        "baseline"=>(array(q,"retention")?.iter().collect::<Vec<_>>(),"baselineRetention","acquire",false),
        "retention"=>(array(q,"retention")?.iter().collect::<Vec<_>>(),"mergedRetention","selection",false),
        "selection"=>(array(q,"observations")?.iter().filter(|r|r["partition"]=="selection").collect::<Vec<_>>(),"mergedSelection","complete",true),
        _=>return Err("E_CHECKPOINT: unrecognized language integration phase".into()),
    };
    let index=state["index"].as_u64().ok_or("E_CHECKPOINT: language integration index")? as usize;
    if index>=rows.len(){
        if next=="complete"{return Ok(result(&base,&state,true,"Retained original competence and new source selection replayed exactly"));}
        state["phase"]=json!(next);state["index"]=json!(0);return suspended(&state,Value::Null);
    }
    let row=rows[index];
    let expected=if selected{super::acquisition::selection_target(row)?}else{row.get("meaning").ok_or("E_LANGUAGE_INTEGRATION: retention meaning")?};
    let model=if phase=="baseline"{json!(base)}else{state["candidate"].clone()};
    let mut request=json!({"model":model,"text":row["text"],"language":row["language"],"grant":grant});
    if let Some(inner)=state.get("inner"){request["checkpoint"]=inner.clone();}
    let checked=super::parse(&request,cancel)?;state["grantWork"]=checked["progress"]["grantWork"].clone();
    if checked["state"]=="suspended"{
        state["inner"]=checked["checkpoint"].clone();
        state["childProgress"]=checked["progress"].clone();
        return suspended(&state,child_blocker(&checked,available,reserve,&grant));
    }
    let exact=checked["state"]=="understood"&&checked["interpretations"][0]["meaning"]==*expected;
    state[output].as_array_mut().ok_or("E_CHECKPOINT: language integration assessment results")?.push(json!({
        "observation":row["id"],"sourceRoot":row["sourceRoot"],"sourceWork":row["sourceWork"],
        "exact":exact,"state":checked["state"],"interpretations":checked["interpretations"]
    }));
    state.as_object_mut().unwrap().remove("inner");state["index"]=json!(index+1);
    if !exact{return Ok(result(&base,&state,false,if phase=="baseline"{"Predecessor did not establish the supplied retention reading"}else{"Merged candidate failed an independent exact reading"}));}
    suspended(&state,Value::Null)
}
