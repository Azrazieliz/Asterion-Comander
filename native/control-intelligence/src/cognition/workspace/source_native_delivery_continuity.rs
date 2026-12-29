//! Shared native semantic delivery frontier. An actual interrupted playback
//! is a change in communication context, not a change in world beliefs or
//! evidence that previously rendered words were heard. Continue complete
//! native claims, not a byte suffix of stale response text.
use super::*;
use crate::cognition::semantic::Atom;
const KEY:&str="nativeSpeechDeliverySemanticFrontier";
const PENDING:&str="nativeLiveInterruptedDeliveryContinuations";
const TEXT_OFFERS:&str="nativeLiveInterruptedTextDeliveryOffers";
const LEGACY_SCHEMA:&str="asterion.control.native-speech-delivery-semantic-frontier/1";
const SCHEMA:&str="asterion.control.native-speech-delivery-semantic-frontier/2";
fn digest(v:&Value)->String{asterion_store::persistence::hash(v.to_string().as_bytes())}
fn strings(v:&Value)->BTreeSet<String>{v.as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect()}
fn source_roots_live(s:&Interaction,required:&BTreeSet<String>)->bool{
    let mut missing=required.clone();
    missing.remove(&s.source);for r in meaning_context::roots(s){missing.remove(&r);}
    for r in s.evidence.roots(){missing.remove(r);}
    if missing.is_empty(){return true;}
    for f in &s.knowledge.bases{
        if f.valid.contains(s.time){for r in &f.sources{missing.remove(r);}}
        if missing.is_empty(){return true;}
    }
    for r in &s.knowledge.rules{
        for root in &r.sources{missing.remove(root);}
        if missing.is_empty(){return true;}
    }
    missing.is_empty()
}
fn checked_proof(s:&Interaction,a:&Atom,w:&Value)->bool{
    let Some(id)=w["belief"].as_str()else{return false;};
    if a.validate(true).is_err()||w["atom"]!=json!(a){return false;}
    let sources=strings(&w["sources"]);
    if sources.is_empty()||!source_roots_live(s,&sources){return false;}
    let mut exact=false;for b in s.knowledge.live_relation_beliefs(&a.predicate,a.arguments.len(),s.time){
        if b.epistemic.conditional(){continue;}
        if b.atom==a.opposite(){return false;}
        if b.id==id&&b.atom==*a&&b.sources==sources{exact=true;}
    }
    exact
}
fn exact_span(text:&str,surface:&str)->Option<[usize;2]>{
    let surface=surface.trim();if surface.is_empty(){return None;}
    for phrase in [surface,surface.trim_end_matches(['.','。','?','？','!','！'])]{
        if phrase.is_empty(){continue;}
        let matches=text.match_indices(phrase).filter(|(i,raw)|{
            let end=*i+raw.len();
            (!phrase.chars().next().is_some_and(char::is_alphanumeric)||!text.get(..*i).and_then(|v|v.chars().last()).is_some_and(char::is_alphanumeric))&&
                (!phrase.chars().last().is_some_and(char::is_alphanumeric)||!text.get(end..).and_then(|v|v.chars().next()).is_some_and(char::is_alphanumeric))
        }).map(|(i,raw)|[i,i+raw.len()]).collect::<Vec<_>>();
        if matches.len()==1{return matches.first().copied();}
    }
    None
}
fn claim(s:&Interaction,row:&Value,group:&Value,span:[usize;2],kind:&str)->Option<Value>{
    let a:Atom=serde_json::from_value(row["atom"].clone()).ok()?;
    let old=&row["actualOriginalInterruptedDeliveryUnit"];
    if old["actualNativeDeliveryUnitKind"]=="source-measured-relation"{
        if !measurement_live(s,old){return None;}let mut unit=old.clone();unit["actualSpeakableByteSpan"]=json!(span);return Some(unit);
    }
    let proof=&row["exactLiveProof"];if !checked_proof(s,&a,proof){return None;}
    let roots=strings(&proof["sources"]);
    Some(json!({"actualNativeDeliveryAtom":a,"actualExactNativeDeliveryProof":proof,
        "actualOriginalSourceMeaningExpression":row["sourceMeaningExpression"],
        "actualOriginalAnswerGroup":group,"actualSpeakableByteSpan":span,
        "actualNativeDeliveryUnitKind":kind,"actualSourceRoots":roots}))
}
/// Actual compact source-scene discourse moves already selected by the
/// ordinary multimodal explanation engine. No separate speech task model.
pub(super) fn source_moves(s:&Interaction)->Vec<&Value>{
    let answer=&s.answers["actualNativeUnifiedSceneOrdinaryReasoning"];
    let mut moves=vec![];
    for clause in answer["actualIndependentSourceObligationAnswers"].as_array().into_iter().flatten(){
        for component in clause["actualOriginalSourceWitnesses"].as_array().into_iter().flatten(){
            moves.extend(component["actualNativeComponentCommunicativeProgram"]["actualSourceComponentCommunicativeMoves"].as_array().into_iter().flatten().filter(|v|v["actualConclusionInCompactSurface"]==true));
        }
    }
    moves
}
fn original_reference_live(s:&Interaction,r:&Value)->bool{
    let Some(root)=r["sourceRoot"].as_str()else{return false;};
    if let(Some(id),Some(pin))=(r["sourceFactId"].as_str(),r["sourceFactDigest"].as_str()){
        return s.evidence.original_perceptual_facts().find(|(k,_)|*k==root).is_some_and(|(_,rows)|rows.iter().any(|f|f.id==id&&f.valid.contains(s.time)&&f.sources.len()==1&&f.sources[0]==root&&serde_json::to_vec(f).ok().is_some_and(|b|asterion_store::persistence::hash(&b)==pin)));
    }
    let(Some(pin),Some(scope),Some(fragment),Some(a),Some(b))=(r["sourceArtifactSha256"].as_str(),r["sourceSelectedScopeDigest"].as_str(),r["sourceByteSpanDigest"].as_str(),r["sourceByteSpan"][0].as_u64().and_then(|v|usize::try_from(v).ok()),r["sourceByteSpan"][1].as_u64().and_then(|v|usize::try_from(v).ok()))else{return false;};
    s.evidence.explanatory_document_refs().ok().is_some_and(|docs|docs.iter().any(|(x,p,d,t)|*x==root&&*p==pin&&d.as_str()==scope&&t.get(a..b).is_some_and(|v|hash(v)==fragment)))
}
fn original_source_label(o:&Value)->(String,Vec<Value>){
    let mut names=BTreeMap::<String,Vec<Value>>::new();
    for cue in o["sourceCues"].as_array().into_iter().flatten().filter(|c|
        crate::cognition::workspace::visual_context_graph::source_identity_cue_can_name(o,c)&&
        c["sourceFacts"].as_array().is_some_and(|v|!v.is_empty())&&
        c["authority"].as_str().is_some_and(|a|!a.contains("hypothesis")&&!a.contains("conditional")&&!a.contains("candidate")&&!a.contains("model"))){
        if let Some(name)=cue["text"].as_str(){names.entry(name.into()).or_default().extend(cue["sourceFacts"].as_array().into_iter().flatten().cloned());}
    }
    if names.len()==1{return names.into_iter().next().unwrap_or_default();}
    if let Some(b)=o["normalizedBounds"].as_array().filter(|a|a.len()==4){if let(Some(x),Some(y),Some(a),Some(b))=(b[0].as_f64(),b[1].as_f64(),b[2].as_f64(),b[3].as_f64()){return (format!("source region near ({:.2}, {:.2})",(x+a)/2.,(y+b)/2.),vec![]);}}
    if let(Some(a),Some(b))=(o["sourceInterval"]["start"].as_i64(),o["sourceInterval"]["end"].as_i64()){return (format!("source interval {a}–{b}"),vec![]);}
    ("source observation".into(),vec![])
}
/// For the source-conditioned response path, retain only actual measured
/// relation meaning with exact original coordinates and live source
/// witnesses. A previous interpretation or model class label cannot become
/// a current physical fact merely because it was in the spoken response.
fn measured_source_unit(s:&Interaction,scene:&Value,row:&Value,span:[usize;2])->Option<Value>{
    if row["actualEpistemicDiscourseKind"]!="measured"{return None;}
    let a:Atom=serde_json::from_value(row["actualOriginalNativeSourceAtom"].clone()).ok()?;
    if a.negative||a.arguments.len()!=2{return None;}
    let (x,y)=(a.arguments[0].as_str()?,a.arguments[1].as_str()?);
    let(xo,yo)=(&scene["occurrences"][x],&scene["occurrences"][y]);
    if xo["scope"]!=yo["scope"]||!xo["scope"].is_object(){return None;}
    let mut refs=vec![];let mut relations=vec![];
    for id in row["actualOriginalSourceRelationIds"].as_array()?.iter().filter_map(Value::as_str){
        let rel=&scene["relations"][id];
        if rel["from"]!=x||rel["to"]!=y||!matches!(rel["status"].as_str(),Some("measured"|"derived")){return None;}
        let expected=match rel["relation"].as_str()?{"contains"=>"source_contains","leftOf"=>"left_of","above"=>"above","earlierThan"=>"source_before","overlaps"=>"overlaps","disjoint"=>"disjoint",_=>return None};
        if a.predicate!=expected{return None;}
        refs.extend(rel["sourceFacts"].as_array()?.iter().cloned());relations.push(json!({"actualOriginalSourceRelationId":id,"actualExactRelationDigest":digest(rel)}));
    }
    if relations.is_empty(){return None;}
    for o in [xo,yo]{refs.extend(o["sourceFacts"].as_array()?.iter().cloned());}
    let(x_name,x_refs)=original_source_label(xo);let(y_name,y_refs)=original_source_label(yo);
    refs.extend(x_refs);refs.extend(y_refs);
    refs.sort_by_key(digest);refs.dedup();if refs.is_empty()||!refs.iter().all(|r|original_reference_live(s,r)){return None;}
    let roots=refs.iter().filter_map(|r|r["sourceRoot"].as_str().map(str::to_owned)).collect::<BTreeSet<_>>();
    let mut surface=a.clone();surface.arguments=vec![json!(x_name),json!(y_name)];
    Some(json!({"actualNativeDeliveryAtom":a,"actualSourceConditionedSurfaceAtom":surface,
        "actualOriginalSourceMeaningExpression":row["actualOriginalSourceWitnessDigests"],
        "actualOriginalAnswerGroup":"original-reviewed-source-coordinate-meaning","actualSpeakableByteSpan":span,
        "actualNativeDeliveryUnitKind":"source-measured-relation","actualSourceRoots":roots,
        "actualOriginalSourceMeasurementProof":{"actualOriginalSourceFactReferences":refs,
            "actualOriginalSourceRelationReferences":relations,"actualOriginalCoordinateScope":xo["scope"],
            "sourceCoordinateMeasurementNotPhysicalWorldFact":true}}))
}
fn measurement_live(s:&Interaction,u:&Value)->bool{
    let proof=&u["actualOriginalSourceMeasurementProof"];
    proof["sourceCoordinateMeasurementNotPhysicalWorldFact"]==true&&
        proof["actualOriginalCoordinateScope"].is_object()&&
        proof["actualOriginalSourceRelationReferences"].as_array().is_some_and(|v|!v.is_empty())&&
        proof["actualOriginalSourceFactReferences"].as_array().is_some_and(|v|!v.is_empty()&&v.iter().all(|r|original_reference_live(s,r)))
}
/// Map actual native answer realizations to their speech bytes. When syntax
/// coordinates several claims, the entire exact composed surface is the
/// smallest jointly deliverable semantic unit; do not infer a partial proof
/// from the number of characters pronounced.
fn units(s:&Interaction,text:&str,c:&AtomicBool)->Result<(Vec<Value>,bool),String>{
    let program=&s.answers["actualMeaningCommunicativeProgram"];
    let groups=program["actualAnswerGroups"].as_array().map(Vec::as_slice).unwrap_or(&[]);
    let mut out=vec![];let mut complete=!groups.is_empty();
    for group in groups{
        if c.load(Ordering::Acquire){return Err("E_CANCELLED: native speech delivery frontier".into());}
        let identity=&group["answerExpression"];
        let claims=group["actualClaimRealizations"].as_array().map(Vec::as_slice).unwrap_or(&[]);
        if claims.is_empty(){complete=false;continue;}
        let group_span=group["actualSyntaxComposition"]["text"].as_str().and_then(|v|exact_span(text,v));
        for row in claims{
            let span=row["text"].as_str().and_then(|v|exact_span(text,v)).or(group_span);
            if let Some(unit)=span.and_then(|span|claim(s,row,identity,span,"claim")){out.push(unit);}else{complete=false;}
        }
        // Explanatory premises can also be the portion left unspoken.
        // They are retained only when actual rule-parent proof and native
        // rendered premise both identify the original proposition.
        for ex in group["actualExplanation"].as_array().into_iter().flatten(){
            let composed=ex["actualNativeExplanationComposition"]["text"].as_str().and_then(|v|exact_span(text,v));
            for premise in ex["actualPremiseRealizations"].as_array().into_iter().flatten(){
                let Some(span)=premise["surface"]["text"].as_str().and_then(|v|exact_span(text,v)).or(composed)else{complete=false;continue;};
                let Some(w)=ex["actualRuleReplay"]["actualParentWitnesses"].as_array().into_iter().flatten().find(|r|r["atom"]==premise["atom"])else{complete=false;continue;};
                let row=json!({"atom":premise["atom"],"exactLiveProof":w,"sourceMeaningExpression":identity});
                if let Some(unit)=claim(s,&row,identity,span,"explanation-premise"){out.push(unit);}else{complete=false;}
            }
        }
    }
    // The full resumable proof-discourse engine transports an actual
    // derivation DAG and qualified paragraph-to-slot mapping, rather than
    // the simpler answer-group surface. Treat each exact composed paragraph
    // as one semantic delivery scope and retain all of its native claims.
    if groups.is_empty(){
        let p=&s.answers["actualResumableProofDiscourseProgram"]["program"];
        if p["schema"]=="asterion.control.resumable-proof-discourse-program/1"{
            let paragraphs=p["paragraphs"].as_array().map(Vec::as_slice).unwrap_or(&[]);
            complete=!paragraphs.is_empty()&&p["queryOutcome"]["actualVerifiedCount"].is_null()&&p["queryOutcome"]["actualCountRequested"]!=true&&p["queryOutcome"]["actualAlternativeRequested"]!=true&&
                !matches!(p["queryOutcome"]["actualOriginalAnswerStatus"].as_str(),Some("unknown"|"inconsistent"|"refuted"));
            for paragraph in paragraphs{
                if c.load(Ordering::Acquire){return Err("E_CANCELLED: native proof discourse delivery mapping".into());}
                let kind=match paragraph["segment"].as_str(){Some("direct-answer")=>"claim",Some("logical-proof-step")=>"explanation-premise",_=>{complete=false;continue;}};
                let Some(span)=paragraph["text"].as_str().and_then(|v|exact_span(text,v))else{complete=false;continue;};
                let slots=paragraph["slots"].as_array().map(Vec::as_slice).unwrap_or(&[]);
                if slots.is_empty(){complete=false;continue;}
                for slot in slots{
                    let Some(i)=slot.as_u64()else{complete=false;continue;};
                    let n=&p["nodes"][i.to_string()];
                    let proof=json!({"belief":n["belief"],"atom":n["atom"],"sources":n["sources"]});
                    let row=json!({"atom":n["atom"],"exactLiveProof":proof,"sourceMeaningExpression":p["queryExpression"]});
                    if let Some(unit)=claim(s,&row,&paragraph["group"],span,kind){out.push(unit);}else{complete=false;}
                }
            }
        }
    }
    if out.is_empty(){
        let scene=&s.answers["actualNativeUnifiedVisualScene"];
        let moves=source_moves(s);
        if !moves.is_empty()&&scene["candidateProjectionOnly"]!=true{
            complete=s.answers["actualNativeUnifiedSceneOrdinaryReasoning"]["actualIndependentSourceObligationAnswers"].as_array().is_some_and(|v|!v.is_empty()&&v.iter().all(|row|row["actualAcquiredObligationKind"]=="source-whole-scene-contextual-meaning"));
            for row in moves{
                if c.load(Ordering::Acquire){return Err("E_CANCELLED: native source delivery mapping".into());}
                let Some(span)=row["actualCompactSourceClaimText"].as_str().and_then(|v|exact_span(text,v))else{complete=false;continue;};
                if let Some(unit)=measured_source_unit(s,scene,row,span){out.push(unit);}else{
                    // Bound the already realized but still conditional source
                    // meaning. We may not reassert it without native proof;
                    // a pending gap returns to the ordinary contextual route.
                    out.push(json!({"actualNativeDeliveryAtom":row["actualOriginalNativeSourceAtom"],
                        "actualOriginalSourceMeaningExpression":row["actualOriginalSourceWitnessDigests"],
                        "actualOriginalAnswerGroup":"original-reviewed-source-conditional-meaning",
                        "actualSpeakableByteSpan":span,"actualNativeDeliveryUnitKind":"source-semantic-gap",
                        "actualSourceRoots":scene["actualSourceRoots"],"actualIndependentCurrentSourceProofRequired":true}));
                }
            }
        }
    }
    out.sort_by_key(|r|(r["actualSpeakableByteSpan"][0].as_u64().unwrap_or(0),r["actualSpeakableByteSpan"][1].as_u64().unwrap_or(0)));
    out.dedup();
    Ok((out,complete))
}
/// Compare semantic units, never their previous realization positions.
/// A continuation may only settle the prior delivery frontier if it
/// independently realized every original pending proof unit.
fn claim_identity(unit:&Value)->Option<String>{
 let atom=unit.get("actualNativeDeliveryAtom").filter(|v|v.is_object())?;
 let kind=unit["actualNativeDeliveryUnitKind"].as_str()?;
 if kind=="source-semantic-gap"{return None;}
 let (qualification,proof)=if kind=="source-measured-relation"{("reviewed-source-measurement",unit.get("actualOriginalSourceMeasurementProof")?)}else{("native-current-proof",unit.get("actualExactNativeDeliveryProof")?)};
 proof.is_object().then(||digest(&json!([atom,qualification,proof])))
}
type DeliveryIdentity=(String,String);
fn identities(value:&Value)->BTreeSet<DeliveryIdentity>{value.as_array().into_iter().flatten().filter_map(|v|{
 let pin=v[0].as_str().filter(|x|x.len()==64&&x.bytes().all(|b|b.is_ascii_hexdigit()))?;
 let voice=v[1].as_str().filter(|x|x.starts_with("reviewed-elysium-voice:"))?;Some((pin.into(),voice.into()))
}).collect()}
fn continuation_ancestry(s:&Interaction,units:&[Value],complete:bool)->BTreeSet<DeliveryIdentity>{
 if !complete||s.answers["actualRetainedProofUnitsReRealized"]!=true{return BTreeSet::new();}
 let continuation=&s.answers["actualNativeInterruptedDeliveryContinuation"];
 let (Some(parent),Some(prior_voice))=(continuation["actualPriorNativeExpressionReceiptSha256"].as_str(),continuation["actualPreviousReviewedVoiceSourceRoot"].as_str())else{return BTreeSet::new();};
 let Some(pending)=continuation["actualPriorPendingNativeClaimUnits"].as_array()else{return BTreeSet::new();};
 let Some(expected)=pending.iter().map(claim_identity).collect::<Option<BTreeSet<_>>>()else{return BTreeSet::new();};
 let Some(rendered)=units.iter().map(claim_identity).collect::<Option<BTreeSet<_>>>()else{return BTreeSet::new();};
 if expected.is_empty()||expected!=rendered{return BTreeSet::new();}
 let matches=retained(s).into_iter().filter(|old|old["actualNativeExpressionReceiptSha256"]==parent&&old["actualReviewedVoiceSourceRoot"]==continuation["actualPreviousReviewedVoiceSourceRoot"]).collect::<Vec<_>>();
 let [old]=matches.as_slice()else{return BTreeSet::new();};
 let mut ancestry=identities(&old["actualContinuationPriorDeliveryIdentities"]);ancestry.insert((parent.into(),prior_voice.into()));ancestry
}
pub(super) fn remember(s:&mut Interaction,receipt:&Value,text:&str,grant:&Value,c:&AtomicBool)->Result<(),String>{
    let delivery=meaning_context::current_voice_delivery(s)?;
    let Some(voice_root)=delivery["actualVoiceSourceRoot"].as_str()else{return Ok(());};
    let (units,complete)=units(s,text,c)?;
    let ancestry=continuation_ancestry(s,&units,complete);
    let mut roots=BTreeSet::from([s.source.clone(),voice_root.into()]);
    for unit in &units{roots.extend(strings(&unit["actualSourceRoots"]));}
    let phrases=receipt["sourceSpeechPhrases"].as_array().into_iter().flatten().map(|r|json!({
        "actualSourceByteSpan":[r["sourceStartByte"],r["sourceEndByte"]],
        "actualNativeMeaningExpressionIds":r["actualAlignedMeaningExpressionIds"]
    })).collect::<Vec<_>>();
    if phrases.is_empty(){return Ok(());}
    let mut record=json!({"actualOriginalUtteranceSource":s.source,"actualReviewedVoiceSourceRoot":voice_root,
        "actualNativeExpressionReceiptSha256":digest(receipt),"actualSpeakableTextSha256":hash(text),
        "actualSpeakableByteExtent":text.len(),"actualOriginalMeaningGraphDigest":receipt["actualAcceptedMeaningGraphDigest"],
        "actualOriginalNativeSpeechPhrases":phrases,"actualNativeDeliveryUnits":units,
        "actualAllNativeDeliveryScopesMapped":complete,
        "actualAllNativeProofDeliveryUnitsMapped":complete&&units.iter().all(|u|u["actualNativeDeliveryUnitKind"]!="source-semantic-gap"),"actualOriginalSourceRoots":roots,
        "actualOriginalEphemeralVoicePacketLease":s.evidence.source_packet_lease(),"actualContinuationPriorDeliveryIdentities":ancestry,
        "rawPreviouslySpokenAnswerRetained":false,"actualPlaybackOrSpeechComprehensionEstablished":false});
    let reserve=grant["memoryBytes"].as_u64().unwrap_or(64<<20)/48;
    if crate::cognition::engineering::resident_bytes(&record)?.saturating_mul(2)>reserve{
        // Fail closed on replay but preserve the exact interrupted source
        // reference for ordinary native re-inference under a smaller grant.
        let omitted=record["actualNativeDeliveryUnits"].as_array().map_or(0,Vec::len);
        record["actualNativeDeliveryUnits"]=json!([]);
        record["actualDeliveryUnitsDeferredForMemory"]=json!(omitted);
        record["actualAllNativeDeliveryScopesMapped"]=json!(false);
        record["actualAllNativeProofDeliveryUnitsMapped"]=json!(false);
        record["actualContinuationPriorDeliveryIdentities"]=json!([]);
        record["actualOriginalSourceRoots"]=json!([s.source,voice_root]);
        if crate::cognition::engineering::resident_bytes(&record)?.saturating_mul(2)>reserve{return Ok(());}
    }
    let mut records=retained(s).into_iter().map(|old|sanitize(s,old)).filter(|r|r["actualNativeExpressionReceiptSha256"]!=record["actualNativeExpressionReceiptSha256"]||r["actualReviewedVoiceSourceRoot"]!=record["actualReviewedVoiceSourceRoot"]).collect::<Vec<_>>();
    records.push(record);
    let mut costs=records.iter().map(|r|crate::cognition::engineering::resident_bytes(r).map(|v|v.saturating_mul(2))).collect::<Result<std::collections::VecDeque<_>,_>>()?;
    let mut total=costs.iter().copied().fold(0u64,u64::saturating_add);
    let pending=pending_rows(s).into_iter().filter_map(|r|prior_expression(&r["body"]["delivery"]["actualPriorReplyInterruption"]).map(|(pin,_)|pin.to_owned())).collect::<BTreeSet<_>>();
    while records.len()>1&&total>reserve{
        let remove=records.iter().take(records.len()-1).position(|r|!r["actualNativeExpressionReceiptSha256"].as_str().is_some_and(|pin|pending.contains(pin))).unwrap_or(0);
        records.remove(remove);total=total.saturating_sub(costs.remove(remove).unwrap_or(0));
    }
    let records=json!(records);
    if !s.discourse.is_object(){s.discourse=json!({});}
    s.discourse[KEY]=json!({"schema":SCHEMA,"records":records,"digest":digest(&records)});
    Ok(())
}
/// Preserve each exact split-to-full native surface identity alongside the
/// original full delivery record, independent of later turns. It is not a
/// device receipt and never establishes that either segment was rendered.
pub(super) fn bind_progressive_final(s:&mut Interaction,binding:&Value,grant:&Value)->Result<bool,String>{
 let Some(lease)=s.evidence.source_packet_lease()else{return Ok(false);};
 if binding["schema"]!="asterion.control.native-progressive-speech-final-binding/1"||binding["actualOriginalOwnerSource"]!=s.source||binding["actualSourcePacketLease"]!=lease||binding["actualPlaybackOrOwnerUnderstandingEstablished"]!=false||binding["newCaptureOrExternalExecutionAuthorized"]!=false{return Ok(false);}
 let roots=strings(&binding["actualOriginalSourceRoots"]);if !source_roots_live(s,&roots){return Ok(false);}
 let mut records=retained(s).into_iter().map(|r|sanitize(s,r)).collect::<Vec<_>>();let candidates=records.iter().enumerate().filter(|(_,r)|r["actualOriginalUtteranceSource"]==s.source&&r["actualOriginalEphemeralVoicePacketLease"]==lease&&r["actualNativeExpressionReceiptSha256"]==binding["actualOriginalFullExpressionSha256"]&&r["actualSpeakableTextSha256"]==binding["actualExactFinalSpeakableSha256"]&&r["actualSpeakableByteExtent"]==binding["actualFullFinalSourceByteExtent"]).map(|(i,_)|i).collect::<Vec<_>>();
 let [index]=candidates.as_slice()else{return Ok(false);};let record=&mut records[*index];
 let mut all=strings(&record["actualOriginalSourceRoots"]);all.extend(roots);record["actualOriginalSourceRoots"]=json!(all);record["actualOriginalProgressiveFinalBinding"]=binding.clone();
 let reserve=grant["memoryBytes"].as_u64().unwrap_or(64<<20)/48;let pending=pending_rows(s).into_iter().filter_map(|r|prior_expression(&r["body"]["delivery"]["actualPriorReplyInterruption"]).map(|(pin,_)|pin.to_owned())).collect::<BTreeSet<_>>();
 while crate::cognition::engineering::resident_bytes(&json!(records))?.saturating_mul(2)>reserve{let Some(index)=records.iter().position(|r|r["actualNativeExpressionReceiptSha256"]!=binding["actualOriginalFullExpressionSha256"]&&!r["actualNativeExpressionReceiptSha256"].as_str().is_some_and(|pin|pending.contains(pin)))else{return Ok(false);};records.remove(index);}
 let rows=json!(records);s.discourse[KEY]=json!({"schema":SCHEMA,"records":rows,"digest":digest(&rows)});Ok(true)
}
fn metadata_live(s:&Interaction,r:&Value)->bool{
    let (Some(source),Some(root))=(r["actualOriginalUtteranceSource"].as_str(),r["actualReviewedVoiceSourceRoot"].as_str())else{return false;};
    s.evidence.roots().any(|v|v==root)&&source_roots_live(s,&BTreeSet::from([source.to_owned(),root.to_owned()]))
}
fn retained(s:&Interaction)->Vec<&Value>{
    let state=&s.discourse[KEY];
    if state["schema"]==SCHEMA&&state["digest"]==digest(&state["records"]){
        return state["records"].as_array().into_iter().flatten().filter(|r|metadata_live(s,r)).collect();
    }
    if state["schema"]==LEGACY_SCHEMA&&state["digest"]==digest(&state["record"])&&metadata_live(s,&state["record"]){return vec![&state["record"]];}
    vec![]
}
fn sanitized_unit(s:&Interaction,u:&Value)->Value{
    let roots=strings(&u["actualSourceRoots"]);
    // A retired individual source unit cannot invalidate all other original
    // semantic delivery context, but its private claim/proof content must
    // not be replayed or exposed as still available.
    if !roots.is_empty()&&!source_roots_live(s,&roots){
        return json!({"actualNativeDeliveryUnitKind":"source-semantic-gap","actualSpeakableByteSpan":u["actualSpeakableByteSpan"],
            "actualOriginalDeliveryUnitSourceRetired":true,"actualIndependentCurrentSourceProofRequired":true});
    }
    if u["actualNativeDeliveryUnitKind"]=="source-measured-relation"&&!measurement_live(s,u){
        return json!({"actualNativeDeliveryUnitKind":"source-semantic-gap","actualSpeakableByteSpan":u["actualSpeakableByteSpan"],
            "actualOriginalDeliveryUnitSourceRetired":true,"actualIndependentCurrentSourceProofRequired":true});
    }
    u.clone()
}
fn sanitize(s:&Interaction,r:&Value)->Value{
    let mut row=r.clone();
    let units=r["actualNativeDeliveryUnits"].as_array().into_iter().flatten().map(|u|sanitized_unit(s,u)).collect::<Vec<_>>();
    let mut roots=BTreeSet::new();
    for key in ["actualOriginalUtteranceSource","actualReviewedVoiceSourceRoot"]{if let Some(root)=r[key].as_str(){roots.insert(root.to_owned());}}
    for u in &units{roots.extend(strings(&u["actualSourceRoots"]));}
    let binding=&r["actualOriginalProgressiveFinalBinding"];if binding.is_object(){let dependencies=strings(&binding["actualOriginalSourceRoots"]);if !dependencies.is_empty()&&source_roots_live(s,&dependencies){roots.extend(dependencies);}else if let Some(o)=row.as_object_mut(){o.remove("actualOriginalProgressiveFinalBinding");}}
    row["actualOriginalSourceRoots"]=json!(roots);
    row["actualAllNativeProofDeliveryUnitsMapped"]=json!(r["actualAllNativeProofDeliveryUnitsMapped"]==true&&units.iter().all(|u|u["actualNativeDeliveryUnitKind"]!="source-semantic-gap"));
    row["actualNativeDeliveryUnits"]=json!(units);row
}
pub(super) fn surviving_after_retraction(s:&Interaction,removed:&BTreeSet<String>)->BTreeMap<String,Value>{
 let mut out=BTreeMap::new();if s.evidence.source_packet_lease().is_none()||!s.source.starts_with("transient:"){return out;}
 let disjoint=|v:&Value|super::super::source_presence_state::value_disjoint(v,removed);
 let mut records=Vec::new();for original in retained(s){if !disjoint(&original["actualOriginalUtteranceSource"])||!disjoint(&original["actualReviewedVoiceSourceRoot"]){continue;}
  let mut row=sanitize(s,original);let units=row["actualNativeDeliveryUnits"].as_array().into_iter().flatten().map(|u|if disjoint(u){u.clone()}else{json!({"actualNativeDeliveryUnitKind":"source-semantic-gap","actualSpeakableByteSpan":u["actualSpeakableByteSpan"],"actualOriginalDeliveryUnitSourceRetired":true,"actualIndependentCurrentSourceProofRequired":true})}).collect::<Vec<_>>();
  let mut roots=BTreeSet::new();for key in ["actualOriginalUtteranceSource","actualReviewedVoiceSourceRoot"]{if let Some(root)=row[key].as_str(){roots.insert(root.to_owned());}}for unit in &units{roots.extend(strings(&unit["actualSourceRoots"]));}
  let binding=row["actualOriginalProgressiveFinalBinding"].clone();if binding.is_object(){if disjoint(&binding){roots.extend(strings(&binding["actualOriginalSourceRoots"]));}else if let Some(o)=row.as_object_mut(){o.remove("actualOriginalProgressiveFinalBinding");}}
  row["actualOriginalSourceRoots"]=json!(roots);row["actualAllNativeProofDeliveryUnitsMapped"]=json!(row["actualAllNativeProofDeliveryUnitsMapped"]==true&&units.iter().all(|u|u["actualNativeDeliveryUnitKind"]!="source-semantic-gap"));row["actualNativeDeliveryUnits"]=json!(units);if disjoint(&row){records.push(row);}
 }
 if !records.is_empty(){let rows=json!(records);out.insert(KEY.into(),json!({"schema":SCHEMA,"records":rows,"digest":digest(&rows)}));}
 let offers=s.discourse[TEXT_OFFERS].as_array().into_iter().flatten().filter(|r|disjoint(r)).cloned().collect::<Vec<_>>();if !offers.is_empty(){out.insert(TEXT_OFFERS.into(),json!(offers));}
 let pending=pending_rows(s).into_iter().filter(|r|disjoint(r)).collect::<Vec<_>>();if !pending.is_empty(){let rows=json!(pending);out.insert(PENDING.into(),json!({"schema":"asterion.control.live-interrupted-delivery-references/1","digest":digest(&rows),"rows":rows}));}out
}
pub(super) fn roots(s:&Interaction)->BTreeSet<String>{
    if s.discourse[KEY].is_null(){return BTreeSet::new();}
    let mut roots=retained(s).into_iter().flat_map(|r|strings(&sanitize(s,r)["actualOriginalSourceRoots"])).collect::<BTreeSet<_>>();
    for offer in s.discourse[TEXT_OFFERS].as_array().into_iter().flatten(){roots.extend(strings(&offer["body"]["actualOriginalSourceRoots"]));}
 for r in pending_rows(s){for reference in r["body"]["originalVoiceReceiptReferences"].as_array().into_iter().flatten(){if let Some(root)=reference["sourceRoot"].as_str(){roots.insert(root.to_owned());}}if let Some(root)=r["body"]["delivery"]["actualCurrentOrdinaryTextSource"].as_str(){roots.insert(root.to_owned());}}roots
}
/// Exact current reviewed host interruption + immutable speech expression
/// identity determines what rendering was complete, partial, or remaining.
/// Already rendered is not equivalent to heard or understood.
fn prior_expression(interruption:&Value)->Option<(&str,&str)>{
 let host=&interruption["actualNativeSemanticExpressionDelivery"];if let Some(pair)=host["actualNativeExpressionReceiptSha256"].as_str().zip(host["actualSpeakableTextSha256"].as_str()){return Some(pair);}
 let progress=&interruption["actualProgressiveProofDeliveryAtInterruption"];let b=&progress["actualOriginalNativeFinalBinding"];
 (interruption["actualNativeInterruptedHostStage"]=="forming-with-progressive-delivery"&&b["schema"]=="asterion.control.native-progressive-speech-final-binding/1").then(||b["actualOriginalFullExpressionSha256"].as_str().zip(b["actualExactFinalSpeakableSha256"].as_str())).flatten()
}
fn progressive_rendered(s:&Interaction,event:&Value,old:&Value)->Option<(u64,Value)>{
 if event["actualNativeInterruptedHostStage"]!="forming-with-progressive-delivery"||!super::super::source_native_voice_revision::interruption_observation_valid(event){return None;}
 let p=&event["actualProgressiveProofDeliveryAtInterruption"];let b=&p["actualOriginalNativeFinalBinding"];let lease=s.evidence.source_packet_lease()?;let gen=s.evidence.source_packet_generation()?;let roots=strings(&b["actualOriginalSourceRoots"]);if roots.is_empty()||roots.iter().any(|r|!evidence::packet_source_allowed(lease,gen,r)){return None;}
 if b!=&old["actualOriginalProgressiveFinalBinding"]||b["schema"]!="asterion.control.native-progressive-speech-final-binding/1"||b["actualOriginalOwnerSource"]!=old["actualOriginalUtteranceSource"]||b["actualSourcePacketLease"]!=lease||b["actualOriginalProofPrefixDigest"]!=p["actualOriginalProofPrefixDigest"]||b["actualOriginalInputSha256"]!=p["actualOriginalInputSha256"]||b["actualExactPrefixSha256"]!=p["actualExactPrefixSha256"]||b["actualPrefixExpressionSha256"]!=p["actualPrefixExpressionSha256"]||!source_roots_live(s,&strings(&b["actualOriginalSourceRoots"])){return None;}
 let head=b["actualExactPrefixUtf8Bytes"].as_u64()?;let start=b["actualExactFinalRemainderFromByte"].as_u64()?;let end=b["actualFullFinalSourceByteExtent"].as_u64()?;if head==0||head>start||start>end||old["actualSpeakableByteExtent"]!=end{return None;}
 let prefix=&p["actualEarlierPrefixDeviceReceipt"];let tail=&p["actualCurrentSegmentDeviceBoundary"];
 let drained=super::super::source_native_voice_revision::drained_progressive_segment(prefix,&event["actualPreviousHostVoiceTurnEpoch"],&b["actualExactPrefixSha256"],&b["actualPrefixExpressionSha256"],head);
 let (prefix_bytes,remainder_bytes,boundary)=match p["actualCurrentProgressiveSegment"].as_str()?{
  "prefix" if !drained=>{let n=tail["actualRenderedSourceByteBoundary"].as_u64()?;if n>head||tail["actualNativeExpressionReceiptSha256"]!=b["actualPrefixExpressionSha256"]||tail["actualSpeakableTextSha256"]!=b["actualExactPrefixSha256"]{return None;}(n,0,n)},
  "between-segments" if drained=>(head,0,head),
  "remainder" if drained=>{let bytes=if tail.is_null(){0}else{let n=tail["actualRenderedSourceByteBoundary"].as_u64()?;if n>end-start||tail["actualNativeExpressionReceiptSha256"]!=b["actualRemainderExpressionSha256"]||tail["actualSpeakableTextSha256"]!=b["actualRemainderTextSha256"]{return None;}n};(head,bytes,if bytes==0{head}else{start.checked_add(bytes)?})},
  _=>return None,
 };
 Some((boundary,json!({"actualOriginalFullExpressionSha256":b["actualOriginalFullExpressionSha256"],"actualOriginalProofPrefixDigest":b["actualOriginalProofPrefixDigest"],"actualObservedCompletedPrefixSourceBytes":prefix_bytes,"actualObservedCompletedRemainderSourceBytes":remainder_bytes,"actualExactNativeRemainderStartByte":start,"actualContiguousOriginalFullSourceDeliveryBoundary":boundary,"actualFullOriginalPlanDeviceClockNotObserved":true,"heardOrUnderstoodEstablished":false,"externalEffectsAuthorized":false})))
}
fn interrupted_from_delivery(s:&Interaction,delivery:&Value)->Value{
    let interruption=&delivery["actualPriorReplyInterruption"];
    let Some((pin,sha))=prior_expression(interruption)else{return Value::Null;};
    let matching=retained(s).into_iter().filter(|old|interruption["actualPreviousReviewedVoiceSourceRoot"]==old["actualReviewedVoiceSourceRoot"]&&old["actualNativeExpressionReceiptSha256"]==pin&&old["actualSpeakableTextSha256"]==sha).collect::<Vec<_>>();
    let [old]=matching.as_slice()else{return Value::Null;};let old=sanitize(s,old);
    let Some(extent)=old["actualSpeakableByteExtent"].as_u64()else{return Value::Null;};let progressive=progressive_rendered(s,interruption,&old);if progressive.is_some()&&(old["actualAllNativeDeliveryScopesMapped"]!=true||old["actualAllNativeProofDeliveryUnitsMapped"]!=true){return Value::Null;}
    let boundary=if let Some((b,_))=&progressive{*b}else{
      let host=&interruption["actualNativeSemanticExpressionDelivery"];if host["heardWordsOrUnderstandingEstablished"]!=false{return Value::Null;}
      let(Some(boundary),Some(count))=(host["actualRenderedSourceByteBoundary"].as_u64(),host["actualCompletePlannedPhraseFrameCount"].as_u64())else{return Value::Null;};
      let phrases=old["actualOriginalNativeSpeechPhrases"].as_array().map(Vec::as_slice).unwrap_or(&[]);
      if boundary>extent||count>phrases.len()as u64||boundary==0&&count!=0||boundary>0&&(count==0||!phrases.iter().any(|p|p["actualSourceByteSpan"][1]==boundary))||boundary>0&&phrases.iter().filter(|p|p["actualSourceByteSpan"][1].as_u64().is_some_and(|x|x<=boundary)).count()<count as usize{return Value::Null;}boundary
    };
    let mut rendered=vec![];let mut pending=vec![];
    for unit in old["actualNativeDeliveryUnits"].as_array().into_iter().flatten(){
        let mut row=unit.clone();
        let(Some(a),Some(b))=(row["actualSpeakableByteSpan"][0].as_u64(),row["actualSpeakableByteSpan"][1].as_u64())else{return Value::Null;};
        if a>=b||b>extent{return Value::Null;}
        if b<=boundary{row["actualSemanticDeliveryDisposition"]=json!("prior-native-claim-within-completed-planned-phrase-byte-extent-not-confirmed-heard");rendered.push(row);}
        else{row["actualSemanticDeliveryDisposition"]=json!(if a<boundary{"interrupted-native-claim-requires-complete-realization"}else{"native-claim-not-yet-rendered"});pending.push(row);}
    }
    let mut original_roots=strings(&old["actualOriginalSourceRoots"]);
    for key in ["actualCurrentHostInterruptionSourceRoot","actualCurrentOrdinaryTextSource"]{if let Some(root)=delivery[key].as_str(){original_roots.insert(root.to_owned());}}
    let mut body=json!({"actualPriorNativeExpressionReceiptSha256":old["actualNativeExpressionReceiptSha256"],
        "actualOriginalInterruptedGoalSource":old["actualOriginalUtteranceSource"],
        "actualPreviousReviewedVoiceSourceRoot":old["actualReviewedVoiceSourceRoot"],
        "actualCurrentReviewedVoiceSourceRoot":delivery["actualVoiceSourceRoot"],
        "actualCurrentVoiceInterruptionSourceReceipt":interruption,
        "actualPreviousRenderedSourceByteBoundary":boundary,
        "actualPriorRenderedNativeClaimUnits":rendered,"actualPriorPendingNativeClaimUnits":pending,
         "actualAllNativeDeliveryScopesMapped":old["actualAllNativeDeliveryScopesMapped"],"actualAllNativeProofDeliveryUnitsMapped":old["actualAllNativeProofDeliveryUnitsMapped"],
        "actualOriginalSourceRoots":original_roots,
        "previouslyRenderedNotAssumedHeard":true,"newCaptureOrExternalExecutionAuthorized":false});
    if let Some((_,projection))=progressive{body["actualProgressiveOriginalProofSourceByteProjection"]=projection;}
    if delivery["actualCurrentHostInterruptionSourceRoot"].is_string(){for key in ["actualCurrentHostInterruptionSourceRoot","actualCurrentOrdinaryTextSource","actualCurrentOrdinaryTextSha256"]{body[key]=delivery[key].clone();}}
    let mut out=body;out["actualInterruptedNativeSemanticFrontierDigest"]=json!(digest(&out));out
}
/// A genuine spoken interruption is still relevant after an unrelated
/// owner utterance. Preserve only the exact reviewed receipt reference and
/// boundary, never the previous raw answer, audio, or an executable action.
/// Retire an interrupted semantic continuation only when the exact new
/// native expression was actually drained by the already-authorized device.
/// Rendered content is never evidence of hearing or understanding.
/// A generated answer cannot establish its own delivery. A compact native
/// offer qualifies the exact complete set of independently re-realized
/// claims; only a separate actual foreground text display can settle it.
fn text_offer(s:&mut Interaction,context:&Value,realized:&[Value],text:&str,grant:&Value)->Result<Value,String>{
 let Some(lease)=s.evidence.source_packet_lease()else{return Ok(Value::Null);};
 if context["actualAllNativeProofDeliveryUnitsMapped"]!=true||context["actualAllNativeDeliveryScopesMapped"]!=true{return Ok(Value::Null);}
 let Some(expected)=context["actualPriorPendingNativeClaimUnits"].as_array().and_then(|v|v.iter().map(claim_identity).collect::<Option<BTreeSet<_>>>())else{return Ok(Value::Null);};
 let Some(actual)=realized.iter().map(|v|claim_identity(&v["actualOriginalInterruptedDeliveryUnit"])).collect::<Option<BTreeSet<_>>>()else{return Ok(Value::Null);};
 if actual.is_empty()||actual!=expected{return Ok(Value::Null);}
 let mut roots=strings(&context["actualOriginalSourceRoots"]);roots.insert(s.source.clone());
 let body=json!({"schema":"asterion.control.native-interrupted-text-delivery-offer/1","actualContinuationOwnerSource":s.source,"actualSourcePacketLease":lease,"actualProjectIdentity":meaning_context::project_identity(s),"actualNativeModelRevision":s.model["revision"],"actualExactContinuationTextSha256":hash(text),"actualExactContinuationTextByteExtent":text.len(),"actualPriorNativeExpressionReceiptSha256":context["actualPriorNativeExpressionReceiptSha256"],"actualPreviousReviewedVoiceSourceRoot":context["actualPreviousReviewedVoiceSourceRoot"],"actualOriginalPendingClaimIdentities":expected,"actualOriginalSourceRoots":roots,"actualCompletePendingProofSetReRealized":true,"actualTextWasDisplayed":false,"ownerReadOrUnderstoodEstablished":false,"newCaptureOrExternalExecutionAuthorized":false});
 let offer=json!({"body":body,"digest":digest(&body)});
 let mut offers=s.discourse[TEXT_OFFERS].as_array().cloned().unwrap_or_default();offers.retain(|v|v["body"]["actualContinuationOwnerSource"]!=s.source&&v["body"]["actualSourcePacketLease"]==lease);offers.push(offer.clone());
 if crate::cognition::engineering::resident_bytes(&json!(offers))?.saturating_mul(2)>grant["memoryBytes"].as_u64().unwrap_or(64<<20)/128{return Ok(Value::Null);}
 s.discourse[TEXT_OFFERS]=json!(offers);Ok(offer)
}
fn completed_text_parent(s:&Interaction,root:&str,body:&Value)->Option<BTreeSet<DeliveryIdentity>>{
 let lease=s.evidence.source_packet_lease()?;let gen=s.evidence.source_packet_generation()?;
 if body["schema"]!="asterion.control.elysium-native-completed-text-delivery/1"||body["actualOriginalSourcePacketLease"]!=lease||body["actualDisplayedInForeground"]!=true||body["ownerReadOrUnderstoodEstablished"]!=false||body["ownerApprovalOrNewExecutionEstablished"]!=false||body["externalEffectsAuthorized"]!=false{return None;}
 let offer=&body["actualNativeTextDeliveryOffer"];let b=&offer["body"];let owner=b["actualContinuationOwnerSource"].as_str()?;
 if b["schema"]!="asterion.control.native-interrupted-text-delivery-offer/1"||offer["digest"]!=digest(b)||!s.discourse[TEXT_OFFERS].as_array().is_some_and(|v|v.contains(offer))||owner==s.source||!meaning_context::contextual_owner_source(s,owner)||body["actualOriginalUtteranceSource"]!=owner||b["actualSourcePacketLease"]!=lease||body["actualDisplayedCoreTextSha256"]!=b["actualExactContinuationTextSha256"]||body["actualDisplayedCoreTextByteExtent"]!=b["actualExactContinuationTextByteExtent"]||b["actualExactContinuationTextByteExtent"].as_u64().is_none_or(|v|v==0)||b["actualProjectIdentity"]!=json!(meaning_context::project_identity(s))||b["actualNativeModelRevision"]!=s.model["revision"]||b["actualCompletePendingProofSetReRealized"]!=true||b["actualTextWasDisplayed"]!=false||b["newCaptureOrExternalExecutionAuthorized"]!=false||b["ownerReadOrUnderstoodEstablished"]!=false||body["actualSourceRoots"]!=b["actualOriginalSourceRoots"]{return None;}
 let roots=strings(&b["actualOriginalSourceRoots"]);if !roots.contains(owner)||!roots.iter().all(|r|evidence::packet_source_allowed(lease,gen,r)){return None;}
 let parent=b["actualPriorNativeExpressionReceiptSha256"].as_str()?;let voice=b["actualPreviousReviewedVoiceSourceRoot"].as_str()?;if !roots.contains(voice){return None;}
 let records=retained(s);let matched=records.into_iter().filter(|r|r["actualNativeExpressionReceiptSha256"]==parent&&r["actualReviewedVoiceSourceRoot"]==voice&&r["actualAllNativeProofDeliveryUnitsMapped"]==true).collect::<Vec<_>>();let [old]=matched.as_slice()else{return None;};
 // Reopen the original interruption and independently match the same
 // pending proof identities without invoking pending_rows (which consumes
 // these completed display observations).
 let state=&s.discourse[PENDING];if state["digest"]!=digest(&state["rows"]){return None;}
 let matches=state["rows"].as_array()?.iter().filter_map(|row|{
  if row["digest"]!=digest(&row["body"])||row["body"]["lease"]!=lease{return None;}
  let delivery=&row["body"]["delivery"];if delivery["actualPriorReplyInterruption"]["actualPreviousReviewedVoiceSourceRoot"]!=voice||prior_expression(&delivery["actualPriorReplyInterruption"]).is_none_or(|(pin,_)|pin!=parent){return None;}
  let refs=row["body"]["originalVoiceReceiptReferences"].as_array()?;
  if let Some(event)=delivery["actualCurrentHostInterruptionSourceRoot"].as_str(){let h=super::source_host_interruption_observation::reopen(s,event)?;if h["actualOriginalSourceFactReferences"]!=json!(refs)||h["actualHostInterruptionBody"]["actualOwnerInterruption"]!=delivery["actualPriorReplyInterruption"]{return None;}}else{let current=delivery["actualVoiceSourceRoot"].as_str()?;if refs.len()!=4||!refs.iter().all(|r|original_reference_live(s,r))||!retained_receipt_matches(s,delivery,voice,current){return None;}}
  let context=interrupted_from_delivery(s,delivery);let expected=context["actualPriorPendingNativeClaimUnits"].as_array()?.iter().map(claim_identity).collect::<Option<BTreeSet<_>>>()?;
  (!expected.is_empty()&&b["actualOriginalPendingClaimIdentities"]==json!(expected)).then_some(context)
 }).count();
 if matches==0||!evidence::packet_source_allowed(lease,gen,root){return None;}
 let mut ancestry=identities(&old["actualContinuationPriorDeliveryIdentities"]);ancestry.insert((parent.into(),voice.into()));Some(ancestry)
}
/// Reopen an actual split device delivery against the original persisted
/// lease-local native prefix and final surface/semantic delivery binding.
/// Never collapse the two physical streams into a fictitious full PCM clock.
fn completed_progressive(s:&Interaction,root:&str,body:&Value)->Option<(Value,BTreeSet<DeliveryIdentity>)>{
 let lease=s.evidence.source_packet_lease()?;let gen=s.evidence.source_packet_generation()?;
 if body["schema"]!="asterion.control.elysium-native-completed-progressive-voice-delivery/1"||body["actualOriginalSourcePacketLease"]!=lease||body["ownerReadOrUnderstoodEstablished"]!=false||body["ownerApprovalOrNewExecutionEstablished"]!=false||body["externalEffectsAuthorized"]!=false||!evidence::packet_source_allowed(lease,gen,root){return None;}
 let owner=body["actualOriginalUtteranceSource"].as_str()?;let voice=body["actualOriginalReviewedVoiceSourceRoot"].as_str()?;if owner==s.source||!meaning_context::contextual_owner_source(s,owner){return None;}
 let d=&body["actualNativeProgressiveDeviceDelivery"];let b=&d["actualNativeProgressiveFinalBinding"];
 if d["schema"]!="asterion.control.native-observed-progressive-expression-delivery/1"||d["actualBothExactNativeSourceSegmentsDrained"]!=true||d["ownerReadOrUnderstoodEstablished"]!=false||d["newCaptureOrExternalExecutionAuthorized"]!=false||b["schema"]!="asterion.control.native-progressive-speech-final-binding/1"||b["actualOriginalOwnerSource"]!=owner||b["actualSourcePacketLease"]!=lease||b["actualPlaybackOrOwnerUnderstandingEstablished"]!=false||b["newCaptureOrExternalExecutionAuthorized"]!=false{return None;}
 let matches=retained(s).into_iter().filter(|r|r["actualOriginalUtteranceSource"]==owner&&r["actualReviewedVoiceSourceRoot"]==voice&&r["actualOriginalEphemeralVoicePacketLease"]==lease&&r["actualNativeExpressionReceiptSha256"]==b["actualOriginalFullExpressionSha256"]&&r["actualSpeakableTextSha256"]==b["actualExactFinalSpeakableSha256"]&&r["actualSpeakableByteExtent"]==b["actualFullFinalSourceByteExtent"]&&r["actualOriginalProgressiveFinalBinding"]==*b).collect::<Vec<_>>();let [old]=matches.as_slice()else{return None;};
 let mut roots=strings(&b["actualOriginalSourceRoots"]);roots.insert(owner.into());roots.insert(voice.into());if strings(&body["actualSourceRoots"])!=roots||!roots.iter().all(|r|evidence::packet_source_allowed(lease,gen,r)){return None;}
 let(Some(head),Some(start),Some(end),Some(epoch))=(b["actualExactPrefixUtf8Bytes"].as_u64(),b["actualExactFinalRemainderFromByte"].as_u64(),b["actualFullFinalSourceByteExtent"].as_u64(),d["actualPlaybackSourceHostTurnEpoch"].as_u64())else{return None;};if head==0||start<head||end<start||epoch==0{return None;}
 let prefix=&d["actualObservedPrefixDeviceReceipt"];let tail=&d["actualObservedRemainderDeviceReceipt"];if !super::super::source_native_voice_revision::drained_progressive_segment(prefix,&json!(epoch),&b["actualExactPrefixSha256"],&b["actualPrefixExpressionSha256"],head){return None;}
 if end==start{if !tail.is_null()||!b["actualRemainderExpressionSha256"].is_null(){return None;}}else if !super::super::source_native_voice_revision::drained_progressive_segment(tail,&json!(epoch),&b["actualRemainderTextSha256"],&b["actualRemainderExpressionSha256"],end-start){return None;}
 let(_,voice_facts)=s.evidence.original_voice_facts().find(|(r,_)|*r==voice)?;
 let capture=voice_facts.iter().any(|f|!f.atom.negative&&f.valid.contains(s.time)&&f.epistemic==Epistemic::Observed&&f.sources.as_slice()==[voice]&&f.atom.predicate=="preview_reviewed_foreground_pcm_capture_receipt"&&f.atom.arguments.first()==Some(&json!(voice))&&f.atom.arguments.get(1).is_some_and(|v|v["actualForegroundPcmCaptureReceipt"]["actualNativeVoiceTurnEpoch"]==epoch&&v["actualForegroundPcmCaptureReceipt"]["microphoneClosureConfirmed"]==true));
 let recognition=voice_facts.iter().any(|f|!f.atom.negative&&f.valid.contains(s.time)&&f.epistemic==Epistemic::Hypothesis&&f.sources.as_slice()==[voice]&&f.atom.predicate=="preview_reviewed_native_speech_candidate_receipt"&&f.atom.arguments.first()==Some(&json!(voice))&&f.atom.arguments.get(1).is_some_and(|v|v["actualNativeUtteranceSource"]==owner&&v["actualRecognitionCandidateTextSha256"]==b["actualOriginalInputSha256"]&&v["actualAcceptedNativeRecognitionDispatch"]==true&&v["speechRecognitionTruthOrGeneralCompetenceEstablished"]==false));if !capture||!recognition{return None;}

 let ancestry=if old["actualAllNativeProofDeliveryUnitsMapped"]==true{identities(&old["actualContinuationPriorDeliveryIdentities"])}else{BTreeSet::new()};
 Some((json!({"actualObservedDeviceDeliverySourceRoot":root,"actualOriginalOwnerSource":owner,"actualReviewedVoiceSourceRoot":voice,"actualIndependentPrefixDeviceReceipt":prefix,"actualIndependentRemainderDeviceReceipt":tail,"actualOriginalFullNativeExpressionSha256":b["actualOriginalFullExpressionSha256"],"actualExactFinalSpeakableSha256":b["actualExactFinalSpeakableSha256"],"actualOriginalSourceRoots":roots,"actualBothSeparateSegmentsDrained":true,"heardWordsOrUnderstandingEstablished":false,"newCaptureOrExternalExecutionAuthorized":false}),ancestry))
}
pub(super) fn progressive_device_receipts(s:&Interaction)->Vec<Value>{
 let mut rows=Vec::new();for(root,sha,kind,text,facts)in s.evidence.original_elysium_presence_sources(){
  if kind!="typed-observation"||root.strip_prefix("reviewed-elysium-presence:")!=Some(sha)||hash(text)!=sha||facts.len()!=1{continue;}
  let f=&facts[0];if f.atom.predicate!="elysium_actual_native_progressive_voice_delivery_completed"||f.id!=format!("{root}:source:fact")||f.epistemic!=Epistemic::Observed||f.atom.negative||!f.valid.contains(s.time)||f.sources.as_slice()!=[root]{continue;}
  let Ok(body)=serde_json::from_str::<Value>(text)else{continue;};if f.atom.arguments.as_slice()!=[json!(root),body.clone()]{continue;}
  if let Some((receipt,_))=completed_progressive(s,root,&body){rows.push(receipt);}
 }rows
}
fn completed_continuation_parents(s:&Interaction)->BTreeSet<DeliveryIdentity>{
 let Some(lease)=s.evidence.source_packet_lease()else{return BTreeSet::new();};
 if !s.source.starts_with("transient:"){return BTreeSet::new();}
 let records=retained(s);let mut complete=BTreeSet::new();
 for(root,sha,kind,text,facts)in s.evidence.original_elysium_presence_sources(){
  if !root.starts_with("reviewed-elysium-presence:")||kind!="typed-observation"||root.rsplit_once(':').is_none_or(|(_,pin)|pin!=sha)||hash(text)!=sha||facts.len()!=1{continue;}
  let f=&facts[0];let Ok(body)=serde_json::from_str::<Value>(text)else{continue;};
  if f.atom.predicate=="elysium_actual_native_progressive_voice_delivery_completed"&&f.id==format!("{root}:source:fact")&&f.epistemic==Epistemic::Observed&&!f.atom.negative&&f.valid.contains(s.time)&&f.sources.as_slice()==[root]&&f.atom.arguments.as_slice()==[json!(root),body.clone()]{if let Some((_,parents))=completed_progressive(s,root,&body){complete.extend(parents);}continue;}
  if f.atom.predicate=="elysium_actual_native_text_delivery_completed"&&f.id==format!("{root}:source:fact")&&f.epistemic==Epistemic::Observed&&!f.atom.negative&&f.valid.contains(s.time)&&f.sources.as_slice()==[root]&&f.atom.arguments.as_slice()==[json!(root),body.clone()]{if let Some(parents)=completed_text_parent(s,root,&body){complete.extend(parents);}continue;}
  if f.id!=format!("{root}:source:fact")||f.epistemic!=Epistemic::Observed||f.atom.negative||!f.valid.contains(s.time)||f.atom.predicate!="elysium_actual_native_voice_device_delivery_completed"||f.sources.as_slice()!=[root]||
     f.atom.arguments.as_slice()!=[json!(root),body.clone()]||body["schema"]!="asterion.control.elysium-native-completed-voice-delivery/1"||body["actualOriginalSourcePacketLease"]!=lease||
     body["actualForegroundAudioDeviceDrainObserved"]!=true||body["ownerReadOrUnderstoodEstablished"]!=false||body["ownerApprovalOrNewExecutionEstablished"]!=false||body["externalEffectsAuthorized"]!=false{continue;}
  let(Some(owner),Some(voice))=(body["actualOriginalUtteranceSource"].as_str(),body["actualOriginalReviewedVoiceSourceRoot"].as_str())else{continue;};
  if owner==s.source||!super::super::meaning_context::contextual_owner_source(s,owner)||!voice.starts_with("reviewed-elysium-voice:")||body["actualSourceRoots"]!=json!([voice,owner]){continue;}
  let d=&body["actualNativeDeviceDelivery"];let(Some(frames),Some(epoch),Some(rate))=(d["actualPlayedPcmFrames"].as_u64(),d["actualPlaybackSourceHostTurnEpoch"].as_u64(),d["actualPlaybackSampleRateHz"].as_u64())else{continue;};
  if d["schema"]!="asterion.control.native-observed-complete-expression-device-delivery/1"||frames==0||epoch==0||!(8000..=96000).contains(&rate)||d["actualAcceptedPcmFrames"]!=frames||d["actualWrittenPcmFrames"]!=frames||d["actualDroppedPcmFrames"]!=0||
     d["actualNativePlannedDeviceStreamDrained"]!=true||d["actualPlaybackDeviceClosed"]!=true||d["heardWordsOrUnderstandingEstablished"]!=false||d["rawPcmOrAnswerRetained"]!=false||d["newCaptureOrExternalExecutionAuthorized"]!=false{continue;}
  let Some((_,voice_facts))=s.evidence.original_voice_facts().find(|(r,_)|*r==voice)else{continue;};
  let capture=voice_facts.iter().any(|f|!f.atom.negative&&f.valid.contains(s.time)&&f.epistemic==Epistemic::Observed&&f.sources.as_slice()==[voice]&&f.atom.predicate=="preview_reviewed_foreground_pcm_capture_receipt"&&f.atom.arguments.first()==Some(&json!(voice))&&f.atom.arguments.get(1).is_some_and(|v|v["actualForegroundPcmCaptureReceipt"]["actualNativeVoiceTurnEpoch"]==epoch&&v["actualForegroundPcmCaptureReceipt"]["microphoneClosureConfirmed"]==true));
  let recognition=voice_facts.iter().any(|f|!f.atom.negative&&f.valid.contains(s.time)&&f.epistemic==Epistemic::Hypothesis&&f.sources.as_slice()==[voice]&&f.atom.predicate=="preview_reviewed_native_speech_candidate_receipt"&&f.atom.arguments.first()==Some(&json!(voice))&&f.atom.arguments.get(1).is_some_and(|v|v["actualNativeUtteranceSource"]==owner&&v["actualAcceptedNativeRecognitionDispatch"]==true&&v["speechRecognitionTruthOrGeneralCompetenceEstablished"]==false));
  if !capture||!recognition{continue;}
  let matched=records.iter().copied().filter(|r|r["actualOriginalUtteranceSource"]==owner&&r["actualReviewedVoiceSourceRoot"]==voice&&r["actualOriginalEphemeralVoicePacketLease"]==lease&&
    r["actualNativeExpressionReceiptSha256"]==d["actualNativeExpressionReceiptSha256"]&&r["actualSpeakableTextSha256"]==d["actualSpeakableTextSha256"]&&r["actualAllNativeProofDeliveryUnitsMapped"]==true).collect::<Vec<_>>();
  let [old]=matched.as_slice()else{continue;};
  let Some(spans)=old["actualOriginalNativeSpeechPhrases"].as_array()else{continue;};let Some(actual)=d["actualCompletedPlannedPhraseSourceByteSpans"].as_array()else{continue;};
  if spans.is_empty()||spans.len()!=actual.len()||spans.iter().zip(actual).any(|(a,b)|a["actualSourceByteSpan"]!=*b)||d["actualRenderedSourceByteBoundary"]!=actual.last().unwrap()[1]||d["actualRenderedSourceByteBoundary"]!=old["actualSpeakableByteExtent"]{continue;}
  complete.extend(identities(&old["actualContinuationPriorDeliveryIdentities"]));
 }complete
}
fn pending_rows(s:&Interaction)->Vec<Value>{
 let Some(lease)=s.evidence.source_packet_lease()else{return vec![];};
 if !s.source.starts_with("transient:"){return vec![];}
 let state=&s.discourse[PENDING];if state["schema"]!="asterion.control.live-interrupted-delivery-references/1"||state["digest"]!=digest(&state["rows"]){return vec![];}
 let completed=completed_continuation_parents(s);
 state["rows"].as_array().into_iter().flatten().filter(|row|{
  let body=&row["body"];let delivery=&body["delivery"];let refs=&body["originalVoiceReceiptReferences"];
  if prior_expression(&delivery["actualPriorReplyInterruption"]).map(|(pin,_)|pin).zip(delivery["actualPriorReplyInterruption"]["actualPreviousReviewedVoiceSourceRoot"].as_str()).is_some_and(|(pin,voice)|completed.contains(&(pin.into(),voice.into()))){return false;}
  if row["digest"]!=digest(body)||body["lease"]!=lease||body["project"]!=json!(meaning_context::project_identity(s))||body["nativeModelRevision"]!=s.model["revision"]||body["rawAudioOrPriorAnswerRetained"]!=false{return false;}
  if let Some(root)=delivery["actualCurrentHostInterruptionSourceRoot"].as_str(){
   let Some(h)=super::source_host_interruption_observation::reopen(s,root)else{return false;};let event=&h["actualHostInterruptionBody"];
   return delivery["actualVoiceSourceRoot"].is_null()&&event["actualOwnerInterruption"]==delivery["actualPriorReplyInterruption"]&&event["actualTargetOrdinaryTextSource"]==delivery["actualCurrentOrdinaryTextSource"]&&event["actualTargetOrdinaryTextSha256"]==delivery["actualCurrentOrdinaryTextSha256"]&&h["actualOriginalSourceFactReferences"]==*refs;
  }
  if refs.as_array().is_none_or(|v|v.len()!=4||v.iter().any(|r|!original_reference_live(s,r))){return false;}
  let previous=delivery["actualPriorReplyInterruption"]["actualPreviousReviewedVoiceSourceRoot"].as_str();let current=delivery["actualVoiceSourceRoot"].as_str();
  previous.is_some()&&current.is_some()&&previous!=current&&retained_receipt_matches(s,delivery,previous.unwrap(),current.unwrap())&&[previous.unwrap(),current.unwrap()].iter().all(|root|refs.as_array().unwrap().iter().filter(|r|r["sourceRoot"]==*root).count()==2)
 }).cloned().collect()
}
fn retained_receipt_matches(s:&Interaction,delivery:&Value,previous:&str,current:&str)->bool{
 let source=|root:&str,predicate:&str|s.evidence.original_voice_facts().find(|(r,_)|*r==root).and_then(|(_,facts)|facts.iter().find(|f|!f.atom.negative&&f.valid.contains(s.time)&&f.sources.len()==1&&f.sources[0]==root&&f.atom.predicate==predicate&&f.atom.arguments.first()==Some(&json!(root)))).and_then(|f|f.atom.arguments.get(1));
 let(Some(prior),Some(now),Some(recognition))=(source(previous,"preview_reviewed_foreground_pcm_capture_receipt"),source(current,"preview_reviewed_foreground_pcm_capture_receipt"),source(current,"preview_reviewed_native_speech_candidate_receipt"))else{return false;};
 let v=&delivery["actualPriorReplyInterruption"];
 recognition["actualAcceptedNativeRecognitionDispatch"]==true&&recognition["actualPreviousReplyDeliveryInterruption"]==*v&&super::super::source_native_voice_revision::interruption_valid(v,&now["actualForegroundPcmCaptureReceipt"])&&
 super::super::source_native_voice_revision::same_foreground_scope(prior,now)&&prior["actualForegroundPcmCaptureReceipt"]["actualNativeVoiceTurnEpoch"]==v["actualPreviousHostVoiceTurnEpoch"]
}
fn write_pending(s:&mut Interaction,rows:Vec<Value>){
 if !s.discourse.is_object(){s.discourse=json!({});}
 if let Some(offers)=s.discourse[TEXT_OFFERS].as_array_mut(){offers.retain(|offer|rows.iter().any(|r|{let v=&r["body"]["delivery"]["actualPriorReplyInterruption"];let b=&offer["body"];v["actualPreviousReviewedVoiceSourceRoot"]==b["actualPreviousReviewedVoiceSourceRoot"]&&prior_expression(v).is_some_and(|(pin,_)|b["actualPriorNativeExpressionReceiptSha256"]==pin)}));}
 let rows=json!(rows);s.discourse[PENDING]=json!({"schema":"asterion.control.live-interrupted-delivery-references/1","digest":digest(&rows),"rows":rows});
}
fn live_voice_references(s:&Interaction,roots:[&str;2])->Option<Vec<Value>>{
 let mut out=vec![];for root in roots{
  let (_,facts)=s.evidence.original_voice_facts().find(|(r,_)|*r==root)?;
  for predicate in ["preview_reviewed_foreground_pcm_capture_receipt","preview_reviewed_native_speech_candidate_receipt"]{
   let f=facts.iter().find(|f|!f.atom.negative&&f.valid.contains(s.time)&&f.sources.len()==1&&f.sources[0]==root&&f.atom.predicate==predicate&&f.atom.arguments.first()==Some(&json!(root)))?;
   out.push(json!({"sourceRoot":root,"sourceFactId":f.id,"sourceFactDigest":asterion_store::persistence::hash(&serde_json::to_vec(f).ok()?)}));
  }
 }Some(out)
}
pub(super) fn immediate(s:&Interaction)->Value{interrupted_from_delivery(s,&super::source_host_interruption_observation::current_delivery(s))}
pub(super) fn pending_contexts(s:&Interaction)->Vec<Value>{
 let mut contexts=pending_rows(s).into_iter().map(|r|interrupted_from_delivery(s,&r["body"]["delivery"])).filter(|v|v.is_object()&&v["actualPriorPendingNativeClaimUnits"].as_array().is_some_and(|a|!a.is_empty())).collect::<Vec<_>>();
 // When an actual resumed expression is itself interrupted, its exact
 // remaining speech frontier supersedes its ancestor as the current
 // remaining delivery while preserving original proof and pending history.
 let mut covered=BTreeSet::new();for context in &contexts{for record in retained(s){if record["actualNativeExpressionReceiptSha256"]==context["actualPriorNativeExpressionReceiptSha256"]&&record["actualReviewedVoiceSourceRoot"]==context["actualPreviousReviewedVoiceSourceRoot"]&&record["actualAllNativeProofDeliveryUnitsMapped"]==true{covered.extend(identities(&record["actualContinuationPriorDeliveryIdentities"]));}}}
 contexts.retain(|r|!r["actualPriorNativeExpressionReceiptSha256"].as_str().zip(r["actualPreviousReviewedVoiceSourceRoot"].as_str()).is_some_and(|(pin,voice)|covered.contains(&(pin.into(),voice.into()))));
 contexts.sort_by_key(|r|r["actualInterruptedNativeSemanticFrontierDigest"].as_str().unwrap_or("").to_owned());contexts.dedup_by(|a,b|a["actualInterruptedNativeSemanticFrontierDigest"]==b["actualInterruptedNativeSemanticFrontierDigest"]);contexts
}
pub(super) fn interrupted(s:&Interaction)->Value{
 let current=immediate(s);if current.is_object(){return current;}
 // Do not guess which of several independently interrupted explanations
 // should continue. The shared context selector preserves the alternatives.
 let mut contexts=pending_contexts(s);if contexts.len()==1{contexts.pop().unwrap()}else{Value::Null}
}
pub(super) fn retain_interruption(s:&mut Interaction,grant:&Value)->Result<(),String>{
 let Some(lease)=s.evidence.source_packet_lease().map(str::to_owned)else{return Ok(());};if !s.source.starts_with("transient:"){return Ok(());}
 let mut rows=pending_rows(s);
 // Generating an answer is not device delivery. Keep its interrupted
 // agenda until an independently observed completed continuation.
 let delivery=super::source_host_interruption_observation::current_delivery(s);let direct=interrupted_from_delivery(s,&delivery);
 if direct.is_object()&&direct["actualPriorPendingNativeClaimUnits"].as_array().is_some_and(|v|!v.is_empty()){
  let refs=if let Some(root)=delivery["actualCurrentHostInterruptionSourceRoot"].as_str(){
   super::source_host_interruption_observation::reopen(s,root).and_then(|h|h["actualOriginalSourceFactReferences"].as_array().cloned())
  }else if let Some((previous,current))=direct["actualPreviousReviewedVoiceSourceRoot"].as_str().zip(direct["actualCurrentReviewedVoiceSourceRoot"].as_str()){live_voice_references(s,[previous,current])}else{None};
  if let Some(refs)=refs{
   let mut minimal=json!({"actualVoiceSourceRoot":delivery["actualVoiceSourceRoot"],"actualPriorReplyInterruption":delivery["actualPriorReplyInterruption"]});if delivery["actualCurrentHostInterruptionSourceRoot"].is_string(){for key in ["actualCurrentHostInterruptionSourceRoot","actualCurrentOrdinaryTextSource","actualCurrentOrdinaryTextSha256"]{minimal[key]=delivery[key].clone();}}
   let body=json!({"lease":lease,"project":meaning_context::project_identity(s),"nativeModelRevision":s.model["revision"],"delivery":minimal,"originalVoiceReceiptReferences":refs,"rawAudioOrPriorAnswerRetained":false});
   let key=digest(&body);if !rows.iter().any(|r|r["digest"]==key||r["body"]["delivery"]["actualPriorReplyInterruption"]==minimal["actualPriorReplyInterruption"]){rows.push(json!({"body":body,"digest":key}));}
  }
 }
 let reserve=grant["memoryBytes"].as_u64().unwrap_or(64<<20)/128;
 while !rows.is_empty()&&crate::cognition::engineering::resident_bytes(&json!(rows))?.saturating_mul(2)>reserve{rows.remove(0);}
 let interruption=&delivery["actualPriorReplyInterruption"];
 let prior_root=interruption["actualPreviousReviewedVoiceSourceRoot"].as_str();
 let retained=direct.is_object()&&rows.iter().any(|r|r["body"]["delivery"]["actualPriorReplyInterruption"]==*interruption);
 let no_remaining=direct["actualAllNativeProofDeliveryUnitsMapped"]==true&&direct["actualAllNativeDeliveryScopesMapped"]==true&&direct["actualPriorPendingNativeClaimUnits"].as_array().is_some_and(Vec::is_empty);
 write_pending(s,rows);
 if direct.is_object()&&prior_root.is_some(){s.answers["actualNativeInterruptedSpeechSourceConsumption"]=json!({"actualOriginalHostInterruptionReceiptConsumed":retained||no_remaining,"actualHostInterruptionSettledWithoutFurtherRetention":no_remaining,"actualConsumedPreviousHostVoiceTurnEpoch":interruption["actualPreviousHostVoiceTurnEpoch"],"actualConsumedOwnerInterruptionElapsedMs":interruption["actualOwnerInterruptionElapsedMs"],"actualConsumedPreviousReviewedVoiceSourceRoot":prior_root,"actualAlreadyRenderedNotAssumedHeard":true,"newCaptureOrExternalExecutionAuthorized":false});}
 Ok(())
}
fn append(text:&mut String,clause:&str,language:&str){
    let body=clause.trim();if body.is_empty(){return;}
    if !text.is_empty()&&language!="ja"{text.push(' ');}
    text.push_str(body);if !body.ends_with(['.','?','!','。','？','！']){text.push(if language=="ja"{'。'}else{'.'});}
}
/// Resume only a native acquired discourse-continue operation and only the
/// exact verified interrupted expression. Re-realize each original current
/// proof; a revoked or contradicted proof must return to ordinary native
/// contextual re-inference instead of replaying the old response.
pub(super) fn resume(s:&mut Interaction,witness:&Value,grant:&Value,c:&AtomicBool)->Result<bool,String>{
    if witness["operation"]!="continue"||witness["acquiredOperationWitnesses"]["continue"].is_null()||
        !witness["conditional"].is_null()||witness["sourceNominalSpans"].as_array().into_iter().flatten().any(|v|v["genericContextReference"]!=true&&!v["actualNominalContentLabel"].as_str().unwrap_or("").is_empty())||
        !matches!(witness["temporalReferenceScope"].as_str(),Some("unspecified"|"current")){return Ok(false);}
    let context=interrupted(s);
    if context.is_null()||witness["actualInterruptedNativeSemanticDelivery"]["actualInterruptedNativeSemanticFrontierDigest"]!=context["actualInterruptedNativeSemanticFrontierDigest"]||
        context["actualAllNativeDeliveryScopesMapped"]!=true{return Ok(false);}
    let pending=context["actualPriorPendingNativeClaimUnits"].as_array().map(Vec::as_slice).unwrap_or(&[]);
    if pending.is_empty(){return Ok(false);}
    let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let work=grant["work"].as_u64().unwrap_or(0);
    if pending.len()as u64>work/128{return Ok(false);}
    let mut unique=BTreeSet::new();let mut claims=vec![];
    for unit in pending{
        if c.load(Ordering::Acquire){return Err("E_CANCELLED: native interrupted-delivery continuation".into());}
        if unit["actualNativeDeliveryUnitKind"]=="source-semantic-gap"{return Ok(false);}
        let Ok(a)=serde_json::from_value::<Atom>(unit["actualNativeDeliveryAtom"].clone())else{return Ok(false);};
        let w=&unit["actualExactNativeDeliveryProof"];
        if unit["actualNativeDeliveryUnitKind"]=="source-measured-relation"{
            if !measurement_live(s,unit){return Ok(false);}
            let Ok(surface)=serde_json::from_value::<Atom>(unit["actualSourceConditionedSurfaceAtom"].clone())else{return Ok(false);};
            if unique.insert(digest(&json!([a,unit["actualOriginalSourceMeasurementProof"]]))){claims.push((surface,Value::Null,unit.clone()));}
        }else{
            if !checked_proof(s,&a,w){return Ok(false);}
            if unique.insert(digest(&json!([a,w,unit["actualOriginalAnswerGroup"]]))){claims.push((a,w.clone(),unit.clone()));}
        }
    }
    if claims.is_empty(){return Ok(false);}
    // The acquired native surface grammar, not previous words or their
    // inferred playback delivery, supplies the continuation content.
    let old_language=s.language.clone();let language=witness["sourceLanguage"].as_str().unwrap_or("en").to_owned();
    s.language=language.clone();
    let source_measurements=claims.iter().any(|(_,_,u)|u["actualNativeDeliveryUnitKind"]=="source-measured-relation");
    let mut text=match(language.as_str(),source_measurements){
        ("fr",true)=>"Pour la source examinée, je reprends la partie interrompue :",
        ("de",true)=>"Für die überprüfte Quelle fahre ich mit dem unterbrochenen Teil fort:",
        ("ja",true)=>"確認済みの資料について、中断した部分から続けます。",
        (_,true)=>"Continuing the interrupted explanation of that reviewed source projection:",
        ("fr",_)=>"Je reprends la partie interrompue :",("de",_)=>"Ich fahre mit dem unterbrochenen Teil fort:",("ja",_)=>"中断した部分から続けます。",_=>"Continuing from the interrupted part:"
    }.to_owned();
    let mut realized=vec![];
    let mut local=grant.clone();local["work"]=json!(work/(claims.len().max(1)as u64));
    for(a,w,u)in claims{
        let phrase=match dialogue::realize_document_conclusion(s,&json!(a),&local,c){
            Ok(Some(v))if !v.trim().is_empty()=>v,
            Ok(_)if u["actualNativeDeliveryUnitKind"]=="source-measured-relation"=>format!("{}: {}",a.predicate.replace('_'," "),a.arguments.iter().map(|v|v.as_str().unwrap_or("source observation")).collect::<Vec<_>>().join("; ")),
            Ok(_)=>{s.language=old_language;return Ok(false);},
            Err(e)=>{s.language=old_language;return Err(e);}
        };
        append(&mut text,&phrase,&language);
        realized.push(json!({"atom":a,"text":phrase,"exactLiveProof":w,"sourceMeaningExpression":u["actualOriginalSourceMeaningExpression"],"actualOriginalInterruptedDeliveryUnit":u}));
    }
    let offer=text_offer(s,&context,&realized,&text,grant)?;
    let program=json!({"schema":"asterion.control.meaning-driven-communicative-program/1","actualAnswerGroups":[{"answerExpression":context["actualInterruptedNativeSemanticFrontierDigest"],"actualClaimRealizations":realized}],"actualDeliveryContinuationOnly":true,"allCurrentAnswerBindingsRealized":false,"allOriginalQueryRelationsRealized":false});
    let result=json!({"status":"source-delivery-continued","actualNativeInterruptedDeliveryContinuation":context,"actualNativeTextDeliveryOffer":offer,
        "actualMeaningCommunicativeProgram":program,"actualRetainedProofUnitsReRealized":true,"actualOriginalReviewedSourceCoordinateMeaningReRealized":source_measurements,"previousDeliveryAssumedHeard":false,
        "worldFactsModified":false,"externalEffectsAuthorized":false});
    if crate::cognition::engineering::resident_bytes(&result)?.saturating_mul(2)>memory/8{s.language=old_language;return Ok(false);}
    s.meaning=json!({"act":"source-delivery-continuation","originalSource":s.source,"contextualResumeWitness":witness,"actualOriginalInterruptedGoalSource":context["actualOriginalInterruptedGoalSource"],"readOnly":true});
    s.answers=result;s.responses.push(json!({"text":text}));s.phase="done".into();s.blocker=Value::Null;s.pending=None;
    Ok(true)
}
