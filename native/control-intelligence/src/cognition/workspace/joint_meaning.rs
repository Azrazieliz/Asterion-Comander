//! Source-grounded joint semantic hypotheses resolve a previously unparsed
//! ordinary question only after the owner confirms the candidate reading.
//! Never represent confirmation as independent original surface replay,
//! acquired competence, or new fact authority.
use super::*;
const FIELD:&str="pendingSourceSemanticHypothesis";
const SCHEMA:&str="asterion.control.source-semantic-clarification/1";
/// Retain owner-authored source and distinct confirmation as source
/// evidence, not an exact-text interpretation table. The existing native
/// context model can fit transferable patterns from eligible rows.
#[derive(Clone,Debug,Default,Serialize,Deserialize)]
#[serde(rename_all="camelCase")]
pub(super) struct Feedback{observations:BTreeMap<String,Value>}
impl Feedback{
    pub(super) fn is_empty(&self)->bool{self.observations.is_empty()}
    pub(super) fn sources(&self)->impl Iterator<Item=String>+'_{
        self.observations.values().flat_map(|row|[&row["originalSource"],&row["confirmationSource"],&row["context"]["source"]])
        .filter_map(Value::as_str).filter(|id|registered_utterance(id)).map(str::to_owned)
    }
}
pub(super) fn clear(s:&mut Interaction){if let Some(row)=s.discourse.as_object_mut(){row.remove(FIELD);}}
pub(super) fn roots(s:&Interaction)->impl Iterator<Item=&str>{
    s.discourse[FIELD]["body"]["sourceDependencies"].as_array().into_iter().flatten().filter_map(Value::as_str)
}
fn admissible(row:&Value)->bool{
    row["ownerConfirmable"]==true&&row["allRolesBound"]==true&&row["allLexicalValuesSourceGrounded"]==true&&
        row["independentOriginalSurfaceReplay"]==false&&row["semanticMeaningEstablished"]==false&&row["externalEffectsAuthorized"]==false&&
        row["unrepresentedConstraints"].as_array().is_some_and(Vec::is_empty)&&semantic_choice::admissible(&row["meaningHypothesis"])
}
fn evidence_valid(s:&Interaction,reading:&Value)->bool{
    let known=s.model["evidence"].as_array().into_iter().flatten().chain(s.model["sourceWorks"].as_array().into_iter().flatten()).filter_map(Value::as_str).collect::<BTreeSet<_>>();
    ["sourceRoots","sourceWorks"].iter().all(|key|reading[*key].as_array().is_some_and(|rows|!rows.is_empty()&&rows.iter().all(|root|root.as_str().is_some_and(|root|known.contains(root)))))&&
        reading["resolvedRoles"].as_array().is_some_and(|rows|!rows.is_empty()&&rows.iter().all(|row|matches!(row["basis"].as_str(),Some("original-acquired-form"|"original-acquired-lemma"))&&
            row["lexicalEvidence"].as_array().is_some_and(|roots|!roots.is_empty()&&roots.iter().all(|root|root.as_str().is_some_and(|root|known.contains(root)))) ))
}
pub(super) fn offer(s:&mut Interaction,hypotheses:&Value)->Result<bool,String>{
    if hypotheses["schema"]!="asterion.control.dependency-semantic-hypotheses/1"||hypotheses["frameRevision"]!=control_language_structure::embedded_meaning::FRAME_REVISION||
        hypotheses["originalSha256"]!=asterion_store::persistence::hash(s.text.as_bytes())||hypotheses["meaningEstablished"]!=false{return Ok(false);}
    let Some(readings)=hypotheses["jointHypotheses"].as_array()else{return Ok(false);};
    let mut meanings=BTreeSet::new();let mut choices=vec![];let mut sources=BTreeSet::from([s.source.clone()]);
    for reading in readings.iter().filter(|row|admissible(row)&&evidence_valid(s,row)){
        let meaning=&reading["meaningHypothesis"];let pin=digest("control.source-semantic-choice-meaning",meaning)?;
        if !meanings.insert(pin.clone()){continue;}
        sources.extend(reading["sourceRoots"].as_array().into_iter().flatten().chain(reading["sourceWorks"].as_array().into_iter().flatten()).filter_map(Value::as_str).map(str::to_owned));
        for role in reading["resolvedRoles"].as_array().into_iter().flatten(){sources.extend(role["lexicalEvidence"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));}
        choices.push(json!({"label":semantic_choice::label(meaning)?,"meaningDigest":pin,"hypothesis":reading}));
    }
    if choices.is_empty(){return Ok(false);}
    let mut label_counts=BTreeMap::<String,usize>::new();for row in &choices{*label_counts.entry(nonempty(row,"label")?).or_default()+=1;}
    if label_counts.values().any(|&count|count!=1){return Ok(false);}
    let teaching_context=context_features(s).map(|mut context|{context["evidenceSource"]=json!(s.source);context}).unwrap_or_default();
    let body=json!({"schema":SCHEMA,"originalSource":s.source,"modelRevision":s.model["revision"],"structureRevision":control_language_structure::embedded::MODEL_REVISION,
        "frameRevision":hypotheses["frameRevision"],"language":"en","time":s.time,"originalUtteranceSha256":hypotheses["originalSha256"],"originalText":s.text,"context":teaching_context,"choices":choices,"sourceDependencies":sources});
    let pin=digest("control.source-semantic-choice",&body)?;
    if !s.discourse.is_object(){s.discourse=json!({});}
    semantic_choice::clear(s);lexical_context::clear_pending(s);goal_input::clear(s);
    s.discourse[FIELD]=json!({"body":body,"digest":pin});
    let public=choices.iter().enumerate().map(|(i,row)|json!({"option":i+1,"label":row["label"]})).collect::<Vec<_>>();
    let mut response=if public.len()==1{String::from("I found a possible reading of your question from the language I have acquired. Is this what you mean?")}else{String::from("I found several possible readings of your question. Which did you mean?")};
    for row in &public{response.push_str(&format!("\n{}. {}",row["option"],row["label"].as_str().unwrap_or("")));}
    if public.len()==1{response.push_str("\nYou can reply yes, choose option 1, or restate the request.");}else{response.push_str("\nYou can reply with the option number or restate the request.");}
    s.meaning=Value::Null;s.answers=json!({"status":"source-semantic-hypothesis","options":public,"meaningEstablished":false,"externalEffectsAuthorized":false});
    s.capability_plans["pendingSemanticChoices"]=json!(public);s.responses.clear();s.response_meanings.clear();s.response_index=0;s.responses.push(json!({"text":response}));
    reject(s,"source-semantic-clarification",json!({"options":public,"originalSource":s.source,"originalUtterancePreserved":true,"independentOriginalSurfaceReplay":false}));Ok(true)
}
pub(super) fn choose(s:&mut Interaction,grant:&Value)->Result<bool,String>{
    let Some(record)=s.discourse.get(FIELD).cloned()else{return Ok(false);};
    let body=&record["body"];
    if body["schema"]!=SCHEMA||record["digest"]!=digest("control.source-semantic-choice",body)?{return Err("E_EVIDENCE: pending source semantic hypothesis changed".into());}
    let choices=body["choices"].as_array().filter(|rows|!rows.is_empty()).ok_or("E_EVIDENCE: missing source semantic hypotheses")?;
    let labels=choices.iter().map(|row|row["label"].clone()).collect::<Vec<_>>();
    let yes=choices.len()==1&&matches!(s.text.trim().trim_end_matches(['.','!']).to_ascii_lowercase().as_str(),"yes"|"confirm meaning");
    let Some(index)=(if yes{Some(0)}else{dialogue::select_option(&s.text,&labels)})else{clear(s);return Ok(false);};
    if body["modelRevision"]!=s.model["revision"]||body["structureRevision"]!=control_language_structure::embedded::MODEL_REVISION||body["frameRevision"]!=control_language_structure::embedded_meaning::FRAME_REVISION{
        clear(s);reject(s,"source-semantic-revoked",json!({"needsNewRequest":true}));return Ok(true);
    }
    let choice=&choices[index];let proof=&choice["hypothesis"];let meaning=&proof["meaningHypothesis"];
    if !admissible(proof)||!evidence_valid(s,proof)||choice["meaningDigest"]!=digest("control.source-semantic-choice-meaning",meaning)?{
        return Err("E_EVIDENCE: selected source semantic hypothesis changed".into());
    }
    let needed=crate::cognition::engineering::resident_bytes(&json!(s))?.saturating_mul(8).saturating_add(crate::cognition::engineering::resident_bytes(choice)?.saturating_mul(4));
    if needed>grant["memoryBytes"].as_u64().unwrap_or(64<<20){s.blocker=json!({"kind":"memory","minimumMemoryBytes":needed});return Ok(true);}
    s.meaning=meaning.clone();s.meaning["composition"]=json!("owner-confirmed-source-semantic-hypothesis/1");
    s.meaning["clarifiedBy"]=json!({"schema":SCHEMA,"source":body["originalSource"],"referenceSources":body["sourceDependencies"],"option":index+1,"originalUtteranceSha256":body["originalUtteranceSha256"],"frameRevision":body["frameRevision"]});
    s.interpretations=json!([{"meaning":s.meaning,"surfaceReplayed":false,"surfaceScope":"original-owner-utterance","ownerConfirmedSourceHypothesis":true,
        "sourceSemanticHypothesis":proof,"originalSemanticHypothesisDigest":choice["meaningDigest"],"independentCompetenceEstablished":false}]);
    s.language="en".into();s.time=decode(&body["time"],"original source semantic hypothesis time")?;
    clear(s);s.pending=None;s.answers=Value::Null;s.blocker=Value::Null;s.phase="interpret".into();
    remember_feedback(s,body,choice,proof,meaning)?;
    experience(s,"language.owner-source-semantic-clarification",1,Some(true),Value::Null);Ok(true)
}

