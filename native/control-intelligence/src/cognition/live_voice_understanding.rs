//! Read-only semantic observation of the original accepted live acoustic
//! prefix. No dispatch, memory promotion, speaker identity or recognition
//! authority attaches to a conditional lexical candidate.
use serde_json::{json,Value};
use std::{collections::{BTreeMap,BTreeSet},sync::atomic::{AtomicBool,Ordering}};
use super::language;
fn hash(v:&Value)->String{asterion_store::persistence::hash(v.to_string().as_bytes())}
fn stop(cancel:&AtomicBool)->Result<(),String>{if cancel.load(Ordering::Acquire){Err("E_CANCELLED: live acoustic meaning retired".into())}else{Ok(())}}

/// Connect the native grammar's independently replayed lexical byte spans
/// to actual retained acoustic phone/word intervals. No visual or acoustic
/// source identity is manufactured from an approximate semantic match.
fn aligned_lexical_roles(surface:&str,reading:&Value,lattice:&Value,budget:&mut u64)->Vec<Value>{
    let alignment=&reading["sourceAlignment"];
    if alignment["surfaceReplayed"]!=true||alignment["complete"]!=true||alignment["surfaceSha256"]!=asterion_store::persistence::hash(surface.as_bytes()){return vec![];}
    let mut result=Vec::new();
    for path in lattice["conditionalLexicalAlternatives"].as_array().into_iter().flatten(){
        if *budget==0{break;}*budget-=1;if path["conditionalExactSourceLexicalCandidate"]!=surface{continue;}
        let Some(words)=path["actualExactOriginalLexicalReadings"].as_array()else{continue;};let mut roles=Vec::new();
        for node in alignment["nodes"].as_array().into_iter().flatten(){if *budget==0{break;}*budget-=1;let lex=&node["lexical"];if lex.is_null(){continue;}
            let (Some(a),Some(b))=(lex["byteSpan"][0].as_u64().and_then(|v|usize::try_from(v).ok()),lex["byteSpan"][1].as_u64().and_then(|v|usize::try_from(v).ok()))else{continue;};
            if surface.get(a..b)!=lex["surface"].as_str(){continue;}
            let mut pieces=Vec::new();let mut through=a;
            for w in words{if *budget==0{pieces.clear();break;}*budget-=1;let (Some(lo),Some(hi))=(w["actualOriginalCandidateByteSpan"][0].as_u64().and_then(|v|usize::try_from(v).ok()),w["actualOriginalCandidateByteSpan"][1].as_u64().and_then(|v|usize::try_from(v).ok()))else{continue;};if hi<=a||lo>=b{continue;}if lo<a||hi>b||lo<through||surface.get(through..lo).is_none_or(|v|!v.chars().all(char::is_whitespace)){pieces.clear();break;}through=hi;pieces.push(w);}
            if pieces.is_empty()||surface.get(through..b).is_none_or(|v|!v.chars().all(char::is_whitespace)){continue;}
            roles.push(json!({"actualNativeLexeme":lex["lexeme"],"actualNativeLexicalMeaning":lex["meaning"],"actualNativeCandidateByteSpan":[a,b],"actualOriginalCandidateSurfaceSha256":asterion_store::persistence::hash(surface[a..b].as_bytes()),"actualOriginalAcousticWordPathWitnesses":pieces,"conditionalLexicalSemanticAlignmentNotVerifiedSpeechOrWordTiming":true}));
        }
        if !roles.is_empty(){result.push(json!({"actualOriginalAcousticAlternativeIndex":path["actualOriginalAcousticAlternativeIndex"],"actualOriginalLexicalCandidateSha256":path["actualCandidateSha256"],"actualSourceMeaningAlignmentDigest":alignment["digest"],"actualNativeLexicalRolesAndAcousticIntervals":roles}));}
    }
    result
}

