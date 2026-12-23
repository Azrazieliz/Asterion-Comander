//! Renewable original-source ingestion and independent semantic selection.
//! Grammar and semantic induction retain node/rule cursors and exact learned
//! structures. A primitive failure retries only the uncommitted transition.
use super::*;

#[derive(Clone,Debug,Serialize,Deserialize)]
#[serde(rename_all="camelCase")]
struct State {
    schema:String,input_digest:String,phase:String,
    source_cursor:usize,byte_offset:usize,sentence_ordinal:usize,document_open:bool,
    // Source policy is pinned with the cursor, not inferred from the
    // currently installed code when an older exact import resumes.
    #[serde(default,skip_serializing_if="is_false")]
    english_relational_default:bool,
    #[serde(default,skip_serializing_if="is_false")]
    source_aligned_replay:bool,
    observations:Value,source_documents:Vec<Value>,unresolved_alignments:Vec<Value>,
    acquisition:Option<Value>,selection_cursor:usize,selection_checkpoint:Option<Value>,selection:Vec<Value>,
    source_observations:usize,induction_attempts:u64,total_work:u64,state_digest:String,
    #[serde(default)] grammar_fit:Option<asterion_store::native_program::linguistic_acquisition::GrammarFit>,
    #[serde(default)] meaning_fit:Option<acquisition::MeaningFit>,
    #[serde(default)] native_fit:Option<Value>,
    #[serde(default)] native_work:u64,
    #[serde(default)] committed_induction_steps:u64,
    #[serde(default)] native_admission:Value,
}
fn is_false(value:&bool)->bool{!*value}
// A resident estimate must not allocate another serialized copy of the
// very corpus it is trying to admit. Count the same wire bytes in place.
fn bytes<T:Serialize>(value:&T)->Result<u64,String>{
    #[derive(Default)] struct Counter(u64);
    impl std::io::Write for Counter{
        fn write(&mut self,chunk:&[u8])->std::io::Result<usize>{self.0=self.0.saturating_add(chunk.len()as u64);Ok(chunk.len())}
        fn flush(&mut self)->std::io::Result<()>{Ok(())}
    }
    let mut counter=Counter::default();
    serde_json::to_writer(&mut counter,value).map_err(|e|e.to_string())?;
    Ok(counter.0.saturating_mul(4).saturating_add(256))
}
// Transfer the retained aligned rows into the canonical checkpoint rather
// than create a second DOM for them. Verification borrows them back after
// hashing; publication moves them into the response. Both encode the same
// normalized /1 checkpoint, including the original empty digest field.
fn seal(state:&mut State,retain_rows:bool)->Result<Value,String>{
    state.state_digest.clear();
    let mut encoded={
        let rows=std::mem::replace(&mut state.observations,Value::Null);
        // Keep the large rows out of serialization only while forming the
        // small checkpoint skeleton. Restore before making the exact digest.
        let skeleton=serde_json::to_value(&*state).map_err(|e|e.to_string());
        state.observations=rows;
        skeleton?
    };
    encoded["observations"]=std::mem::replace(&mut state.observations,Value::Null);
    let sealed=digest("control-language-learning-checkpoint",&encoded);
    if retain_rows||sealed.is_err(){state.observations=encoded["observations"].take();}
    state.state_digest=sealed?;
    encoded["stateDigest"]=json!(state.state_digest);
    Ok(encoded)
}
fn charge(state:&mut State,consumed:&mut u64,work:u64)->Result<(),String>{state.total_work=state.total_work.checked_add(work).ok_or("E_LANGUAGE_RESOURCE: learning progress overflow")?;*consumed=consumed.checked_add(work).ok_or("E_LANGUAGE_RESOURCE: learning grant overflow")?;Ok(())}
fn physical(error:&str)->bool{["E_RESOURCE","E_BUDGET","E_LIMIT","E_CANCELLED"].iter().any(|prefix|error.starts_with(prefix))}

