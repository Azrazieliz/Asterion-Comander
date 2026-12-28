//! Whole native workflow revision: preserve a live capability's exact
//! interface, replace independently derived source stages, execute old and
//! new complete graphs on separately sourced original outcome records,
//! preserve regression behavior across all terminal ports, and return a
//! reversible *candidate* (never an activation or production permission).
use serde_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet};
use std::sync::atomic::{AtomicBool,Ordering};
type R<T>=Result<T,String>;
#[path="autonomous_workflow_repair.rs"] mod autonomous_workflow_repair;
fn sha(s:&str)->String{asterion_store::persistence::hash(s.as_bytes())}
fn st<'a>(v:&'a Value,k:&str)->R<&'a str>{v[k].as_str().filter(|s|!s.is_empty()).ok_or_else(||format!("E_TYPE: whole workflow revision {k}"))}
fn stop(c:&AtomicBool)->R<()>{if c.load(Ordering::Acquire){Err("E_CANCELLED: whole workflow revision".into())}else{Ok(())}}
fn seal(v:&Value)->Value{json!({"body":v,"digest":sha(&v.to_string())})}
fn cap_pin(b:&Value)->R<String>{asterion_store::operative::digest("control.native-skill.capsule",b).map_err(|e|e.to_string())}
fn hex(v:&str)->bool{v.len()==64&&v.bytes().all(|b|b.is_ascii_hexdigit())}
fn upstream(row:&Value)->R<BTreeSet<String>>{if row["originalIndependentWitnessSha256s"].is_null(){return Ok(BTreeSet::new());}let pins=row["originalIndependentWitnessSha256s"].as_array().filter(|a|a.len()<=96).ok_or("E_SCOPE: original whole-workflow upstream witness extent")?;let mut result=BTreeSet::new();for p in pins{if !result.insert(p.as_str().filter(|p|hex(p)).ok_or("E_INTEGRITY: original workflow upstream pin")?.to_owned()){return Err("E_INTEGRITY: duplicate original workflow upstream pin".into());}}Ok(result)}
fn compatible(v:&Value,s:&Value)->bool{
    if v.is_null(){return s["nullable"]==true||s["kind"]=="null";}
    match s["kind"].as_str(){
        Some("integer")=>v.is_i64(),Some("number")=>v.is_number(),Some("string")=>v.is_string(),Some("boolean")=>v.is_boolean(),
        Some("array")=>v.as_array().is_some_and(|a|a.iter().all(|v|compatible(v,&s["item"]))),
        Some("record")=>v.as_object().is_some_and(|m|s["fields"].as_object().is_some_and(|p|p.iter().all(|(k,f)|m.get(k).map(|v|compatible(v,f)).unwrap_or(f["optional"]==true)))),
        _=>false
    }
}
fn ports(shape:&Value,path:&str,out:&mut Vec<(String,Value)>){
    if shape["kind"]=="supplied-by-upstream"||shape["optional"]==true{return;}
    if let Some(fields)=shape["fields"].as_object(){for(k,v)in fields{ports(v,&format!("{path}/{}",k.replace('~',"~0").replace('/',"~1")),out);}}
    else if !path.is_empty()&&shape["kind"].is_string(){out.push((path.into(),shape.clone()));}
}
fn strip_stage(s:&str)->&str{s.strip_prefix('/').and_then(|r|r.split('/').next()).unwrap_or("")}
fn leaf(p:&str)->String{p.rsplit('/').next().unwrap_or("").replace("~1","/").replace("~0","~")}
fn canon(s:&str)->String{s.chars().filter(|c|c.is_alphanumeric()).flat_map(char::to_lowercase).collect()}
fn assign(root:&mut Value,ptr:&str,value:Value)->R<()>{
    let mut at=root;
    let mut it=ptr.strip_prefix('/').ok_or("E_TYPE: whole workflow input port")?.split('/').peekable();
    while let Some(p)=it.next(){
        let key=p.replace("~1","/").replace("~0","~");
        let m=at.as_object_mut().ok_or("E_TYPE: whole workflow input parent")?;
        if it.peek().is_none(){if m.insert(key,value).is_some(){return Err("E_SCOPE: duplicate workflow input role".into());}return Ok(());}
        at=m.entry(key).or_insert_with(||json!({}));
    }
    Err("E_TYPE: empty workflow input port".into())
}
fn replace(q:&Value,c:&AtomicBool)->R<Value>{
    let baseline=&q["baselineCapsule"];super::native_skill::validate_capsule(baseline)?;
    let mut b=baseline["body"].clone();let rows=q["reviewedReplacements"].as_array().filter(|r|!r.is_empty()&&r.len()<=16)
        .ok_or("E_SCOPE: explicit exact source-derived replacement stages required")?;
    let mut replacements=Vec::new();let mut seen=BTreeSet::new();let(mut retained_roots,mut retained_pins,_)=old_support(baseline);let mut replacement_transition_interface=Value::Null;
    for row in rows{
        stop(c)?;
        let id=st(row,"baselineStageId")?;let candidate=&row["candidateCapsule"];
        super::native_skill::validate_capsule(candidate)?;let(roots,pins,_)=old_support(candidate);retained_roots.extend(roots);retained_pins.extend(pins);
        if !seen.insert(id)||row["baselineCapsuleDigest"]!=baseline["digest"]||row["candidateCapsuleDigest"]!=candidate["digest"]{
            return Err("E_SCOPE: exact stage and candidate identities required".into());
        }
        let current=b["stages"].as_array_mut().unwrap().iter_mut().find(|r|r["id"]==id&&r["programDigest"]==row["baselineProgramDigest"])
            .ok_or("E_SCOPE: original baseline program stage changed")?;
        let source=candidate["body"]["stages"].as_array().unwrap().iter().find(|r|r["id"]==row["candidateStageId"]&&r["programDigest"]==row["candidateProgramDigest"])
            .ok_or("E_SCOPE: exact revised candidate stage changed")?;
        // Never reinterpret links, public fields, or data representation
        // silently. Changed interfaces need a separately qualified adapter.
        if current["inputShape"]!=source["inputShape"]||current["outputShape"]!=source["outputShape"]{
            return Ok(json!({"state":"whole-workflow-replacement-interface-unresolved","baselineStage":id,
                "originalInputShape":current["inputShape"],"revisedInputShape":source["inputShape"],
                "originalOutputShape":current["outputShape"],"revisedOutputShape":source["outputShape"],
                "requiresSeparatelyEvaluatedSourceAdapter":true,"externalEffectsAuthorized":false}));
        }
        if current["programDigest"]==source["programDigest"]{return Err("E_EVIDENCE: selected replacement does not change original mechanism".into());}
        replacements.push(json!({"stageId":id,"originalProgramDigest":current["programDigest"],"candidateProgramDigest":source["programDigest"],
            "candidateCapsuleDigest":candidate["digest"],"originalSourceRoot":current["sourceRoot"],"revisedSourceRoot":source["sourceRoot"]}));
        if baseline["body"]["stages"].as_array().is_some_and(|a|a.len()==1)&&candidate["body"]["originalObservedTransitionInterface"].is_object(){replacement_transition_interface=candidate["body"]["originalObservedTransitionInterface"].clone();}
        let mut next=source.clone();next["id"]=json!(id);*current=next;
    }
    let identity=sha(&json!([baseline["digest"],replacements]).to_string());
    b["creationSource"]=json!(format!("source-derived-workflow-revision:{identity}"));
    // Prior assessment/transition proofs describe the exact prior program,
    // never the revised candidate. Retain their source pins only to prevent
    // later qualification leakage, and preserve the one rollback identity.
    let prior_qualification=b["wholeGraphIndependentAssessmentSource"].clone();
    if let Some(fields)=b.as_object_mut(){for key in ["wholeGraphIndependentAssessmentSource","preAssessmentCapsuleDigest","originalObservedTransitionInterface","sourceSkillCapsules","retainedOriginalInternalLinkCount"]{fields.remove(key);}}
    if replacement_transition_interface.is_object(){b["originalObservedTransitionInterface"]=replacement_transition_interface;}
    b["derivedSkillSources"]=json!(retained_roots);b["originalSourceContentPins"]=json!(retained_pins);
    b["reconfigurationLineage"]=json!({"originalCapsuleDigest":baseline["digest"],"exactStageReplacements":replacements,
        "publicInterfaceUnchanged":true,"previousQualificationNotCarriedForward":true,"priorWholeGraphQualificationSourceForExclusionOnly":prior_qualification});
    // Restore exact original DAG shape/links; recompute its capsule seal and
    // invoke the native validator across every actual consumer/producer port.
    let candidate=json!({"body":b,"digest":cap_pin(&b)?});
    super::native_skill::validate_capsule(&candidate)?;
    Ok(json!({"state":"whole-workflow-replacement-candidate","candidateCapsule":candidate,"exactReplacedStages":replacements,"externalEffectsAuthorized":false}))
}
fn old_support(cap:&Value)->(BTreeSet<String>,BTreeSet<String>,BTreeSet<String>){
    let b=&cap["body"];let mut ids=BTreeSet::new();let mut bodies=BTreeSet::new();let mut inputs=BTreeSet::new();
    ids.extend(b["derivedSkillSources"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));if let Some(id)=b["creationSource"].as_str(){ids.insert(id.into());}
    bodies.extend(b["originalSourceContentPins"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));
    for s in b["stages"].as_array().into_iter().flatten(){
        if let Some(id)=s["sourceRoot"].as_str(){ids.insert(id.into());}
        for source in s["originalEvidenceSources"].as_array().into_iter().flatten(){
            if let Some(id)=source["sourceId"].as_str(){ids.insert(id.into());}
            if let Some(pin)=source["sourceSha256"].as_str(){bodies.insert(pin.into());}
            bodies.extend(source["originalIndependentWitnessSha256s"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));
        }
        for r in s["sourceExamples"].as_array().into_iter().flatten(){inputs.insert(sha(&r["input"].to_string()));}
    }
    let prior=&b["wholeGraphIndependentAssessmentSource"];if let Some(id)=prior["sourceId"].as_str(){ids.insert(id.into());}if let Some(pin)=prior["sourceSha256"].as_str(){bodies.insert(pin.into());}
    bodies.extend(prior["originalIndependentWitnessSha256s"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));
    (ids,bodies,inputs)
}
fn consumed_output(path:&str,link:&Value)->bool{
 let stage=strip_stage(path);if link["fromStage"]!=stage{return false;}let source=link["fromPath"].as_str().unwrap_or("");let suffix=path.strip_prefix(&format!("/{stage}")).unwrap_or("");
 source.is_empty()||suffix==source||suffix.strip_prefix(source).is_some_and(|p|p.starts_with('/'))
}
fn affected_stages(baseline:&Value,replacements:&Value)->BTreeSet<String>{
 let mut affected=replacements.as_array().into_iter().flatten().filter_map(|r|r["stageId"].as_str()).map(str::to_owned).collect::<BTreeSet<_>>();
 loop{let before=affected.len();for l in baseline["body"]["links"].as_array().into_iter().flatten(){if l["fromStage"].as_str().is_some_and(|s|affected.contains(s)){if let Some(to)=l["toStage"].as_str(){affected.insert(to.into());}}}if before==affected.len(){break;}}affected
}
fn tables(v:&Value,p:&str,out:&mut Vec<(String,Vec<Value>)>,d:u8,c:&AtomicBool)->R<()>{
    stop(c)?;if d>10||out.len()>48{return Err("E_RESOURCE: whole workflow original assessment table extent".into());}
    if let Some(a)=v.as_array(){if (2..=128).contains(&a.len())&&a.iter().all(Value::is_object){out.push((p.to_owned(),a.clone()));}}
    else if let Some(m)=v.as_object(){for(k,v)in m{tables(v,&format!("{p}/{}",k.replace('~',"~0").replace('/',"~1")),out,d+1,c)?;}}
    Ok(())
}
fn leaf_values(v:&Value,p:&str,out:&mut Vec<String>,d:u8){
    if d>10||out.len()>128{return;}
    if let Some(m)=v.as_object(){for(k,v)in m{leaf_values(v,&format!("{p}/{}",k.replace('~',"~0").replace('/',"~1")),out,d+1);}}
    else if !p.is_empty(){out.push(p.into());}
}
fn mappings(rows:&[Value],inputs:&[(String,Value)],outputs:&[(String,Value)],c:&AtomicBool)->R<Vec<(usize,Vec<Value>)>>{
    let mut field_paths=Vec::new();leaf_values(&rows[0],"",&mut field_paths,0);
    let mut all=inputs.iter().map(|(p,s)|(p,s,false)).chain(outputs.iter().map(|(p,s)|(p,s,true))).collect::<Vec<_>>();
    all.sort_by_key(|(_,_,output)|*output);
    let mut beam=vec![(0usize,BTreeSet::<String>::new(),Vec::<Value>::new())];
    for(port,shape,output) in all{
        stop(c)?;
        let options=field_paths.iter().filter(|p|rows.iter().all(|r|r.pointer(p).is_some_and(|v|compatible(v,shape)))).collect::<Vec<_>>();
        let mut next=Vec::new();
        for(score,used,bindings) in beam{
            for p in &options{
                if used.contains(*p){continue;}
                let role_match=if canon(&leaf(port))==canon(&leaf(p)){100}else{0};
                let full_suffix=if p.ends_with(port.as_str()){50}else{0};
                let mut selected=used.clone();selected.insert((*p).clone());
                let mut b=bindings.clone();b.push(json!({"workflowPort":port,"originalRowPointer":p,"expectedOutput":output,"requiredShape":shape}));
                next.push((score+role_match+full_suffix,selected,b));
            }
        }
        next.sort_by(|a,b|b.0.cmp(&a.0).then_with(||json!(a.2).to_string().cmp(&json!(b.2).to_string())));
        next.truncate(24);beam=next;if beam.is_empty(){break;}
    }
    Ok(beam.into_iter().map(|(s,_,b)|(s,b)).collect())
}
pub(super) fn qualify(q:&Value,c:&AtomicBool)->R<Value>{
    if q["autonomousWorkflowEvolution"]==true{return autonomous_workflow_repair::evolve(q,c);}
    qualify_reviewed(q,c)
}
fn qualify_reviewed(q:&Value,c:&AtomicBool)->R<Value>{
    stop(c)?;
    let replacement=replace(q,c)?;
    if replacement["state"]!="whole-workflow-replacement-candidate"{return Ok(replacement);}
    let baseline=&q["baselineCapsule"];let candidate=&replacement["candidateCapsule"];
    let autonomous=q["actualAutonomousCompleteTerminalProjectionRequired"]==true;
    let (input_ports,output_ports)=if autonomous{autonomous_workflow_repair::external_terminal_ports(baseline)?}else{
        let mut inputs=Vec::new();let mut outputs=Vec::new();
        ports(&baseline["body"]["externalInputShape"],"",&mut inputs);ports(&baseline["body"]["outputShape"],"",&mut outputs);
        outputs.retain(|(path,_)|!baseline["body"]["links"].as_array().into_iter().flatten().any(|l|consumed_output(path,l)));
        (inputs,outputs)
    };
    let affected=affected_stages(baseline,&replacement["exactReplacedStages"]);
    if input_ports.is_empty()||output_ports.is_empty(){return Err("E_SCOPE: full portable workflow must expose independently assessable input and terminal outcome roles".into());}
    let (mut original_ids,mut original_bodies,mut historical_inputs)=old_support(baseline);
    let (new_ids,new_bodies,new_inputs)=old_support(candidate);
    original_ids.extend(new_ids);original_bodies.extend(new_bodies);historical_inputs.extend(new_inputs);
    let mut choices=Vec::new();let mut evidence=BTreeMap::new();let mut seen=BTreeSet::new();
    let selected=q["wholeWorkflowAssessmentSourceIds"].as_array().filter(|a|!a.is_empty()&&a.len()<=16).ok_or("E_SCOPE: original whole-workflow assessment source selection")?;
    let selected_ids=selected.iter().map(|r|r.as_str().ok_or("E_SCOPE: original assessment source identity")).collect::<Result<BTreeSet<_>,_>>()?;
    if selected_ids.len()!=selected.len(){return Err("E_SCOPE: duplicate original workflow assessment source identity".into());}
    for src in q["sourceObservations"].as_array().into_iter().flatten(){
        let id=st(src,"sourceId")?;let pin=st(src,"sourceSha256")?;let raw=st(src,"sourceJson")?;let scope=st(src,"sourceScopeDigest")?;
        if !selected_ids.contains(id){continue;}
        let witnesses=upstream(src)?;
        if !seen.insert(id)||original_ids.contains(id)||original_bodies.contains(pin)||!witnesses.is_disjoint(&original_bodies)||!hex(scope)||sha(raw)!=pin||
            src["originalSourceSelected"]!=true||src["externalEffectsAuthorized"]!=false||src["originalSourceOperatorOnly"]==true||
            !q["sourceScopes"].as_array().into_iter().flatten().any(|s|s["sourceId"]==id&&s["scopeDigest"]==scope&&s["ownerSelected"]==true&&s["externalEffectsAuthorized"]==false)||
            src["providerReportedOnly"]==true||src["sourceKind"]=="reviewed-partner-outcome-observation"{
            return Err("E_SCOPE: whole-workflow assessment requires newly selected original source disjoint from baseline and candidate construction/assessment".into());
        }
        if raw.len()>512*1024{return Err("E_RESOURCE: original whole-workflow assessment source".into());}
        let doc:Value=serde_json::from_str(raw).map_err(|_|"E_TYPE: original whole workflow assessment document")?;
        let mut ts=Vec::new();
        if let Some(p)=src.get("selectedPointers"){
            for path in p.as_array().ok_or("E_SCOPE: exact source selected fields")?{
                let p=path.as_str().ok_or("E_TYPE: original assessment pointer")?;
                tables(doc.pointer(p).ok_or("E_SCOPE: original selected assessment pointer missing")?,p,&mut ts,0,c)?;
            }
        }else{tables(&doc,"",&mut ts,0,c)?;}
        for(path,rows)in ts{
            let key=sha(&json!([id,pin,scope,path]).to_string());
            if autonomous{
                let mut exact=true;
                for row in &rows{if autonomous_workflow_repair::input_output(row,&input_ports,&output_ports)?.is_none(){exact=false;break;}}
                if exact{
                    let mut choice=json!({"sourceId":id,"sourceSha256":pin,"sourceScopeDigest":scope,"originalIndependentWitnessSha256s":witnesses,"collectionPointer":path,"tableKey":key,"bindings":[],"score":1000000,"rowCount":rows.len(),"coversAllOriginalTerminalOutputPorts":true,"originalOutcomeValuesInvented":false,"actualExactAutonomousOriginalSourceRecordBinding":true,"actualOriginalTerminalPortShapes":output_ports});
                    choice["mappingDigest"]=json!(sha(&choice.to_string()));choices.push(choice);
                }
                // Do not guess independent role names for frozen autonomous
                // source repair; the chosen source itself must resolve the
                // exact original whole terminal outcome correspondence.
                evidence.insert(key,rows);continue;
            }
            for(score,bindings)in mappings(&rows,&input_ports,&output_ports,c)?{
                let mut choice=json!({"sourceId":id,"sourceSha256":pin,"sourceScopeDigest":scope,"originalIndependentWitnessSha256s":witnesses,"collectionPointer":path,
                    "tableKey":key,"bindings":bindings,"score":score,"rowCount":rows.len(),
                    "coversAllOriginalTerminalOutputPorts":true,"originalOutcomeValuesInvented":false});
                choice["mappingDigest"]=json!(sha(&choice.to_string()));choices.push(choice);
                if choices.len()>128{return Err("E_RESOURCE: narrow whole workflow assessment source scope".into());}
            }
            evidence.insert(key,rows);
        }
    }
    if seen!=selected_ids{return Err("E_SCOPE: exact selected original workflow assessment sources unavailable".into());}
    choices.sort_by(|a,b|b["score"].as_u64().cmp(&a["score"].as_u64()));
    let scope=sha(&json!([baseline["digest"],candidate["digest"],choices]).to_string());
    let Some(selection)=q["selectedWholeWorkflowMappingDigest"].as_str()else{
        return Ok(json!({"state":"review-whole-workflow-independent-regression-mapping","scopeDigest":scope,"mappingChoices":choices,
            "candidateCapsule":candidate,"originalBaselineCapsuleDigest":baseline["digest"],"activationAuthorized":false,"externalEffectsAuthorized":false}));
    };
    if q["wholeWorkflowScopeDigest"]!=scope{return Err("E_SCOPE: exact current whole workflow original assessment review required".into());}
    let mapping=choices.iter().find(|r|r["mappingDigest"]==selection).ok_or("E_SCOPE: unreviewed whole workflow original assessment correspondence")?;
    let mut cases=Vec::new();let mut seen_inputs=BTreeMap::new();
    for row in evidence.get(st(mapping,"tableKey")?).ok_or("E_SCOPE: original whole-workflow assessment collection missing")?{
        let (input,expected)=if autonomous{
            if mapping["actualExactAutonomousOriginalSourceRecordBinding"]!=true{return Err("E_INTEGRITY: independent autonomous original role correspondence changed".into());}
            autonomous_workflow_repair::input_output(row,&input_ports,&output_ports)?.ok_or("E_EVIDENCE: exact original independent whole workflow source record unavailable")?
        }else{
            let mut input=json!({});let mut expected=BTreeMap::new();
            for b in mapping["bindings"].as_array().unwrap(){
                let ptr=st(b,"workflowPort")?;let value=row.pointer(st(b,"originalRowPointer")?).ok_or("E_EVIDENCE: original whole workflow assessment field missing")?.clone();
                if b["expectedOutput"]==true{expected.insert(ptr,value);}else{assign(&mut input,ptr,value)?;}
            }
            (input,json!(expected))
        };
        // Reject repeated historical per-stage source examples where the
        // external input record is fully represented in that stage.
        let repeats_known=if autonomous{autonomous_workflow_repair::repeats_known_graph_inputs(baseline,Some(candidate),&input)}else{input.as_object().unwrap().values().any(|v|historical_inputs.contains(&sha(&v.to_string())))};if repeats_known{continue;}
        let pin=sha(&input.to_string());
        if let Some(old)=seen_inputs.insert(pin.clone(),expected.clone()){if old!=expected{return Err("E_EVIDENCE: contradictory original full workflow outcomes for identical inputs".into());}continue;}
        cases.push(json!({"input":input,"expected":expected,"inputPin":pin}));
    }
    if cases.len()<2{return Err("E_EVIDENCE: at least two fresh original whole workflow assessment inputs required".into());}
    let case_pin=sha(&json!(cases).to_string());
    let mut cur=if q["wholeWorkflowCheckpoint"].is_null(){json!({"schema":"asterion.control.whole-workflow-revision-assessment-cursor/1","scopeDigest":scope,
        "mappingDigest":selection,"caseDigest":case_pin,"at":0,"phase":"baseline","child":null,"baseline":null,"receipts":[]})}else{
        let cp=&q["wholeWorkflowCheckpoint"];if cp["digest"]!=sha(&cp["body"].to_string()){return Err("E_INTEGRITY: whole workflow assessment cursor changed".into());}cp["body"].clone()
    };
    if cur["scopeDigest"]!=scope||cur["mappingDigest"]!=selection||cur["caseDigest"]!=case_pin{return Err("E_SCOPE: whole workflow original case sources changed".into());}
    let at=cur["at"].as_u64().ok_or("E_TYPE: whole workflow assessment case cursor")? as usize;
    if at>cases.len()||cur["receipts"].as_array().is_none_or(|a|a.len()!=at){return Err("E_INTEGRITY: whole workflow assessment cursor position".into());}
    if at==cases.len(){
        let mut fixes=0usize;let mut regressions=0usize;let mut new_failures=0usize;let mut unknown=0usize;let mut blocked_cases=0usize;let mut unaffected_changes=0usize;
        for r in cur["receipts"].as_array().unwrap(){
         blocked_cases+=usize::from(r["actualBaselineProgramBlocked"]==true);unaffected_changes+=r["unaffectedCompletedStageChanges"].as_u64().unwrap_or(0)as usize;
         for w in r["originalOutcomeComparisons"].as_array().unwrap(){
            if w["baselineMatched"].is_null(){unknown+=1;}
            if w["baselineMatched"]==false&&w["candidateMatched"]==true{fixes+=1;}
            if w["baselineMatched"]==true&&w["candidateMatched"]==false{regressions+=1;}
            if w["candidateMatched"]==false{new_failures+=1;}
         }
        }
        let all=cur["receipts"].as_array().unwrap();
        let sum=|key:&str|all.iter().try_fold(0u64,|acc,r|acc.checked_add(r[key].as_u64()?));
        let old_steps=sum("actualBaselineNativeSteps");let new_steps=sum("actualCandidateNativeSteps");let old_work=sum("actualBaselineNativeWork");let new_work=sum("actualCandidateNativeWork");
        // If both complete graphs produce every independently observed
        // required result, compare like-for-like actual native execution,
        // never wrapper overhead or inferred speed. Require substantial
        // reduction in both measured steps and primitive work.
        let efficiency=blocked_cases==0&&fixes==0&&all.iter().all(|r|r["originalOutcomeComparisons"].as_array().is_some_and(|a|a.iter().all(|w|w["baselineMatched"]==true&&w["candidateMatched"]==true)))&&
            new_steps.zip(old_steps).is_some_and(|(new,old)|old>0&&new.saturating_mul(5)<old.saturating_mul(4))&&new_work.zip(old_work).is_some_and(|(new,old)|old>0&&new.saturating_mul(5)<old.saturating_mul(4));
        let passed=(fixes>0||efficiency)&&regressions==0&&new_failures==0&&unknown==0&&unaffected_changes==0;
        let qualified=if passed{super::native_skill::with_whole_graph_assessment(candidate,&json!({"sourceId":mapping["sourceId"],"sourceSha256":mapping["sourceSha256"],"sourceScopeDigest":mapping["sourceScopeDigest"],"originalIndependentWitnessSha256s":mapping["originalIndependentWitnessSha256s"],"supportKind":"independent-assessment"}))?}else{candidate.clone()};
        return Ok(json!({"state":if passed{"whole-workflow-differential-improvement-qualified"}else{"whole-workflow-revision-not-qualified"},
            "baselineCapsule":baseline,"candidateCapsule":qualified,"actualEvaluatedCandidateCapsuleDigest":candidate["digest"],"exactStageReplacements":replacement["exactReplacedStages"],
            "originalOutcomeAssessment":mapping,"actualFullGraphDifferentialReceipts":cur["receipts"],
            "originalOutcomeFailuresCorrected":fixes,"originallyCorrectBehaviorRegressions":regressions,"remainingCandidateFailures":new_failures,"unresolvedBaselineOutcomeComparisons":unknown,
            "actualBaselineProgramBlockedCases":blocked_cases,"unaffectedCompletedStageChanges":unaffected_changes,"actualAffectedStageIdentities":affected,
            "actualWholeWorkflowImprovementEstablished":passed,"actualMeasuredWholeWorkflowEfficiencyImprovementEstablished":efficiency&&passed,
            "actualSameOriginalCasesNativeWorkComparison":{"baselineNativeSteps":old_steps,"candidateNativeSteps":new_steps,"baselineNativePrimitiveWork":old_work,"candidateNativePrimitiveWork":new_work,"exactIdenticalAssessmentScope":true},
            "recommendedRetention":if passed{"replace-exact-baseline-after-owner-review"}else{"retain-existing-baseline"},"allTerminalOriginalOutcomeRolesAssessed":true,"allExposedUnconsumedOriginalOutputRolesAssessed":true,"internalConsumedOutputsIndependentlyQualified":false,
            "rollbackBaselineCapsuleDigest":baseline["digest"],"requiresSeparateHostSourceRevalidationAndActivation":true,
            "activationAuthorized":false,"publicationAuthorized":false,"externalEffectsAuthorized":false}));
    }

    let row=&cases[at];let phase=st(&cur,"phase")?.to_owned();
    let cap=if phase=="baseline"{baseline}else if phase=="candidate"{candidate}else{return Err("E_INTEGRITY: unknown whole workflow evaluation phase".into());};
    let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(128<<20);
    let held=(q.to_string().len() as u64).saturating_add(cur.to_string().len() as u64).saturating_mul(4).saturating_add(65536);
    let grant=json!({"memoryBytes":memory.checked_sub(held).filter(|m|*m>0).ok_or("E_RESOURCE: whole workflow parent state grant")?,
        "steps":q["grant"]["steps"].as_u64().or_else(||q["grant"]["work"].as_u64()).unwrap_or(8000)});
    if cur["child"].is_null(){let start=super::native_skill::start(&json!({"capsule":cap,"inputs":row["input"],
        "requestId":format!("whole-{phase}-{at}"),"grant":grant}),c)?;cur["child"]=start["checkpoint"].clone();}
    let actual=super::native_skill::resume(&json!({"checkpoint":cur["child"],"grant":grant}),c)?;
    if actual["state"]=="suspended"{cur["child"]=actual["checkpoint"].clone();}
    else if phase=="baseline"&&actual["state"]=="blocked"&&actual["blocker"]["kind"]=="program"{
        let blocked=st(&actual,"stageId")?;
        let prefix=actual["completedStageReceipts"].as_array().ok_or("E_EVIDENCE: actual blocked baseline completed prefix")?;
        let stages=baseline["body"]["stages"].as_array().ok_or("E_INTEGRITY: baseline stage identities")?;
        if actual["skillDigest"]!=baseline["digest"]||actual["requestId"]!=format!("whole-baseline-{at}")||actual["executionEstablished"]!=false||actual["externalEffectsAuthorized"]!=false||
            !affected.contains(blocked)||stages.get(prefix.len()).is_none_or(|s|s["id"]!=blocked)||prefix.iter().enumerate().any(|(i,r)|r["stageId"]!=stages[i]["id"]||r["programDigest"]!=stages[i]["programDigest"]||r["outputDigest"].as_str().is_none_or(|p|!hex(p))){
            return Ok(json!({"state":"whole-workflow-independent-execution-blocked","actualExecution":actual,"actualBlockerWithinSelectedRepairDependencyClosure":false,"activationAuthorized":false,"externalEffectsAuthorized":false}));
        }
        // A genuine baseline program fault is observed behavior. Execute
        // the frozen revised graph on exactly the same fresh original input.
        cur["child"]=Value::Null;cur["baseline"]=actual;cur["phase"]=json!("candidate");
    }
    else if actual["state"]=="completed"{
        cur["child"]=Value::Null;
        if phase=="baseline"{cur["baseline"]=actual;cur["phase"]=json!("candidate");}
        else{
            let old=&cur["baseline"];if old["skillDigest"]!=baseline["digest"]||actual["skillDigest"]!=candidate["digest"]||old["requestId"]!=format!("whole-baseline-{at}")||actual["requestId"]!=format!("whole-candidate-{at}")||actual["executionEstablished"]!=true||actual["externalEffectsAuthorized"]!=false{
                return Err("E_INTEGRITY: actual old/new graph execution identity changed".into());
            }
            let blocked=old["state"]=="blocked";if !blocked&&(old["state"]!="completed"||old["externalInputDigest"]!=actual["externalInputDigest"]){return Err("E_INTEGRITY: baseline comparison lacks actual completion or identical original inputs".into());}
            let old_receipts=if blocked{&old["completedStageReceipts"]}else{&old["stageReceipts"]};
            let old_receipts=old_receipts.as_array().ok_or("E_EVIDENCE: actual baseline execution receipts")?;
            let new_receipts=actual["stageReceipts"].as_array().ok_or("E_EVIDENCE: actual revised graph stage receipts")?;
            let mut prefix_comparisons=Vec::new();let mut unaffected_changes=0usize;
            for previous in old_receipts{
                let stage=st(previous,"stageId")?;let current=new_receipts.iter().find(|r|r["stageId"]==stage).ok_or("E_EVIDENCE: revised original completed stage absent")?;
                let same=previous["outputDigest"]==current["outputDigest"];let unchanged_required=!affected.contains(stage);
                if unchanged_required&&(!same||previous["programDigest"]!=current["programDigest"]||previous["inputDigest"]!=current["inputDigest"]){unaffected_changes+=1;}
                prefix_comparisons.push(json!({"stageId":stage,"baselineOutputDigest":previous["outputDigest"],"candidateOutputDigest":current["outputDigest"],"exactCompletedOutputPreserved":same,"stageOutsideSelectedRepairDependencyClosure":unchanged_required}));
            }
            let mut rows=Vec::new();
            for(ptr,want)in row["expected"].as_object().unwrap(){
                let b=actual["results"].pointer(ptr).ok_or("E_EVIDENCE: revised full graph terminal result absent")?;
                let (baseline_matched,baseline_value,baseline_basis)=if !blocked{
                    let a=old["results"].pointer(ptr).ok_or("E_EVIDENCE: original full graph terminal result absent")?;(json!(a==want),json!(sha(&a.to_string())),"actual-baseline-original-output")
                }else{let stage=strip_stage(ptr);if let Some(previous)=old_receipts.iter().find(|r|r["stageId"]==stage){
                    let current=new_receipts.iter().find(|r|r["stageId"]==stage).ok_or("E_EVIDENCE: revised original terminal stage receipt absent")?;
                    if previous["outputDigest"]==current["outputDigest"]{(json!(b==want),json!(sha(&b.to_string())),"actual-completed-baseline-output-content-identical")}
                    else{(Value::Null,Value::Null,"baseline-completed-output-changed-but-leaf-value-unavailable")}
                }else{(json!(false),Value::Null,"actual-baseline-program-fault-prevented-output")}};
                rows.push(json!({"originalWorkflowPort":ptr,"originalExpectedValueSha256":sha(&want.to_string()),"actualBaselineValueSha256":baseline_value,"actualCandidateValueSha256":sha(&b.to_string()),
                    "baselineMatched":baseline_matched,"baselineOutcomeBasis":baseline_basis,"candidateMatched":b==want}));
            }
            let work=|receipts:&[Value]|receipts.iter().try_fold(0u64,|acc,r|acc.checked_add(r["actualNativeExecutionReceipt"]["totalNativeWork"].as_u64()?));
            let receipt=json!({"originalInputSha256":row["inputPin"],"originalOutcomeComparisons":rows,"actualBaselineNativeSteps":if blocked{Value::Null}else{old["totalSteps"].clone()},"actualCandidateNativeSteps":actual["totalSteps"],
                "actualBaselineNativeWork":if blocked{None}else{work(old_receipts)},"actualCandidateNativeWork":work(new_receipts),"actualBaselineProgramBlocked":blocked,"actualBaselineProgramBlocker":if blocked{old["blocker"].clone()}else{Value::Null},
                "actualBaselineBlockedStage":if blocked{old["stageId"].clone()}else{Value::Null},"baselineActualStageReceipts":old_receipts,"candidateActualStageReceipts":new_receipts,
                "actualCompletedStageOutputComparisons":prefix_comparisons,"unaffectedCompletedStageChanges":unaffected_changes,"baselineExecutedCapsuleDigest":old["skillDigest"],"candidateExecutedCapsuleDigest":actual["skillDigest"]});
            cur["receipts"].as_array_mut().unwrap().push(receipt);cur["at"]=json!(at+1);cur["phase"]=json!("baseline");cur["baseline"]=Value::Null;
        }
    }else{return Ok(json!({"state":"whole-workflow-independent-execution-blocked","actualExecution":actual,"activationAuthorized":false,"externalEffectsAuthorized":false}));}
    Ok(json!({"state":"continue-whole-workflow-differential-assessment","wholeWorkflowCheckpoint":seal(&cur),"completedComparisons":cur["at"],
        "activationAuthorized":false,"externalEffectsAuthorized":false}))
}
