//! Learn lexical correspondences from attributed ordinary paraphrase/correction
//! pairs by reversing acquired semantic composition. Neither sentence is a
//! fixed response template. Known noncorrected meanings must remain identical;
//! unfamiliar lexical meanings are transferred only when composition determines
//! them, and ambiguous projections are returned without changing the model.
use super::*;
use std::collections::{BTreeSet,VecDeque};

#[derive(Clone,Debug,Serialize,Deserialize)]
#[serde(rename_all="camelCase")]
struct State{
    schema:String,binding:String,target:Option<Value>,target_checkpoint:Option<Value>,source:Option<Value>,source_checkpoint:Option<Value>,
    cursor:usize,proposals:BTreeMap<String,Value>,rejections:Vec<Value>,total_work:u64,state_digest:String,
}
fn seal(state:&mut State)->Result<(),String>{state.state_digest.clear();state.state_digest=digest("control-language-paraphrase-continuation",&serde_json::to_value(&*state).map_err(|e|e.to_string())?)?;Ok(())}
fn size(value:&impl Serialize)->Result<u64,String>{Ok((serde_json::to_vec(value).map_err(|e|e.to_string())?.len()as u64).saturating_mul(4).saturating_add(256))}
fn sources(request:&Value,model:&LanguageModel)->Result<Vec<String>,String>{
    text(request,"sourceWork")?;let mut result=BTreeSet::new();
    let roots=array(request,"sourceRoots")?;if roots.is_empty(){return Err("E_LANGUAGE_EVIDENCE: attributed paraphrase source roots".into());}
    for value in roots{result.insert(value.as_str().filter(|v|!v.is_empty()).ok_or("E_LANGUAGE_EVIDENCE: paraphrase source identity")?.to_owned());}
    result.insert(text(request,"sourceWork")?.into());result.extend(model.evidence.iter().cloned());Ok(result.into_iter().collect())
}
fn unresolved(value:&Value)->bool{
    let mut pending=VecDeque::from([value]);while let Some(v)=pending.pop_front(){
        if matches!(v["kind"].as_str(),Some("unresolved-lexical-reference"|"discourse-reference")){return true;}
        match v{Value::Object(o)=>pending.extend(o.values()),Value::Array(a)=>pending.extend(a),_=>{}}
    }false
}
fn project(model:&LanguageModel,tree:&Value,source:&Value,target:&Value,request:&Value,cancel:&AtomicBool)->Result<Option<Vec<Value>>,String>{
    let nodes=array(tree,"nodes")?;let mut agenda=vec![(text(tree,"root")?.to_owned(),target.clone())];let mut visited=BTreeSet::new();
    let mut updates=BTreeMap::<String,Value>::new();let support=sources(request,model)?;let input=text(request,"text")?;
    while let Some((id,wanted))=agenda.pop(){
        cancelled(cancel)?;
        if !visited.insert(id.clone()){return Err("E_LANGUAGE_CORRECTION: cyclic or multiply owned source tree".into());}
        let node=nodes.iter().find(|n|n["id"]==id).ok_or("E_LANGUAGE_CORRECTION: missing source node")?;
        let rule_id=node["features"][SEMANTIC_CORRESPONDENCE].as_str().ok_or("E_LANGUAGE_CORRECTION: exact acquired semantic rule")?;
        let index=node["controlRecipe"].as_u64().ok_or("E_LANGUAGE_CORRECTION: selected semantic correspondence")? as usize;
        let recipe=model.rule_meanings.get(rule_id).and_then(|r|r.get(index)).ok_or("E_LANGUAGE_CORRECTION: source recipe changed")?;
        let mut children=BTreeMap::new();let mut lexical=None;
        if !generation::match_recipe(&recipe.value,&wanted,&mut children,&mut lexical)?{return Ok(None);}
        for edge in array(node,"children")?{
            let role=text(edge,"role")?;let Some(meaning)=children.remove(role)else{return Ok(None);};agenda.push((text(edge,"id")?.into(),meaning));
        }
        if !children.is_empty(){return Ok(None);}
        if let Some(meaning)=lexical{
            if meaning==node["controlLexicalMeaning"]{continue;}
            if unresolved(&meaning){return Ok(None);}
            let lexical_id=text(node,"lexeme")?;
            let mut evidence=if let Some(original)=array(&model.grammar,"lexemes")?.iter().find(|l|l["id"]==lexical_id){
                if request["operation"]!="cognition.language.learn_correction"{return Ok(None);}
                let span=node["controlLexicalByteSpan"].as_array().filter(|v|v.len()==2).ok_or("E_LANGUAGE_CORRECTION: exact lexical source span unavailable")?;
                let start=span[0].as_u64().ok_or("E_LANGUAGE_CORRECTION: source span start")? as usize;
                let end=span[1].as_u64().ok_or("E_LANGUAGE_CORRECTION: source span end")? as usize;
                if input.get(start..end)!=node["controlLexicalForm"]["text"].as_str(){return Err("E_LANGUAGE_CORRECTION: source lexical occurrence differs from proof".into());}
                json!({"lexeme":lexical_id,"lemma":original["lemma"],"category":original["category"],"language":original["language"],
                    "features":node["controlLexicalForm"]["features"],"lexicalSpan":[input[..start].chars().count(),input[..end].chars().count()]})
            }else{
                let descriptor=array(source,"learningObjectives")?.iter().find(|o|o["lexicalEvidence"]["lexeme"]==lexical_id)
                    .map(|o|o["lexicalEvidence"].clone()).ok_or("E_LANGUAGE_CORRECTION: unknown lexical node has no contextual source evidence")?;
                let mut descriptor=descriptor;
                descriptor["lexeme"]=json!(format!("acquired:{}",digest("control-paraphrase-lexeme",&json!({"lemma":descriptor["lemma"],"category":descriptor["category"],"language":descriptor["language"],"meaning":meaning}))?));descriptor
            };
            evidence["text"]=json!(input);evidence["sourceWork"]=request["sourceWork"].clone();evidence["sourceRoots"]=json!(support);evidence["meaning"]=meaning;
            let key=digest("control-paraphrase-lexical-projection",&json!({"lexeme":evidence["lexeme"],"features":evidence["features"],"meaning":evidence["meaning"]}))?;
            updates.entry(key).or_insert(evidence);
        }
    }
    Ok(Some(updates.into_values().collect()))
}
fn base_request(request:&Value,remaining:u64,memory:u64)->Value{
    let mut result=request.clone();let object=result.as_object_mut().unwrap();object.remove("checkpoint");
    if result.get("grant").is_none(){result["grant"]=json!({});}result["grant"]["work"]=json!(remaining);result["grant"]["memoryBytes"]=json!(memory);result
}

