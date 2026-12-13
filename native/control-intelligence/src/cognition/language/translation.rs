//! One host-owned continuation spans source interpretation and target search.
//! Once interpretation finishes its checked meaning/tree is retained; later
//! generation grants never invoke the source parser again.
use super::*;

#[derive(Clone,Debug,Serialize,Deserialize)]
#[serde(rename_all="camelCase")]
struct State {
    schema:String,
    input_digest:String,
    model_revision:String,
    phase:String,
    source_checkpoint:Option<Value>,
    source:Option<Value>,
    generation_checkpoint:Option<Value>,
    source_work:u64,
    generation_work:u64,
    state_digest:String,
}

fn seal(state:&mut State)->Result<(),String>{
    state.state_digest.clear();state.state_digest=digest("control-language-translation-checkpoint",&serde_json::to_value(&*state).map_err(|e|e.to_string())?)?;Ok(())
}

fn without_checkpoint(mut result:Value)->Value{
    if let Some(fields)=result.as_object_mut(){fields.remove("checkpoint");fields.remove("generationCheckpoint");}result
}

fn stage_request(request:&Value)->Value{
    let mut request=request.clone();if let Some(fields)=request.as_object_mut(){fields.remove("checkpoint");fields.remove("generationCheckpoint");}request
}
fn retained_bytes(state:&State)->Result<u64,String>{
    Ok((serde_json::to_vec(state).map_err(|e|e.to_string())?.len()as u64).saturating_mul(4).saturating_add(256))
}
fn unique_source(source:&Value)->bool{
    matches!(source["state"].as_str(),Some("understood"|"scope-required"))&&source["completeSearch"]==true
        &&source["interpretations"].as_array().is_some_and(|rows|rows.len()==1)
}

fn response(mut state:State,status:&str,source:Value,translation:Value,suspended:bool,reason:Value,grant_work:u64,reused:bool)->Result<Value,String>{
    let total=state.source_work.checked_add(state.generation_work).ok_or("E_LANGUAGE_RESOURCE: translation progress overflow")?;
    let progress=json!({"grantWork":grant_work,"totalWork":total,"sourceWork":state.source_work,"generationWork":state.generation_work});
    let checkpoint=if suspended{seal(&mut state)?;serde_json::to_value(&state).map_err(|e|e.to_string())?}else{Value::Null};
    let boundary=if !translation["policyBoundary"].is_null(){translation["policyBoundary"].clone()}else{source["policyBoundary"].clone()};
    Ok(json!({"state":status,"source":source,"translation":translation,"checkpoint":checkpoint,"policyBoundary":boundary,
        "stage":state.phase,"suspension":reason,"progress":progress,"sourceParseReused":reused,
        "semanticTransfer":state.source.is_some(),"generalTranslationQualified":false,"worldFactsAsserted":false,
        "checkpointAuthority":"host-owned durable cognition; digest detects corruption, not an authorization signature"}))
}

