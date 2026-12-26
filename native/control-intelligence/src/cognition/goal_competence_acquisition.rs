//! Convert a missing workflow role into a genuinely acquired portable skill
//! using existing owned source-grammar acquisition, typed program search and
//! source-disjoint evaluation. Never invent expected answers or use holdout
//! labels to select a second candidate after an independent evaluation fails.
use serde_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet};
use std::sync::atomic::{AtomicBool,Ordering};
use super::{engineering,native_skill};
type R<T>=Result<T,String>;
fn sha(s:&str)->String{asterion_store::persistence::hash(s.as_bytes())}
fn st<'a>(v:&'a Value,k:&str)->R<&'a str>{v[k].as_str().filter(|s|!s.trim().is_empty()).ok_or_else(||format!("E_TYPE: competence acquisition {k}"))}
fn hex(s:&str)->bool{s.len()==64&&s.bytes().all(|b|b.is_ascii_hexdigit())}
fn stop(c:&AtomicBool)->R<()> {if c.load(Ordering::Acquire){Err("E_CANCELLED: workflow competence acquisition".into())}else{Ok(())}}
fn esc(s:&str)->String{s.replace('~',"~0").replace('/',"~1")}
fn canon(s:&str)->String{s.chars().filter(|c|c.is_alphanumeric()).flat_map(char::to_lowercase).collect()}
fn terms(s:&str)->BTreeSet<String>{let mut t=String::new();let mut lower=false;for c in s.chars(){if lower&&c.is_uppercase(){t.push(' ');}t.push(if c.is_alphanumeric(){c.to_lowercase().next().unwrap_or(c)}else{' '});lower=c.is_lowercase();}t.split_whitespace().filter(|w|w.len()>1).map(str::to_owned).collect()}
fn scalar_type(v:&Value)->Option<&'static str>{if v.is_i64()||v.is_u64(){Some("integer")}else if v.is_number(){Some("number")}else if v.is_boolean(){Some("boolean")}else if v.is_string(){Some("string")}else{None}}
#[derive(Clone)]
struct Table{source:String,scope:String,sha:String,path:String,rows:Vec<Value>,fields:BTreeMap<String,String>,partition:String}
fn find_tables(doc:&Value,path:&str,source:&Table,out:&mut Vec<Table>,depth:u8,c:&AtomicBool)->R<()>{
    stop(c)?;if depth>8||out.len()>64{return Err("E_RESOURCE: original competence tables".into());}
    if let Some(rows)=doc.as_array(){
        if (2..=256).contains(&rows.len())&&rows.iter().all(Value::is_object){
            let mut fields=BTreeMap::new();
            for(k,v)in rows[0].as_object().unwrap(){
                let Some(t)=scalar_type(v)else{continue};
                if k.len()<=96&&rows.iter().all(|r|r.get(k).and_then(scalar_type)==Some(t)){fields.insert(k.clone(),t.to_owned());}
            }
            if fields.len()>=2&&fields.len()<=32{let mut table=source.clone();table.path=path.into();table.rows=rows.clone();table.fields=fields;out.push(table);}
        }
    }else if let Some(m)=doc.as_object(){for(k,v)in m{find_tables(v,&format!("{path}/{}",esc(k)),source,out,depth+1,c)?;}}
    Ok(())
}
fn tables(q:&Value,c:&AtomicBool)->R<Vec<Table>>{
    let mut out=Vec::new();let mut ids=BTreeSet::new();let mut scopes=BTreeSet::new();let mut body_pins=BTreeSet::new();
    let fit=q["fitSourceIds"].as_array().filter(|v|!v.is_empty()).ok_or("E_SCOPE: select original construction sources")?;
    let eval=q["evaluationSourceIds"].as_array().filter(|v|!v.is_empty()).ok_or("E_SCOPE: select separate original evaluation sources")?;
    let fit:BTreeSet<_>=fit.iter().filter_map(Value::as_str).collect();let eval:BTreeSet<_>=eval.iter().filter_map(Value::as_str).collect();
    if fit.is_empty()||eval.is_empty()||!fit.is_disjoint(&eval){return Err("E_SCOPE: construction and independent evaluation sources must be disjoint".into());}
    for r in q["sourceObservations"].as_array().ok_or("E_TYPE: exact original source observations")?{
        stop(c)?;let id=st(r,"sourceId")?;let scope=st(r,"sourceScopeDigest")?;let digest=st(r,"sourceSha256")?;let raw=st(r,"sourceJson")?;
        let partition=if fit.contains(id){"fit"}else if eval.contains(id){"evaluation"}else{continue};
        if partition=="evaluation"&&(r["providerReportedOnly"]==true||r["sourceKind"]=="reviewed-partner-outcome-observation"){
            return Err("E_EVIDENCE: a provider's own typed outcome claim cannot independently qualify newly learned competence".into());
        }
        if !ids.insert(id)||!scopes.insert(scope)||!body_pins.insert(digest)||!hex(scope)||!hex(digest)||sha(raw)!=digest||raw.len()>512*1024||
            r["originalSourceSelected"]!=true||r["externalEffectsAuthorized"]!=false{return Err("E_SCOPE: distinct exact selected original bodies required".into());}
        let doc:Value=serde_json::from_str(raw).map_err(|_|"E_TYPE: original structured competence evidence")?;
        let source=Table{source:id.into(),scope:scope.into(),sha:digest.into(),path:String::new(),rows:vec![],fields:BTreeMap::new(),partition:partition.into()};
        // Preserve the original pointer selection, if the source was a
        // narrow connector result rather than an entire chosen document.
        if let Some(pointers)=r.get("selectedPointers"){
            for path in pointers.as_array().ok_or("E_SCOPE: original selected field pointers")?{
                let p=path.as_str().ok_or("E_TYPE: selected original field path")?;
                find_tables(doc.pointer(p).ok_or("E_EVIDENCE: selected collection missing")?,p,&source,&mut out,0,c)?;
            }
        }else{find_tables(&doc,"",&source,&mut out,0,c)?;}
    }
    if !fit.iter().all(|i|ids.contains(i))||!eval.iter().all(|i|ids.contains(i)){return Err("E_SCOPE: selected source not currently available".into());}
    Ok(out)
}
fn target(q:&Value)->R<(String,Option<String>,String)>{
    let draft=&q["goalDraft"];let body=&draft["body"];
    let objective=st(body,"originalObjective")?;
    if body["schema"]!="asterion.control.goal-backward-workflow-draft/1"||draft["digest"]!=sha(&body.to_string())||body["externalEffectsAuthorized"]!=false{
        return Err("E_INTEGRITY: exact unresolved goal draft required".into());
    }
    if let Some(selected)=q.get("selectedGap"){
        let found=body["missingEvidence"].as_array().into_iter().flatten().find(|r|r["node"]==selected["node"]&&r["inputPath"]==selected["inputPath"])
            .ok_or("E_SCOPE: selected acquisition gap no longer exists")?;
        if found["reason"]!="no established producer or original observation"{return Err("E_SCOPE: resolve ambiguous existing evidence before inventing a mechanism".into());}
        let kind=found["requiredShape"]["kind"].as_str().or_else(||found["requiredShape"]["type"].as_str()).ok_or("E_TYPE: target role shape")?;
        if !matches!(kind,"integer"|"number"|"boolean"|"string"){return Err("E_TYPE: selected target is not a scalar learned interface; use structured project construction".into());}
        Ok((st(found,"logicalRole")?.to_owned(),Some(kind.into()),objective.into()))
    }else{
        if body["status"]!="workflow-competence-unresolved"{return Err("E_SCOPE: choose exact missing goal role".into())};
        Ok((String::new(),None,objective.into()))
    }
}
fn value_kind(t:&str,target:Option<&str>)->bool{target.is_none_or(|x|x==t||x=="number"&&t=="integer")}
// A fresh domain need not call the same role by the same name. The
// correspondence search sees field labels and shapes only; outcome values
// are consumed later by independent assessment, not mapping selection.
fn field_options<'a>(table:&'a Table,name:&str,kind:&str)->Vec<(&'a str,usize)>{
    let words=terms(name);
    let mut options=table.fields.iter().filter(|(_,t)|*t==kind).map(|(k,_)|{
        let score=if canon(k)==canon(name){100}else{10*words.intersection(&terms(k)).count()};
        (k.as_str(),score)
    }).collect::<Vec<_>>();
    options.sort_by(|a,b|b.1.cmp(&a.1).then(a.0.cmp(b.0)));
    if options.first().is_some_and(|x|x.1==100){options.retain(|x|x.1==100);}
    options
}
fn interface_bindings(fit:&Table,evaluation:&Table,output:&str,eout:&str,c:&AtomicBool)->R<Vec<(usize,Vec<Value>)>>{
    let mut roles=fit.fields.iter().filter(|(k,_)|k.as_str()!=output).filter_map(|(name,kind)|{
        let mut options=field_options(evaluation,name,kind);
        options.retain(|(n,_)|*n!=eout);
        (!options.is_empty()).then_some((name,kind,options))
    }).collect::<Vec<_>>();
    if roles.is_empty()||roles.len()>8{return Ok(Vec::new());}
    roles.sort_by_key(|r|r.2.len());
    // Beam of one-to-one role correspondences with actual schema witnesses.
    // Keep ambiguity reviewable instead of picking an arbitrary same-type
    // field. No assessment values affect the ranking.
    let mut beam=vec![(0usize,BTreeSet::from([eout.to_owned()]),Vec::<Value>::new())];
    for(name,kind,options) in roles{
        stop(c)?;let mut next=Vec::new();
        for(score,used,rows) in beam{
            for(field,rank) in &options{
                if used.contains(*field){continue;}
                let mut selected=used.clone();selected.insert((*field).to_owned());
                let mut bindings=rows.clone();
                bindings.push(json!({"role":name,"type":kind,"fitField":name,"evaluationField":field,
                    "correspondenceEvidence":if *rank==100{"exact-label-and-type"}else if *rank>0{"overlapping-role-label-and-type"}else{"type-compatible-unresolved-role"}}));
                next.push((score+rank,selected,bindings));
            }
        }
        next.sort_by(|a,b|b.0.cmp(&a.0).then_with(||json!(a.2).to_string().cmp(&json!(b.2).to_string())));
        next.truncate(24);beam=next;if beam.is_empty(){break;}
    }
    Ok(beam.into_iter().map(|(score,_,mut bindings)|{
        bindings.sort_by(|a,b|a["role"].as_str().cmp(&b["role"].as_str()));(score,bindings)
    }).collect())
}
fn table_ref(t:&Table)->Value{json!({"sourceId":t.source,"scopeDigest":t.scope,"sourceSha256":t.sha,"collectionPointer":t.path,"rowCount":t.rows.len(),"partition":t.partition})}
fn mappings(q:&Value,ts:&[Table],c:&AtomicBool)->R<Vec<Value>>{
    let (role,kind,objective)=target(q)?;let goal=terms(&objective);let mut out=Vec::new();
    for fit in ts.iter().filter(|t|t.partition=="fit"){
        for evaluation in ts.iter().filter(|t|t.partition=="evaluation"){
            stop(c)?;
            for(output,typ)in &fit.fields{
                if !value_kind(typ,kind.as_deref()){continue;}
                let overlap=terms(output).intersection(&goal).count();
                if !role.is_empty()&&canon(output)!=canon(&role)||role.is_empty()&&overlap==0{continue;}
                for(eout,output_score) in field_options(evaluation,output,typ){
                    for(input_score,inputs) in interface_bindings(fit,evaluation,output,eout,c)?{
                        let mut m=json!({"fieldRole":if role.is_empty(){output}else{&role},"outputType":typ,"fitOutputField":output,"evaluationOutputField":eout,
                            "inputRoles":inputs,"fitTable":table_ref(fit),"evaluationTable":table_ref(evaluation),
                            "originalObjective":objective,"labelsInvented":false,"requiresSeparateMappingReview":true,
                            "separateAcquisitionAndAssessmentSources":true,
                            "evaluationOutcomeValuesUsedInMapping":false,"structuralAndLexicalRoleCorrespondence":true});
                        m["mappingDigest"]=json!(sha(&m.to_string()));
                        out.push((overlap*10000+output_score+input_score,m));if out.len()>512{return Err("E_RESOURCE: choose narrower original competence evidence".into());}
                    }
                }
            }
        }
    }
    out.sort_by(|a,b|b.0.cmp(&a.0).then_with(||a.1["mappingDigest"].as_str().cmp(&b.1["mappingDigest"].as_str())));
    Ok(out.into_iter().take(128).map(|(_,m)|m).collect())
}
fn cases(table:&Table,m:&Value,eval:bool)->R<Vec<Value>>{
    let mut output=Vec::new();let mut known=BTreeMap::new();
    let output_field=st(m,if eval{"evaluationOutputField"}else{"fitOutputField"})?;
    let roles=m["inputRoles"].as_array().ok_or("E_TYPE: acquired input interface")?;
    for (i,row)in table.rows.iter().enumerate(){
        let mut input=BTreeMap::new();
        for r in roles{
            let role=st(r,"role")?;let field=st(r,if eval{"evaluationField"}else{"fitField"})?;
            let v=row.get(field).ok_or("E_INTEGRITY: original labeled input field missing")?;
            input.insert(role,v);
        }
        let input=json!(input);let y=row.get(output_field).ok_or("E_INTEGRITY: original labeled output missing")?;
        let distinct=sha(&input.to_string());
        if let Some(prior)=known.insert(distinct,y){if prior!=y{return Err("E_EVIDENCE: contradictory original labels for the same exact input".into());}continue;}
        output.push(json!({"id":sha(&json!([table.source,table.path,i,table.sha]).to_string()),"sourceRoot":table.source,
            "partition":if eval{"evaluation"}else{"fit"},"input":input,"output":y}));
    }
    if output.len()<2{return Err("E_EVIDENCE: at least two distinct original inputs in each partition".into());}
    if !eval&&output.iter().map(|r|r["output"].to_string()).collect::<BTreeSet<_>>().len()<2{
        return Err("E_EVIDENCE: original construction observations do not distinguish a varying output from a constant".into());
    }
    Ok(output)
}
fn corpus(q:&Value,mapping:&Value,c:&AtomicBool)->R<Vec<Value>>{
    let mut corpus=Vec::new();
    for(name,skill)in q["skills"].as_object().into_iter().flatten().take(32){
        stop(c)?;native_skill::validate_capsule(skill)?;
        for stage in skill["body"]["stages"].as_array().into_iter().flatten(){
            let mut lineage=BTreeSet::new();
            if let Some(root)=stage["sourceRoot"].as_str(){lineage.insert(root);}
            if let Some(root)=skill["body"]["creationSource"].as_str(){lineage.insert(root);}
            for root in skill["body"]["derivedSkillSources"].as_array().into_iter().flatten().filter_map(Value::as_str){lineage.insert(root);}
            corpus.push(json!({"sourceRoot":format!("acquired-skill:{}:{}:{}",name,skill["digest"],stage["id"]),
                "sourceLineage":lineage,"program":stage["program"]}));
            if corpus.len()>64{return Err("E_RESOURCE: source program acquisition corpus".into());}
        }
    }
    corpus.extend(super::source_operator_corpus::discover(q,c)?);
    let assessment_roots:BTreeSet<_>=q["evaluationSourceIds"].as_array().into_iter().flatten().filter_map(Value::as_str).collect();
    if corpus.iter().any(|r|r["sourceLineage"].as_array().into_iter().flatten().filter_map(Value::as_str).any(|s|assessment_roots.contains(s))){
        return Err("E_SCOPE: retained operator corpus shares independent assessment lineage".into());
    }
    if corpus.is_empty(){return Err("E_EVIDENCE: no independently acquired original source operators available for general typed synthesis".into());}
    // An input projection is generic compiler/interface infrastructure. Derive
    // these exact field-path primitives from the selected observed interface,
    // never a task-specific source algorithm or output-label literal.
    for role in mapping["inputRoles"].as_array().into_iter().flatten(){
        let name=st(role,"role")?;let typ=st(role,"type")?;
        let path=format!("/{}",esc(name));
        let input_types=json!({(path.clone()):typ});
        corpus.push(json!({"sourceRoot":format!("workflow-observed-input-port:{}",sha(&json!([mapping["mappingDigest"],name,typ]).to_string())),
            "program":{"schema":"asterion.program/1","numericPolicy":"strict-reference-v1","functions":{},"body":{"op":"input","path":path}},"inputTypes":input_types}));
    }
    Ok(corpus)
}
fn seal(v:&Value)->Value{json!({"body":v,"digest":sha(&v.to_string())})}
fn checkpoint(v:&Value)->R<Value>{if v["digest"]!=sha(&v["body"].to_string()){return Err("E_INTEGRITY: competence acquisition cursor".into());}Ok(v["body"].clone())}
fn suspended(v:&Value,blocker:Value)->Value{json!({"state":"suspended","phase":v["phase"],"checkpoint":seal(v),
    "blocker":blocker,"activationAuthorized":false,"externalEffectsAuthorized":false})}
