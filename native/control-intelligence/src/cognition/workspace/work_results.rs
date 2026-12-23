//! A local Work request remains a native objective until actual reviewed
//! results arrive. A follow-up can observe the original reviewed task
//! receipts instead of authorizing a second submission of the same plan.
use super::*;
const FIELD:&str="pendingLocalWorkGoals";
const SCHEMA:&str="asterion.control.pending-local-work-goal/1";

fn record(s:&Interaction,plan:&Value)->Result<Value,String>{
    let body=json!({"schema":SCHEMA,"originalSource":s.source,"modelRevision":s.model["revision"],"plan":plan});
    Ok(json!({"body":body,"digest":digest("control.pending-local-work-goal",&body)?}))
}
pub(super) fn roots(s:&Interaction)->impl Iterator<Item=&str>{
    s.discourse[FIELD].as_array().into_iter().flatten().filter_map(|row|row["body"]["originalSource"].as_str())
}
fn checked(row:&Value)->Result<&Value,String>{
    let body=&row["body"];
    if body["schema"]!=SCHEMA||body["originalSource"].as_str().is_none_or(str::is_empty)||
        body["plan"]["kind"]!="local-work"||row["digest"]!=digest("control.pending-local-work-goal",body)?{
        return Err("E_EVIDENCE: original pending local Work objective changed".into());
    }
    Ok(body)
}
/// Only explicitly admitted current Work receipts, never a document claim
/// or historical display response, can complete a result observation.
pub(super) fn observe_or_remember(s:&mut Interaction,plan:&Value)->Result<bool,String>{
    let mut pending=s.discourse[FIELD].as_array().cloned().unwrap_or_default();
    let roots=s.evidence.local_work_roots().collect::<BTreeSet<_>>();
    let mut matches:BTreeMap<String,Vec<Value>>=BTreeMap::new();
    for row in &pending{checked(row)?;}
    for fact in &s.knowledge.bases{
        if fact.epistemic!=Epistemic::Observed||fact.atom.predicate!="work_local_goal"||fact.atom.negative||fact.atom.arguments.len()!=4||fact.sources.len()!=1{continue;}
        let [root,origin,encoded,snapshot]=fact.atom.arguments.as_slice()else{continue;};
        let (Some(root),Some(original),Some(encoded))=(root.as_str(),origin.as_str(),encoded.as_str())else{continue;};
        if original.is_empty()||fact.sources[0]!=root||!roots.contains(root)||!root.starts_with("reviewed-work:"){continue;}
        if serde_json::from_str::<Value>(encoded).ok().as_ref()!=Some(plan){continue;}
        // An explicitly reselected exact receipt also works after a UI
        // process interruption, even if its old private offer was not saved.
        if pending.iter().any(|row|row["body"]["originalSource"]==original&&row["body"]["plan"]!=*plan){
            return Err("E_EVIDENCE: reviewed Work changed its original objective".into());
        }
        let observations=s.knowledge.bases.iter().filter(|f|f.epistemic==Epistemic::Observed&&!f.atom.negative&&
            f.sources.len()==1&&f.sources[0]==root&&f.atom.predicate.starts_with("work_")&&f.atom.predicate!="work_local_goal")
            .map(|f|json!({"atom":f.atom,"sourceRoot":root,"epistemic":"observed"})).collect::<Vec<_>>();
        if !observations.iter().any(|o|o["atom"]["predicate"]=="work_reported_state"){continue;}
        let results=matches.entry(original.to_owned()).or_default();
        if !results.iter().any(|r|r["sourceRoot"]==root){results.push(json!({"sourceRoot":root,"snapshotDigest":snapshot,"observations":observations}));}
    }
    if !matches.is_empty(){
        let results=matches.into_iter().map(|(origin,receipts)|json!({"originalGoalSource":origin,"receipts":receipts})).collect::<Vec<_>>();
        let mut observed_roots=results.iter().flat_map(|group|group["receipts"].as_array().into_iter().flatten())
            .filter_map(|row|row["sourceRoot"].as_str()).map(str::to_owned).collect::<Vec<_>>();
        observed_roots.sort();observed_roots.dedup();
        s.meaning=json!({"act":"review-local-work","arguments":plan,"utteranceSource":s.source,"operandSources":observed_roots});
        s.answers=json!({"status":"reviewed-local-work-results","objectives":results,"sourceEvidence":observed_roots,
            "originalGoalEstablished":false,"publicationAuthorized":false,"externalEffectsAuthorized":false,"newWorkAuthorized":false});
        s.plan=Value::Null;s.blocker=Value::Null;s.phase="done".into();
        s.responses.push(json!({"state":"observed","text":"Observed exact reviewed Work results. No new work, source publication, or overall project completion is established."}));
        experience(s,"semantic.reviewed-work-observation",1,Some(true),Value::Null);
        return Ok(true);
    }
    if !pending.iter().any(|row|row["body"]["originalSource"]==s.source){pending.push(record(s,plan)?);}
    if !s.discourse.is_object(){s.discourse=json!({});}
    s.discourse[FIELD]=json!(pending);Ok(false)
}