pub(super) fn translate(request:&Value,cancel:&AtomicBool)->Result<Value,String>{
    if request.get("grant").is_some_and(|grant|!grant.is_object()){return Err("E_LANGUAGE_INPUT: physical translation grant record".into());}
    let model_revision=text(&request["model"],"revision")?;
    let source_language=request.get("sourceLanguage").or_else(||request.get("language")).cloned().unwrap_or(Value::Null);
    if request.get("sourceLanguage").is_some()&&request.get("language").is_some()&&request["sourceLanguage"]!=request["language"]{
        return Err("E_LANGUAGE_INPUT: conflicting source language fields".into());
    }
    let target_language=text(request,"targetLanguage")?;
    let mut input_value=json!({"model":model_revision,"text":text(request,"text")?,
        "sourceLanguage":source_language,"targetLanguage":target_language,"features":request["features"],"targetFeatures":request["targetFeatures"],
        "rootCategories":request["rootCategories"],"targetRootCategories":request["targetRootCategories"]});
    let contextual=request.get("context").is_some_and(|v|!v.is_null());
    if contextual{
        input_value["context"]=request["context"].clone();input_value["sourceWork"]=request["sourceWork"].clone();input_value["sourceRoots"]=request["sourceRoots"].clone();
    }
    let input=digest("control-language-translation-input",&input_value)?;
    let mut state=if let Some(checkpoint)=request.get("checkpoint"){
        let mut state:State=serde_json::from_value(checkpoint.clone()).map_err(|e|format!("E_LANGUAGE_TRANSLATION_CHECKPOINT: {e}"))?;
        if state.schema!="asterion.control.language.translate/1"||state.input_digest!=input||state.model_revision!=model_revision{
            return Err("E_LANGUAGE_TRANSLATION_CHECKPOINT: changed source, target language or acquired model".into());
        }
        let expected=state.state_digest.clone();seal(&mut state)?;if expected!=state.state_digest{return Err("E_LANGUAGE_TRANSLATION_CHECKPOINT: corrupted serialized computation".into());}
        if !matches!(state.phase.as_str(),"parse"|"generate")||state.phase=="generate"&&state.source.as_ref().is_none_or(|v|!unique_source(v)){
            return Err("E_LANGUAGE_TRANSLATION_CHECKPOINT: unsupported stage or missing unique interpretation".into());
        }
        state
    }else{
        State{schema:"asterion.control.language.translate/1".into(),input_digest:input,model_revision:model_revision.into(),phase:"parse".into(),
            source_checkpoint:None,source:None,generation_checkpoint:None,source_work:0,generation_work:0,state_digest:String::new()}
    };
    let grant=request["grant"]["work"].as_u64().unwrap_or(100000);let memory=request["grant"]["memoryBytes"].as_u64().unwrap_or(64<<20);
    let mut consumed=0u64;let reused=state.phase=="generate";
    if state.phase=="parse"{
        let retained=retained_bytes(&state)?;
        if retained>=memory{return response(state,"suspended",Value::Null,Value::Null,true,json!("memory"),0,false);}
        let mut parse_request=stage_request(request);parse_request["language"]=source_language;
        if parse_request.get("grant").is_none(){parse_request["grant"]=json!({});}
        parse_request["grant"]["memoryBytes"]=json!(memory-retained);
        if let Some(checkpoint)=&state.source_checkpoint{parse_request["checkpoint"]=checkpoint.clone();}
        let parsed=if contextual{super::interpret(&parse_request,cancel)?}else{super::parse(&parse_request,cancel)?};
        consumed=parsed["progress"]["grantWork"].as_u64().ok_or("E_LANGUAGE_TRANSLATION: source grant receipt")?;
        state.source_work=parsed["progress"]["totalWork"].as_u64().ok_or("E_LANGUAGE_TRANSLATION: source continuation receipt")?;
        if parsed["state"]=="suspended"{
            state.source_checkpoint=Some(parsed.get("checkpoint").filter(|v|!v.is_null()).cloned().ok_or("E_LANGUAGE_TRANSLATION: source suspension lost continuation")?);
            let reason=parsed["suspension"].clone();return response(state,"suspended",without_checkpoint(parsed),Value::Null,true,reason,consumed,false);
        }
        // Faithful realization of an acquired scoped meaning does not execute
        // its speech act. Preserve modality/quantifiers in the source value;
        // the generator must replay that entire value through acquired syntax.
        if !unique_source(&parsed){
            let status=parsed["state"].as_str().ok_or("E_LANGUAGE_TRANSLATION: source result state")?.to_owned();
            return response(state,&status,without_checkpoint(parsed),Value::Null,false,json!("unique supported interpretation required"),consumed,false);
        }
        state.source=Some(without_checkpoint(parsed));state.source_checkpoint=None;state.phase="generate".into();
    }
    let source=state.source.clone().ok_or("E_LANGUAGE_TRANSLATION_CHECKPOINT: missing interpreted source")?;
    if consumed>=grant{return response(state,"suspended",source,Value::Null,true,json!("work"),consumed,reused);}
    // The source proof, discourse and target continuation coexist with target
    // search. Their retention is not a second independent physical allowance.
    let retained=retained_bytes(&state)?;
    if retained>=memory{return response(state,"suspended",source,Value::Null,true,json!("memory"),consumed,reused);}
    let mut target=stage_request(request);target["meaning"]=source["interpretations"][0]["meaning"].clone();target["language"]=json!(target_language);
    target.as_object_mut().unwrap().remove("text");target.as_object_mut().unwrap().remove("sourceLanguage");
    if let Some(features)=request.get("targetFeatures"){target["features"]=features.clone();}
    if let Some(roots)=request.get("targetRootCategories"){target["rootCategories"]=roots.clone();}
    if target.get("grant").is_none(){target["grant"]=json!({});}target["grant"]["work"]=json!(grant-consumed);target["grant"]["memoryBytes"]=json!(memory-retained);
    if let Some(checkpoint)=&state.generation_checkpoint{target["generationCheckpoint"]=checkpoint.clone();}
    let realized=super::realize(&target,cancel)?;
    consumed=consumed.checked_add(realized["progress"]["grantWork"].as_u64().ok_or("E_LANGUAGE_TRANSLATION: target grant receipt")?).ok_or("E_LANGUAGE_RESOURCE: translation grant overflow")?;
    state.generation_work=realized["progress"]["totalWork"].as_u64().ok_or("E_LANGUAGE_TRANSLATION: target continuation receipt")?;
    let status=realized["state"].as_str().ok_or("E_LANGUAGE_TRANSLATION: target state")?.to_owned();let suspended=status=="suspended";
    if suspended{state.generation_checkpoint=Some(realized.get("generationCheckpoint").filter(|v|!v.is_null()).cloned().ok_or("E_LANGUAGE_TRANSLATION: target suspension lost continuation")?);}
    let reason=realized["suspension"].clone();response(state,&status,source,without_checkpoint(realized),suspended,reason,consumed,reused)
}
