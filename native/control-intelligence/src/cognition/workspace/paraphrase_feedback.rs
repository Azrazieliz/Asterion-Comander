//! Conversation-local, explicitly confirmed linguistic evidence. A native
//! parser proof establishes the second utterance only; the owner establishes
//! equivalence. The candidate is assessed, not silently installed.
use super::*;

const COMMAND:&str="remember equivalent wording";
#[derive(Clone,Debug,Default,Serialize,Deserialize)]
#[serde(rename_all="camelCase")]
pub(super) struct Feedback{
    revision:String,last_seen:String,failed:Value,offer:Value,retention:Value,
    pairs:Vec<Value>,attempted:usize,candidate:Value,
    #[serde(default)] candidate_roots:BTreeSet<String>,
    #[serde(default)] goal_offer:Value,
}
impl Feedback{
    pub(super) fn is_empty(&self)->bool{self.last_seen.is_empty()&&self.pairs.is_empty()&&self.candidate.is_null()}
    pub(super) fn sources(&self)->impl Iterator<Item=String>+'_ {
        [&self.failed["source"],&self.offer["earlierSource"],&self.offer["utteranceSource"],&self.retention["sourceRoot"]]
            .into_iter().chain(self.pairs.iter().flat_map(|p|[&p["innerSource"],&p["outerSource"],&p["confirmationSource"]]))
            .chain(self.goal_offer["body"]["sourceDependencies"].as_array().into_iter().flatten())
            .filter_map(Value::as_str).filter(|id|registered_utterance(id)).map(str::to_owned).chain(self.candidate_roots.iter().cloned())
    }
    pub(super) fn parent(&self,text:&str)->Result<Option<String>,String>{
        let value=if command(text){&self.offer}else if goal_command(text){&self.goal_offer}else{return Ok(None)};
        if value.is_null(){Ok(None)}else{Ok(Some(digest("control.paraphrase-feedback-parent",value)?))}
    }
    fn current(&mut self,revision:&str){if self.revision!=revision{*self=Self{revision:revision.to_owned(),..Self::default()};}}
}
fn proof(s:&Interaction)->Option<Value>{
    let [row]=s.interpretations.as_array()?.as_slice()else{return None;};
    let mut observed=s.meaning.clone();if observed["utteranceSource"]==s.source{observed.as_object_mut()?.remove("utteranceSource");}
    if row["surfaceReplayed"]!=true||!row["normalizedSurface"].is_null()||!row["editorialReplay"].is_null()||row["grammarRevision"]!=s.model["grammar"]["revision"]||row["meaning"]!=observed||
        !matches!(s.meaning["act"].as_str(),Some("assert"|"query"|"goal"|"rule"|"count-query"))||read_only_context(&s.meaning)||s.language=="auto"{return None;}
    Some(json!({"id":s.source,"sourceRoot":s.source,"text":s.text,"language":s.language,"meaning":row["meaning"]}))
}
fn command(text:&str)->bool{text.trim().trim_end_matches(['.','!']).trim_end().eq_ignore_ascii_case(COMMAND)}
fn goal_command(text:&str)->bool{text.trim().trim_end_matches(['.','!']).trim_end().eq_ignore_ascii_case("confirm learned meaning")}
fn plain(s:&str)->bool{!s.trim().is_empty()&&!s.chars().any(|c|c.is_control())}
pub(super) fn observe(s:&mut Interaction){
    if !registered_utterance(&s.source)||!matches!(s.phase.as_str(),"done"|"blocked"|"awaiting-action"){return;}
    let established=proof(s);let revision=s.model["revision"].as_str().unwrap_or("");
    let feedback=&mut s.learning.paraphrase;feedback.current(revision);
    if feedback.last_seen==s.source{return;}feedback.last_seen=s.source.clone();
    if feedback.goal_offer["body"]["source"]!=s.source{feedback.goal_offer=Value::Null;}
    if command(&s.text)||goal_command(&s.text){return;}
    let prior=std::mem::take(&mut feedback.failed);feedback.offer=Value::Null;
    if let Some(known)=established{
        if let Some(earlier)=prior["source"].as_str().filter(|id|registered_utterance(id)&&*id!=s.source){
            if prior["language"]==s.language||prior["language"]=="auto"{
                let wording=prior["text"].as_str().unwrap_or("");
                if plain(wording)&&plain(&s.text)&&wording!=s.text{
                    feedback.offer=json!({"schema":"asterion.control.paraphrase-feedback-offer/1","earlierSource":earlier,"utteranceSource":s.source,
                        "earlierText":wording,"verifiedText":s.text,"verifiedMeaning":known["meaning"],"language":s.language,"modelRevision":revision,"confirmedEquivalent":false});
                    return;
                }
            }
        }
        // Independent, original exact replay, never fitted by this collector.
        // Assessment only, not a new asserted relation. Keep the latest
        // separately grounded source rather than copying all conversation text.
        if !feedback.pairs.iter().any(|pair|pair["innerText"]==known["text"]||pair["outerText"]==known["text"]){feedback.retention=known;}
    }else if s.phase=="blocked"&&s.meaning.is_null()&&s.interpretations.as_array().is_none_or(|rows|rows.is_empty())&&
        matches!(s.blocker["kind"].as_str(),Some("linguistic-or-formal-evidence"|"linguistic-acquisition-required"|"missing-predicate"))&&plain(&s.text){
        feedback.failed=json!({"source":s.source,"text":s.text,"language":s.language});
    }
}
fn receipt(s:&mut Interaction,state:&str,detail:&str){
    let feedback=&s.learning.paraphrase;
    s.paraphrase_receipt=json!({"schema":"asterion.control.paraphrase-feedback/1","state":state,"feedbackSource":s.source,"confirmedPairs":feedback.pairs.len(),
        "candidateRevision":feedback.candidate["revision"],"candidateActivationAuthorized":false,"externalEffectsAuthorized":false});
    if state=="training"{s.phase="paraphrase-adapt".into();return;}
    s.phase="done".into();s.pending=None;s.blocker=Value::Null;
    s.answers=json!({"status":"paraphrase-feedback-recorded","candidateActivated":false});s.responses.push(json!({"text":detail}));
}
pub(super) fn instruction(s:&mut Interaction)->Result<bool,String>{
    if goal_command(&s.text){return confirm_goal(s);}
    if !command(&s.text){return Ok(false);}s.meaning=json!({"act":"confirm-equivalent-wording"});
    if !registered_utterance(&s.source){receipt(s,"history-required","This requires retained conversation history.");return Ok(true);}
    let feedback=&mut s.learning.paraphrase;feedback.current(s.model["revision"].as_str().unwrap_or(""));
    let offer=std::mem::take(&mut feedback.offer);feedback.failed=Value::Null;
    if s.paraphrase_parent.as_deref()!=Some(digest("control.paraphrase-feedback-parent",&offer)?.as_str()){receipt(s,"offer-unavailable","The original wording comparison changed.");return Ok(true);}
    let Some(inner)=offer["utteranceSource"].as_str().filter(|id|registered_utterance(id)&&*id==feedback.last_seen&&*id!=s.source)else{receipt(s,"offer-unavailable","There is no current wording comparison to confirm.");return Ok(true);};
    let Some(outer)=offer["earlierSource"].as_str().filter(|id|registered_utterance(id)&&*id!=inner&&*id!=s.source)else{receipt(s,"offer-unavailable","The original wording source is unavailable.");return Ok(true);};
    if offer["schema"]!="asterion.control.paraphrase-feedback-offer/1"||offer["modelRevision"]!=feedback.revision||offer["verifiedMeaning"].is_null()||feedback.pairs.iter().any(|p|p["innerSource"]==inner||p["outerSource"]==outer||p["outerText"]==offer["earlierText"]){receipt(s,"offer-unavailable","This example changed or has already been retained.");return Ok(true);}
    feedback.pairs.push(json!({"id":s.source,"sourceWork":format!("confirmed-wording:{}",s.source),"innerSource":inner,"outerSource":outer,"confirmationSource":s.source,
        "innerText":offer["verifiedText"],"outerText":offer["earlierText"],"language":offer["language"],"verifiedMeaning":offer["verifiedMeaning"],"confirmedEquivalent":true}));
    let Some(root)=feedback.retention["sourceRoot"].as_str()else{receipt(s,"awaiting-independent-evidence","I kept the wording, but need a separate understood example before assessing it.");return Ok(true);};
    if feedback.pairs.len()<3||feedback.pairs.iter().any(|p|["innerSource","outerSource","confirmationSource"].iter().any(|k|p[*k]==root)||p["innerText"]==feedback.retention["text"]||p["outerText"]==feedback.retention["text"]){receipt(s,"awaiting-independent-evidence","I kept the wording. Separate learning, selection and retention evidence is still needed.");return Ok(true);}
    feedback.attempted=feedback.pairs.len();receipt(s,"training","");Ok(true)
}
pub(super) fn advance(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<(),String>{
    let feedback=&s.learning.paraphrase;
    if feedback.attempted!=feedback.pairs.len()||feedback.attempted<3||feedback.revision!=s.model["revision"]||feedback.retention.is_null(){return Err("E_SCOPE: conversation wording evidence changed".into());}
    let mut pairs=feedback.pairs.clone();let last=pairs.len()-1;let mut chars=0u64;let mut max_text=1u64;
    for (i,row) in pairs.iter_mut().enumerate(){row["partition"]=json!(if i==last{"selection"}else{"fit"});let input=row["outerText"].as_str().ok_or("E_SCOPE: confirmed wording")?;chars=chars.saturating_add(input.chars().count()as u64);max_text=max_text.max(input.len()as u64);}
    let mut limits=s.model["grammar"]["limits"].clone();if !limits.is_object(){return Err("E_SCOPE: native model grammar limits".into());}
    limits["maximumNodes"]=json!(limits["maximumNodes"].as_u64().unwrap_or(1).max(chars));limits["maximumTextBytes"]=json!(limits["maximumTextBytes"].as_u64().unwrap_or(1).max(max_text));
    let policy=json!({"maximumObservations":pairs.len(),"minimumFitWorks":2,"minimumSelectionWorks":1,"maximumRules":chars.max(1),"maximumLexemes":chars.max(1),"costScale":1000,"minimumSelectionExactFraction":1.0,"grammarLimits":limits});
    let parent=crate::cognition::engineering::serialized_resident_bytes(s)?.saturating_mul(2);
    let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);if parent>=memory{s.blocker=json!({"kind":"memory","minimumMemoryBytes":parent.saturating_add(1)});return Ok(());}
    let mut child=grant.clone();child["memoryBytes"]=json!(memory-parent);
    let mut request=json!({"operation":"cognition.language.integrate","model":s.model,"paraphrasePairs":pairs,"retention":[feedback.retention],"policy":policy,"grant":child});
    if let Some(cp)=&s.pending{request["checkpoint"]=cp.clone();}
    let result=match language::execute_cancelable(&request,cancel){Ok(result)=>result,Err(error) if error.starts_with("E_LANGUAGE_ALIGNMENT:")=>{receipt(s,"candidate-rejected","The original wording could not yet be structurally aligned. The prior model remains unchanged.");return Ok(());},Err(error)=>return Err(error)};
    // Charge actual child proof/induction work, or a single committed
    // control transition. A physical refusal is not a completed work slice.
    let used=result["progress"]["grantWork"].as_u64().ok_or("E_SCOPE: wording integration work receipt missing")?;
    if used>grant["work"].as_u64().unwrap_or(0){return Err("E_RESOURCE: wording integration exceeded work grant".into());}
    let control_transition=used==0&&result["blocker"].is_null();
    s.total_work=s.total_work.saturating_add(if control_transition{1}else{used});
    if result["complete"]!=true{
        s.pending=Some(result["checkpoint"].clone());s.blocker=result["blocker"].clone();if s.blocker.is_null(){s.blocker=json!({"kind":"renewable-work-grant"});}
        crate::cognition::engineering::include_parent_memory(&mut s.blocker,parent);receipt(s,"training","");return Ok(());
    }
    if result["state"]=="integrated-within-observations"&&result["independentRetentionPassed"]==true&&result["independentSelectionPassed"]==true&&result["activationAuthorized"]==false{
        let retained=&s.learning.paraphrase;
        let roots=retained.pairs.iter().flat_map(|pair|[&pair["innerSource"],&pair["outerSource"],&pair["confirmationSource"]]).chain(std::iter::once(&retained.retention["sourceRoot"]))
            .filter_map(Value::as_str).map(str::to_owned).collect::<BTreeSet<_>>();
        s.learning.paraphrase.candidate_roots=roots;s.learning.paraphrase.candidate=result["model"].clone();receipt(s,"candidate-assessed","The new wording passed a separate assessment. The candidate is retained, not activated.");
    }else{receipt(s,"candidate-rejected","The new wording did not pass its independent assessment. The prior model remains unchanged.");}
    Ok(())
}
pub(super) fn offer(s:&Interaction)->Value{let offer=&s.learning.paraphrase.offer;if offer["utteranceSource"]==s.source{offer.clone()}else{Value::Null}}
/// The independently assessed model is a conversation-local interpretation
/// hypothesis, not a canonical language-model replacement. Existing native
/// exact and symbolic interpretations always take precedence.
pub(super) fn begin_candidate(s:&mut Interaction)->bool{
    let feedback=&s.learning.paraphrase;
    if !registered_utterance(&s.source)||!s.meaning.is_null()||feedback.revision!=s.model["revision"]||!feedback.candidate["revision"].is_string(){return false;}
    s.phase="paraphrase-parse".into();s.pending=None;s.blocker=Value::Null;true
}
pub(super) fn advance_candidate(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<(),String>{
    let feedback=&s.learning.paraphrase;
    if feedback.revision!=s.model["revision"]||!feedback.candidate["revision"].is_string(){return Err("E_SCOPE: local wording candidate revoked".into());}
    let parent=crate::cognition::engineering::serialized_resident_bytes(s)?.saturating_mul(2);
    let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);if parent>=memory{s.blocker=json!({"kind":"memory","minimumMemoryBytes":parent.saturating_add(1)});return Ok(());}
    let mut child=grant.clone();child["memoryBytes"]=json!(memory-parent);
    let mut request=json!({"operation":"cognition.language.parse","model":feedback.candidate,"text":s.text,"grant":child});
    if s.language!="auto"{request["language"]=json!(s.language);}
    if let Some(cp)=&s.pending{request["checkpoint"]=cp.clone();}
    let result=language::execute_cancelable(&request,cancel)?;
    let used=result["progress"]["grantWork"].as_u64().ok_or("E_SCOPE: candidate parse work receipt missing")?;
    if used>grant["work"].as_u64().unwrap_or(0){return Err("E_RESOURCE: candidate parse exceeded work grant".into());}
    s.total_work=s.total_work.saturating_add(used);
    if result["state"]=="suspended"{
        s.pending=Some(result["checkpoint"].clone());s.blocker=json!({"kind":result["suspension"],"detail":result["verificationDiagnostic"],"policyBoundary":result["policyBoundary"]});
        crate::cognition::engineering::include_parent_memory(&mut s.blocker,parent);return Ok(());
    }
    let row=&result["interpretations"][0];let meaning=&row["meaning"];
    if result["state"]!="understood"||result["completeSearch"]!=true||result["interpretations"].as_array().is_none_or(|rows|rows.len()!=1)||row["surfaceReplayed"]!=true||
        !row["normalizedSurface"].is_null()||!row["editorialReplay"].is_null()||row["grammarRevision"]!=feedback.candidate["grammar"]["revision"]||atoms(meaning).is_err(){
        s.pending=None;s.phase="formal".into();s.blocker=json!({"kind":"linguistic-evidence","detail":"The independently assessed wording candidate did not establish a unique original interpretation."});return Ok(());
    }
    let language=if s.language!="auto"{Some(s.language.as_str())}else{let tree=&row["tree"];tree["nodes"].as_array().into_iter().flatten().find(|node|node["id"]==tree["root"]).and_then(|node|node["features"]["language"].as_str())};
    let Some(language)=language.map(str::to_owned)else{return Err("E_SCOPE: candidate language not grounded".into());};
    let mut roots=feedback.sources().collect::<BTreeSet<_>>();roots.insert(s.source.clone());
    if meaning["act"]=="query"{
        s.meaning=meaning.clone();s.meaning["composition"]=json!("assessed-paraphrase-candidate/1");
        s.meaning["candidateEvidence"]=json!({"revision":feedback.candidate["revision"],"sourceRoots":roots,"readOnly":true});
        let mut reading=row.clone();reading["meaning"]=s.meaning.clone();reading["surfaceReplayed"]=json!(false);reading["surfaceScope"]=json!("assessed-candidate-original-utterance");
        s.interpretations=json!([reading]);s.language=language;s.pending=None;s.blocker=Value::Null;s.phase="interpret".into();return Ok(());
    }
    if meaning["act"]=="goal"{
        let body=json!({"source":s.source,"candidateRevision":feedback.candidate["revision"],"modelRevision":s.model["revision"],"sourceDependencies":roots,"language":language,"proof":row,"originalText":s.text});
        let label=atoms(meaning)?.iter().map(|atom|format!("{}{} ({})",if atom.negative{"not "}else{""},atom.predicate.replace('_'," "),atom.arguments.iter().map(|arg|arg.as_str().map(str::to_owned).unwrap_or_else(||arg.to_string())).collect::<Vec<_>>().join(", "))).collect::<Vec<_>>().join(" and ");
        let pin=digest("control.paraphrase-candidate-goal",&body)?;s.learning.paraphrase.goal_offer=json!({"body":body,"digest":pin});
        s.meaning=Value::Null;s.answers=json!({"status":"paraphrase-goal-confirmation","proposedGoal":label,"externalEffectsAuthorized":false});
        s.pending=None;s.responses.push(json!({"text":format!("I may have understood the objective: {label}. Reply ‘confirm learned meaning’ if that is the intended objective. No action has been taken.")}));
        reject(s,"paraphrase-goal-confirmation",json!({"source":s.source,"candidateRevision":s.learning.paraphrase.candidate["revision"],"externalEffectsAuthorized":false}));return Ok(());
    }
    // Candidate assertions and other speech acts never become facts.
    s.pending=None;s.phase="formal".into();s.blocker=json!({"kind":"linguistic-evidence","detail":"The wording hypothesis is not a read-only query or confirmable goal."});Ok(())
}
fn confirm_goal(s:&mut Interaction)->Result<bool,String>{
    if !goal_command(&s.text){return Ok(false);}
    let feedback=&mut s.learning.paraphrase;let offer=std::mem::take(&mut feedback.goal_offer);let body=&offer["body"];let row=&body["proof"];
    let valid=s.paraphrase_parent.as_deref()==Some(digest("control.paraphrase-feedback-parent",&offer)?.as_str())&&registered_utterance(&s.source)&&body["source"].as_str().is_some_and(|id|registered_utterance(id)&&id==feedback.last_seen&&id!=s.source)&&
        body["modelRevision"]==s.model["revision"]&&body["candidateRevision"]==feedback.candidate["revision"]&&offer["digest"]==digest("control.paraphrase-candidate-goal",body)?&&
        row["surfaceReplayed"]==true&&row["grammarRevision"]==feedback.candidate["grammar"]["revision"]&&row["meaning"]["act"]=="goal"&&atoms(&row["meaning"]).is_ok();
    if !valid{reject(s,"paraphrase-goal-revoked",json!({"needsNewRequest":true}));return Ok(true);}
    s.meaning=row["meaning"].clone();s.meaning["clarifiedBy"]=json!({"schema":"asterion.control.owner-confirmed-paraphrase-goal/1","source":body["source"],"referenceSources":body["sourceDependencies"],"confirmationSource":s.source});
    let mut reading=row.clone();reading["meaning"]=s.meaning.clone();reading["surfaceReplayed"]=json!(false);reading["surfaceScope"]=json!("owner-confirmed-original-goal");
    s.interpretations=json!([reading]);s.language=body["language"].as_str().ok_or("E_SCOPE: candidate goal language")?.to_owned();s.pending=None;s.blocker=Value::Null;s.phase="interpret".into();Ok(true)
}