pub(super) fn learn(request:&Value,cancel:&AtomicBool)->Result<Value,String>{
    learn_with_checkpoint(request,request.get("checkpoint").cloned(),cancel,false)
}
pub(super) fn learn_source_aligned(request:&Value,cancel:&AtomicBool)->Result<Value,String>{
    learn_with_checkpoint(request,request.get("checkpoint").cloned(),cancel,true)
}
pub(super) fn learn_owned(mut request:Value,cancel:&AtomicBool)->Result<Value,String>{
    let checkpoint=request.as_object_mut().ok_or("E_LANGUAGE_INPUT: corpus learning request")?.remove("checkpoint");
    learn_with_checkpoint(&request,checkpoint,cancel,false)
}
fn learn_with_checkpoint(request:&Value,checkpoint:Option<Value>,cancel:&AtomicBool,source_aligned_replay:bool)->Result<Value,String>{
    let documents=request.get("documents");let observations=request.get("observations");
    if documents.is_some()==observations.is_some(){return Err("E_LANGUAGE_INPUT: exactly one original documents or aligned observations sequence".into());}
    let sources=documents.or(observations).and_then(Value::as_array).ok_or("E_LANGUAGE_INPUT: source sequence")?;
    // Trusted admission maxima may be enlarged while a fit is pending. Source
    // identities, partition requirements, fit choices and acceptance criteria
    // remain pinned; physical maxima are not a lifetime capability ceiling.
    let mut criteria=request["policy"].clone();let fields=criteria.as_object_mut().ok_or("E_LANGUAGE_INPUT: acquisition policy")?;
    fields.retain(|key,_|!key.starts_with("maximum")&&key!="grammarLimits");
    let absent=Value::Null;
    let identity=asterion_store::operative::digest_borrowed_object("control-language-learning-input",
        &[("documents",documents.unwrap_or(&absent)),("observations",observations.unwrap_or(&absent)),("criteria",&criteria)]).map_err(|e|e.to_string())?;
    let mut state=if let Some(value)=checkpoint{
        let mut state:State=serde_json::from_value(value).map_err(|e|format!("E_LANGUAGE_LEARNING_CHECKPOINT: {e}"))?;
        if !state.observations.is_array()||state.schema!="asterion.control.language.learn/1"||state.input_digest!=identity||state.source_aligned_replay!=source_aligned_replay{return Err("E_LANGUAGE_LEARNING_CHECKPOINT: changed original sources or acceptance criteria".into());}
        let expected=state.state_digest.clone();seal(&mut state,true)?;if expected!=state.state_digest{return Err("E_LANGUAGE_LEARNING_CHECKPOINT: corrupted serialized computation".into());}state
    }else{State{schema:"asterion.control.language.learn/1".into(),input_digest:identity,phase:"sources".into(),source_cursor:0,byte_offset:0,sentence_ordinal:0,document_open:false,
        english_relational_default:documents.is_some(),source_aligned_replay,
        observations:Value::Array(Vec::new()),source_documents:Vec::new(),unresolved_alignments:Vec::new(),acquisition:None,selection_cursor:0,selection_checkpoint:None,selection:Vec::new(),
        source_observations:0,induction_attempts:0,total_work:0,state_digest:String::new(),grammar_fit:None,meaning_fit:None,native_fit:None,native_work:0,committed_induction_steps:0,native_admission:Value::Null}};
    let checkpoint_after_sources=request["grant"].get("checkpointAfterSources").map(|v|v.as_bool().ok_or("E_LANGUAGE_INPUT: checkpointAfterSources must be boolean")).transpose()?.unwrap_or(false);
    let work=request["grant"]["work"].as_u64().unwrap_or(100000);let memory=request["grant"]["memoryBytes"].as_u64().unwrap_or(64<<20);
    let mut resident=bytes(&state)?.saturating_add(bytes(sources)?).saturating_add(65536);let mut consumed=0u64;let mut suspension=None;let mut diagnostic=None;
    if resident>memory{suspension=Some("memory");}
    while suspension.is_none()&&state.phase!="done"{
        if cancel.load(Ordering::Acquire){suspension=Some("cancelled");break;}
        if consumed>=work{suspension=Some("work");break;}
        match state.phase.as_str(){
            "sources"=>{
                if state.source_cursor>=sources.len(){
                    state.phase="induction".into();
                    // A host may persist all aligned originals before the
                    // first large grammar allocation. Renewal continues
                    // from this exact phase; no fit or selection is skipped.
                    if checkpoint_after_sources{suspension=Some("source-checkpoint");break;}
                    continue;
                }
                let source=&sources[state.source_cursor];
                if documents.is_none(){
                    let extra=bytes(source)?;if resident.saturating_add(extra)>memory{suspension=Some("memory");break;}
                    state.observations.as_array_mut().unwrap().push(source.clone());state.source_observations+=1;state.source_cursor+=1;resident+=extra;charge(&mut state,&mut consumed,1)?;continue;
                }
                let original=text(source,"text")?;
                if !state.document_open{
                    let actual=asterion_store::persistence::hash(original.as_bytes());
                    if text(source,"sourceSha256")?!=actual{return Err("E_LANGUAGE_EVIDENCE: original corpus bytes differ from pinned source digest".into());}
                    if !matches!(text(source,"partition")?,"fit"|"selection"){return Err("E_LANGUAGE_EVIDENCE: original corpus partition".into());}
                    let mut record=json!({"id":source["id"],"sourceSha256":actual,"sourceWork":source["sourceWork"],"partition":source["partition"],"acceptedSentences":0,"rejectedSentences":0});
                    if (state.english_relational_default&&source["language"]=="en")||source["constructionProfile"]=="relational-adjacent-attachments-v2"{
                        record["constructionProfile"]=json!(corpus::construction_profile(source,true));
                    }
                    let extra=bytes(&record)?;if resident.saturating_add(extra)>memory{suspension=Some("memory");break;}
                    state.source_documents.push(record);state.document_open=true;resident+=extra;charge(&mut state,&mut consumed,1)?;continue;
                }
                if state.byte_offset>=original.len(){state.source_cursor+=1;state.byte_offset=0;state.sentence_ordinal=0;state.document_open=false;charge(&mut state,&mut consumed,1)?;continue;}
                let remaining=original.get(state.byte_offset..).ok_or("E_LANGUAGE_LEARNING_CHECKPOINT: source character boundary")?;
                let (block,length)=corpus::source_block(remaining,source,state.english_relational_default);
                let next=state.byte_offset+length;
                if block.trim().is_empty(){state.byte_offset=next;charge(&mut state,&mut consumed,1)?;continue;}
                let imported=corpus::sentence(block,source,state.sentence_ordinal,state.english_relational_default);
                let entry=match imported{Ok(row)=>Ok(row),Err(reason)=>Err(json!({"document":source["id"],"sentenceOrdinal":state.sentence_ordinal,"reason":reason,
                    "originalBlockSha256":asterion_store::persistence::hash(block.as_bytes()),"retainedSourceSha256":source["sourceSha256"]}))};
                let extra=bytes(match &entry{Ok(row)|Err(row)=>row})?;if resident.saturating_add(extra)>memory{suspension=Some("memory");break;}
                let record=state.source_documents.last_mut().ok_or("E_LANGUAGE_LEARNING_CHECKPOINT: source receipt")?;
                match entry{Ok(row)=>{record["acceptedSentences"]=json!(record["acceptedSentences"].as_u64().unwrap_or(0)+1);state.observations.as_array_mut().unwrap().push(row);state.source_observations+=1;},
                    Err(row)=>{record["rejectedSentences"]=json!(record["rejectedSentences"].as_u64().unwrap_or(0)+1);state.unresolved_alignments.push(row);}}
                state.byte_offset=next;state.sentence_ordinal+=1;resident+=extra;charge(&mut state,&mut consumed,1)?;
            },
            "induction"=>{
                let limits=request.get("limits").map(|v|serde_json::from_value::<Limits>(v.clone())).transpose().map_err(|e|e.to_string())?.unwrap_or_default();
                let primitive=request["grant"]["primitiveWork"].as_u64().unwrap_or(limits.work);
                let available=memory.saturating_sub(resident);
                let mut numerical=asterion_store::owned_inference::Budget::new(available,primitive);
                let rows=&state.observations;
                if state.grammar_fit.is_none(){
                    state.induction_attempts=state.induction_attempts.checked_add(1).ok_or("E_LANGUAGE_RESOURCE: induction attempt receipt")?;
                    use asterion_store::native_program::linguistic_acquisition::GrammarFit;
                    let started=if state.source_aligned_replay{GrammarFit::start_source_aligned(rows,&request["policy"],&mut numerical,cancel)}
                        else{GrammarFit::start(rows,&request["policy"],&mut numerical,cancel)};
                    match started{
                        Ok(fit)=>state.grammar_fit=Some(fit),
                        Err(error)=>{let error=error.to_string();if physical(&error){state.native_work=state.native_work.saturating_add(numerical.work);diagnostic=Some(error);suspension=Some("induction-resource");break;}return Err(error);}
                    }
                }
                let fit=state.grammar_fit.as_mut().unwrap();let before=fit.total_steps;
                let advanced=fit.advance(rows,&request["policy"],work-consumed,&mut numerical,cancel);
                let used=fit.total_steps-before;
                state.committed_induction_steps=state.committed_induction_steps.checked_add(used).ok_or("E_LANGUAGE_RESOURCE: induction progress overflow")?;
                state.native_work=state.native_work.checked_add(numerical.work).ok_or("E_LANGUAGE_RESOURCE: native work count")?;
                state.native_admission=json!({"work":primitive,"memoryBytes":available,"observedWork":numerical.work,"totalObservedWork":state.native_work,
                    "peakWorkspaceBytes":numerical.peak_bytes,"retainedEstimateBytes":resident,"source":"renewable native fitting grant"});
                charge(&mut state,&mut consumed,used)?;
                resident=bytes(&state)?.saturating_add(bytes(sources)?).saturating_add(65536);
                if let Err(error)=advanced{let error=error.to_string();if physical(&error){diagnostic=Some(error);suspension=Some("induction-resource");break;}return Err(error);}
                if state.grammar_fit.as_ref().unwrap().phase=="done"{
                    state.native_fit=Some(state.grammar_fit.as_ref().unwrap().result(&request["policy"]).map_err(|e|e.to_string())?);
                    state.grammar_fit=None;state.meaning_fit=Some(acquisition::MeaningFit::default());state.phase="semantics".into();
                    resident=bytes(&state)?.saturating_add(bytes(sources)?).saturating_add(65536);
                }
            },
            "semantics"=>{
                let meaning=state.meaning_fit.as_ref().ok_or("E_LANGUAGE_LEARNING_CHECKPOINT: semantic fit state")?;
                let fitted=state.native_fit.as_ref().ok_or("E_LANGUAGE_LEARNING_CHECKPOINT: native grammar")?;
                if !meaning.complete(state.observations.as_array().unwrap().len()){
                    let delta=meaning.prepare_step(state.observations.as_array().unwrap(),&fitted["grammar"],cancel)?;
                    let required=resident.saturating_add(delta.growth(meaning)?);
                    if required.saturating_add(delta.staging_bytes()?)>memory{suspension=Some("memory");break;}
                    if cancel.load(Ordering::Acquire){suspension=Some("cancelled");break;}
                    state.meaning_fit.as_mut().unwrap().apply_step(delta);
                    resident=required;charge(&mut state,&mut consumed,1)?;continue;
                }
                let model=meaning.clone().finish(state.observations.as_array().unwrap(),fitted["grammar"].clone())?;
                let fit=json!({"evaluateSemanticSelection":false});
                let mut acquired=acquisition::complete_acquisition_rows(&fit,state.observations.as_array().unwrap(),fitted,model,cancel)?;acquired["nativeAdmission"]=state.native_admission.clone();
                let selection=state.observations.as_array().unwrap().iter().filter(|row|row["partition"]=="selection").cloned().collect::<Vec<_>>();
                let next=resident.saturating_sub(bytes(&state.observations)?).saturating_sub(bytes(meaning)?).saturating_sub(bytes(fitted)?).saturating_add(bytes(&selection)?).saturating_add(bytes(&acquired)?);
                if next>memory{suspension=Some("memory");break;}
                state.observations=Value::Array(selection);state.acquisition=Some(acquired);state.meaning_fit=None;state.native_fit=None;state.phase="selection".into();resident=next;
                charge(&mut state,&mut consumed,1)?;
            },
            "selection"=>{
                if state.selection_cursor>=state.observations.as_array().unwrap().len(){state.phase="done".into();continue;}
                let row=&state.observations[state.selection_cursor];
                let expected=acquisition::selection_target(row)?;
                let acquired=state.acquisition.as_ref().ok_or("E_LANGUAGE_LEARNING_CHECKPOINT: fitted model")?;
                let mut parse_request=json!({"model":acquired["model"],"text":row["text"],"language":row["language"],"grant":{"work":work-consumed,"memoryBytes":memory.saturating_sub(resident)}});
                if let Some(primitive_work)=request["grant"].get("primitiveWork"){parse_request["grant"]["primitiveWork"]=primitive_work.clone();}
                if let Some(limits)=request.get("limits"){parse_request["limits"]=limits.clone();}
                if let Some(checkpoint)=&state.selection_checkpoint{parse_request["checkpoint"]=checkpoint.clone();}
                let parsed=super::parse(&parse_request,cancel)?;let used=parsed["progress"]["grantWork"].as_u64().ok_or("E_LANGUAGE_LEARNING: selection progress receipt")?;
                let previous=state.selection_checkpoint.as_ref().map(bytes).transpose()?.unwrap_or(0);
                if parsed["state"]=="suspended"{
                    let checkpoint=parsed.get("checkpoint").filter(|v|!v.is_null()).cloned().ok_or("E_LANGUAGE_LEARNING: selection suspension lost continuation")?;
                    resident=resident.saturating_sub(previous).saturating_add(bytes(&checkpoint)?);state.selection_checkpoint=Some(checkpoint);
                    diagnostic=parsed.get("verificationDiagnostic").and_then(Value::as_str).map(str::to_owned);
                    // The child chart can refuse memory or acknowledge cancellation
                    // without a separate verification diagnostic. Preserve those
                    // exact stops; a primitive renewal cannot resolve either.
                    suspension=Some(match parsed["suspension"].as_str(){
                        Some("work")=>"work",Some("memory")=>"memory",Some("cancelled")=>"cancelled",
                        _=>"selection-resource",
                    });
                    charge(&mut state,&mut consumed,used)?;break;
                }
                let result=json!({"observation":row["id"],"sourceWork":row["sourceWork"],"exact":parsed["state"]=="understood"&&parsed["interpretations"][0]["meaning"]==*expected,"result":parsed});
                resident=resident.saturating_sub(previous).saturating_add(bytes(&result)?);state.selection_checkpoint=None;state.selection.push(result);state.selection_cursor+=1;charge(&mut state,&mut consumed,used)?;
            },
            _=>return Err("E_LANGUAGE_LEARNING_CHECKPOINT: unsupported acquisition stage".into()),
        }
    }
    let complete=state.phase=="done";let acquired=state.acquisition.as_ref();let surface_state=acquired.map(|v|v["surfaceSelectionState"].clone()).unwrap_or(Value::Null);
    let semantic_exact=complete&&!state.selection.is_empty()&&state.selection.iter().all(|row|row["exact"]==true);
    let status=if !complete{"suspended"}else if surface_state=="fitted"&&semantic_exact{"fitted"}else{"unresolved"};
    let progress=json!({"grantWork":consumed,"totalWork":state.total_work,"sourceCursor":state.source_cursor,"sourceByteOffset":state.byte_offset,
        "importedObservations":state.source_observations,"selectionCursor":state.selection_cursor,"inductionAttempts":state.induction_attempts,"committedInductionSteps":state.committed_induction_steps,"grammarPhase":state.grammar_fit.as_ref().map(|fit|fit.phase.clone()),"residentEstimateBytes":resident});
    let model=if complete{acquired.map(|v|v["model"].clone()).unwrap_or(Value::Null)}else{Value::Null};
    let surface=if complete{acquired.map(|v|v["surfaceSelection"].clone()).unwrap_or(Value::Null)}else{Value::Null};
    let checkpoint=if complete{Value::Null}else{seal(&mut state,false)?};
    let admission_reason=match suspension{Some("induction-resource"|"selection-resource")=>Some(if diagnostic.as_deref().is_some_and(|error|error.contains("memory")){"memory"}else if diagnostic.as_deref().is_some_and(|error|error.starts_with("E_CANCELLED")){"cancelled"}else{"primitive-grant"}),_=>suspension};
    let mut result=json!({"state":status,"phase":state.phase,"model":model,"progress":progress,"suspension":suspension,"reason":admission_reason,"diagnostic":diagnostic,"policyBoundary":policy_boundary(diagnostic.as_deref()),
        "surfaceSelectionState":surface_state,"surfaceSelection":surface,"semanticSelection":state.selection,"semanticSelectionExact":semantic_exact,
        "sourceDocuments":state.source_documents,"unresolvedAlignments":state.unresolved_alignments,
        "selectionParametersUpdated":false,"generalLanguageQualified":false,"worldFactsAsserted":false,"rawTextUnderstood":false,
        "inductionBoundary":{"atomic":false,"internalInductionCheckpoint":true,"semanticInductionCheckpoint":true,"minimumCommitUnit":"one aligned node, rule, or independent surface comparison","resourceFailureRetainsPriorSourceWork":true,"nativeAdmission":state.native_admission,
            "committedInductionSteps":state.committed_induction_steps,"nativeWork":state.native_work,"workAccounting":"source, grammar-node, semantic-node and selection transitions; native primitive work separately accounted"},
        "checkpointAuthority":"host-owned durable cognition; digest detects corruption, not an authorization signature"});
    result["checkpoint"]=checkpoint;
    Ok(result)
}
