//! Infer the structural roles of unfamiliar surface forms from acquired syntax.
//! Temporary lexical hypotheses explicitly represent unknown meaning; they are
//! never installed as acquired knowledge or returned as complete comprehension.
use super::*;

fn bytes<T:Serialize>(value:&T)->Result<u64,String>{Ok((serde_json::to_vec(value).map_err(|error|error.to_string())?.len()as u64).saturating_mul(4).saturating_add(256))}

fn evidence(request:&Value)->Result<(String,Vec<String>),String>{
    let source=text(request,"sourceWork")?.to_owned();
    let roots=array(request,"sourceRoots")?.iter().map(|value|value.as_str().filter(|s|!s.is_empty()).map(str::to_owned)
        .ok_or("E_LANGUAGE_EVIDENCE: exact original source root".into())).collect::<Result<Vec<_>,String>>()?;
    if roots.is_empty(){return Err("E_LANGUAGE_EVIDENCE: original contextual evidence required".into());}Ok((source,roots))
}
fn unresolved(value:&Value,found:&mut BTreeMap<String,Value>){
    if value["kind"]=="unresolved-lexical-reference"{
        if let Some(id)=value["hypothesis"].as_str(){found.insert(id.into(),value.clone());}return;
    }
    match value{Value::Array(values)=>for value in values{unresolved(value,found);},Value::Object(values)=>for value in values.values(){unresolved(value,found);},_=>{}}
}
pub(super) fn investigate(request:&Value,cancel:&AtomicBool)->Result<Value,String>{
    let model=read_model(request)?;let input=text(request,"text")?;let(source,roots)=evidence(request)?;
    let language=request["language"].as_str();
    let binding=digest("control-language-investigation-input",&json!({"model":model.revision,"text":input,"language":language,"sourceWork":source,"sourceRoots":roots}))?;
    let mut parse_request=request.clone();parse_request.as_object_mut().unwrap().remove("checkpoint");
    let (temporary,descriptors,diagnosis)=if let Some(checkpoint)=request.get("checkpoint"){
        if checkpoint["schema"]!="asterion.control.language-investigation/1"||checkpoint["binding"]!=binding{
            return Err("E_LANGUAGE_CHECKPOINT: changed contextual investigation".into());
        }
        if checkpoint["digest"]!=digest("control-language-investigation-checkpoint",&json!({"binding":binding,"model":checkpoint["model"],"descriptors":checkpoint["descriptors"],"diagnosis":checkpoint["diagnosis"],"parse":checkpoint["parse"]}))?{
            return Err("E_LANGUAGE_CHECKPOINT: corrupted contextual investigation".into());
        }
        parse_request["checkpoint"]=checkpoint["parse"].clone();
        (checkpoint["model"].clone(),checkpoint["descriptors"].clone(),checkpoint["diagnosis"].clone())
    }else{
        let diagnosis=diagnostics::inspect(&model,input,language,None,cancel)?;
        let mut prototypes=BTreeMap::<String,Value>::new();
        for lexeme in array(&model.grammar,"lexemes")?{
            if language.is_some_and(|language|lexeme["language"]!=language){continue;}
            for form in array(lexeme,"forms")?{
                let prototype=json!({"category":lexeme["category"],"language":lexeme["language"],"features":form["features"]});
                prototypes.entry(digest("control-observed-lexical-profile",&prototype)?).or_insert(prototype);
            }
        }
        let mut descriptors=serde_json::Map::new();let mut hypotheses=Vec::new();
        let memory=request["grant"]["memoryBytes"].as_u64().unwrap_or(64<<20);
        let mut resident=bytes(&model)?.saturating_add(bytes(request)?).saturating_add(bytes(&diagnosis)?).saturating_add(bytes(&prototypes)?);
        // Every candidate references the same input. Convert byte offsets to
        // scalar coordinates once, rather than rescanning the sentence for
        // every unknown surface multiplied by every acquired lexical profile.
        let boundary_bytes=(input.chars().count() as u64).saturating_add(1)
            .saturating_mul(std::mem::size_of::<usize>() as u64);
        resident=resident.saturating_add(boundary_bytes);
        if resident>memory{return Err("E_RESOURCE_EXHAUSTED: contextual lexical boundary memory".into());}
        let mut offsets=input.char_indices().map(|(byte,_)|byte).collect::<Vec<_>>();offsets.push(input.len());
        for gap in array(&diagnosis,"unacquiredSurfaces")?{
            let start=gap["byteSpan"][0].as_u64().ok_or("E_LANGUAGE_EVIDENCE: source span")? as usize;
            let end=gap["byteSpan"][1].as_u64().ok_or("E_LANGUAGE_EVIDENCE: source span")? as usize;
            let surface=input.get(start..end).ok_or("E_LANGUAGE_EVIDENCE: UTF8 source boundary")?;
            let a=offsets.binary_search(&start).map_err(|_|"E_LANGUAGE_EVIDENCE: lexical start scalar boundary")?;
            let z=offsets.binary_search(&end).map_err(|_|"E_LANGUAGE_EVIDENCE: lexical end scalar boundary")?;
            for prototype in prototypes.values(){
                cancelled(cancel)?;
                let id=digest("control-provisional-lexical-reference",&json!({"binding":binding,"span":[start,end],"profile":prototype}))?;
                let descriptor=json!({"sourceWork":source,"sourceRoots":roots,"lexicalSpan":[a,z],
                    "lexeme":format!("investigated:{id}"),"lemma":surface,"language":prototype["language"],"category":prototype["category"],"features":prototype["features"]});
                let mut hypothesis=descriptor.clone();hypothesis["meaning"]=json!({"kind":"unresolved-lexical-reference","surface":surface,
                    "hypothesis":id,"category":prototype["category"],"sourceByteSpan":[start,end],"actualMeaningKnown":false});
                resident=resident.saturating_add(bytes(&descriptor)?).saturating_add(bytes(&hypothesis)?);
                if resident>memory{return Err("E_RESOURCE_EXHAUSTED: contextual lexical hypotheses memory; renew hypothesis construction admission".into());}
                descriptors.insert(id,descriptor);hypotheses.push(hypothesis);
            }
        }
        drop(offsets); // The shared acquisition owns its own one-source index.
        let temporary=if hypotheses.is_empty(){json!(model)}else{json!(acquisition::extend_shared_source(&model,&hypotheses,input,cancel)?)};
        (temporary,Value::Object(descriptors),diagnosis)
    };
    parse_request["model"]=temporary.clone();
    let reserve=bytes(&model)?.saturating_add(bytes(&descriptors)?).saturating_add(bytes(&diagnosis)?);
    let memory=request["grant"]["memoryBytes"].as_u64().unwrap_or(64<<20);
    if parse_request.get("grant").is_none(){parse_request["grant"]=json!({});}
    parse_request["grant"]["memoryBytes"]=json!(memory.saturating_sub(reserve));
    let parsed=super::parse(&parse_request,cancel)?;
    let mut references=BTreeMap::new();
    for interpretation in array(&parsed,"interpretations")?{
        unresolved(&interpretation["meaning"],&mut references);
        // An acquired construction can omit a lexical contribution from its
        // returned proposition. That does not make the word itself understood.
        unresolved(&interpretation["tree"],&mut references);
    }
    let objectives=references.iter().map(|(id,reference)|{
        // Reconstruct the public attributed observation only for actual
        // structurally relevant unknown references, not every candidate.
        // Old authenticated checkpoints already carry the full literal.
        let mut evidence=descriptors[id].clone();
        if evidence.get("text").is_none() {evidence["text"]=json!(input);}
        json!({"kind":"acquire-executable-or-observational-meaning","surface":reference["surface"],
            "structurallySupportedCategory":reference["category"],"lexicalEvidence":evidence,"actualMeaningKnown":false,
            "requirements":["attributed original operational evidence","candidate construction","source-disjoint evaluation"]})
    }).collect::<Vec<_>>();
    let checkpoint=if parsed["state"]=="suspended"{
        let body=json!({"binding":binding,"model":temporary,"descriptors":descriptors,"diagnosis":diagnosis,"parse":parsed["checkpoint"]});
        let mut checkpoint=body.clone();checkpoint["schema"]=json!("asterion.control.language-investigation/1");
        checkpoint["digest"]=json!(digest("control-language-investigation-checkpoint",&body)?);checkpoint
    }else{Value::Null};
    let state=if parsed["state"]=="suspended"{"suspended"}else if references.is_empty(){parsed["state"].as_str().unwrap_or("unresolved")}
        else if parsed["interpretations"].as_array().unwrap().len()==1{"partially-interpreted"}else{"ambiguous-partial-interpretation"};
    Ok(json!({"state":state,"hypotheses":parsed["interpretations"],"learningObjectives":objectives,"diagnosis":diagnosis,
        "checkpoint":checkpoint,"progress":parsed["progress"],"blocker":parsed["suspension"],"policyBoundary":parsed["policyBoundary"],
        "verificationDiagnostic":parsed["verificationDiagnostic"],"retainedWrapperEstimateBytes":reserve,"completeStructuralSearch":parsed["completeSearch"],
        "persistentModelRevision":model.revision,"persistentModelChanged":false,"unresolvedMeaningsInstalled":false,
        "sourceWork":source,"sourceRoots":roots,"generalLanguageQualified":false,"worldFactsAsserted":false,
        "interpretation":"syntactically supported unknown lexical references are acquisition questions, not acquired meanings"}))
}