fn resumable(error:&str)->bool{["E_RESOURCE","E_BUDGET","E_LIMIT","E_CANCELLED"].iter().any(|prefix|error.starts_with(prefix))}
fn response(mut state:State,model:&LanguageModel,updated:Value,acquired:Vec<Value>,status:&str,blocker:Value,before:u64,request:&Value)->Result<Value,String>{
    let checkpoint=if status=="suspended"{seal(&mut state)?;serde_json::to_value(&state).map_err(|e|e.to_string())?}else{Value::Null};
    Ok(json!({"state":status,"model":updated,"predecessorRevision":model.revision,"checkpoint":checkpoint,"blocker":blocker,
        "acquiredLexicalEvidence":acquired,"proposals":state.proposals,"rejectedProjections":state.rejections,"sourceInterpretation":state.source,"paraphraseInterpretation":state.target,
        "progress":{"grantWork":state.total_work-before,"totalWork":state.total_work,"projectionCursor":state.cursor},
        "priorReadingsRetained":true,"fitSource":request["sourceWork"],"partition":"fit","selectionParametersUpdated":false,
        "evidenceAuthority":"attributed paraphrase/correction claim; semantic transfer from acquired interpretation, not independently established world truth",
        "modelChanged":status=="lexical-correspondence-acquired","generalLanguageQualified":false,"autonomousDiscoveryClaimed":false}))
}
fn suspended(state:State,model:&LanguageModel,error:String,before:u64,request:&Value)->Result<Value,String>{
    response(state,model,Value::Null,Vec::new(),"suspended",json!({"kind":"native-stage-admission","detail":error,"policyBoundary":policy_boundary(Some(&error))}),before,request)
}

