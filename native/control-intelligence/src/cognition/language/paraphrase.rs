//! Derive compositional acquisition observations from independent, attributed
//! paraphrase pairs and exact native inner-surface proofs. No task-specific
//! wrapper table, external model, invented syntax annotation, or activation.
use super::*;
use std::collections::BTreeSet;

const SCHEMA:&str="asterion.control.paraphrase-alignment-cursor/1";
#[derive(Clone,Debug,Serialize,Deserialize)]
#[serde(rename_all="camelCase")]
struct State{schema:String,binding:String,cursor:usize,observations:Vec<Value>,receipts:Vec<Value>,pending:Option<Value>,work:u64,digest:String}
/// The host renews the total physical native grant. A child request is
/// measured only within its residual workspace, so translate it through
/// every retained outer frame rather than reporting a smaller grant.
fn lift_memory(mut blocker:Value,reserved:u64)->Value{
    for key in ["minimumMemoryBytes","requestedMemoryBytes"]{
        if let Some(bytes)=blocker[key].as_u64(){blocker[key]=json!(bytes.saturating_add(reserved));}
    }
    blocker
}
fn seal(s:&mut State)->Result<(),String>{s.digest.clear();s.digest=digest("control.paraphrase-alignment-cursor",&serde_json::to_value(&*s).map_err(|e|e.to_string())?)?;Ok(())}
fn exact_wrapper(inner:&str,outer:&str)->Result<(usize,usize,String),String>{
    let mut variants=vec![inner.to_owned()];
    if let Some(first)=inner.chars().next().filter(|ch|ch.is_ascii_alphabetic()){
        let changed=if first.is_ascii_uppercase(){first.to_ascii_lowercase()}else{first.to_ascii_uppercase()};
        variants.push(format!("{changed}{}",&inner[first.len_utf8()..]));
    }
    let mut candidates=vec![];
    for variant in variants{for(start,_)in outer.match_indices(&variant){candidates.push((start,start+variant.len(),variant.clone()));}}
    if candidates.len()!=1{return Err("E_LANGUAGE_ALIGNMENT: paraphrase requires a unique retained inner surface".into());}
    let(start,end,matched)=candidates.remove(0);
    if start==0&&end==outer.len(){return Err("E_LANGUAGE_ALIGNMENT: no new original wrapper surface".into());}
    if inner.chars().count()!=matched.chars().count(){return Err("E_LANGUAGE_ALIGNMENT: inner surface offsets changed".into());}
    Ok((start,end,matched))
}
fn shifted(value:&Value,offset:usize)->Result<Value,String>{
    let pair=value.as_array().filter(|v|v.len()==2).ok_or("E_LANGUAGE_ALIGNMENT: exact character span")?;
    let a=pair[0].as_u64().and_then(|v|usize::try_from(v).ok()).ok_or("E_LANGUAGE_ALIGNMENT: character start")?;
    let b=pair[1].as_u64().and_then(|v|usize::try_from(v).ok()).ok_or("E_LANGUAGE_ALIGNMENT: character end")?;
    if a>=b{return Err("E_LANGUAGE_ALIGNMENT: empty source span".into());}
    Ok(json!([a.checked_add(offset).ok_or("E_RESOURCE: shifted span")?,b.checked_add(offset).ok_or("E_RESOURCE: shifted span")?]))
}
fn semantic_paths(value:&Value,path:&str,out:&mut serde_json::Map<String,Value>){
    if value.as_object().is_some_and(|v|v.len()==1){
        if let Some(child)=value["$child"].as_str(){out.insert(path.into(),json!(child));return;}
        if value["$lexical"]==true{out.insert(path.into(),json!("$lexical"));return;}
        if value.get("$literal").is_some()||value.get("$extend").is_some(){return;}
    }
    match value{
        Value::Object(rows)=>for(key,row)in rows{semantic_paths(row,&format!("{path}/{}",key.replace('~',"~0").replace('/',"~1")),out);},
        Value::Array(rows)=>for(i,row)in rows.iter().enumerate(){semantic_paths(row,&format!("{path}/{i}"),out);},
        _=>{}
    }
}
fn validate_sources(pairs:&[Value])->Result<(),String>{
    let mut fit=BTreeSet::new();let mut selection=BTreeSet::new();let mut ids=BTreeSet::new();let mut fit_surfaces=BTreeSet::new();let mut selection_surfaces=BTreeSet::new();
    for row in pairs{
        if !ids.insert(text(row,"id")?.to_owned()){return Err("E_SCOPE: duplicate paraphrase observation identity".into());}
        let mut roots=BTreeSet::new();
        for field in ["sourceWork","innerSource","outerSource","confirmationSource"]{
            let value=text(row,field)?;if value.trim().is_empty()||!roots.insert(value.to_owned()){return Err("E_SCOPE: independently attributed original and confirmation sources required".into());}
        }
        let partition=text(row,"partition")?;let set=match partition{"fit"=>&mut fit,"selection"=>&mut selection,_=>return Err("E_SCOPE: fit or independent selection partition".into())};
        set.extend(roots);
        let surfaces=if partition=="fit"{&mut fit_surfaces}else{&mut selection_surfaces};surfaces.insert(text(row,"outerText")?.to_owned());
    }
    if fit.is_empty()||selection.is_empty()||!fit.is_disjoint(&selection)||!fit_surfaces.is_disjoint(&selection_surfaces){return Err("E_SCOPE: paraphrase fit and independent selection sources must be disjoint".into());}Ok(())
}
fn observation(model:&LanguageModel,pair:&Value,proof:&Value)->Result<(Value,Value),String>{
    let inner=text(pair,"innerText")?;let outer=text(pair,"outerText")?;let language=text(pair,"language")?;
    let verified=if let Some(expected)=pair.get("verifiedMeaning").filter(|v|!v.is_null()){expected}else if pair["confirmedEquivalent"]==true{&proof["meaning"]}else{return Err("E_LANGUAGE_ALIGNMENT: independently confirmed equivalent meaning required".into());};
    if proof["surfaceReplayed"]!=true||proof["meaning"]!=*verified{return Err("E_LANGUAGE_ALIGNMENT: exact inner semantic proof does not match independently confirmed outer meaning".into());}
    let receipt=&proof["sourceAlignment"];
    if receipt["schema"]!="asterion.control.acquired-source-alignment/1"||receipt["complete"]!=true||
        receipt["surfaceScope"]!="exact-original-surface"||receipt["surfaceSha256"]!=asterion_store::persistence::hash(inner.as_bytes())||receipt["modelRevision"]!=model.revision{
        return Err("E_LANGUAGE_ALIGNMENT: original source-aligned proof not available".into());
    }
    let mut body=receipt.clone();let pin=body.as_object_mut().ok_or("E_LANGUAGE_ALIGNMENT: source receipt")?.remove("digest").ok_or("E_LANGUAGE_ALIGNMENT: source receipt digest")?;
    if pin!=digest("control.acquired-source-alignment",&body)?{return Err("E_LANGUAGE_ALIGNMENT: source alignment changed".into());}
    let(start,end,matched)=exact_wrapper(inner,outer)?;
    let offset=outer[..start].chars().count();let total=outer.chars().count();
    let tree=&proof["tree"];let mut aligned=BTreeMap::new();
    for row in array(receipt,"nodes")?{if aligned.insert(text(row,"node")?.to_owned(),row).is_some(){return Err("E_LANGUAGE_ALIGNMENT: duplicate aligned proof node".into());}}
    let mut nodes=vec![];
    for node in array(tree,"nodes")?{
        let id=text(node,"id")?;let row=aligned.remove(id).ok_or("E_LANGUAGE_ALIGNMENT: original node alignment missing")?;
        if row["category"]!=node["category"]{return Err("E_LANGUAGE_ALIGNMENT: proof category changed".into());}
        let spans=array(row,"characterSpans")?.iter().map(|span|shifted(span,offset)).collect::<Result<Vec<_>,_>>()?;
        let mut features=node["features"].clone();features.as_object_mut().ok_or("E_LANGUAGE_ALIGNMENT: proof node feature map")?.remove(SEMANTIC_CORRESPONDENCE);
        let mut alignment=serde_json::Map::new();semantic_paths(&row["semanticRecipe"],"",&mut alignment);
        let mut value=json!({"id":id,"category":node["category"],"features":features,"children":node["children"],"lexeme":node["lexeme"],"spans":spans,"meaning":row["meaning"],"semanticAlignment":alignment});
        if let Some(lexeme)=node["lexeme"].as_str(){
            let lexical=&row["lexical"];
            if lexical["lexeme"]!=lexeme||lexical["meaning"]!=node["controlLexicalMeaning"]{return Err("E_LANGUAGE_ALIGNMENT: lexical semantic identity changed".into());}
            let declared=array(&model.grammar,"lexemes")?.iter().find(|r|r["id"]==lexeme).ok_or("E_LANGUAGE_ALIGNMENT: original lexical declaration")?;
            value["lemma"]=declared["lemma"].clone();value["language"]=declared["language"].clone();value["lexicalFeatures"]=node["controlLexicalForm"]["features"].clone();
            value["lexicalSpan"]=shifted(&lexical["characterSpan"],offset)?;value["lexicalMeaning"]=lexical["meaning"].clone();
        }
        nodes.push(value);
    }
    if !aligned.is_empty(){return Err("E_LANGUAGE_ALIGNMENT: unused original aligned proof".into());}
    let root=text(tree,"root")?;let inner_root=nodes.iter().find(|node|node["id"]==root).ok_or("E_LANGUAGE_ALIGNMENT: original root missing")?;
    let category=inner_root["category"].clone();let features=inner_root["features"].clone();
    let wrapper="derived-wrapper-root";
    if nodes.iter().any(|node|node["id"]==wrapper){return Err("E_LANGUAGE_ALIGNMENT: wrapper root identity collision".into());}
    nodes.push(json!({"id":wrapper,"category":category,"features":features,"children":[{"role":"inner","id":root}],"lexeme":null,"spans":[[0,total]],"meaning":verified,"semanticAlignment":{"":"inner"}}));
    let roots=["innerSource","outerSource","confirmationSource"].iter().map(|key|pair[*key].clone()).collect::<Vec<_>>();
    let row=json!({"id":pair["id"],"sourceWork":pair["sourceWork"],"sourceRoots":roots,"partition":pair["partition"],"language":language,"text":outer,"events":[],"tree":{"root":wrapper,"nodes":nodes}});
    let derivation=json!({"id":pair["id"],"innerSource":pair["innerSource"],"outerSource":pair["outerSource"],"confirmationSource":pair["confirmationSource"],
        "innerSourceAlignmentDigest":pin,"innerByteSpanInOuter":[start,end],"actualInnerSurface":matched,"caseVariant":matched!=inner,
        "outerSha256":asterion_store::persistence::hash(outer.as_bytes()),"verifiedMeaning":verified,"newWrapperDiscovered":true,"activationAuthorized":false});
    Ok((row,derivation))
}
pub(super) fn derive(q:&Value,cancel:&AtomicBool)->Result<Value,String>{
    let model=read_model(q)?;let pairs=array(q,"pairs")?;validate_sources(pairs)?;
    let binding=digest("control.paraphrase-alignment-input",&json!({"model":model.revision,"pairs":pairs}))?;
    let mut s=if let Some(cp)=q.get("checkpoint"){
        let mut s:State=serde_json::from_value(cp.clone()).map_err(|e|format!("E_CHECKPOINT: paraphrase alignment {e}"))?;let expected=s.digest.clone();seal(&mut s)?;
        if s.digest!=expected||s.schema!=SCHEMA||s.binding!=binding||s.cursor!=s.observations.len()||s.cursor!=s.receipts.len()||s.cursor>pairs.len(){return Err("E_REVISION: paraphrase alignment source changed".into());}s
    }else{State{schema:SCHEMA.into(),binding,cursor:0,observations:vec![],receipts:vec![],pending:None,work:0,digest:String::new()}};
    let budget=q["grant"]["work"].as_u64().unwrap_or(100000);let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(256<<20);let mut used=0;let mut blocker=Value::Null;
    while s.cursor<pairs.len(){
        if cancel.load(Ordering::Acquire){blocker=json!({"kind":"interrupted"});break;}
        let remaining=budget.saturating_sub(used);if remaining==0{blocker=json!({"kind":"work"});break;}
        let reserved=crate::cognition::engineering::resident_bytes(&json!(s))?.saturating_mul(4).saturating_add(crate::cognition::engineering::resident_bytes(q)?.saturating_mul(2));
        if reserved>=memory{blocker=json!({"kind":"memory","minimumMemoryBytes":reserved.saturating_add(1)});break;}
        let pair=&pairs[s.cursor];
        let mut child_grant=q.get("grant").cloned().unwrap_or_else(||json!({}));child_grant["work"]=json!(remaining);child_grant["memoryBytes"]=json!(memory-reserved);let mut request=json!({"model":q["model"],"text":pair["innerText"],"language":pair["language"],"retainAcquisitionAlignment":true,"grant":child_grant});
        if let Some(cp)=&s.pending{request["checkpoint"]=cp.clone();}
        let result=parser::parse_single(&request,cancel)?;
        let work=result["progress"]["grantWork"].as_u64().ok_or("E_LANGUAGE_INVARIANT: inner native proof work")?;
        let charged=if result["state"]!="suspended"{work.max(1)}else{work};
        used=used.checked_add(charged).filter(|used|*used<=budget).ok_or("E_RESOURCE: paraphrase proof work")?;s.work=s.work.checked_add(charged).ok_or("E_RESOURCE: paraphrase work counter")?;
        if result["state"]=="suspended"{
            s.pending=Some(result["checkpoint"].clone());
            blocker=json!({"kind":result["suspension"],"detail":result["verificationDiagnostic"],"policyBoundary":result["policyBoundary"]});
            if blocker["policyBoundary"].is_null(){
                let available=memory-reserved;
                let diagnostic=result["verificationDiagnostic"].as_str().unwrap_or("");
                if blocker["kind"]=="memory"||diagnostic.contains("memory")||diagnostic.contains("retained language state"){
                    let measured=result["progress"]["residentEstimateBytes"].as_u64().unwrap_or(available);
                    blocker["kind"]=json!("memory");blocker["minimumMemoryBytes"]=json!(reserved.saturating_add(measured.max(available.saturating_add((available/2).max(1)))));
                }else if blocker["kind"]=="primitive-grant"||diagnostic.contains("query budget"){
                    let supplied=q["grant"]["primitiveWork"].as_u64().unwrap_or(1_000_000);
                    blocker["kind"]=json!("primitive-grant");blocker["requestedPrimitiveWork"]=json!(supplied.saturating_add((supplied/2).max(1)));
                }
            }
            break;
        }
        if result["state"]!="understood"||result["interpretations"].as_array().is_none_or(|rows|rows.len()!=1){return Err("E_LANGUAGE_ALIGNMENT: independently confirmed inner utterance has no unique native source proof".into());}
        let(row,receipt)=observation(&model,pair,&result["interpretations"][0])?;
        s.observations.push(row);s.receipts.push(receipt);s.pending=None;s.cursor+=1;
    }
    let complete=s.cursor==pairs.len();let checkpoint=if complete{Value::Null}else{seal(&mut s)?;serde_json::to_value(&s).map_err(|e|e.to_string())?};
    Ok(json!({"schema":"asterion.control.paraphrase-observations/1","state":if complete{"derived"}else{"suspended"},"complete":complete,
        "observations":if complete{json!(s.observations)}else{Value::Null},"derivationReceipts":s.receipts,"checkpoint":checkpoint,"blocker":blocker,
        "progress":{"grantWork":used,"totalWork":s.work,"pairsProcessed":s.cursor},"candidateActivationAuthorized":false,"independentQualificationEstablished":false,"externalEffectsAuthorized":false}))
}