fn feedback_receipt(s:&mut Interaction,mut receipt:Value){
    receipt["schema"]=json!("asterion.control.context-learning/1");receipt["feedbackSource"]=json!(s.source);
    receipt["labelBasis"]=json!("owner-confirmed-source-semantic-hypothesis");receipt["canonicalLanguageModelChanged"]=json!(false);
    receipt["independentOriginalSurfaceReplay"]=json!(false);s.context_learning_receipt=receipt;
}
fn remember_feedback(s:&mut Interaction,body:&Value,choice:&Value,proof:&Value,meaning:&Value)->Result<(),String>{
    let Some(original)=body["originalText"].as_str()else{return Ok(());}; // old pending reading remains usable, not retroactively learnable
    let Some(original_source)=body["originalSource"].as_str().filter(|id|registered_utterance(id))else{return Ok(());};
    if !registered_utterance(&s.source)||s.source==original_source{return Ok(());} // history-off is never silently retained
    if body["originalUtteranceSha256"]!=asterion_store::persistence::hash(original.as_bytes()){return Err("E_EVIDENCE: original semantic feedback bytes changed".into());}
    let observation=json!({"schema":"asterion.control.confirmed-source-semantic-observation/1","originalSource":original_source,
        "confirmationSource":s.source,"originalText":original,"originalSha256":body["originalUtteranceSha256"],"meaning":meaning,
        "meaningDigest":choice["meaningDigest"],"hypothesis":proof,"context":body["context"],"languageModelRevision":s.model["revision"],
        "structureRevision":body["structureRevision"],"frameRevision":body["frameRevision"],"ownerMeaningConfirmed":true,
        "independentOriginalSurfaceReplay":false,"canonicalModelActivationAuthorized":false});
    let feedback=&mut s.learning.source_semantic;
    if feedback.observations.contains_key(original_source){return Ok(());}
    feedback.observations.insert(original_source.to_owned(),observation);
    let context=&body["context"];
    if context["evidenceSource"]!=original_source||context["source"].as_str().is_none_or(|id|!registered_utterance(id)){
        feedback_receipt(s,json!({"state":"retained-source-evidence","evidenceAccepted":true,"contextModelFitted":false,"activeRevision":Value::Null}));return Ok(());
    }
    // Owner's answer to an explicit meaning proposal is a supervised
    // label, not a prediction's self-confirmation. The existing learner
    // still independently partitions original authored and approval
    // sources and will not activate an unqualified candidate.
    match s.learning.contextual.learn(original,context,meaning,&s.source){
        Ok(mut receipt)=>{receipt["sourceSemanticEvidenceRetained"]=json!(true);if receipt["state"]=="training"{s.phase="joint-context-adapt".into();}feedback_receipt(s,receipt);}
        Err(error)=>feedback_receipt(s,json!({"state":"retained-source-evidence","sourceSemanticEvidenceRetained":true,"contextModelFitted":false,"reason":error})),
    }Ok(())
}
pub(super) fn advance_learning(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<(),String>{
    let receipt=s.learning.contextual.advance(grant["work"].as_u64().unwrap_or(10000),cancel)?;
    let used=receipt["workThisGrant"].as_u64().unwrap_or(0);s.total_work=s.total_work.saturating_add(used);
    if receipt["state"]=="training"{s.blocker=if receipt["interrupted"]==true{json!({"kind":"interrupted"})}else{Value::Null};}
    else{s.phase="interpret".into();s.blocker=Value::Null;}
    feedback_receipt(s,receipt);Ok(())
}