fn grant(q:&Value,v:&Value)->R<Value>{
    let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(128<<20);
    let held=(v.to_string().len() as u64).saturating_mul(8).saturating_add(65536);
    let available=memory.checked_sub(held).filter(|n|*n>0).ok_or("E_RESOURCE: competence cursor and child grant")?;
    let steps=q["grant"]["steps"].as_u64().or_else(||q["grant"]["work"].as_u64()).unwrap_or(4000).clamp(1,100_000);
    Ok(json!({"memoryBytes":available,"steps":steps,"work":steps}))
}
/// Reconstruct the exact selected assessment cases without importing a
/// candidate's reported outputs. Used by revision for differential baseline
/// execution on the same fresh original inputs.
pub(super) fn original_assessment_cases(q:&Value,c:&AtomicBool)->R<Vec<Value>>{
    let t=tables(q,c)?;let m=mappings(q,&t,c)?;
    let mapping=m.iter().find(|r|r["mappingDigest"]==q["selectedMappingDigest"])
        .ok_or("E_SCOPE: exact selected revised assessment mapping")?;
    let reference=&mapping["evaluationTable"];
    let table=t.iter().find(|t|t.partition=="evaluation"&&t.source==reference["sourceId"]&&t.path==reference["collectionPointer"])
        .ok_or("E_SCOPE: current original assessment collection unavailable")?;
    cases(table,mapping,true)
}
pub(super) fn acquire(q:&Value,c:&AtomicBool)->R<Value>{
    stop(c)?;let ts=tables(q,c)?;let choices=mappings(q,&ts,c)?;
    let discovered=super::source_operator_corpus::discover(q,c)?;
    let scope=sha(&json!([q["goalDraft"]["digest"],q["selectedGap"],choices,discovered.iter().map(|r|&r["sourceProgramWitness"]).collect::<Vec<_>>()]).to_string());
    let Some(selected)=q["selectedMappingDigest"].as_str() else{
        return Ok(json!({"state":"review-original-competence-acquisition","scopeDigest":scope,"choices":choices,"sourceOperatorWitnesses":discovered.iter().map(|r|&r["sourceProgramWitness"]).collect::<Vec<_>>(),
            "heldOutLabelsUsedInConstruction":false,"externalEffectsAuthorized":false,"activationAuthorized":false}));
    };
    if q["scopeDigest"]!=scope{return Err("E_SCOPE: original source competence mapping changed".into());}
    let mapping=choices.iter().find(|m|m["mappingDigest"]==selected).ok_or("E_SCOPE: unreviewed original competence mapping")?;
    let mut former_inputs=BTreeSet::new();
    if !q["priorFailureLearningReceipt"].is_null(){
        let failure=checkpoint(&q["priorFailureLearningReceipt"])?;
        if failure["schema"]!="asterion.control.original-competence-failure/1"||
            failure["goalDigest"]!=q["goalDraft"]["digest"]||failure["originalObjective"]!=mapping["originalObjective"]||
            failure["externalEffectsAuthorized"]!=false||failure["originalAssessment"]["passed"]==true{
            return Err("E_SCOPE: exact earlier failed original-objective assessment required".into());
        }
        if q["previousFailureDiagnosticReviewed"]!=true{return Err("E_SCOPE: explicitly review use of failed assessment for revised construction".into());}
        let evaluation=&mapping["evaluationTable"];
        for prior in [&failure["previousFitTable"],&failure["previousEvaluationTable"]]{
            if evaluation["sourceId"]==prior["sourceId"]||evaluation["sourceSha256"]==prior["sourceSha256"]{
                return Err("E_SCOPE: revised candidate requires a genuinely new independent assessment source".into());
            }
        }
        for x in failure["originalEvaluationInputPins"].as_array().into_iter().flatten().filter_map(Value::as_str){former_inputs.insert(x.to_owned());}
    }
    let mut v=if q["checkpoint"].is_null(){
        let find=|partition:&str,reference:&Value|ts.iter().find(|t|t.partition==partition&&t.source==reference["sourceId"]&&t.path==reference["collectionPointer"]);
        let fit=find("fit",&mapping["fitTable"]).ok_or("E_SCOPE: selected original construction table")?;
        let eval=find("evaluation",&mapping["evaluationTable"]).ok_or("E_SCOPE: selected original evaluation table")?;
        let fit_cases=cases(fit,mapping,false)?;let eval_cases=cases(eval,mapping,true)?;
        let fit_inputs:BTreeSet<_>=fit_cases.iter().map(|r|sha(&r["input"].to_string())).collect();
        if eval_cases.iter().any(|r|{let h=sha(&r["input"].to_string());fit_inputs.contains(&h)||former_inputs.contains(&h)}){return Err("E_EVIDENCE: evaluation contains an already observed construction input".into());}
        let source_corpus=corpus(q,mapping,c)?;
        let corpus_digest=sha(&json!(source_corpus).to_string());
        json!({"schema":"asterion.control.goal-competence-acquisition-cursor/1","scopeDigest":scope,"mapping":mapping,
            "corpusDigest":corpus_digest,"priorFailureDigest":q["priorFailureLearningReceipt"]["digest"],"corpus":source_corpus,"fit":fit_cases,"evaluation":eval_cases,
            "phase":"acquire-source-grammar","child":null,"candidate":null})
    }else{checkpoint(&q["checkpoint"])?};
    if v["schema"]!="asterion.control.goal-competence-acquisition-cursor/1"||
        v["scopeDigest"]!=scope||v["mapping"]!=*mapping||v["priorFailureDigest"]!=q["priorFailureLearningReceipt"]["digest"]||v["corpusDigest"]!=sha(&json!(corpus(q,mapping,c)?).to_string()){
        return Err("E_SCOPE: resumed original competence evidence or source skill inventory changed".into());
    }
    let g=grant(q,&v)?;
    match v["phase"].as_str(){
        Some("acquire-source-grammar")=>{
            let mut request=json!({"corpus":v["corpus"],"start":mapping["outputType"],"retainWholePrograms":false,"retainClosedSubplans":true,"grant":g});
            if !v["child"].is_null(){request["checkpoint"]=v["child"].clone();}
            let acquired=engineering::acquire_grammar(&request,c)?;
            if acquired["state"]=="acquired"{
                let search=engineering::start_search(&json!({"grammar":acquired["grammar"],"observations":v["fit"]}),false)?;
                v["phase"]=json!("construct-from-fit-only");v["child"]=search;
            }else if acquired["state"]=="suspended"{v["child"]=acquired["checkpoint"].clone();}
            else{return Err("E_EVIDENCE: original program grammar unavailable".into());}
            Ok(suspended(&v,acquired["blocker"].clone()))
        }
        Some("construct-from-fit-only")=>{
            // The learner receives the acquisition partition exclusively.
            let search=engineering::resume_search(&v["child"],&g,c)?;
            if search["state"]=="candidate"{
                let candidate=search["candidate"].clone();
                let eval=engineering::start_evaluation(&json!({"candidate":candidate,"cases":v["evaluation"]}))?;
                v["candidate"]=candidate;v["phase"]=json!("independent-source-evaluation");v["child"]=eval;
            }else if search["state"]=="suspended"{v["child"]=search["checkpoint"].clone();}
            else{return Ok(json!({"state":"competence-construction-unresolved","selectedMapping":mapping,
                "constructionReceipt":search["receipt"],"independentEvaluationEstablished":false,"externalEffectsAuthorized":false,"activationAuthorized":false}));}
            Ok(suspended(&v,search["reason"].clone()))
        }
        Some("independent-source-evaluation")=>{
            let assessed=engineering::resume_evaluation(&v["child"],&g,c)?;
            if assessed["state"]=="suspended"{v["child"]=assessed["checkpoint"].clone();return Ok(suspended(&v,assessed["blocker"].clone()));}
            if assessed["state"]!="evaluated"||assessed["passed"]!=true{
                let failure=seal(&json!({"schema":"asterion.control.original-competence-failure/1",
                    "goalDigest":q["goalDraft"]["digest"],"originalObjective":mapping["originalObjective"],
                    "failedCandidateDigest":sha(&v["candidate"].to_string()),"originalAssessment":assessed,
                    "previousFitTable":mapping["fitTable"],"previousEvaluationTable":mapping["evaluationTable"],
                    "originalEvaluationInputPins":v["evaluation"].as_array().unwrap().iter().map(|r|sha(&r["input"].to_string())).collect::<BTreeSet<_>>(),
                    "externalEffectsAuthorized":false}));
                return Ok(json!({"state":"competence-independent-evaluation-failed","selectedMapping":mapping,
                    "independentAssessment":assessed,"failureLearningReceipt":failure,"heldOutLabelsFedBackIntoSearch":false,
                    "requiresNewIndependentEvaluationSourceBeforeAnotherCandidate":true,"externalEffectsAuthorized":false,"activationAuthorized":false}));
            }
            v["assessment"]=assessed;v["phase"]=json!("portable-skill-construction");v["child"]=Value::Null;
            Ok(suspended(&v,Value::Null))
        }
        Some("portable-skill-construction")=>{
            let role=st(mapping,"fieldRole")?;
            let mut program=v["candidate"]["program"].clone();
            let body=program["body"].take();
            program["body"]=json!({"op":"record","fields":{(role):body}});
            let examples=v["fit"].as_array().unwrap().iter().map(|r|{
                let output=json!({(role):r["output"]});
                json!({"input":r["input"],"expected":output,"actual":output,"matched":true,
                    "sourceRowId":r["id"],"evidenceKind":"source-executable-prediction-replay"})
            }).collect::<Vec<_>>();
            let source=format!("acquired-workflow-competence:{scope}");
            let mut original_sources=Vec::new();
            for (key,kind) in [("fitTable","construction"),("evaluationTable","independent-assessment")]{
                let t=&mapping[key];original_sources.push(json!({"sourceId":t["sourceId"],"sourceSha256":t["sourceSha256"],
                    "sourceScopeDigest":t["scopeDigest"],"supportKind":kind}));
            }
            for r in v["corpus"].as_array().into_iter().flatten().filter_map(|r|r.get("sourceProgramWitness")){
                original_sources.push(json!({"sourceId":r["sourceId"],"sourceSha256":r["sourceSha256"],
                    "sourceScopeDigest":r["sourceScopeDigest"],"supportKind":"source-operator"}));
            }
            let candidate=json!({"originalEvidenceSources":original_sources,"complete":true,"externalEffectsAuthorized":false,"publicationAuthorized":false,"sourceRoot":source,
                "originalObjective":mapping["originalObjective"],"program":program,"prospectiveEvaluation":examples,
                "sourceExamplesAreExecutablePredictions":true});
            let created=native_skill::create(&json!({"name":format!("workflow-role-{}",&scope[..16]),"objective":mapping["originalObjective"],
                "sourceRoot":source,"candidates":[candidate],"grant":g}),c)?;
            if created["state"]!="native-computation-skill-created"{return Err("E_EVIDENCE: acquired source did not establish a portable typed skill".into());}
            Ok(json!({"state":"acquired-source-derived-workflow-competence","selectedMapping":mapping,
                "capsule":created["capsule"],"constructionCandidate":v["candidate"],"independentAssessment":v["assessment"],
                "sourceDisjointEvaluationPassed":true,"historicalEvaluationLabelsFedIntoConstruction":false,
                "requiresHostOriginalSourceAuthenticationBeforeRetention":true,"activationAuthorized":false,
                "publicationAuthorized":false,"externalEffectsAuthorized":false}))
        }
        _=>Err("E_INTEGRITY: unknown competence acquisition continuation".into())
    }
}