/// Carry the derived original observations directly into the existing
/// independent grammar integration gate. The host can submit confirmed
/// utterance pairs; it does not have to author parse trees or orchestrate
/// separate model-learning requests.
pub(super) fn integrate_pairs(q:&Value,cancel:&AtomicBool)->Result<Value,String>{
    if q.get("observations").is_some(){return Err("E_LANGUAGE_ALIGNMENT: choose original annotated observations or confirmed paraphrase pairs".into());}
    let model=read_model(q)?;
    let mut criteria=q["policy"].clone();
    criteria.as_object_mut().ok_or("E_LANGUAGE_ALIGNMENT: language qualification policy")?.retain(|key,_|!key.starts_with("maximum")&&key!="grammarLimits");
    let binding=digest("control.paraphrase-integration-input",&json!({"model":model.revision,"pairs":q["paraphrasePairs"],"retention":q["retention"],"criteria":criteria}))?;
    let mut state=if let Some(cp)=q.get("checkpoint"){
        let value=&cp["state"];if cp["digest"]!=digest("control.paraphrase-integration-cursor",value)?||value["schema"]!="asterion.control.paraphrase-integration-cursor/1"||value["binding"]!=binding{return Err("E_REVISION: paraphrase integration source changed".into());}
        value.clone()
    }else{json!({"schema":"asterion.control.paraphrase-integration-cursor/1","binding":binding,"phase":"derive","quanta":0})};
    state["quanta"]=json!(state["quanta"].as_u64().ok_or("E_CHECKPOINT: paraphrase integration work")?.checked_add(1).ok_or("E_RESOURCE: paraphrase integration work")?);
    let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(256<<20);
    let reserve=crate::cognition::engineering::resident_bytes(q)?.saturating_mul(2).saturating_add(crate::cognition::engineering::resident_bytes(&state)?.saturating_mul(2));
    let suspend=|state:&Value,blocker:Value|->Result<Value,String>{Ok(json!({"state":"suspended","complete":false,"objectiveComplete":false,"blocker":blocker,
        "checkpoint":{"state":state,"digest":digest("control.paraphrase-integration-cursor",state)?},"progress":{"stage":state["phase"],"quanta":state["quanta"],"childProgress":state["childProgress"]},"activationAuthorized":false,"externalEffectsAuthorized":false}))};
    if reserve>=memory{return suspend(&state,json!({"kind":"memory","minimumMemoryBytes":reserve.saturating_add(1)}));}
    let mut grant=q.get("grant").cloned().unwrap_or_else(||json!({}));grant["memoryBytes"]=json!(memory-reserve);
    if state["phase"]=="derive"{
        let mut request=json!({"model":q["model"],"pairs":q["paraphrasePairs"],"grant":grant});
        if let Some(cp)=state.get("child"){request["checkpoint"]=cp.clone();}
        let result=derive(&request,cancel)?;state["childProgress"]=result["progress"].clone();
        if result["complete"]==true{
            state["observations"]=result["observations"].clone();state["derivationReceipts"]=result["derivationReceipts"].clone();
            state.as_object_mut().ok_or("E_CHECKPOINT: paraphrase integration state")?.remove("child");state["phase"]=json!("integrate");
            return suspend(&state,Value::Null);
        }
        state["child"]=result["checkpoint"].clone();return suspend(&state,lift_memory(result["blocker"].clone(),reserve));
    }
    if state["phase"]!="integrate"{return Err("E_CHECKPOINT: paraphrase integration stage".into());}
    let mut request=json!({"model":q["model"],"observations":state["observations"],"retention":q["retention"],"policy":q["policy"],"grant":grant});
    if let Some(cp)=state.get("child"){request["checkpoint"]=cp.clone();}
    let mut result=integration::integrate(&request,cancel)?;
    if result["complete"]==true{
        result["automaticallyDerivedAnnotations"]=json!(true);result["paraphraseDerivationReceipts"]=state["derivationReceipts"].clone();return Ok(result);
    }
    state["childProgress"]=result["progress"].clone();state["child"]=result["checkpoint"].clone();suspend(&state,lift_memory(result["blocker"].clone(),reserve))
}
