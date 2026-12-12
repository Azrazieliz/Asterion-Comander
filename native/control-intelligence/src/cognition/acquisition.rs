//! Connected original-source -> constructed procedure -> independent execution.
//! Native acquisition, behavioral induction, discrimination and the protected
//! evaluator perform the work. Predictions and serialized definitions do not
//! become acquired competence. Storage and external effects stay host-owned.
use super::{engineering, induction, science};
use serde::{Deserialize,Serialize};
use serde_json::{json,Value};
use std::{collections::BTreeSet,sync::atomic::{AtomicBool,Ordering}};
const SCHEMA:&str="asterion.control.intellectual-acquisition/1";
#[derive(Clone,Debug,Serialize,Deserialize)]
#[serde(rename_all="camelCase",deny_unknown_fields)]
struct Cycle {
    schema:String,objective:String,phase:String,source_roots:BTreeSet<String>,
    source_request:Value,observations:Value,grammar:Value,source_cursor:Option<Value>,
    induction_cursor:Option<Value>,candidate:Value,evaluation_cursor:Option<Value>,
    assessment:Value,probe_cursor:Option<Value>,probe_inputs:Value,
    previous_candidates:Vec<Value>,gap:Value,transitions:u64,revision:u64,
    #[serde(default)] absolute_tolerances:Value,
    #[serde(default)] investigations:Vec<Value>,
    #[serde(default="default_strategy")] construction_strategy:String,
    #[serde(default)] scoped_cursor:Option<Value>,
    #[serde(default)] construction_history:Vec<Value>,
}
fn default_strategy()->String{"behavioral-composition".into()}
fn encode<T:Serialize>(v:&T)->Result<Value,String>{engineering::encode(v)}
fn seal(s:&Cycle)->Result<Value,String>{let v=encode(s)?;Ok(json!({"state":v,"digest":engineering::digest("control.acquisition-cycle",&v)?}))}
fn open(cp:&Value)->Result<Cycle,String>{
    if cp["digest"]!=engineering::digest("control.acquisition-cycle",&cp["state"])?{return Err("E_INTEGRITY: intellectual acquisition cursor".into());}
    let s:Cycle=serde_json::from_value(cp["state"].clone()).map_err(|e|format!("E_TYPE: acquisition cycle: {e}"))?;
    if s.schema!=SCHEMA||!matches!(s.phase.as_str(),"source"|"construct"|"awaiting-assessment"|"assess"|"assessed"|"experiment"|"awaiting-observation"|"needs-evidence")||
        !matches!(s.construction_strategy.as_str(),"behavioral-composition"|"scope-directed-construction"){
        return Err("E_REVISION: intellectual acquisition phase".into());
    }Ok(s)
}
fn report(s:&Cycle,state:&str,blocker:Value)->Result<Value,String>{
    Ok(json!({"state":state,"phase":s.phase,"checkpoint":seal(s)?,"candidate":s.candidate,
        "assessment":s.assessment,"gap":s.gap,"blocker":blocker,"sourceRoots":s.source_roots,
        "investigationHistory":s.investigations,
        "constructionStrategy":s.construction_strategy,"constructionHistory":s.construction_history,
        "priorBehavioralCursorRetained":s.scoped_cursor.is_some()&&s.induction_cursor.is_some(),
        "progress":{"transitionsTotal":s.transitions,"revision":s.revision},
        "objectiveComplete":false,"computationComplete":s.phase=="assessed",
        "retention":"dependent host task state; independent Knowledge retention requires existing owner authority",
        "attribution":{"external":"generic algorithms, supplied originals/measurements and independent assessment","native":"source-production acquisition, executable composition, observed trial execution and experiment ranking"},
        "canonicalWrite":false,"activationAuthorized":false,"generalIntelligenceQualified":false}))
}
fn start(q:&Value)->Result<Cycle,String>{
    let rows=engineering::observations(&q["observations"],true)?;
    let corpus=q["corpus"].as_array().filter(|v|!v.is_empty()).ok_or("E_EVIDENCE: original executable source corpus required")?;
    let mut source_roots:BTreeSet<String>=rows.iter().map(|r|r.source_root.clone()).collect();
    for row in corpus{
        source_roots.insert(engineering::nonempty(row,"sourceRoot")?);
        if let Some(lineage)=row["sourceLineage"].as_array(){for root in lineage{source_roots.insert(root.as_str().filter(|s|!s.is_empty()).ok_or("E_PROVENANCE: source lineage")?.into());}}
    }
    let objective=q["objectiveId"].as_str().filter(|s|!s.is_empty()).map(str::to_owned)
        .unwrap_or(engineering::digest("control.acquisition-objective",&json!({"corpus":corpus,"observations":rows}))?);
    Ok(Cycle{schema:SCHEMA.into(),objective,phase:"source".into(),source_roots,
        source_request:json!({"corpus":corpus,"start":q["resultType"].as_str().unwrap_or("any")}),
        observations:json!(rows),grammar:Value::Null,source_cursor:None,induction_cursor:None,
        candidate:Value::Null,evaluation_cursor:None,assessment:Value::Null,probe_cursor:None,
        probe_inputs:q.get("probeInputs").cloned().unwrap_or(json!([])),previous_candidates:vec![],gap:Value::Null,transitions:0,revision:0,
        absolute_tolerances:q.get("absoluteTolerances").cloned().unwrap_or(json!({})),investigations:vec![],
        construction_strategy:default_strategy(),scoped_cursor:None,construction_history:vec![]})
}
fn binds_scope(value:&Value)->bool{
    if value["op"]=="const"{return false;}
    if value.get("$hole").is_some(){return value["bind"].as_object().is_some_and(|v|!v.is_empty());}
    match value{
        Value::Array(values)=>values.iter().any(binds_scope),
        Value::Object(values)=>values.iter().any(|(key,child)|(value["op"]!="match"||key!="pattern")&&binds_scope(child)),
        _=>false,
    }
}
/// Choose an existing construction mechanism from the actual source's binding
/// requirements, rather than asking the caller to supply a target program or
/// discard an earlier search. Staged constructors also require scoped search.
fn prepare_constructor(s:&mut Cycle,cancel:&AtomicBool)->Result<(),String>{
    let grammar=engineering::Grammar::read(&s.grammar)?;
    let lexical=grammar.productions.iter().any(|p|!p.requires.is_empty()||binds_scope(&p.template));
    let staged=s.observations.as_array().is_some_and(|rows|rows.iter().any(|r|r.get("executionInput").is_some()));
    let scoped=s.scoped_cursor.is_some()||lexical||staged;
    let next=if scoped{"scope-directed-construction"}else{"behavioral-composition"};
    let first=if scoped{s.scoped_cursor.is_none()}else{s.induction_cursor.is_none()};
    if first||s.construction_strategy!=next{
        s.construction_history.push(json!({"selected":next,"sourceRequiresLexicalScope":lexical,"observationsRequireStagedExecution":staged,
            "priorBehavioralCursorRetained":scoped&&s.induction_cursor.is_some(),
            "priorBehavioralCursorDigest":if scoped{s.induction_cursor.as_ref().map(|cp|cp["digest"].clone())}else{None},
            "criterion":"admitted source binding and observation semantics; no held-out labels or supplied target program",
            "newStrategyMayExecuteExistingFitInputs":scoped&&s.induction_cursor.is_some()}));
    }
    if scoped{
        s.scoped_cursor=Some(if let Some(previous)=&s.scoped_cursor{
            engineering::execute_cancelable(&json!({"operation":"cognition.engineering.refine","checkpoint":previous,"grammar":s.grammar}),cancel)?["checkpoint"].clone()
        }else{engineering::start_search(&json!({"grammar":s.grammar,"observations":s.observations,"absoluteTolerances":s.absolute_tolerances}),false)?});
    }else{
        s.induction_cursor=Some(if let Some(previous)=&s.induction_cursor{
            induction::refine(&json!({"checkpoint":previous,"grammar":s.grammar}))?["checkpoint"].clone()
        }else{induction::start(&json!({"grammar":s.grammar,"observations":s.observations,"absoluteTolerances":s.absolute_tolerances,"objectiveId":s.objective}))?});
    }
    s.construction_strategy=next.into();Ok(())
}
fn reserve_blocker(mut value:Value,reserved:u64)->Value{
    for field in ["minimumMemoryBytes","requestedMemoryBytes"]{if let Some(n)=value[field].as_u64(){value[field]=json!(n.saturating_add(reserved));}}
    for field in ["blocker","detail"]{if value[field].is_object(){let child=value[field].take();value[field]=reserve_blocker(child,reserved);}}
    value
}
fn resume(q:&Value,cancel:&AtomicBool)->Result<Value,String>{
    let mut s=if q.get("checkpoint").is_some(){open(&q["checkpoint"])?}else{start(q)?};
    if cancel.load(Ordering::Acquire){return report(&s,"suspended",json!({"kind":"interrupted"}));}
    let mut grant=q.get("grant").cloned().unwrap_or(json!({}));if !grant.is_object(){return Err("E_TYPE: acquisition grant".into());}
    let memory=grant.get("memoryBytes").map(|v|v.as_u64().filter(|n|*n>0).ok_or("E_TYPE: positive exact acquisition memory grant")).transpose()?.unwrap_or(64<<20);
    let reserved=engineering::resident_bytes(&encode(&s)?)?.saturating_mul(2);
    if reserved>=memory{return report(&s,"suspended",json!({"kind":"memory","minimumMemoryBytes":reserved.saturating_add(1)}));}
    grant["memoryBytes"]=json!(memory-reserved);
    let mut blocker=Value::Null;let mut result_state="suspended";
    match s.phase.as_str(){
        "source"=>{
            let mut request=s.source_request.clone();request["grant"]=grant.clone();
            if let Some(cp)=&s.source_cursor{request["checkpoint"]=cp.clone();}
            let r=engineering::acquire_grammar(&request,cancel)?;s.source_cursor=Some(r["checkpoint"].clone());
            if r["state"]=="acquired"{
                s.grammar=r["grammar"].clone();s.source_cursor=None;s.source_request=Value::Null;
                prepare_constructor(&mut s,cancel)?;
                s.phase="construct".into();
            }else{blocker=r["blocker"].clone();}
        },
        "construct"=>{
            let scoped=s.construction_strategy=="scope-directed-construction";
            let r=if scoped{engineering::resume_search(s.scoped_cursor.as_ref().ok_or("E_CHECKPOINT: missing scoped construction")?,&grant,cancel)?}
                else{induction::resume(s.induction_cursor.as_ref().ok_or("E_CHECKPOINT: missing induction")?,&grant,cancel)?};
            if scoped{s.scoped_cursor=Some(r["checkpoint"].clone());blocker=r["reason"].clone();}
            else{s.induction_cursor=Some(r["checkpoint"].clone());blocker=r["blocker"].clone();}
            if r["state"]=="candidate"{s.candidate=r["candidate"].clone();s.phase="awaiting-assessment".into();result_state="awaiting-evidence";}
            else if r["state"]=="awaiting-evidence"||r["state"]=="blocked"||r["state"]=="grammar-exhausted"{
                s.gap=json!({"kind":"operational-construction-gap","diagnostic":blocker,"excludedProductions":r["excludedProductions"],"constructionStrategy":s.construction_strategy,
                    "proposedInvestigation":"obtain additional original procedures or observations distinguishing currently equivalent behavior","falseConclusion":false});
                s.phase="needs-evidence".into();result_state="awaiting-evidence";
            }
        },
        "assess"=>{
            let r=engineering::resume_evaluation(s.evaluation_cursor.as_ref().ok_or("E_CHECKPOINT: missing independent evaluation")?,&grant,cancel)?;
            s.evaluation_cursor=Some(r["checkpoint"].clone());blocker=r["blocker"].clone();
            if r["complete"]==true{
                s.assessment=r;s.phase="assessed".into();result_state="assessed";
                if s.assessment["passed"]!=true{s.gap=json!({"kind":"generalization-refuted","failedObservations":s.assessment["failedObservations"],
                    "nextInvestigation":"acquire fresh fitting evidence; protected assessment outputs do not become training data"});}
            }
        },
        "experiment"=>{
            let mut request=json!({"operation":"cognition.engineering.discriminate","inputs":s.probe_inputs,"grant":grant});
            if let Some(cp)=&s.probe_cursor{request["checkpoint"]=cp.clone();}
            else{request["programs"]=json!(s.previous_candidates.iter().chain(std::iter::once(&s.candidate)).map(|c|c["program"].clone()).collect::<Vec<_>>());}
            let r=engineering::execute_cancelable(&request,cancel)?;s.probe_cursor=Some(r["checkpoint"].clone());blocker=r["blocker"].clone();
            if r["state"]=="proposed"{
                s.investigations.push(json!({"kind":"experimental-proposal","hypotheses":s.previous_candidates.iter().chain(std::iter::once(&s.candidate)).map(|c|c["programDigest"].clone()).collect::<Vec<_>>(),
                    "proposedExperiment":r["experiment"],"predictedAlternatives":r["measurements"],"observed":false,"actionAuthorized":false}));
                s.assessment=r;s.phase="awaiting-observation".into();result_state="awaiting-evidence";
            }
        },
        "assessed"=>result_state="assessed",
        _=>result_state="awaiting-evidence",
    }
    blocker=reserve_blocker(blocker,reserved);
    s.transitions=s.transitions.checked_add(1).ok_or("E_RESOURCE: acquisition transition counter")?;
    s.revision=s.revision.checked_add(1).ok_or("E_RESOURCE: acquisition revision")?;
    report(&s,result_state,blocker)
}
pub fn execute_cancelable(q:&Value,cancel:&AtomicBool)->Result<Value,String>{
    match q["operation"].as_str().unwrap_or(""){
        "cognition.acquire.start"|"cognition.acquire.resume"=>resume(q,cancel),
        "cognition.acquire.assess"=>{
            let mut s=open(&q["checkpoint"])?;
            if s.phase!="awaiting-assessment"{return Err("E_CONFLICT: freeze a newly constructed candidate before independent assessment".into());}
            s.evaluation_cursor=Some(engineering::start_evaluation(&json!({"candidate":s.candidate,"cases":q["cases"]}))?);
            // These sources are dependencies of the assessment, never fitting inputs.
            for row in q["cases"].as_array().ok_or("E_TYPE: independent assessment cases")?{
                s.source_roots.insert(engineering::nonempty(row,"sourceRoot")?);
            }
            s.phase="assess".into();resume(&json!({"checkpoint":seal(&s)?,"grant":q.get("grant").cloned().unwrap_or(json!({}))}),cancel)
        },
        "cognition.acquire.alternative"=>{
            let mut s=open(&q["checkpoint"])?;
            if s.phase!="awaiting-assessment"{return Err("E_CONFLICT: alternative construction precedes protected assessment".into());}
            s.previous_candidates.push(s.candidate.clone());s.candidate=Value::Null;s.phase="construct".into();
            resume(&json!({"checkpoint":seal(&s)?,"grant":q.get("grant").cloned().unwrap_or(json!({}))}),cancel)
        },
        "cognition.acquire.experiment"=>{
            let mut s=open(&q["checkpoint"])?;
            if s.phase!="awaiting-assessment"{return Err("E_SCOPE: active experiment selection precedes protected independent assessment".into());}
            if s.candidate.is_null()||s.previous_candidates.is_empty(){return Err("E_GAP: at least two constructed hypotheses required to discriminate".into());}
            if let Some(inputs)=q.get("probeInputs"){s.probe_inputs=inputs.clone();}
            if s.probe_inputs.as_array().is_none_or(Vec::is_empty){return Err("E_EVIDENCE: actual available experimental inputs required".into());}
            s.probe_cursor=None;s.phase="experiment".into();
            resume(&json!({"checkpoint":seal(&s)?,"grant":q.get("grant").cloned().unwrap_or(json!({}))}),cancel)
        },
        "cognition.acquire.observe"=>{
            let mut s=open(&q["checkpoint"])?;
            if !matches!(s.phase.as_str(),"awaiting-observation"|"awaiting-assessment"|"needs-evidence"){return Err("E_CONFLICT: finish or preserve current computation before acquiring new observations".into());}
            let rows=engineering::observations(&q["observations"],true)?;
            // A completed independent assessment is not convertible into fitting data.
            let scoped=s.construction_strategy=="scope-directed-construction";
            let newly_staged=!scoped&&rows.iter().any(|row|row.execution_input.is_some());
            // Validate new uncertainty even when selecting a different engine;
            // the old behavioral cursor remains an immutable historical prefix.
            induction::tolerances(q,&rows)?;
            let request=json!({"operation":"cognition.engineering.refine","checkpoint":if scoped{&s.scoped_cursor}else{&s.induction_cursor},
                "observations":rows,"absoluteTolerances":q.get("absoluteTolerances").cloned().unwrap_or(json!({}))});
            let revised=if newly_staged{None}else{Some(if scoped{engineering::execute_cancelable(&request,cancel)?}else{induction::refine(&request)?})};
            s.investigations.push(json!({"kind":"acquired-observations","observations":rows,
                "provenance":"newly supplied attributed observations; distinct from prior model predictions",
                "priorCandidateDigests":s.previous_candidates.iter().chain(std::iter::once(&s.candidate)).filter(|c|!c.is_null()).map(|c|c["programDigest"].clone()).collect::<Vec<_>>() }));
            if let Some(values)=q["absoluteTolerances"].as_object(){s.absolute_tolerances.as_object_mut().ok_or("E_CHECKPOINT: observation tolerances")?.extend(values.clone());}
            s.observations.as_array_mut().ok_or("E_CHECKPOINT: observation inventory")?.extend(rows.iter().map(|r|json!(r)));
            if newly_staged{prepare_constructor(&mut s,cancel)?;}
            else if let Some(revised)=revised{
                if scoped{s.scoped_cursor=Some(revised["checkpoint"].clone());}else{s.induction_cursor=Some(revised["checkpoint"].clone());}
            }
            s.source_roots.extend(rows.iter().map(|r|r.source_root.clone()));s.candidate=Value::Null;s.previous_candidates.clear();s.assessment=Value::Null;s.probe_cursor=None;s.gap=Value::Null;s.phase="construct".into();
            report(&s,"suspended",Value::Null)
        },
        "cognition.acquire.sources"=>{
            let mut s=open(&q["checkpoint"])?;
            if !matches!(s.phase.as_str(),"awaiting-assessment"|"awaiting-observation"|"needs-evidence"){return Err("E_CONFLICT: original-source extension needs a retained construction boundary".into());}
            let corpus=q["corpus"].as_array().filter(|v|!v.is_empty()).ok_or("E_EVIDENCE: additional original source corpus required")?;
            for row in corpus{
                s.source_roots.insert(engineering::nonempty(row,"sourceRoot")?);
                if let Some(lineage)=row["sourceLineage"].as_array(){for root in lineage{s.source_roots.insert(root.as_str().filter(|s|!s.is_empty()).ok_or("E_PROVENANCE: source lineage")?.into());}}
            }
            s.source_request=json!({"corpus":corpus,"prior":s.grammar,"start":s.grammar["start"]});
            s.source_cursor=None;s.phase="source".into();s.candidate=Value::Null;s.previous_candidates.clear();s.assessment=Value::Null;s.gap=Value::Null;
            report(&s,"suspended",Value::Null)
        },
        "cognition.acquire.scientific_models"=>{
            let s=open(&q["checkpoint"])?;
            let hypotheses:Vec<_>=s.previous_candidates.iter().chain(std::iter::once(&s.candidate)).filter(|c|!c.is_null()).map(|c|json!({
                "id":c["programDigest"],"program":c["program"],"sourceRoots":c["trainingRoots"],"prior":1.0})).collect();
            science::start(&json!({"hypotheses":hypotheses,"measurements":q.get("measurements").cloned().unwrap_or(json!([])),"experiments":q.get("experiments").cloned().unwrap_or(json!([]))}))
        },
        "cognition.acquire.reuse"=>{
            let s=open(&q["checkpoint"])?;
            if s.phase!="assessed"||s.assessment["passed"]!=true{return Err("E_QUALIFICATION: execute independent evidence before reusable competence extraction".into());}
            // Actual native source acquisition makes this procedure available to
            // later construction. Complete lineage keeps deletion meaningful.
            let root=format!("native-procedure:{}",s.candidate["programDigest"].as_str().ok_or("E_CHECKPOINT: candidate source identity")?);
            engineering::acquire_grammar(&json!({"corpus":[{"sourceRoot":root,"sourceLineage":s.source_roots,
                "program":s.candidate["program"]}],"retainWholePrograms":true,
                "start":s.grammar["start"],"grant":q.get("grant").cloned().unwrap_or(json!({}))}),cancel)
        },
        "cognition.acquire.retract"=>{
            let s=open(&q["checkpoint"])?;
            let removed:BTreeSet<String>=serde_json::from_value(q["removeSources"].clone()).map_err(|e|e.to_string())?;
            if s.source_roots.is_disjoint(&removed){Ok(json!({"state":"unchanged","checkpoint":q["checkpoint"],"invalidated":false}))}
            else{Ok(json!({"state":"needs-reacquisition","checkpoint":null,"invalidated":true,"dependentCompetenceRetained":false}))}
        },
        _=>Err("E_OPERATION: unknown intellectual acquisition operation".into())
    }
}
