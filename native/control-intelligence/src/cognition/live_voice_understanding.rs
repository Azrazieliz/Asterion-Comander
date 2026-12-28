//! Read-only semantic observation of the original accepted live acoustic
//! prefix. No dispatch, memory promotion, speaker identity or recognition
//! authority attaches to a conditional lexical candidate.
use serde_json::{json,Value};
use std::{collections::{BTreeMap,BTreeSet},sync::atomic::{AtomicBool,Ordering}};
use super::language;
fn hash(v:&Value)->String{asterion_store::persistence::hash(v.to_string().as_bytes())}
fn stop(cancel:&AtomicBool)->Result<(),String>{if cancel.load(Ordering::Acquire){Err("E_CANCELLED: live acoustic meaning retired".into())}else{Ok(())}}

pub(super) fn observe(q:&Value,cancel:&AtomicBool)->Result<Value,String>{
    stop(cancel)?;
    let (source,language_id)=crate::voice::live_prefix_source(q)?;
    let alternatives=source["actualRetainedBeamAlternatives"].as_array().ok_or("E_VOICE_PREFIX: actual acoustic alternatives absent")?;
    let mut surfaces=BTreeMap::<String,Vec<usize>>::new();
    // Never interpret the unfinished lexical tail, even when it happens to
    // look like a familiar word. An empty alternative is real uncertainty.
    for (index,a) in alternatives.iter().enumerate(){
        let prefix=a["conditionalCompletedLexicalPrefixText"].as_str().unwrap_or("");
        let candidate=a["conditionalPartialText"].as_str().ok_or("E_VOICE_PREFIX: missing original candidate")?;
        if !candidate.starts_with(prefix)||a["unfinishedAcousticLexicalTailNotSemanticInput"]!=true{return Err("E_VOICE_PREFIX: lexical boundary not source derived".into());}
        surfaces.entry(prefix.to_owned()).or_default().push(index);
    }
    let model=if let Some(model)=q.get("model").filter(|v|v.is_object()){model.clone()}else{language::bootstrap_model(cancel)?};
    let memory=q["grant"]["memoryBytes"].as_u64().ok_or("E_RESOURCE: live acoustic meaning memory grant required")?;
    let total=q["grant"]["work"].as_u64().ok_or("E_RESOURCE: live acoustic meaning work grant required")?;
    let mut remaining=total;let mut rows=Vec::new();let mut common_meanings:Option<BTreeSet<String>>=None;
    let mut common_atoms:Option<BTreeMap<String,Value>>=None;let mut complete=true;let mut meaning_candidates=BTreeMap::new();
    for (at,(surface,indices)) in surfaces.iter().enumerate(){
        stop(cancel)?;
        let share=remaining/(surfaces.len()-at) as u64;
        let result=if surface.trim().is_empty()||share==0{json!({"state":"unresolved","completeSearch":false,"interpretations":[]})}else{
            let request=json!({"model":model,"text":surface,"language":language_id,"grant":{"work":share,"memoryBytes":memory},"compoundComprehension":false});
            match language::parse(&request,cancel){Ok(v)=>v,Err(e) if e.starts_with("E_CANCELLED")=>return Err(e),Err(e)=>json!({"state":"unresolved","completeSearch":false,"interpretations":[],"diagnostic":e})}
        };
        let actual=result["progress"]["grantWork"].as_u64().unwrap_or(0);
        if actual>share{return Err("E_VOICE_PREFIX: language parser exceeded actual work grant".into());}
        remaining=remaining.saturating_sub(actual);
        let mut meanings=BTreeSet::new();let mut atoms:Option<BTreeMap<String,Value>>=None;let mut proofs=Vec::new();
        let valid=result["completeSearch"]==true&&matches!(result["state"].as_str(),Some("understood"|"ambiguous"));
        for reading in result["interpretations"].as_array().into_iter().flatten(){
            let meaning=&reading["meaning"];
            if reading["surfaceReplayed"]!=true||!meaning["act"].is_string(){continue;}
            let digest=hash(meaning);meanings.insert(digest.clone());meaning_candidates.entry(digest.clone()).or_insert_with(||meaning.clone());
            let candidate_atoms=meaning["atoms"].as_array().into_iter().flatten().filter(|a|a.is_object()).map(|a|(hash(a),a.clone())).collect::<BTreeMap<_,_>>();
            match &mut atoms{Some(shared)=>shared.retain(|key,value|candidate_atoms.get(key)==Some(value)),None=>atoms=Some(candidate_atoms)}
            proofs.push(json!({"meaningSha256":digest,"nativeExactSurfaceReplay":true,"nativeGrammarRevision":reading["grammarRevision"],"nativeMeaning":meaning}));
        }
        complete&=valid&&!meanings.is_empty();
        if !valid||meanings.is_empty(){meanings.clear();atoms=Some(BTreeMap::new());}
        match &mut common_meanings{Some(shared)=>shared.retain(|m|meanings.contains(m)),None=>common_meanings=Some(meanings)}
        let candidate_atoms=atoms.unwrap_or_default();
        match &mut common_atoms{Some(shared)=>shared.retain(|k,v|candidate_atoms.get(k)==Some(v)),None=>common_atoms=Some(candidate_atoms)}
        rows.push(json!({"exactClosedLexicalCandidate":surface,"candidateSha256":asterion_store::persistence::hash(surface.as_bytes()),"actualOriginalBeamAlternativeIndices":indices,"nativeParseState":result["state"],"completeNativeSearch":result["completeSearch"],"exactNativeMeaningCandidates":proofs,"actualWork":actual}));
    }
    stop(cancel)?;
    // The host may have continued scoring or retired the microphone while
    // this read was in progress. Never deliver a stale meaning observation.
    let (current,current_language)=crate::voice::live_prefix_source(q)?;
    if current!=source||current_language!=language_id{return Err("E_STALE: live acoustic source changed".into());}
    let meanings=common_meanings.unwrap_or_default().into_iter().filter_map(|k|meaning_candidates.remove(&k)).collect::<Vec<_>>();
    let atoms=common_atoms.unwrap_or_default().into_values().collect::<Vec<_>>();
    let observed=json!({"schema":"asterion.control.native-live-acoustic-meaning/1","actualNativeSessionEpoch":source["actualNativeSessionEpoch"],"actualOriginalAcceptedPcmPrefixSha256":source["actualOriginalAcceptedPcmPrefixSha256"],"actualOriginalAcceptedPcmSourceFrames":source["actualOriginalAcceptedPcmSourceFrames"],"actualAcceptedModelArtifactSha256":source["actualAcceptedModelArtifactSha256"],"actualSpeechAcceptanceId":source["actualSpeechAcceptanceId"],"actualOriginalNativePrefixObservationSha256":hash(&source),"actualNativeLanguageModelRevision":model["revision"],"actualLanguage":language_id,"actualOriginalBeamAlternativeCount":alternatives.len(),"actualNativeConditionalReadings":rows,"conditionalMeaningsSharedByEveryAcousticAlternative":meanings,"conditionalAtomsSharedByEveryNativeReadingOfEveryAlternative":atoms,"allRetainedAlternativeSearchesComplete":complete,"actualWork":total-remaining,"finalSegment":false,"recognitionAcquired":false,"ownerIntentEstablished":false,"externalEffectsAuthorized":false,"rawAudioRetained":false,"canonicalWrite":false,"speakerIdentityEstablished":false});
    crate::voice::retain_live_prefix_meaning(q,&observed)?;
    Ok(observed)
}