pub(super) fn observe(q:&Value,cancel:&AtomicBool)->Result<Value,String>{
    stop(cancel)?;
    let (source,language_id)=crate::voice::live_prefix_source(q)?;
    let alternatives=source["actualRetainedBeamAlternatives"].as_array().ok_or("E_VOICE_PREFIX: actual acoustic alternatives absent")?;
    let model=if let Some(model)=q.get("model").filter(|v|v.is_object()){model.clone()}else{language::bootstrap_model(cancel)?};
    let memory=q["grant"]["memoryBytes"].as_u64().ok_or("E_RESOURCE: live acoustic meaning memory grant required")?;
    let total=q["grant"]["work"].as_u64().ok_or("E_RESOURCE: live acoustic meaning work grant required")?;
    let grammar_language=if q["actualOrdinaryNativeGrammarUsesAutoLanguage"]==true{"auto"}else{language_id.as_str()};
    let mut remaining=total;let mut candidates=BTreeMap::<String,Vec<usize>>::new();let mut ordering=Vec::<String>::new();let mut lattice=Value::Null;
    let snapshot=crate::voice::live_lexical_source(q)?;
    if let Some(snapshot)=snapshot{
        let grant=remaining/3;lattice=snapshot.compose(false,grant,memory/4,cancel)?;let actual=lattice["actualWork"].as_u64().ok_or("E_VOICE_PREFIX: lexical source work receipt")?;
        if actual>grant{return Err("E_VOICE_PREFIX: lexical lattice exceeded source work grant".into());}remaining-=actual;
        // Rank only actual exact source paths using acoustic/prosodic evidence.
        // No conditional spelling has authority over a confirmed transcript.
        for row in lattice["conditionalLexicalAlternatives"].as_array().into_iter().flatten(){
            if let(Some(surface),Some(index))=(row["conditionalExactSourceLexicalCandidate"].as_str(),row["actualOriginalAcousticAlternativeIndex"].as_u64().and_then(|i|usize::try_from(i).ok())){
                if surface.is_empty()||index>=alternatives.len(){continue;}
                if !candidates.contains_key(surface){ordering.push(surface.to_owned());}
                let known=candidates.entry(surface.to_owned()).or_default();if !known.contains(&index){known.push(index);}
            }
        }
    }
    // Native source lattice alternatives may resolve a previously unavailable
    // exact phone reading. Fall back only for acoustic paths whose complete
    // closed lexical region was not covered. An empty path remains unknown.
    let covered=candidates.values().flatten().copied().collect::<BTreeSet<_>>();
    for (index,a) in alternatives.iter().enumerate(){
        let prefix=a["conditionalCompletedLexicalPrefixText"].as_str().unwrap_or("");
        let candidate=a["conditionalPartialText"].as_str().ok_or("E_VOICE_PREFIX: missing original candidate")?;
        if !candidate.starts_with(prefix)||a["unfinishedAcousticLexicalTailNotSemanticInput"]!=true{return Err("E_VOICE_PREFIX: lexical boundary not source derived".into());}
        if covered.contains(&index){continue;}
        if !candidates.contains_key(prefix){ordering.push(prefix.to_owned());}
        candidates.entry(prefix.to_owned()).or_default().push(index);
    }
    // Give each observed acoustic path a chance before a prolific homophone
    // path occupies the available foreground grammar work. Unexamined
    // alternatives remain explicit; they can never imply consensus.
    let candidate_limit=(remaining/1800).max(1).min(ordering.len()as u64)as usize;
    let mut selected=Vec::new();let mut selected_set=BTreeSet::new();let mut represented=BTreeSet::new();
    for surface in &ordering{if selected.len()>=candidate_limit{break;}if candidates[surface].iter().any(|i|!represented.contains(i)){selected.push(surface.clone());selected_set.insert(surface.clone());represented.extend(candidates[surface].iter().copied());}}
    for surface in &ordering{if selected.len()>=candidate_limit{break;}if selected_set.insert(surface.clone()){selected.push(surface.clone());}}
    let deferred=ordering.iter().filter(|s|!selected_set.contains(*s)).map(|s|json!({"candidateSha256":asterion_store::persistence::hash(s.as_bytes()),"actualOriginalBeamAlternativeIndices":candidates[s]})).collect::<Vec<_>>();
    let lexical_complete=lattice.is_null()||lattice["completeSourceSearch"]==true;
    let mut rows=Vec::new();let mut common_meanings:Option<BTreeSet<String>>=None;
    let mut common_atoms:Option<BTreeMap<String,Value>>=None;let mut complete=deferred.is_empty()&&lexical_complete;let mut meaning_candidates=BTreeMap::new();
    for (at,surface) in selected.iter().enumerate(){
        stop(cancel)?;let indices=&candidates[surface];
        let share=remaining/(selected.len()-at) as u64;
        let contextual=match super::workspace::observe_candidate(q,surface,&language_id,&model,share/3,memory,cancel){Ok(v)=>v,Err(e) if e.starts_with("E_CANCELLED")=>return Err(e),Err(_)=>Value::Null};
        let contextual_work=contextual["actualWork"].as_u64().unwrap_or(0);if contextual_work>share/3{return Err("E_RESOURCE: native contextual acoustic grant".into());}remaining-=contextual_work;let share=share-contextual_work;
        let result=if surface.trim().is_empty()||share==0{json!({"state":"unresolved","completeSearch":false,"interpretations":[]})}else{
            let mut request=json!({"model":model,"text":surface,"grant":{"work":share,"memoryBytes":memory},"compoundComprehension":false,"retainAcquisitionAlignment":!lattice.is_null()});if grammar_language!="auto"{request["language"]=json!(grammar_language);}
            match language::parse(&request,cancel){Ok(v)=>v,Err(e) if e.starts_with("E_CANCELLED")=>return Err(e),Err(e)=>json!({"state":"unresolved","completeSearch":false,"interpretations":[],"diagnostic":e})}
        };
        let actual=result["progress"]["grantWork"].as_u64().unwrap_or(0);
        if actual>share{return Err("E_VOICE_PREFIX: language parser exceeded actual work grant".into());}
        remaining=remaining.saturating_sub(actual);
        let mut meaning_alignment_budget=share.saturating_sub(actual);let alignment_before=meaning_alignment_budget;
        let mut meanings=BTreeSet::new();let mut atoms:Option<BTreeMap<String,Value>>=None;let mut proofs=Vec::new();
        let valid=result["completeSearch"]==true&&matches!(result["state"].as_str(),Some("understood"|"ambiguous"));
        for reading in result["interpretations"].as_array().into_iter().flatten(){
            let meaning=&reading["meaning"];
            if reading["surfaceReplayed"]!=true||!meaning["act"].is_string(){continue;}
            let digest=hash(meaning);meanings.insert(digest.clone());meaning_candidates.entry(digest.clone()).or_insert_with(||meaning.clone());
            let candidate_atoms=meaning["atoms"].as_array().into_iter().flatten().filter(|a|a.is_object()).map(|a|(hash(a),a.clone())).collect::<BTreeMap<_,_>>();
            match &mut atoms{Some(shared)=>shared.retain(|key,value|candidate_atoms.get(key)==Some(value)),None=>atoms=Some(candidate_atoms)}
            proofs.push(json!({"meaningSha256":digest,"nativeExactSurfaceReplay":true,"nativeGrammarRevision":reading["grammarRevision"],"nativeMeaning":meaning,"actualNativeOriginalAcousticSemanticAlignment":aligned_lexical_roles(surface,reading,&lattice,&mut meaning_alignment_budget)}));
        }
        let alignment_work=alignment_before-meaning_alignment_budget;remaining=remaining.saturating_sub(alignment_work);
        complete&=valid&&!meanings.is_empty();
        if !valid||meanings.is_empty(){meanings.clear();atoms=Some(BTreeMap::new());}
        match &mut common_meanings{Some(shared)=>shared.retain(|m|meanings.contains(m)),None=>common_meanings=Some(meanings)}
        let candidate_atoms=atoms.unwrap_or_default();
        match &mut common_atoms{Some(shared)=>shared.retain(|k,v|candidate_atoms.get(k)==Some(v)),None=>common_atoms=Some(candidate_atoms)}
        rows.push(json!({"exactClosedLexicalCandidate":surface,"candidateSha256":asterion_store::persistence::hash(surface.as_bytes()),"actualOriginalBeamAlternativeIndices":indices,"nativeParseState":result["state"],"completeNativeSearch":result["completeSearch"],"exactNativeMeaningCandidates":proofs,"actualNativeSemanticsAcousticAlignmentWork":alignment_work,"actualAcousticAlignmentGrantExhausted":!lattice.is_null()&&meaning_alignment_budget==0,"actualWork":actual+alignment_work+contextual_work,"actualConditionalContextualNativeReading":contextual}));
    }
    stop(cancel)?;
    // The host may have continued scoring or retired the microphone while
    // this read was in progress. Never deliver a stale meaning observation.
    let (current,current_language)=crate::voice::live_prefix_source(q)?;
    if current!=source||current_language!=language_id{return Err("E_STALE: live acoustic source changed".into());}
    let examined_meanings=common_meanings.unwrap_or_default().into_iter().filter_map(|k|meaning_candidates.remove(&k)).collect::<Vec<_>>();
    let examined_atoms=common_atoms.unwrap_or_default().into_values().collect::<Vec<_>>();
    let meanings=if complete{examined_meanings.clone()}else{vec![]};let atoms=if complete{examined_atoms.clone()}else{vec![]};
    let lexical_receipt=if lattice.is_null(){Value::Null}else{json!({"schema":lattice["schema"],"actualSourceAcousticPathCount":lattice["actualSourceAcousticPathCount"],"actualOriginalConditionalLexicalAlternativeCount":lattice["conditionalLexicalAlternatives"].as_array().map_or(0,Vec::len),"completeSourceSearch":lattice["completeSourceSearch"],"actualPrunedCompetingLexicalPaths":lattice["actualPrunedCompetingLexicalPaths"],"actualUnresolvedAcousticPathIndices":lattice["actualUnresolvedAcousticPathIndices"],"actualLexicalSourceProofDigest":hash(&lattice),"actualWork":lattice["actualWork"]})};
    let observed=json!({"schema":"asterion.control.native-live-acoustic-meaning/1","actualNativeSessionEpoch":source["actualNativeSessionEpoch"],"actualOriginalAcceptedPcmPrefixSha256":source["actualOriginalAcceptedPcmPrefixSha256"],"actualOriginalAcceptedPcmSourceFrames":source["actualOriginalAcceptedPcmSourceFrames"],"actualAcceptedModelArtifactSha256":source["actualAcceptedModelArtifactSha256"],"actualSpeechAcceptanceId":source["actualSpeechAcceptanceId"],"actualOriginalNativePrefixObservationSha256":hash(&source),"actualNativeLanguageModelRevision":model["revision"],"actualNativeLanguageModelSha256":hash(&model),"actualNativeGrammarInputLanguage":grammar_language,"actualLanguage":language_id,"actualOriginalBeamAlternativeCount":alternatives.len(),"actualNativeConditionalReadings":rows,"actualNativeSourcePhoneticLexicalLattice":lexical_receipt,"actualDeferredConditionalLexicalAlternatives":deferred,"actualConditionalMeaningsSharedByExaminedLexicalAlternatives":examined_meanings,"actualConditionalAtomsSharedByExaminedLexicalAlternatives":examined_atoms,"conditionalMeaningsSharedByEveryAcousticAlternative":meanings,"conditionalAtomsSharedByEveryNativeReadingOfEveryAlternative":atoms,"allRetainedAlternativeSearchesComplete":complete,"actualWork":total-remaining,"finalSegment":false,"recognitionAcquired":false,"ownerIntentEstablished":false,"externalEffectsAuthorized":false,"rawAudioRetained":false,"canonicalWrite":false,"speakerIdentityEstablished":false});
    crate::voice::retain_live_prefix_meaning(q,&observed)?;
    Ok(observed)
}