pub(super) fn learn(request:&Value,cancel:&AtomicBool)->Result<Value,String>{
    if request["partition"]!="fit"{return Err("E_LANGUAGE_EVIDENCE: only explicit acquisition/fit paraphrases may change lexical evidence".into());}
    let model=read_model(request)?;sources(request,&model)?;
    let binding=digest("control-language-paraphrase-input",&json!({"operation":request["operation"],"model":model.revision,"source":text(request,"text")?,
        "paraphrase":text(request,"paraphrase")?,"language":request["language"],"paraphraseLanguage":request["paraphraseLanguage"],
        "sourceWork":request["sourceWork"],"sourceRoots":request["sourceRoots"],"partition":request["partition"],
        "features":request["features"],"rootCategories":request["rootCategories"]}))?;
    let mut state=if let Some(checkpoint)=request.get("checkpoint"){
        let mut state:State=serde_json::from_value(checkpoint.clone()).map_err(|e|format!("E_LANGUAGE_CORRECTION_CHECKPOINT: {e}"))?;
        if state.schema!="asterion.control.language.paraphrase/1"||state.binding!=binding{return Err("E_LANGUAGE_CORRECTION_CHECKPOINT: changed source paraphrase or model".into());}
        let expected=state.state_digest.clone();seal(&mut state)?;if expected!=state.state_digest{return Err("E_LANGUAGE_CORRECTION_CHECKPOINT: corrupted projection state".into());}state
    }else{State{schema:"asterion.control.language.paraphrase/1".into(),binding,target:None,target_checkpoint:None,source:None,source_checkpoint:None,
        cursor:0,proposals:BTreeMap::new(),rejections:Vec::new(),total_work:0,state_digest:String::new()}};
    let work=request["grant"]["work"].as_u64().unwrap_or(100000);let memory=request["grant"]["memoryBytes"].as_u64().unwrap_or(64<<20);
    let before=state.total_work;let mut consumed=0u64;let mut status="suspended";let mut blocker=Value::Null;
    let retained=size(&state)?.saturating_add(size(&model)?);let available=memory.saturating_sub(retained);
    if available==0{blocker=json!({"kind":"memory","minimumMemoryBytes":retained.saturating_add(1)});}
    else if state.target.is_none(){
        let mut q=base_request(request,work,available);q["text"]=request["paraphrase"].clone();
        if let Some(language)=request.get("paraphraseLanguage"){q["language"]=language.clone();}
        if let Some(checkpoint)=&state.target_checkpoint{q["checkpoint"]=checkpoint.clone();}
        let mut target=match parser::parse(&q,cancel){Ok(result)=>result,Err(error) if resumable(&error)=>return suspended(state,&model,error,before,request),Err(error)=>return Err(error)};consumed=target["progress"]["grantWork"].as_u64().ok_or("E_LANGUAGE_CORRECTION: target parse work")?;
        state.total_work=state.total_work.checked_add(consumed).ok_or("E_LANGUAGE_RESOURCE: paraphrase progress overflow")?;
        if target["state"]=="suspended"{state.target_checkpoint=Some(target["checkpoint"].clone());blocker=json!({"kind":"target-interpretation","detail":target["suspension"],"policyBoundary":target["policyBoundary"]});}
        else{target.as_object_mut().unwrap().remove("checkpoint");state.target=Some(target);state.target_checkpoint=None;}
    }
    if state.target.as_ref().is_some_and(|t|t["state"]!="understood"||t["completeSearch"]!=true||unresolved(&t["interpretations"][0]["meaning"])){
        status="target-meaning-unresolved";
    }else if state.target.is_some()&&state.source.is_none()&&blocker.is_null(){
        if consumed>=work{blocker=json!({"kind":"work"});}
        else{
            let retained=size(&state)?.saturating_add(size(&model)?);
            let mut q=base_request(request,work-consumed,memory.saturating_sub(retained));if let Some(checkpoint)=&state.source_checkpoint{q["checkpoint"]=checkpoint.clone();}
            let mut source=match investigation::investigate(&q,cancel){Ok(result)=>result,Err(error) if resumable(&error)=>return suspended(state,&model,error,before,request),Err(error)=>return Err(error)};let amount=source["progress"]["grantWork"].as_u64().ok_or("E_LANGUAGE_CORRECTION: source parse work")?;
            consumed=consumed.checked_add(amount).ok_or("E_LANGUAGE_RESOURCE: paraphrase grant overflow")?;state.total_work=state.total_work.checked_add(amount).ok_or("E_LANGUAGE_RESOURCE: paraphrase progress overflow")?;
            if source["state"]=="suspended"{state.source_checkpoint=Some(source["checkpoint"].clone());blocker=json!({"kind":"source-interpretation","detail":source["blocker"],"policyBoundary":source["policyBoundary"]});}
            else{source.as_object_mut().unwrap().remove("checkpoint");state.source=Some(source);state.source_checkpoint=None;}
        }
    }
    if let Some(source)=&state.source{
        if source["completeStructuralSearch"]!=true{status="source-interpretation-incomplete";}
        else{
            let hypotheses=array(source,"hypotheses")?;
            while state.cursor<hypotheses.len()&&blocker.is_null(){
                if cancel.load(Ordering::Acquire){blocker=json!({"kind":"interrupted"});break;}
                if consumed>=work{blocker=json!({"kind":"work"});break;}
                let projection=match project(&model,&hypotheses[state.cursor]["tree"],source,&state.target.as_ref().unwrap()["interpretations"][0]["meaning"],request,cancel){
                    Ok(result)=>result,Err(error) if resumable(&error)=>return suspended(state,&model,error,before,request),Err(error)=>return Err(error)
                };
                let added=projection.as_ref().map(size).transpose()?.unwrap_or(256);
                if size(&state)?.saturating_add(size(&model)?).saturating_add(added.saturating_mul(3))>memory{blocker=json!({"kind":"memory"});break;}
                if let Some(updates)=projection{
                    let key=digest("control-paraphrase-proposal",&json!(updates))?;
                    let record=state.proposals.entry(key).or_insert_with(||json!({"updates":updates,"sourceInterpretations":[]}));
                    record["sourceInterpretations"].as_array_mut().unwrap().push(json!(state.cursor));
                }else{state.rejections.push(json!({"sourceInterpretation":state.cursor,"reason":"target semantics cannot preserve the acquired compositional and unchanged lexical relationships"}));}
                state.cursor+=1;consumed+=1;state.total_work=state.total_work.checked_add(1).ok_or("E_LANGUAGE_RESOURCE: paraphrase progress overflow")?;
            }
            if state.cursor==hypotheses.len(){status=match state.proposals.len(){0=>"no-supported-lexical-projection",1=>"projection-complete",_=>"ambiguous-lexical-projection"};}
        }
    }
    let mut updated=Value::Null;let mut acquired=Vec::new();
    if status=="projection-complete"{
        let proposal=state.proposals.values().next().unwrap();let updates=array(proposal,"updates")?;
        if updates.is_empty(){status="already-acquired";updated=json!(model);}
        else{
            let result=match acquisition::extend_lexicon(&json!({"model":model,"observations":updates}),cancel){
                Ok(result)=>result,Err(error) if resumable(&error)=>return suspended(state,&model,error,before,request),Err(error)=>return Err(error)
            };updated=result["model"].clone();acquired=updates.clone();status="lexical-correspondence-acquired";
        }
    }
    response(state,&model,updated,acquired,status,blocker,before,request)
}
