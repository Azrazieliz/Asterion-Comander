//! Continue an actual exhausted grounded objective with owner-provided typed
//! input, rather than treating the next value as a new unrelated task. The
//! original target, acquired model, and every owner/source root remain bound.
use super::*;
const SCHEMA:&str="asterion.control.grounded-goal-input/1";
const FIELD:&str="pendingGroundedGoalInput";

pub(super) fn source(s:&Interaction)->String{
    s.meaning["goalInputContinuation"]["originalSource"].as_str().unwrap_or(&s.source).to_owned()
}
pub(super) fn sources(s:&Interaction,result:&Value)->Vec<Value>{
    let mut roots=result["sourceEvidence"].as_array().cloned().unwrap_or_default();
    for root in s.meaning["operandSources"].as_array().into_iter().flatten().filter(|v|v.is_string()).cloned()
        .chain([json!(s.source),json!(source(s))]){if !roots.contains(&root){roots.push(root);}}
    roots
}
pub(super) fn clear(s:&mut Interaction){if let Some(row)=s.discourse.as_object_mut(){row.remove(FIELD);}}
pub(super) fn remember(s:&mut Interaction,need:&Value)->Result<(),String>{
    clear(s);
    if s.meaning["act"]!="discover-composition"||need["schema"]!="asterion.control.grounded-goal-acquisition/1"||
        need["exhaustedCurrentAcquiredMechanisms"]!=true||need["sourceRoot"]!=source(s)||
        need["externalEffectsAuthorized"]!=false||!need["typedArgumentNeeds"].as_array().is_some_and(|v|!v.is_empty()){
        return Ok(());
    }
    let mut objective=json!({"inputs":s.meaning["inputs"]});
    for field in ["target","targets","criterion","criteria"]{if let Some(v)=s.meaning.get(field){objective[field]=v.clone();}}
    let mut roots=s.meaning["operandSources"].as_array().cloned().unwrap_or_default();
    roots.push(json!(s.source));roots.push(json!(source(s)));roots.sort_by_key(Value::to_string);roots.dedup();
    let body=json!({"schema":SCHEMA,"originalSource":source(s),"modelRevision":s.model["revision"],
        "objective":objective,"acquisitionObjective":need,"sourceDependencies":roots});
    let pin=digest("control.pending-grounded-goal-input",&body)?;
    if !s.discourse.is_object(){s.discourse=json!({});}
    s.discourse[FIELD]=json!({"body":body,"digest":pin});
    Ok(())
}
pub(super) fn roots(s:&Interaction)->impl Iterator<Item=&str>{
    s.discourse[FIELD]["body"]["sourceDependencies"].as_array().into_iter().flatten().filter_map(Value::as_str)
}
/// A JSON literal is one way of providing a value, but learned language
/// meanings use the same typed acquisition mechanism after native parsing.
pub(super) fn interpret(s:&mut Interaction,grant:&Value)->Result<bool,String>{
    if s.discourse.get(FIELD).is_none(){return Ok(false);}
    let Ok(value)=serde_json::from_str::<Value>(s.text.trim())else{return Ok(false);};
    let supplied=if value["schema"]=="asterion.control.goal-input-values/1"{
        if value.as_object().map_or(0,|v|v.len())!=2{return Err("E_INPUT: exact owner goal value envelope".into());}
        value["values"].as_array().filter(|v|!v.is_empty()).ok_or("E_INPUT: nonempty owner goal values")?.clone()
    }else{vec![value]};
    resume(s,grant,supplied,"owner-supplied-typed-value",Value::Null)
}
/// Semantic acquisition is available to any native learned language model:
/// an acquired value-bearing speech act is grounded by the original owner
/// utterance, not by recognizing a fixed phrase or taking text as a command.
pub(super) fn interpret_meaning(s:&mut Interaction,grant:&Value)->Result<(),String>{
    let meaning=s.meaning.clone();
    if s.discourse.get(FIELD).is_none(){
        reject(s,"goal-input-no-pending",json!({"needsOriginalGoal":true,"externalEffectsAuthorized":false}));return Ok(());
    }
    let supplied=meaning["values"].as_array().filter(|v|!v.is_empty()).ok_or("E_SEMANTIC_GAP: acquired goal input must contain typed values")?.clone();
    if meaning.as_object().map_or(0,|v|v.len())!=2||meaning["act"]!="provide-goal-input"{
        return Err("E_SEMANTIC_GAP: acquired goal input must be a value-only speech act".into());
    }
    resume(s,grant,supplied,"owner-acquired-language-value",meaning)?;
    Ok(())
}
fn resume(s:&mut Interaction,grant:&Value,supplied:Vec<Value>,authority:&str,acquired:Value)->Result<bool,String>{
    let Some(record)=s.discourse.get(FIELD).cloned()else{return Ok(false);};
    let body=&record["body"];
    if body["schema"]!=SCHEMA||record["digest"]!=digest("control.pending-grounded-goal-input",body)?||
        body["originalSource"].as_str().is_none_or(str::is_empty)||body["objective"]["inputs"].as_array().is_none()||
        body["acquisitionObjective"]["typedArgumentNeeds"].as_array().is_none_or(Vec::is_empty)||
        body["acquisitionObjective"]["sourceRoot"]!=body["originalSource"]{
        return Err("E_EVIDENCE: original pending native objective changed".into());
    }
    if body["modelRevision"]!=s.model["revision"]{
        clear(s);reject(s,"goal-input-model-changed",json!({"needsNewRequest":true}));return Ok(true);
    }
    let need=body["acquisitionObjective"].clone();
    let mut inputs=body["objective"]["inputs"].as_array().unwrap().clone();
    let mut compatible=true;
    for value in &supplied{
        let mut matched=false;
        for row in need["typedArgumentNeeds"].as_array().unwrap(){
            if row["observationEstablished"]==false&&row["externalEffectsAuthorized"]==false&&
                crate::cognition::engineering::source_projection::matches_value_shape(&row["sourceInputShape"],value)?{
                matched=true;break;
            }
        }
        if !matched||inputs.contains(value){compatible=false;break;}inputs.push(value.clone());
    }
    if !compatible{
        s.meaning=json!({"act":"provide-goal-input","originalGoalSource":body["originalSource"],"inputAccepted":false});
        s.answers=json!({"status":"operational-goal-evidence-required","acquisitionObjective":need,"goalInputMismatch":true,"externalEffectsAuthorized":false});
        reject(s,"operational-goal-evidence",json!({"goalInputMismatch":true,"originalGoalRetained":true,"externalEffectsAuthorized":false}));
        return Ok(true);
    }
    let required=(serde_json::to_vec(s).map_err(|e|e.to_string())?.len()as u64).saturating_mul(8)
        .saturating_add(crate::cognition::engineering::resident_bytes(&json!(inputs))?.saturating_mul(4));
    let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);
    if required>memory{s.blocker=json!({"kind":"memory","minimumMemoryBytes":required});return Ok(true);}
    let mut roots=body["sourceDependencies"].as_array().ok_or("E_EVIDENCE: pending goal source roots")?.clone();
    roots.push(json!(s.source));roots.sort_by_key(Value::to_string);roots.dedup();
    let mut meaning=body["objective"].clone();meaning["act"]=json!("discover-composition");meaning["inputs"]=json!(inputs);
    meaning["operandSources"]=json!(roots);
    meaning["goalInputContinuation"]=json!({"schema":"asterion.control.owner-goal-input/1","originalSource":body["originalSource"],
        "sourceDependencies":roots,"priorGoalDigest":record["digest"],"ownerValueSource":s.source,
        "valueAuthority":authority,"modelRevision":s.model["revision"],"acquiredValueMeaning":acquired,
        "observationEstablished":true,"externalEffectsAuthorized":false});
    clear(s);
    let continuation=json!({"meaning":meaning,"utteranceSource":s.source,"interpretationAuthority":authority});
    if acquired.is_null(){s.interpretations=json!([continuation]);}
    else if let Some(readings)=s.interpretations.as_array_mut(){readings.push(continuation);}
    else{s.interpretations=json!([continuation]);}
    s.meaning=meaning;s.answers=Value::Null;s.blocker=Value::Null;s.pending=None;s.phase="grounded-goal".into();
    experience(s,"semantic.goal-input-acquisition",1,Some(true),Value::Null);Ok(true)
}
