//! Independent whole-intelligence behavior qualification. Input observations
//! and expected outcomes originate in exact separately selected original
//! source records. The candidate must not invent its own acceptance labels.
//! Run actual native behavior through the normal pure executors, export
//! actual outcome projections, and compare old/new observations against the
//! frozen source oracle rather than trusting a producer's pass claim.
use serde_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet};
use std::sync::atomic::{AtomicBool,Ordering};
type R<T>=Result<T,String>;
const SUITE:&str="asterion.control.independent-whole-intelligence-suite/1";
fn sha(s:&str)->String{asterion_store::persistence::hash(s.as_bytes())}
fn st<'a>(v:&'a Value,k:&str)->R<&'a str>{v[k].as_str().filter(|s|!s.is_empty()).ok_or_else(||format!("E_TYPE: independent intelligence suite {k}"))}
fn seal(v:&Value)->Value{json!({"body":v,"digest":sha(&v.to_string())})}
fn exact<'a>(v:&'a Value,schema:&str)->R<&'a Value>{
    let b=&v["body"];
    if b["schema"]!=schema||v["digest"]!=sha(&b.to_string())||b["externalEffectsAuthorized"]!=false{return Err("E_INTEGRITY: exact independent intelligence suite record required".into());}Ok(b)
}
fn stop(c:&AtomicBool)->R<()>{if c.load(Ordering::Acquire){Err("E_CANCELLED: independent intelligence suite".into())}else{Ok(())}}
fn esc(s:&str)->String{s.replace('~',"~0").replace('/',"~1")}
/// This is the actual isolated runtime boundary, not a subject-matter
/// restriction: no request may dispatch a real host action or mutate state.
fn domain(op:&str)->Option<&'static str>{
    match op{
        "cognition.interact"=>Some("conversation"),
        "cognition.vision.original_scene_motion"|"cognition.vision.original_connected_photo_scene"|
        "cognition.vision.document_layout"|"cognition.vision.document_diagram_topology"|
        "cognition.vision.document_visual_panels"|"cognition.vision.resolve_source_objective"|
        "cognition.vision.original_source_stereo_depth"|"cognition.vision.original_source_visibility_context"|
        "cognition.vision.original_source_articulated_part_context"|"cognition.vision.original_audiovisual_source_context"|
        "cognition.vision.autonomous_scene_events"|"cognition.vision.autonomous_scene_continuity"|
        "cognition.vision.original_highres_video_context"|"cognition.vision.table.reconstruct"|
        "cognition.vision.objective_relevance"|"cognition.vision.temporal.compare"=>Some("perception"),
        "cognition.engineering.repository.objective_repair"|"cognition.engineering.mechanism.invent"|
        "cognition.engineering.mechanism.compose"|"cognition.engineering.analyze"|
        "cognition.engineering.project.solve_original_goal"|"cognition.engineering.project.construct_ordinary_source"|
        "cognition.engineering.project.invent_source_system"|"cognition.engineering.repository.extend_with_algorithm"|
        "cognition.program.run"|"cognition.reverse.inspect"|"cognition.reverse.compare"=>Some("software-engineering"),
        "cognition.integration.native_skill.start"|"cognition.integration.hybrid_workflow.discover_objective"|
        "cognition.integration.hybrid_workflow.explanatory_research"|
        "cognition.integration.hybrid_workflow.reconcile_original_evidence"|
        "cognition.integration.hybrid_workflow.revise_knowledge"=>Some("native-workflow"),
        _=>None
    }
}
#[derive(Clone)]
struct Original{source:Value,path:String,record:Value}
fn collect(v:&Value,path:&str,source:&Value,out:&mut Vec<Original>,depth:u8,c:&AtomicBool)->R<()>{
    stop(c)?;if depth>10||out.len()>512{return Err("E_RESOURCE: original behavior suite case collection extent".into());}
    if v["caseId"].is_string()&&(v["request"].is_object()||v["turns"].is_array()||v["assertions"].is_array()){
        out.push(Original{source:source.clone(),path:path.into(),record:v.clone()});return Ok(());
    }
    if let Some(m)=v.as_object(){for(k,v)in m{if v.is_array()||v.is_object(){collect(v,&format!("{path}/{}",esc(k)),source,out,depth+1,c)?;}}}
    if let Some(a)=v.as_array(){for(i,v)in a.iter().enumerate(){if v.is_object()||v.is_array(){collect(v,&format!("{path}/{i}"),source,out,depth+1,c)?;}}}
    Ok(())
}
fn orig(q:&Value,c:&AtomicBool)->R<Vec<Original>>{
    let mut out=Vec::new();let mut seen=BTreeSet::new();
    for r in q["sourceObservations"].as_array().into_iter().flatten(){
        let id=st(r,"sourceId")?;let raw=st(r,"sourceJson")?;let digest=st(r,"sourceSha256")?;let scope=st(r,"sourceScopeDigest")?;
        if !seen.insert(id)||sha(raw)!=digest||scope.len()!=64||raw.len()>2*1024*1024||r["originalSourceSelected"]!=true||
            r["externalEffectsAuthorized"]!=false{return Err("E_SCOPE: exact separately selected original behavior suite source".into());}
        let doc:Value=serde_json::from_str(raw).map_err(|_|"E_TYPE: original structured behavior suite evidence")?;
        let source=json!({"sourceId":id,"sourceKind":r["sourceKind"],"sourceSha256":digest,"sourceScopeDigest":scope,
            "providerReportedOnly":r["providerReportedOnly"]==true||r["sourceKind"]=="reviewed-partner-outcome-observation"});
        if let Some(p)=r.get("selectedPointers"){
            for path in p.as_array().ok_or("E_SCOPE: exact original selected behavior suite source fields")?{
                let p=path.as_str().ok_or("E_TYPE: original behavior suite source pointer")?;
                collect(doc.pointer(p).ok_or("E_SCOPE: selected original behavior source field missing")?,p,&source,&mut out,0,c)?;
            }
        }else{collect(&doc,"",&source,&mut out,0,c)?;}
    }
    Ok(out)
}
fn witness(o:&Original,field:&str,v:&Value)->Value{json!({"source":o.source,"originalPointer":format!("{}/{}",o.path,esc(field)),
    "originalRecordSha256":sha(&o.record.to_string()),"originalFieldSha256":sha(&v.to_string())})}
