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
    if let Some(profile)=request.get("fitProfile"){
        if profile!="cross-situational-referents/1"{return Err("E_LANGUAGE_INPUT: unsupported investigation fit profile".into());}
        return fit_referents(request,cancel);
    }
    single_context(request,cancel)
}

fn single_context(request:&Value,cancel:&AtomicBool)->Result<Value,String>{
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
        for gap in array(&diagnosis,"unacquiredSurfaces")?{
            let start=gap["byteSpan"][0].as_u64().ok_or("E_LANGUAGE_EVIDENCE: source span")? as usize;
            let end=gap["byteSpan"][1].as_u64().ok_or("E_LANGUAGE_EVIDENCE: source span")? as usize;
            let surface=input.get(start..end).ok_or("E_LANGUAGE_EVIDENCE: UTF8 source boundary")?;
            for prototype in prototypes.values(){
                cancelled(cancel)?;
                let id=digest("control-provisional-lexical-reference",&json!({"binding":binding,"span":[start,end],"profile":prototype}))?;
                let descriptor=json!({"sourceWork":source,"sourceRoots":roots,"text":input,"lexicalSpan":[input[..start].chars().count(),input[..end].chars().count()],
                    "lexeme":format!("investigated:{id}"),"lemma":surface,"language":prototype["language"],"category":prototype["category"],"features":prototype["features"]});
                let mut hypothesis=descriptor.clone();hypothesis["meaning"]=json!({"kind":"unresolved-lexical-reference","surface":surface,
                    "hypothesis":id,"category":prototype["category"],"sourceByteSpan":[start,end],"actualMeaningKnown":false});
                resident=resident.saturating_add(bytes(&descriptor)?).saturating_add(bytes(&hypothesis)?);
                if resident>memory{return Err("E_RESOURCE_EXHAUSTED: contextual lexical hypotheses memory; renew hypothesis construction admission".into());}
                descriptors.insert(id,descriptor);hypotheses.push(hypothesis);
            }
        }
        let temporary=if hypotheses.is_empty(){json!(model)}else{acquisition::extend_lexicon(&json!({"model":model,"observations":hypotheses}),cancel)?["model"].clone()};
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
    let objectives=references.iter().map(|(id,reference)|json!({"kind":"acquire-executable-or-observational-meaning","surface":reference["surface"],
        "structurallySupportedCategory":reference["category"],"lexicalEvidence":descriptors[id],"actualMeaningKnown":false,
        "requirements":["attributed original operational evidence","candidate construction","source-disjoint evaluation"]})).collect::<Vec<_>>();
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

/// A scene tells us what was present, not which referent a word denotes.
/// Intersect only independently attributed fit scenes in a single acquired
/// lexical profile. Selection and application are separate calls.
#[derive(Default,Serialize,Deserialize)]
#[serde(rename_all="camelCase",deny_unknown_fields)]
struct ContrastFit {
    forms:Vec<Value>,
    remaining:std::collections::BTreeSet<String>,
    context:Option<Value>,
    work:u64,
}

fn contrast_observation(result:&Value)->Result<Value,String>{
    // Mere occurrence in a derivation is not evidence that the lexical slot
    // contributed to the meaning. Competing parses or gaps stay unresolved.
    let mut references=BTreeMap::new();
    unresolved(&result["hypotheses"][0]["meaning"],&mut references);
    if result["completeStructuralSearch"]!=true||result["state"]!="partially-interpreted"||
        references.len()!=1||array(result,"learningObjectives")?.len()!=1||
        array(&result["diagnosis"],"unacquiredSurfaces")?.len()!=1{
        return Ok(Value::Null);
    }
    let mut descriptor=result["learningObjectives"][0]["lexicalEvidence"].clone();
    let profile=json!({"surface":descriptor["lemma"],"category":descriptor["category"],
        "features":descriptor["features"],"language":descriptor["language"]});
    descriptor["lexeme"]=json!(format!("observed:{}",digest("control-language-observed-form",&profile)?));
    Ok(descriptor)
}

fn fit_referents(request:&Value,cancel:&AtomicBool)->Result<Value,String>{
    use std::collections::BTreeSet;
    let model=read_model(request)?;
    let rows=array(request,"lexicalContexts")?;
    let first=rows.first().ok_or("E_LANGUAGE_EVIDENCE: original fit contexts required")?;
    for name in ["text","language","sourceWork","sourceRoots"]{
        if request[name]!=first[name]{return Err("E_LANGUAGE_EVIDENCE: investigation anchor differs from first fit context".into());}
    }
    let mut seen=model.source_works.iter().chain(&model.evidence).cloned().collect::<BTreeSet<_>>();
    let mut texts=BTreeSet::new();
    for row in rows{
        cancelled(cancel)?;
        if row["partition"]!="fit"||row.as_object().is_none_or(|o|o.keys().any(|key|
            !matches!(key.as_str(),"partition"|"text"|"language"|"sourceWork"|"sourceRoots"|"referents"))){
            return Err("E_LANGUAGE_EVIDENCE: only unlabelled original fit scenes are admissible".into());
        }
        let (work,roots)=evidence(row)?;
        let identities=roots.into_iter().chain([work]).collect::<BTreeSet<_>>();
        if identities.into_iter().any(|identity|!seen.insert(identity)){
            return Err("E_LANGUAGE_EVIDENCE: contrast requires independent original sources".into());
        }
        text(row,"language")?;
        texts.insert(text(row,"text")?);
        let mut distinct=BTreeSet::new();
        for value in array(row,"referents")?{
            distinct.insert(value.as_str().filter(|v|!v.trim().is_empty()).ok_or("E_LANGUAGE_EVIDENCE: observed referent identity")?);
        }
        if distinct.len()<2{return Err("E_LANGUAGE_EVIDENCE: contrasting scene must not supply a lexical label".into());}
    }
    let binding=digest("control-language-contrast-fit-input",&json!({"model":model.revision,"contexts":rows,"profile":request["fitProfile"]}))?;
    const SCHEMA:&str="asterion.control.language-contrast-fit/1";
    let mut state=if let Some(cp)=request.get("checkpoint"){
        if cp["schema"]!=SCHEMA||cp["binding"]!=binding||
            cp["digest"]!=digest(SCHEMA,&json!({"binding":binding,"state":cp["state"]}))?{
            return Err("E_LANGUAGE_CHECKPOINT: changed scenes or lexical fit state".into());
        }
        serde_json::from_value::<ContrastFit>(cp["state"].clone()).map_err(|e|format!("E_LANGUAGE_CHECKPOINT: {e}"))?
    }else{ContrastFit::default()};
    if state.forms.len()>rows.len(){return Err("E_LANGUAGE_CHECKPOINT: contrast cursor".into());}
    let work=request["grant"]["work"].as_u64().unwrap_or(100000);
    let memory=request["grant"]["memoryBytes"].as_u64().unwrap_or(64<<20);
    let initial=state.work;
    let retained=bytes(&model)?.saturating_add(bytes(rows)?);
    let mut diagnostic=Value::Null;
    let mut boundary=Value::Null;
    let mut blocker=Value::Null;
    let mut acquired=Value::Null;
    let mut status="suspended";
    loop{
        let available=memory.saturating_sub(retained.saturating_add(bytes(&state)?));
        if cancel.load(Ordering::Acquire){blocker=json!("cancelled");break;}
        if available==0{blocker=json!("memory");break;}
        let remaining=work.saturating_sub(state.work-initial);
        if remaining==0{blocker=json!("work");break;}
        let Some(row)=rows.get(state.forms.len())else{
            let same_form=state.forms.iter().all(|v|v["lexeme"].is_string()&&v["lexeme"]==state.forms[0]["lexeme"]);
            if !same_form||texts.len()<2{status="insufficient-lexical-contrast";}
            else if state.remaining.is_empty(){status="conflicting-lexical-observations";}
            else if state.remaining.len()!=1{status="ambiguous-lexical-association";}
            else{
                // No provisional model or context-bound hypothesis ID escapes.
                if available<bytes(&model)?.saturating_mul(2){blocker=json!("memory");break;}
                let mut observations=state.forms.clone();
                observations.sort_by_key(|row|row["sourceWork"].as_str().map(str::to_owned));
                // Even an explicit exploratory parse of this candidate must carry
                // its epistemic status through the normal meaning composition.
                let meaning=json!({"kind":"co-observation-hypothesis","id":state.remaining.first()});
                for observation in &mut observations{observation["meaning"]=meaning.clone();}
                acquired=acquisition::extend_lexicon(&json!({"model":model,"observations":observations}),cancel)?["model"].clone();
                status="lexical-association-hypothesis";
            }
            state.work=state.work.checked_add(1).ok_or("E_LANGUAGE_RESOURCE: lexical fit work overflow")?;
            break;
        };
        let mut q=json!({"model":model,"language":row["language"],"text":row["text"],"sourceWork":row["sourceWork"],
            "sourceRoots":row["sourceRoots"],"grant":{"work":remaining,"memoryBytes":available}});
        if let Some(value)=request.get("limits"){q["limits"]=value.clone();}
        if let Some(value)=request["grant"].get("primitiveWork"){q["grant"]["primitiveWork"]=value.clone();}
        if let Some(cp)=&state.context{q["checkpoint"]=cp.clone();}
        let result=match single_context(&q,cancel){
            Ok(v)=>v,
            Err(e) if e.starts_with("E_RESOURCE_EXHAUSTED: contextual lexical hypotheses memory")=>{
                blocker=json!("memory");diagnostic=json!(e);break;
            },
            Err(e)=>return Err(e),
        };
        let used=result["progress"]["grantWork"].as_u64().filter(|v|*v<=remaining).ok_or("E_LANGUAGE_RESOURCE: lexical context accounting")?;
        if result["state"]=="suspended"{
            if result["checkpoint"].is_null(){return Err("E_LANGUAGE_CHECKPOINT: suspended context lost parser state".into());}
            state.context=Some(result["checkpoint"].clone());
            state.work=state.work.checked_add(used).ok_or("E_LANGUAGE_RESOURCE: lexical fit work overflow")?;
            blocker=result["blocker"].clone();boundary=result["policyBoundary"].clone();diagnostic=result["verificationDiagnostic"].clone();
            break;
        }
        let ids=array(row,"referents")?.iter().filter_map(Value::as_str).map(str::to_owned).collect::<BTreeSet<_>>();
        if state.forms.is_empty(){state.remaining=ids;}else{state.remaining.retain(|v|ids.contains(v));}
        state.forms.push(contrast_observation(&result)?);
        state.context=None;
        state.work=state.work.checked_add(used.max(1)).ok_or("E_LANGUAGE_RESOURCE: lexical fit work overflow")?;
    }
    let checkpoint=if status=="suspended"{
        let body=json!({"binding":binding,"state":state});
        json!({"schema":SCHEMA,"binding":binding,"state":state,"digest":digest(SCHEMA,&body)?})
    }else{Value::Null};
    Ok(json!({"state":status,"candidateModel":acquired,"predecessorRevision":model.revision,
        "computationComplete":status!="suspended","objectiveComplete":false,
        "independentGroundingEstablished":false,"requiresIndependentEvidence":true,
        "checkpoint":checkpoint,"blocker":blocker,"policyBoundary":boundary,"verificationDiagnostic":diagnostic,
        "progress":{"grantWork":state.work-initial,"totalWork":state.work,"fitCursor":state.forms.len(),"requiredContexts":rows.len()},
        "coObservedCandidates":state.remaining,"selectionUsedToFit":false,"crossSituationalEvidenceOnly":true,
        "persistentModelChanged":false,"canonicalWrite":false,"externalEffectsAuthorized":false,
        "generalLanguageQualified":false,"worldFactsAsserted":false,"independentQualification":false}))
}
