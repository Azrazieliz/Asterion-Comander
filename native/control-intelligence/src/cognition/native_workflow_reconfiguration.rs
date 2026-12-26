//! Whole native workflow revision: preserve a live capability's exact
//! interface, replace independently derived source stages, execute old and
//! new complete graphs on separately sourced original outcome records,
//! preserve regression behavior across all terminal ports, and return a
//! reversible *candidate* (never an activation or production permission).
use serde_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet};
use std::sync::atomic::{AtomicBool,Ordering};
type R<T>=Result<T,String>;
fn sha(s:&str)->String{asterion_store::persistence::hash(s.as_bytes())}
fn st<'a>(v:&'a Value,k:&str)->R<&'a str>{v[k].as_str().filter(|s|!s.is_empty()).ok_or_else(||format!("E_TYPE: whole workflow revision {k}"))}
fn stop(c:&AtomicBool)->R<()>{if c.load(Ordering::Acquire){Err("E_CANCELLED: whole workflow revision".into())}else{Ok(())}}
fn seal(v:&Value)->Value{json!({"body":v,"digest":sha(&v.to_string())})}
fn cap_pin(b:&Value)->R<String>{asterion_store::operative::digest("control.native-skill.capsule",b).map_err(|e|e.to_string())}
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
    let mut replacements=Vec::new();let mut seen=BTreeSet::new();
    for row in rows{
        stop(c)?;
        let id=st(row,"baselineStageId")?;let candidate=&row["candidateCapsule"];
        super::native_skill::validate_capsule(candidate)?;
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
        let mut next=source.clone();next["id"]=json!(id);*current=next;
    }
    let identity=sha(&json!([baseline["digest"],replacements]).to_string());
    b["creationSource"]=json!(format!("source-derived-workflow-revision:{identity}"));
    b["reconfigurationLineage"]=json!({"originalCapsuleDigest":baseline["digest"],"exactStageReplacements":replacements,
        "publicInterfaceUnchanged":true,"previousQualificationNotCarriedForward":true});
    // Restore exact original DAG shape/links; recompute its capsule seal and
    // invoke the native validator across every actual consumer/producer port.
    let candidate=json!({"body":b,"digest":cap_pin(&b)?});
    super::native_skill::validate_capsule(&candidate)?;
    Ok(json!({"state":"whole-workflow-replacement-candidate","candidateCapsule":candidate,"exactReplacedStages":replacements,"externalEffectsAuthorized":false}))
}
fn old_support(cap:&Value)->(BTreeSet<String>,BTreeSet<String>,BTreeSet<String>){
    let mut ids=BTreeSet::new();let mut bodies=BTreeSet::new();let mut inputs=BTreeSet::new();
    for s in cap["body"]["stages"].as_array().into_iter().flatten(){
        if let Some(id)=s["sourceRoot"].as_str(){ids.insert(id.into());}
        for source in s["originalEvidenceSources"].as_array().into_iter().flatten(){
            if let Some(id)=source["sourceId"].as_str(){ids.insert(id.into());}
            if let Some(pin)=source["sourceSha256"].as_str(){bodies.insert(pin.into());}
        }
        for r in s["sourceExamples"].as_array().into_iter().flatten(){inputs.insert(sha(&r["input"].to_string()));}
    }
    (ids,bodies,inputs)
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
    stop(c)?;
    let replacement=replace(q,c)?;
    if replacement["state"]!="whole-workflow-replacement-candidate"{return Ok(replacement);}
    let baseline=&q["baselineCapsule"];let candidate=&replacement["candidateCapsule"];
    let mut input_ports=Vec::new();let mut output_ports=Vec::new();
    ports(&baseline["body"]["externalInputShape"],"",&mut input_ports);ports(&baseline["body"]["outputShape"],"",&mut output_ports);
    let producers:BTreeSet<_>=baseline["body"]["links"].as_array().into_iter().flatten().filter_map(|l|l["fromStage"].as_str()).collect();
    output_ports.retain(|(path,_)|!producers.contains(strip_stage(path)));
    if input_ports.is_empty()||output_ports.is_empty(){return Err("E_SCOPE: full portable workflow must expose independently assessable input and terminal outcome roles".into());}
    let (mut original_ids,mut original_bodies,mut historical_inputs)=old_support(baseline);
    let (new_ids,new_bodies,new_inputs)=old_support(candidate);
    original_ids.extend(new_ids);original_bodies.extend(new_bodies);historical_inputs.extend(new_inputs);
    let mut choices=Vec::new();let mut evidence=BTreeMap::new();let mut seen=BTreeSet::new();
    for src in q["sourceObservations"].as_array().into_iter().flatten(){
        let id=st(src,"sourceId")?;let pin=st(src,"sourceSha256")?;let raw=st(src,"sourceJson")?;let scope=st(src,"sourceScopeDigest")?;
        if !q["wholeWorkflowAssessmentSourceIds"].as_array().into_iter().flatten().any(|r|r==id){continue;}
        if !seen.insert(id)||original_ids.contains(id)||original_bodies.contains(pin)||scope.len()!=64||sha(raw)!=pin||
            src["originalSourceSelected"]!=true||src["externalEffectsAuthorized"]!=false||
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
            for(score,bindings)in mappings(&rows,&input_ports,&output_ports,c)?{
                let mut choice=json!({"sourceId":id,"sourceSha256":pin,"sourceScopeDigest":scope,"collectionPointer":path,
                    "tableKey":key,"bindings":bindings,"score":score,"rowCount":rows.len(),
                    "coversAllOriginalTerminalOutputPorts":true,"originalOutcomeValuesInvented":false});
                choice["mappingDigest"]=json!(sha(&choice.to_string()));choices.push(choice);
                if choices.len()>128{return Err("E_RESOURCE: narrow whole workflow assessment source scope".into());}
            }
            evidence.insert(key,rows);
        }
    }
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
        let mut input=json!({});let mut expected=BTreeMap::new();
        for b in mapping["bindings"].as_array().unwrap(){
            let ptr=st(b,"workflowPort")?;let value=row.pointer(st(b,"originalRowPointer")?).ok_or("E_EVIDENCE: original whole workflow assessment field missing")?.clone();
            if b["expectedOutput"]==true{expected.insert(ptr,value);}else{assign(&mut input,ptr,value)?;}
        }
        // Reject repeated historical per-stage source examples where the
        // external input record is fully represented in that stage.
        if input.as_object().unwrap().values().any(|v|historical_inputs.contains(&sha(&v.to_string()))){continue;}
        let pin=sha(&input.to_string());let expected=json!(expected);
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
        let mut fixes=0usize;let mut regressions=0usize;let mut new_failures=0usize;
        for r in cur["receipts"].as_array().unwrap(){for w in r["originalOutcomeComparisons"].as_array().unwrap(){
            if w["baselineMatched"]==false&&w["candidateMatched"]==true{fixes+=1;}
            if w["baselineMatched"]==true&&w["candidateMatched"]==false{regressions+=1;}
            if w["candidateMatched"]==false{new_failures+=1;}
        }}
        let passed=fixes>0&&regressions==0&&new_failures==0;
        return Ok(json!({"state":if passed{"whole-workflow-differential-improvement-qualified"}else{"whole-workflow-revision-not-qualified"},
            "baselineCapsule":baseline,"candidateCapsule":candidate,"exactStageReplacements":replacement["exactReplacedStages"],
            "originalOutcomeAssessment":mapping,"actualFullGraphDifferentialReceipts":cur["receipts"],
            "originalOutcomeFailuresCorrected":fixes,"originallyCorrectBehaviorRegressions":regressions,"remainingCandidateFailures":new_failures,
            "actualWholeWorkflowImprovementEstablished":passed,"allTerminalOriginalOutcomeRolesAssessed":true,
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
    else if actual["state"]=="completed"{
        cur["child"]=Value::Null;
        if phase=="baseline"{cur["baseline"]=actual;cur["phase"]=json!("candidate");}
        else{
            let old=&cur["baseline"];if old["skillDigest"]!=baseline["digest"]||actual["skillDigest"]!=candidate["digest"]{
                return Err("E_INTEGRITY: actual old/new graph execution identity changed".into());
            }
            let mut rows=Vec::new();
            for(ptr,want)in row["expected"].as_object().unwrap(){
                let a=old["results"].pointer(ptr).ok_or("E_EVIDENCE: original full graph terminal result absent")?;
                let b=actual["results"].pointer(ptr).ok_or("E_EVIDENCE: revised full graph terminal result absent")?;
                rows.push(json!({"originalWorkflowPort":ptr,"originalExpectedValueSha256":sha(&want.to_string()),
                    "actualBaselineValueSha256":sha(&a.to_string()),"actualCandidateValueSha256":sha(&b.to_string()),
                    "baselineMatched":a==want,"candidateMatched":b==want}));
            }
            let receipt=json!({"originalInputSha256":row["inputPin"],"originalOutcomeComparisons":rows,
                "baselineActualStageReceipts":old["stageReceipts"],"candidateActualStageReceipts":actual["stageReceipts"]});
            cur["receipts"].as_array_mut().unwrap().push(receipt);cur["at"]=json!(at+1);cur["phase"]=json!("baseline");cur["baseline"]=Value::Null;
        }
    }else{return Ok(json!({"state":"whole-workflow-independent-execution-blocked","actualExecution":actual,"activationAuthorized":false,"externalEffectsAuthorized":false}));}
    Ok(json!({"state":"continue-whole-workflow-differential-assessment","wholeWorkflowCheckpoint":seal(&cur),"completedComparisons":cur["at"],
        "activationAuthorized":false,"externalEffectsAuthorized":false}))
}