pub(super) fn assertion(a:&Value)->R<bool>{
    let ptr=st(a,"outputPointer")?;let comparator=st(a,"comparison")?;
    if !ptr.starts_with('/')||ptr.len()>512{return Err("E_TYPE: exact original behavior output pointer".into());}
    match comparator{
        "equals"|"not-equals"|"contains"=>if a.get("expected").is_none(){return Err("E_EVIDENCE: original authored behavior expectation absent".into());},
        "any-of"|"contains-all"|"set-equals"=>if !a["expected"].as_array().is_some_and(|v|!v.is_empty()&&v.len()<=256){return Err("E_EVIDENCE: original authored behavior expected set absent".into());},
        "numeric-range"=>if !a["minimum"].as_f64().zip(a["maximum"].as_f64()).is_some_and(|(lo,hi)|lo.is_finite()&&hi.is_finite()&&lo<=hi){return Err("E_EVIDENCE: original authored numeric tolerance absent".into());},
        _=>return Err("E_TYPE: unsupported original behavior comparator".into())
    }
    // A successful host status, empty response or self-declared pass is
    // never enough to qualify a capability.
    let substantive=!ptr.split('/').any(|p|matches!(p,"state"|"status"|"complete"|"objectiveComplete"|"passed"|"externalEffectsAuthorized"|"publicationAuthorized"|"activationAuthorized"));
    Ok(substantive)
}
pub(super) fn original_request(v:&Value)->R<(&'static str,Value)>{
    if let Some(turns)=v["turns"].as_array(){
        if turns.is_empty()||turns.len()>16||turns.iter().any(|t|!t["text"].as_str().is_some_and(|t|!t.trim().is_empty()&&t.len()<=8192)){
            return Err("E_TYPE: original independently authored multi-turn behavior input".into());
        }
        // Only text and language belong to the independently authored
        // ordinary interaction. No host capabilities, prior answer, model,
        // external source authority or continuation is supplied by the case.
        let turns=turns.iter().map(|t|json!({"text":t["text"],"language":t["language"].as_str().unwrap_or("en")})).collect::<Vec<_>>();
        return Ok(("conversation",json!({"operation":"cognition.interact","turns":turns})));
    }
    let req=&v["request"];let op=st(req,"operation")?;
    let domain=domain(op).ok_or("E_SCOPE: original assessment operation has no isolated pure native executor")?;
    if req.get("checkpoint").is_some()||req.get("grant").is_some()||req.get("requestId").is_some()||
        req["externalEffectsAuthorized"]==true||req["publicationAuthorized"]==true||req["productionKernelActivationAuthorized"]==true{
        return Err("E_SCOPE: original behavior case cannot supply execution authority or continuation".into());
    }
    if op=="cognition.interact"{
        let text=st(req,"text")?;if text.len()>8192{return Err("E_RESOURCE: original ordinary behavior input extent".into());}
        return Ok((domain,json!({"operation":op,"turns":[{"text":text,"language":req["language"].as_str().unwrap_or("en")}]})));
    }
    Ok((domain,req.clone()))
}
pub(super) fn prepare(q:&Value,c:&AtomicBool)->R<Value>{
    stop(c)?;let objective=st(q,"objective")?;
    let rows=orig(q,c)?;
    let inputs:BTreeSet<_>=q["originalInputSourceIds"].as_array().into_iter().flatten().filter_map(Value::as_str).collect();
    let oracles:BTreeSet<_>=q["independentOracleSourceIds"].as_array().into_iter().flatten().filter_map(Value::as_str).collect();
    let construction:BTreeSet<_>=q["candidateConstructionSourceIds"].as_array().into_iter().flatten().filter_map(Value::as_str).collect();
    let construction_pins:BTreeSet<_>=q["candidateConstructionSourceSha256"].as_array().into_iter().flatten().filter_map(Value::as_str).collect();
    if inputs.is_empty()||oracles.is_empty()||!inputs.is_disjoint(&oracles)||!oracles.is_disjoint(&construction)||
        q["independentOracleAuthorshipAndScopeReviewed"]!=true{return Err("E_SCOPE: separately selected independent original expected behavior sources required".into());}
    let mut by_input=BTreeMap::new();let mut by_oracle=BTreeMap::new();let mut unresolved=Vec::new();let mut input_pins=BTreeSet::new();
    for row in &rows{
        let id=st(&row.source,"sourceId")?;let case=st(&row.record,"caseId")?;
        if inputs.contains(id)&&(row.record["request"].is_object()||row.record["turns"].is_array()){
            input_pins.insert(st(&row.source,"sourceSha256")?);
            if by_input.insert(case,row).is_some(){return Err("E_SCOPE: ambiguous original behavior case input identity".into());}
        }
        if oracles.contains(id)&&row.record["assertions"].is_array(){
            if row.source["providerReportedOnly"]==true||construction_pins.contains(st(&row.source,"sourceSha256")?){
                return Err("E_SCOPE: provider claim or candidate construction evidence is not an independent original outcome oracle".into());
            }
            if by_oracle.insert(case,row).is_some(){return Err("E_SCOPE: ambiguous independent original behavior expected record identity".into());}
        }
    }
    let complete=q["candidateConstructionProvenanceComplete"]==true||
        (construction.is_empty()&&construction_pins.is_empty()&&q.get("candidateConstructionProvenanceComplete").is_none());
    let mut cases=Vec::new();let mut domains=BTreeSet::new();let mut original_case_sources=BTreeSet::new();
    for(id,input)in by_input{
        stop(c)?;
        let Some(oracle)=by_oracle.get(id)else{unresolved.push(json!({"caseId":id,"missing":"independent original authored behavior outcome",
            "expectedAnswerInvented":false,"actualOriginalInputWitness":witness(input,if input.record["turns"].is_array(){"turns"}else{"request"},
                if input.record["turns"].is_array(){&input.record["turns"]}else{&input.record["request"]})}));continue;};
        if input_pins.contains(st(&oracle.source,"sourceSha256")?){return Err("E_SCOPE: independent outcome source duplicates original input body".into());}
        let (domain,request)=match original_request(&input.record){
            Ok(x)=>x,Err(e)=>{unresolved.push(json!({"caseId":id,"missing":"isolated actual native capability or exact input","detail":e}));continue;}
        };
        let asserts=oracle.record["assertions"].as_array().filter(|a|!a.is_empty()&&a.len()<=64).ok_or("E_EVIDENCE: original independent outcome assertions")?;
        let mut substantive=false;let mut pins=BTreeSet::new();
        for x in asserts{let sufficient=assertion(x)?;substantive|=sufficient;
            if !pins.insert(sha(&x.to_string())){return Err("E_EVIDENCE: duplicate original behavior assertion".into());}}
        if !substantive{unresolved.push(json!({"caseId":id,"missing":"independently authored substantive outcome beyond status or self-claimed success"}));continue;}
        let expected=oracle.record["assertions"].clone();let input_key=if input.record["turns"].is_array(){"turns"}else{"request"};
        let input_is_fresh=!construction.contains(st(&input.source,"sourceId")?)&&!construction_pins.contains(st(&input.source,"sourceSha256")?);
        let mut case=json!({"caseId":id,"domain":domain,"originalCaseObjective":input.record["objective"],
            "request":request,"independentAssertions":expected,"originalInputWitness":witness(input,input_key,&input.record[input_key]),
            "independentOriginalOracleWitness":witness(oracle,"assertions",&oracle.record["assertions"]),
            "reportedOriginalFailureObservationDigest":input.record["originalFailureObservationDigest"],
            "originalFailureProvenanceRequiresHostAuthentication":true,
            "originalInputSourceDisjointFromCandidateConstruction":input_is_fresh,
            "originalOracleSourceDisjointFromCandidateConstruction":true,"freshIndependentCase":complete&&input_is_fresh,
            "candidateAuthoredAcceptance":false,"externalEffectsAuthorized":false});
        case["caseDigest"]=json!(sha(&case.to_string()));cases.push(case);
        domains.insert(domain);original_case_sources.insert(st(&oracle.source,"sourceId")?);
        if cases.len()>128{return Err("E_RESOURCE: bounded independent whole intelligence behavior suite".into());}
    }
    let required=["conversation","perception","software-engineering","native-workflow"];
    let fresh_domains=cases.iter().filter(|r|r["freshIndependentCase"]==true)
        .filter_map(|r|r["domain"].as_str()).collect::<BTreeSet<_>>();
    let missing_fresh_domains=required.iter().filter(|d|!fresh_domains.contains(**d)).map(|d|json!({"domain":d,"missing":"fresh original input outside candidate construction"})).collect::<Vec<_>>();
    let missing_domains=required.iter().filter(|d|!domains.contains(**d)).map(|d|json!({"domain":d,"missing":"original independent authored behavior inputs and observed outcomes"})).collect::<Vec<_>>();
    let b=json!({"schema":SUITE,"originalObjective":objective,"cases":cases,"coveredDomains":domains,
        "distinctIndependentOracleSources":original_case_sources,"missingOriginalOutcomeEvidence":unresolved,
        "missingDomains":missing_domains,"freshInputDomains":fresh_domains,"missingFreshInputDomains":missing_fresh_domains,"independentOracleAuthorshipReviewed":true,
        "candidateConstructionSourcesExcludedFromIndependentOracle":true,"candidateConstructionProvenanceComplete":complete,
        "sourceOracleLabelsInventedByCandidate":false,"wholeIntelligenceCoverageEstablished":false,"externalEffectsAuthorized":false});
    let suite=seal(&b);let input_suite=project_inputs(&json!({"suite":suite}),c)?;
    Ok(json!({"state":"review-frozen-original-intelligence-behavior-suite","suite":suite,"inputSuite":input_suite["inputSuite"],
        "externalEffectsAuthorized":false}))
}
/// The worker receives only actual original input data and the names of the
/// output fields to observe. Expected values, comparisons, thresholds and
/// original oracle source bodies never leave the trusted comparison lane.
pub(super) fn project_inputs(q:&Value,c:&AtomicBool)->R<Value>{
    stop(c)?;let suite=&q["suite"];let b=exact(suite,SUITE)?;
    let mut cases=Vec::new();
    for case in b["cases"].as_array().ok_or("E_TYPE: original frozen suite cases")?{
        stop(c)?;
        let mut unsigned=case.clone();unsigned.as_object_mut().ok_or("E_TYPE: original suite case")?.remove("caseDigest");
        if case["caseDigest"]!=sha(&unsigned.to_string()){return Err("E_INTEGRITY: original frozen suite case changed".into());}
        let mut pointers=Vec::new();
        for a in case["independentAssertions"].as_array().ok_or("E_TYPE: original frozen suite outcome assertions")?{
            assertion(a)?;pointers.push(st(a,"outputPointer")?);
        }
        let mut input=json!({"caseId":case["caseId"],"caseDigest":case["caseDigest"],"domain":case["domain"],
            "request":case["request"],"originalInputWitness":case["originalInputWitness"],"outputObservationPointers":pointers,
            "externalEffectsAuthorized":false});
        input["inputCaseDigest"]=json!(sha(&input.to_string()));cases.push(input);
    }
    let b=json!({"schema":"asterion.control.independent-whole-intelligence-input-suite/1",
        "fullSuiteDigest":suite["digest"],"cases":cases,"independentOracleValuesDisclosed":false,"externalEffectsAuthorized":false});
    Ok(json!({"state":"frozen-input-only-intelligence-suite","inputSuite":seal(&b),"externalEffectsAuthorized":false}))
}
fn compare(actual:Option<&Value>,a:&Value)->R<bool>{
    let Some(actual)=actual else{return Ok(false);};
    let expected=&a["expected"];
    Ok(match st(a,"comparison")?{
        "equals"=>actual==expected,"not-equals"=>actual!=expected,
        "contains"=>if let Some(s)=actual.as_str(){expected.as_str().is_some_and(|x|s.contains(x))}
            else{actual.as_array().is_some_and(|r|r.contains(expected))},
        "contains-all"=>expected.as_array().unwrap().iter().all(|e|{
            actual.as_array().is_some_and(|a|a.contains(e))||actual.as_str().zip(e.as_str()).is_some_and(|(s,e)|s.contains(e))
        }),
        "any-of"=>expected.as_array().unwrap().contains(actual),
        "set-equals"=>actual.as_array().is_some_and(|a|a.iter().map(Value::to_string).collect::<BTreeSet<_>>()==expected.as_array().unwrap().iter().map(Value::to_string).collect::<BTreeSet<_>>()),
        "numeric-range"=>actual.as_f64().is_some_and(|n|n>=a["minimum"].as_f64().unwrap()&&n<=a["maximum"].as_f64().unwrap()),
        _=>false
    })
}
fn result_projection(case:&Value,actual:&Value)->R<Value>{
    let mut observed=Vec::new();let mut complete=true;
    for a in case["independentAssertions"].as_array().unwrap(){
        assertion(a)?;
        let ptr=st(a,"outputPointer")?;let v=actual.pointer(ptr);
        let matched=compare(v,a)?;complete&=matched;
        observed.push(json!({"assertionDigest":sha(&a.to_string()),"originalObservablePointer":ptr,
            "actualValuePresent":v.is_some(),"actualObservedValue":v,"actualObservedValueSha256":v.map(|v|sha(&v.to_string())),
            "nativeExecutorComparison":matched}));
    }
    Ok(json!({"caseId":case["caseId"],"caseDigest":case["caseDigest"],"domain":case["domain"],"actualResultSha256":sha(&actual.to_string()),
        "actualNativeState":actual["state"],"actualNativePhase":actual["phase"],"actualOutcomeProjection":observed,
        "nativeReportedAllAssertionsMatched":complete,"worldEffectsExecuted":false}))
}
fn observed_projection(case:&Value,actual:&Value)->R<Value>{
    let mut observed=Vec::new();
    for ptr in case["outputObservationPointers"].as_array().ok_or("E_TYPE: frozen behavioral output observation pointers")?{
        let ptr=ptr.as_str().ok_or("E_TYPE: frozen actual output observation pointer")?;
        if !ptr.starts_with('/')||ptr.len()>512{return Err("E_TYPE: original behavioral output pointer extent".into());}
        let v=actual.pointer(ptr);
        if v.is_some_and(|x|x.to_string().len()>1024*1024){return Err("E_RESOURCE: original behavior outcome observation projection extent".into());}
        observed.push(json!({"originalObservablePointer":ptr,"actualValuePresent":v.is_some(),"actualObservedValue":v,
            "actualObservedValueSha256":v.map(|v|sha(&v.to_string()))}));
    }
    Ok(json!({"caseId":case["caseId"],"caseDigest":case["caseDigest"],"inputCaseDigest":case["inputCaseDigest"],
        "domain":case["domain"],"actualResultSha256":sha(&actual.to_string()),"actualNativeState":actual["state"],"actualNativePhase":actual["phase"],
        "actualOutcomeProjection":observed,"independentOracleValuesDisclosed":false,"independentComparisonPerformed":false,"worldEffectsExecuted":false}))
}
fn resume_request(req:&Value,child:&Value,grant:&Value)->R<Value>{
    let op=st(req,"operation")?;
    if child.is_null(){let mut q=req.clone();q["grant"]=grant.clone();return Ok(q);}
    // Resume using the existing owned continuation shape, not a test-specific
    // imitation of execution. Only known executor continuations are admitted.
    let mut q=if op=="cognition.program.run"{json!({"operation":"cognition.program.resume"})}
        else if op=="cognition.integration.native_skill.start"{json!({"operation":"cognition.integration.native_skill.resume"})}
        else{req.clone()};
    q["checkpoint"]=child.clone();q["grant"]=grant.clone();Ok(q)
}
pub(super) fn run(q:&Value,c:&AtomicBool)->R<Value>{run_common(q,c,false)}
pub(super) fn run_inputs(q:&Value,c:&AtomicBool)->R<Value>{run_common(q,c,true)}
fn run_common(q:&Value,c:&AtomicBool,input_only:bool)->R<Value>{
    stop(c)?;
    let suite=if input_only{&q["inputSuite"]}else{&q["suite"]};
    let b=exact(suite,if input_only{"asterion.control.independent-whole-intelligence-input-suite/1"}else{SUITE})?;
    let reviewed=if input_only{&q["reviewedInputSuiteDigest"]}else{&q["reviewedSuiteDigest"]};
    if reviewed!=&suite["digest"]||q["isolatedRuntimeIdentity"].as_str().is_none()||
        input_only&&(b["independentOracleValuesDisclosed"]!=false||q.get("suite").is_some()){
        return Err("E_SCOPE: exact frozen independently reviewed input-only suite and isolated runtime identity required".into());
    }
    let cases=b["cases"].as_array().filter(|r|!r.is_empty()&&r.len()<=128).ok_or("E_EVIDENCE: independent behavior suite cases missing")?;
    let mut state=if q["suiteCheckpoint"].is_null(){json!({"schema":"asterion.control.independent-intelligence-suite-cursor/1","suiteDigest":suite["digest"],
         "runtimeIdentity":q["isolatedRuntimeIdentity"],"registeredOrdinaryUtteranceIdentities":true,"at":0,"child":null,"turn":0,"context":null,"turnReceipts":[],"caseReceipts":[]})}else{
        let cp=&q["suiteCheckpoint"];if cp["digest"]!=sha(&cp["body"].to_string()){return Err("E_INTEGRITY: independent behavior suite cursor changed".into());}cp["body"].clone()
    };
    if state["suiteDigest"]!=suite["digest"]||state["runtimeIdentity"]!=q["isolatedRuntimeIdentity"]{return Err("E_SCOPE: immutable independent suite/runtime identity changed".into());}
    let at=state["at"].as_u64().ok_or("E_TYPE: behavior suite case cursor")? as usize;
    if at>cases.len()||state["caseReceipts"].as_array().is_none_or(|a|a.len()!=at){return Err("E_INTEGRITY: behavior suite case cursor position".into());}
    if at==cases.len(){
        let b=json!({"schema":if input_only{"asterion.control.actual-native-intelligence-input-suite-run/1"}else{"asterion.control.actual-native-intelligence-suite-run/1"},
            "suiteDigest":if input_only{&b["fullSuiteDigest"]}else{&suite["digest"]},
            "inputSuiteDigest":if input_only{suite["digest"].clone()}else{Value::Null},
            "isolatedRuntimeIdentity":q["isolatedRuntimeIdentity"],"actualCaseReceipts":state["caseReceipts"],
            "actualCasesExecuted":at,"registeredOrdinaryUtteranceIdentities":state["registeredOrdinaryUtteranceIdentities"]==true,"candidatePassClaimIsNotIndependentVerdict":true,
            "independentOracleValuesDisclosed":!input_only,"externalEffectsAuthorized":false});
        return Ok(json!({"state":"actual-native-intelligence-suite-run-completed","runReceipt":seal(&b),"externalEffectsAuthorized":false}));
    }
    let case=&cases[at];let mut unsigned=case.clone();let field=if input_only{"inputCaseDigest"}else{"caseDigest"};
    unsigned.as_object_mut().unwrap().remove(field);
    if case[field]!=sha(&unsigned.to_string())||input_only&&(case.get("independentAssertions").is_some()||case.get("independentOriginalOracleWitness").is_some()){
        return Err("E_INTEGRITY: exact frozen original input-only case identity or oracle separation changed".into());
    }
    let projection=|actual:&Value|if input_only{observed_projection(case,actual)}else{result_projection(case,actual)};
    let req=&case["request"];let op=st(req,"operation")?;
    if domain(op)!=case["domain"].as_str(){return Err("E_SCOPE: frozen behavior case executor domain changed".into());}
    let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(192<<20);
    let held=(q.to_string().len() as u64).saturating_add(state.to_string().len() as u64).saturating_mul(3).saturating_add(65536);
    let grant=json!({"memoryBytes":memory.checked_sub(held).filter(|m|*m>0).ok_or("E_RESOURCE: independent behavior suite parent memory grant")?,
        "work":q["grant"]["work"].as_u64().unwrap_or(20000),"steps":q["grant"]["steps"].as_u64().unwrap_or(20000),
        "transitions":q["grant"]["transitions"].as_u64().unwrap_or(8),
        "primitiveWork":q["grant"]["primitiveWork"].as_u64().unwrap_or(150000000)});
    let observed=if op=="cognition.interact"{
        let turns=req["turns"].as_array().ok_or("E_TYPE: original ordinary suite turns")?;
        let i=state["turn"].as_u64().ok_or("E_TYPE: ordinary suite turn position")? as usize;
        let turn=turns.get(i).ok_or("E_INTEGRITY: original ordinary suite turn missing")?;
        let source_basis=format!("independent-suite:{}:{at}:{i}",st(suite,"digest")?);
        // Same original host-recognized ordinary utterance identity shape as
        // the app's canonical conversation, derived from the exact frozen
        // independent input and stable across predecessor/successor runtimes.
        // Old in-flight suite cursors preserve their earlier exact identity.
        let source=if state["registeredOrdinaryUtteranceIdentities"]==true{format!("utterance:{}",sha(&source_basis))}else{source_basis};
        let mut run=json!({"operation":"cognition.interact","requestId":format!("suite-{at}-{i}"),"sourceId":source,
            "objectiveId":format!("{source}:objective"),"grant":grant});
        if state["child"].is_null(){
            run["text"]=turn["text"].clone();run["language"]=turn["language"].clone();run["objectiveAnalysisAuthorized"]=json!(true);
            if !state["context"].is_null(){for k in ["knowledge","nativeLearning","selfModel","discourse"]{
                if let Some(v)=state["context"].get(k){run[k]=v.clone();}
            }}
        }else{run["checkpoint"]=state["child"].clone();}
        super::workspace::execute_cancelable(&run,c)
    }else{
        let mut child=resume_request(req,&state["child"],&grant)?;
        child["requestId"]=json!(format!("suite-{at}"));
        super::execute_cancelable(&child,c)
    };
    let actual=match observed{
        Ok(v)=>v,
        Err(e) if e.starts_with("E_CANCELLED")||e.starts_with("E_RESOURCE")||e.starts_with("E_LIMIT")=>return Err(e),
        Err(e)=>json!({"state":"actual-native-executor-failure","actualNativeExecutionError":e,"externalEffectsAuthorized":false})
    };
    if actual["externalEffectsAuthorized"]==true||actual["publicationAuthorized"]==true||actual["productionKernelActivated"]==true{
        return Err("E_SCOPE: isolated original behavior case claimed effect or publication authority".into());
    }
    if actual["state"]=="suspended"{
        let cp=actual.get("checkpoint").filter(|v|!v.is_null()).ok_or("E_EVIDENCE: actual behavior executor continuation absent")?;
        state["child"]=cp.clone();
    }else if actual["phase"]=="awaiting-action"||actual["state"]=="awaiting-action"||actual["state"]=="actual-native-executor-failure"{
        // This is an observed native outcome, but not a successful external
        // action. The case may explicitly assess the action *proposal*.
        let receipt=projection(&actual)?;
        state["caseReceipts"].as_array_mut().unwrap().push(receipt);state["at"]=json!(at+1);
        state["child"]=Value::Null;state["context"]=Value::Null;state["turn"]=json!(0);state["turnReceipts"]=json!([]);
    }else if op=="cognition.interact"{
        state["turnReceipts"].as_array_mut().unwrap().push(json!({"answer":actual["answer"],"meaning":actual["meaning"],
            "answers":actual["answers"],"phase":actual["phase"],"state":actual["state"],"blocker":actual["blocker"]}));
        let next=state["turn"].as_u64().unwrap()+1;
        if next<req["turns"].as_array().unwrap().len() as u64{
            state["turn"]=json!(next);state["child"]=Value::Null;state["context"]=actual["context"].clone();
        }else{
            let mut final_result=actual;final_result["originalScenarioTurns"]=state["turnReceipts"].clone();
            let receipt=projection(&final_result)?;
            state["caseReceipts"].as_array_mut().unwrap().push(receipt);state["at"]=json!(at+1);
            state["child"]=Value::Null;state["context"]=Value::Null;state["turn"]=json!(0);state["turnReceipts"]=json!([]);
        }
    }else{
        let receipt=projection(&actual)?;
        state["caseReceipts"].as_array_mut().unwrap().push(receipt);state["at"]=json!(at+1);state["child"]=Value::Null;
    }
    Ok(json!({"state":"suspended","suiteCheckpoint":seal(&state),"completedCases":state["at"],"externalEffectsAuthorized":false}))
}
fn assess_case(case:&Value,row:&Value)->R<(bool,Vec<Value>)>{
    if row["caseDigest"]!=case["caseDigest"]||row["caseId"]!=case["caseId"]||row["worldEffectsExecuted"]!=false{return Err("E_INTEGRITY: actual original behavior case receipt mismatch".into());}
    let observed=row["actualOutcomeProjection"].as_array().ok_or("E_EVIDENCE: actual original case output projection absent")?;
    let assertions=case["independentAssertions"].as_array().unwrap();
    if observed.len()!=assertions.len(){return Err("E_EVIDENCE: actual original behavior outcome projection incomplete".into());}
    let mut rows=Vec::new();let mut passed=true;
    for (a,o)in assertions.iter().zip(observed){
        assertion(a)?;
        if (row["independentOracleValuesDisclosed"]!=false&&o["assertionDigest"]!=sha(&a.to_string()))||
            o["originalObservablePointer"]!=a["outputPointer"]{return Err("E_INTEGRITY: expected/actual original outcome role mismatch".into());}
        let actual=if o["actualValuePresent"]==true{
            let v=&o["actualObservedValue"];if o["actualObservedValueSha256"]!=sha(&v.to_string()){return Err("E_INTEGRITY: actual native observed value bytes changed".into());}Some(v)
        }else{None};
        let matches=compare(actual,a)?;passed&=matches;
        rows.push(json!({"originalAssertion":a,"actualValuePresent":o["actualValuePresent"],"actualObservedValue":actual,
            "independentlyComparedToFrozenOriginalOracle":true,"matched":matches}));
    }
    Ok((passed,rows))
}
pub(super) fn compare_runs(q:&Value,c:&AtomicBool)->R<Value>{
    stop(c)?;let suite=&q["suite"];let b=exact(suite,SUITE)?;
    let input_only=q["baselineRun"]["body"]["schema"]=="asterion.control.actual-native-intelligence-input-suite-run/1"&&
        q["candidateRun"]["body"]["schema"]=="asterion.control.actual-native-intelligence-input-suite-run/1";
    let schema=if input_only{"asterion.control.actual-native-intelligence-input-suite-run/1"}else{"asterion.control.actual-native-intelligence-suite-run/1"};
    let old=exact(&q["baselineRun"],schema)?;
    let new=exact(&q["candidateRun"],schema)?;
    let projected=project_inputs(&json!({"suite":suite}),c)?;let expected_input=&projected["inputSuite"];
    if input_only&&(old["inputSuiteDigest"]!=expected_input["digest"]||new["inputSuiteDigest"]!=expected_input["digest"]||
        old["independentOracleValuesDisclosed"]!=false||new["independentOracleValuesDisclosed"]!=false){
        return Err("E_SCOPE: actual worker did not run the exact original input-only suite without oracle values".into());
    }
    if old["suiteDigest"]!=suite["digest"]||new["suiteDigest"]!=suite["digest"]||old["isolatedRuntimeIdentity"]==new["isolatedRuntimeIdentity"]||
        q["actualPairedWorkerRuntimeIdentityReviewed"]!=true{return Err("E_SCOPE: exact same frozen suite and distinct authenticated baseline/candidate runtime identities required".into());}
    let cases=b["cases"].as_array().unwrap();
    let old_rows=old["actualCaseReceipts"].as_array().ok_or("E_EVIDENCE: actual baseline case receipts missing")?;
    let new_rows=new["actualCaseReceipts"].as_array().ok_or("E_EVIDENCE: actual candidate case receipts missing")?;
    if old_rows.len()!=cases.len()||new_rows.len()!=cases.len(){return Err("E_EVIDENCE: actual independent behavior suite execution incomplete".into());}
    let mut results=Vec::new();let mut domains=BTreeMap::<String,(usize,usize,usize,usize)>::new();let mut goals=Vec::new();
    for (i,((case,a),z)) in cases.iter().zip(old_rows).zip(new_rows).enumerate(){
        stop(c)?;
        if input_only&&(a["inputCaseDigest"]!=expected_input["body"]["cases"][i]["inputCaseDigest"]||
            z["inputCaseDigest"]!=expected_input["body"]["cases"][i]["inputCaseDigest"]||
            a["independentOracleValuesDisclosed"]!=false||z["independentOracleValuesDisclosed"]!=false){
            return Err("E_INTEGRITY: exact original input-only case projection receipt changed".into());
        }
        let (before,before_rows)=assess_case(case,a)?;let (after,after_rows)=assess_case(case,z)?;
        let role=st(case,"domain")?;let count=domains.entry(role.into()).or_default();
        count.0+=1;if after{count.1+=1;}if !before&&after{count.2+=1;}if before&&!after{count.3+=1;}
        results.push(json!({"caseId":case["caseId"],"domain":role,"originalInputWitness":case["originalInputWitness"],"independentOriginalOracleWitness":case["independentOriginalOracleWitness"],"baselineMatchedOriginalOracle":before,"candidateMatchedOriginalOracle":after,
            "actualOriginalFailureCorrected":!before&&after,"actualPreviouslyCorrectBehaviorRegression":before&&!after,
            "baselineIndependentOutcomeComparison":before_rows,"candidateIndependentOutcomeComparison":after_rows}));
        if !after{
            let unmet=after_rows.iter().filter(|r|r["matched"]==false).cloned().collect::<Vec<_>>();
            goals.push(json!({"originalCaseId":case["caseId"],"domain":role,"originalCaseObjective":case["originalCaseObjective"],
                "actualCandidateUnmetOriginalOutcomes":unmet,"originalInputWitness":case["originalInputWitness"],
                "independentOriginalOracleWitness":case["independentOriginalOracleWitness"],
                "diagnoseActualSourceMechanismBeforeRevision":true,"requiresNewIndependentOutcomeEvidenceBeforeNextQualification":true,
                "previousActivationAuthorityCarriedForward":false}));
        }
    }
    let total=domains.values().map(|r|r.0).sum::<usize>();let passed=domains.values().map(|r|r.1).sum::<usize>();
    let corrected=domains.values().map(|r|r.2).sum::<usize>();let regressions=domains.values().map(|r|r.3).sum::<usize>();
    let coverage=["conversation","perception","software-engineering","native-workflow"].iter().all(|d|domains.contains_key(*d));
    let domain_scores=domains.into_iter().map(|(d,(n,p,f,r))|json!({"domain":d,"actualCases":n,"candidatePassed":p,"originalFailuresCorrected":f,"regressions":r})).collect::<Vec<_>>();
    let real_ordinary_identity=old["registeredOrdinaryUtteranceIdentities"]==true&&new["registeredOrdinaryUtteranceIdentities"]==true;
    let qualified=input_only&&real_ordinary_identity&&coverage&&total==passed&&corrected>0&&regressions==0&&b["candidateConstructionProvenanceComplete"]==true&&b["missingOriginalOutcomeEvidence"].as_array().is_some_and(Vec::is_empty)&&
        b["distinctIndependentOracleSources"].as_array().is_some_and(|r|r.len()>=2)&&
        b["missingFreshInputDomains"].as_array().is_some_and(Vec::is_empty);
    let report=json!({"schema":"asterion.control.actual-independent-intelligence-suite-differential/1","suiteDigest":suite["digest"],
        "baselineRunDigest":q["baselineRun"]["digest"],"candidateRunDigest":q["candidateRun"]["digest"],
        "actualOriginalBehaviorComparisons":results,"actualDomainScores":domain_scores,"originalCaseFailuresCorrected":corrected,
        "previouslyCorrectOriginalCaseRegressions":regressions,"candidatePassedCases":passed,"actualCaseCount":total,
        "allFourIntelligenceDomainSourcesCovered":coverage,"frozenOriginalBehaviorSuiteImprovementQualified":qualified,
        "candidateSelfReportedPassClaimUsedForDecision":false,"independentOracleValuesDisclosedToEvaluatedRuntimes":!input_only,
        "actualIndependentInputOnlyWorkerRuns":input_only,"actualRegisteredOrdinaryUtteranceIdentitiesUsed":real_ordinary_identity,"nextSourceRevisionObjectives":goals,
        "generalIntelligenceQualified":false,"productionKernelActivationAuthorized":false,"externalEffectsAuthorized":false});
    Ok(json!({"state":if qualified{"actual-original-intelligence-suite-improvement-qualified"}else{"actual-original-intelligence-suite-revision-required"},
        "report":seal(&report),"externalEffectsAuthorized":false}))
}
