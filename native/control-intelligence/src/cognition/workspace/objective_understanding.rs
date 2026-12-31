//! General source-trained language structure and capability objective hypotheses.
//! Exact acquired semantics and established context take precedence. The
//! learned broad graph retains every original clause/constraint; it proposes
//! typed local capabilities only from the authenticated host catalog, and
//! confirmation establishes intent, never source access or external effects.
use super::*;
const PENDING:&str="pendingGeneralObjective";
const SCHEMA:&str="asterion.control.general-objective-confirmation/1";
fn root_source(source:&str)->bool{source.strip_prefix("transient:").or_else(||source.strip_prefix("utterance:")).is_some_and(|id|id.len()==64&&id.bytes().all(|c|c.is_ascii_hexdigit()))}
fn catalog(s:&Interaction)->Result<Option<&Value>,String>{
    if s.objective_catalog.is_null(){return Ok(None);}
    let catalog=&s.objective_catalog;
    if catalog["schema"]!="asterion.control.objective-catalog/1"||catalog["externalEffectsAuthorized"]!=false||catalog["descriptors"].as_array().is_none_or(|rows|rows.is_empty()){
        return Err("E_SCOPE: authenticated capability catalog required".into());
    }
    let roots=catalog["sourceRoots"].as_array().filter(|v|!v.is_empty()).ok_or("E_SCOPE: reviewed objective source roots required")?;
    let admitted=s.evidence.roots().collect::<BTreeSet<_>>();
    if roots.iter().any(|root|root.as_str().is_none_or(|id|!admitted.contains(id))){return Err("E_SCOPE: reviewed objective catalog source revoked".into());}
    Ok(Some(catalog))
}
fn memory(s:&Interaction)->Result<u64,String>{
    use control_language_structure::{embedded,embedded_semantic,embedded_boundary};
    let own=crate::cognition::engineering::serialized_resident_bytes(s)?.saturating_mul(2);
    // Components load sequentially. Physical admission must cover the peak,
    // not sum two transient decoding workspaces that never coexist.
    let structural_resident=if embedded::loaded(){0}else{embedded::RESIDENT_BYTES};
    let load=embedded::required_memory().max(structural_resident.saturating_add(embedded_semantic::required_memory()).max(structural_resident.saturating_add(embedded_semantic::RESIDENT_BYTES).saturating_add(embedded_boundary::required_memory())));
    Ok(own.saturating_add(load).saturating_add((s.text.len()as u64).saturating_mul(32)).saturating_add(4<<20))
}
/// Exact measured admission for the optional executive reconsideration.
pub(super) fn reconsideration_memory_need(s:&mut Interaction,grant:&Value)->Result<Option<u64>,String>{
    let available=grant["memoryBytes"].as_u64().unwrap_or(64<<20);
    let language=super::source_requested_operation::language_for_structure(s,grant)?;
    let required=if matches!(language.as_str(),"fr"|"de"|"ja"){
        let own=crate::cognition::engineering::serialized_resident_bytes(s)?.saturating_mul(2);
        let load=control_language_structure::multilingual_pack::required_memory(&language)?.ok_or("E_SCOPE: original language pack unavailable")?;
        own.saturating_add(load).saturating_add((s.text.len() as u64).saturating_mul(32)).saturating_add(2<<20)
    }else{memory(s)?};Ok((required>available).then_some(required))
}
pub(super) fn should_begin(s:&Interaction,reviewed_first:bool)->bool{
    s.objective_analysis_authorized&&s.objective_analysis.is_null()&&s.meaning.is_null()&&root_source(&s.source)&&!s.text.trim().is_empty()&&
        (!reviewed_first||!s.objective_catalog.is_null())
}
pub(super) fn begin(s:&mut Interaction,reviewed_first:bool)->bool{
    if !should_begin(s,reviewed_first){return false;}
    s.objective_analysis=json!({"state":"preparing","priorBlocker":s.blocker,"reviewedFirst":reviewed_first});
    s.phase="objective-understand".into();s.pending=None;s.blocker=Value::Null;true
}
/// An unverified relational-discourse reading can misinterpret a question
/// marker as an ordinary entity. Reconsider only an actually unresolved
/// read-only query; keep its complete earlier result to restore if the
/// source-bound joint mechanism cannot improve it.
pub(super) fn begin_reconsideration(s:&mut Interaction)->bool{
    if !s.objective_analysis_authorized||!s.objective_analysis.is_null()||!root_source(&s.source)||
        s.phase!="blocked"||s.blocker["kind"]!="expressive-knowledge"||s.answers["status"]!="unknown"||
        s.meaning["act"]!="query"||
        s.interpretations.as_array().is_some_and(|rows|rows.iter().any(|row|row["surfaceReplayed"]==true)){return false;}
    let prior=json!({"meaning":s.meaning,"interpretations":s.interpretations,"answers":s.answers,"blocker":s.blocker,"responses":s.responses,
        "responseMeanings":s.response_meanings,"responseIndex":s.response_index});
    s.objective_analysis=json!({"state":"preparing","reconsideration":prior,"reviewedFirst":false});
    s.meaning=Value::Null;s.interpretations=Value::Null;s.answers=Value::Null;s.responses.clear();s.response_meanings.clear();s.response_index=0;
    s.phase="objective-understand".into();s.pending=None;s.blocker=Value::Null;true
}
fn has_question_role_confusion(prior:&Value,result:&Value)->bool{
    let literal_arguments=prior["meaning"]["atoms"].as_array().into_iter().flatten().flat_map(|atom|atom["arguments"].as_array().into_iter().flatten())
        .filter_map(Value::as_str).map(str::to_lowercase).collect::<BTreeSet<_>>();
    result["structure"]["tokens"].as_array().into_iter().flatten().any(|token|{
        token["surface"].as_str().is_some_and(|surface|literal_arguments.contains(&surface.to_lowercase()))&&
        (token["tag"].as_str().is_some_and(|tag|tag.contains("PronType=Int"))||
            result["semanticGraph"]["constructionRoleHypotheses"].as_array().into_iter().flatten().any(|r|r["roleToken"]==token["id"]&&r["role"]=="WHWord"))
    })
}
fn restore_reconsideration(s:&mut Interaction,prior:&Value)->Result<(),String>{
    s.meaning=prior["meaning"].clone();s.interpretations=prior["interpretations"].clone();s.answers=prior["answers"].clone();s.blocker=prior["blocker"].clone();
    s.responses=decode(&prior["responses"],"earlier query responses")?;s.response_meanings=decode(&prior["responseMeanings"],"earlier query response meanings")?;
    s.response_index=decode(&prior["responseIndex"],"earlier query response index")?;s.phase="blocked".into();Ok(())
}
pub(super) fn parent(text:&str,discourse:&Value)->Result<Option<String>,String>{
    let Some(record)=discourse.get(PENDING)else{return Ok(None);};let options=labels(record);
    if dialogue::select_option(text,&options).is_some()||confirm(text)&&options.len()==1{Ok(Some(digest("control.general-objective-parent",record)?))}else{Ok(None)}
}
fn confirm(text:&str)->bool{text.trim().trim_end_matches(['.','!']).trim_end().eq_ignore_ascii_case("confirm objective")}
fn labels(record:&Value)->Vec<Value>{record["body"]["options"].as_array().into_iter().flatten().map(|row|row["label"].clone()).collect()}
pub(super) fn roots(s:&Interaction)->impl Iterator<Item=&str>{s.discourse[PENDING]["body"]["sourceDependencies"].as_array().into_iter().flatten().filter_map(Value::as_str)}
pub(super) fn clear(s:&mut Interaction){if let Some(row)=s.discourse.as_object_mut(){row.remove(PENDING);}s.objective_analysis=Value::Null;}
fn plan(capability:&str,inputs:&Value,catalog:&Value,text:&str)->Option<Value>{
    let d=catalog["descriptors"].as_array()?.iter().find(|row|row["id"]==capability)?;
    if d["pure"]!=true||d["publicationAuthorized"]!=false||d["sourceKind"]!="exact-reviewed-repository"||inputs.as_object()?.len()!=1||inputs["objective"]!=text{return None;}
    if d["inputFields"]!=json!(["objective"]){return None;}
    Some(json!({"kind":"local-work","capability":capability,"inputs":inputs}))
}
fn ready(analysis:&Value,catalog:&Value,text:&str)->Vec<Value>{
    let mut options=vec![];let mut seen=BTreeSet::new();let workflow=&analysis["workflowHypothesis"];
    if workflow["kind"]=="consolidated-capability-hypothesis"{
        if let Some(id)=workflow["capability"].as_str(){if let Some(plan)=plan(id,&workflow["candidateInputs"],catalog,text){
            if let Some(desc)=catalog["descriptors"].as_array().and_then(|rows|rows.iter().find(|row|row["id"]==id)){
                options.push(json!({"label":desc["title"],"plan":plan,"basis":"source-preserving-consolidated-workflow-hypothesis"}));seen.insert(id.to_owned());
            }
        }}
    }
    for row in analysis["hypotheses"].as_array().into_iter().flatten(){
        if row["readyForReview"]!=true{continue;}
        if let Some(id)=row["capability"].as_str(){if !seen.insert(id.to_owned()){continue;}if let Some(plan)=plan(id,&row["candidateInputs"],catalog,text){options.push(json!({"label":row["title"],"plan":plan,"basis":"learned-capability-retrieval-hypothesis"}));}}
    }
    options
}
/// Prefer a source-backed read-only interpretation over a speculative
/// repository operation when the owner's original is a direct question.
fn likely_read_only_question(result:&Value)->bool{
    result["structure"]["questionPunctuation"]==true&&
        !result["structure"]["frames"].as_array().into_iter().flatten().any(|frame|frame["parent"]==0&&frame["directiveMorphology"]==true)
}
fn try_source_meaning(s:&mut Interaction,model:&control_language_structure::StructureModel,result:&Value,analyzer_memory:u64,reconsideration:Option<&Value>,cancel:&AtomicBool)->Result<bool,String>{
    if matches!(s.language.as_str(),"en"|"auto")&&result["structure"]["sentenceRoots"].as_array().is_none_or(|rows|rows.len()==1) {
        let required=model.semantic.as_ref().map_or(0,control_language_structure::morphology::required_bytes);
        if required>analyzer_memory{return Err(format!("E_RESOURCE: native source morphology requires {required} bytes"));}
        let bank=joint_meaning::bank(s,model)?;
        let aliases=joint_meaning::source_aliases(s,model,&s.text,&result["structure"],analyzer_memory,cancel)?;let admitted=s.learning.source_semantic.admitted();
        match control_language_structure::meaning::interpret_graph_admitted(model,bank,&s.model,&s.text,&result["structure"],&result["semanticGraph"],&aliases,&admitted,analyzer_memory,cancel){
            Ok(mut readings)=>{
                if let Some(prior)=reconsideration{if let Some(rows)=readings["jointHypotheses"].as_array_mut(){
                    // A plain missing-fact answer does not justify replacing
                    // a reading that the new joint graph also ranks first.
                    // Reconsider a different top source-supported reading,
                    // or a literal question-role mistake, only with owner review.
                    let best=rows.iter().filter(|row|row["ownerReviewablePartial"]==true||row["ownerConfirmable"]==true).filter_map(|row|row["jointScore"].as_i64()).max();
                    let same=|row:&Value|row["meaningHypothesis"]["act"]==prior["meaning"]["act"]&&row["meaningHypothesis"]["atoms"]==prior["meaning"]["atoms"];
                    if !has_question_role_confusion(prior,result)&&rows.iter().any(|row|row["jointScore"].as_i64()==best&&same(row)){rows.clear();}
                    else{rows.retain(|row|!same(row));}
                }}
                s.objective_analysis["sourceSemanticHypotheses"]=readings.clone();if joint_meaning::offer(s,&readings)?{return Ok(true);}
            },
            Err(error) if error.starts_with("E_RESOURCE")=>{s.objective_analysis["sourceSemanticAdmission"]=json!({"state":"deferred","reason":"physical-memory-grant","detail":error});},
            Err(error)=>return Err(error),
        }
    }
    Ok(false)
}
/// Recover original source-role hypotheses from irreversible early syntactic
/// decisions. The new joint decoder is an independent candidate producer;
/// its alternatives do not silently override an established reading. Exact
/// source roles, lexical evidence and owner confirmation are still required.
fn try_joint_source_meaning(s:&mut Interaction,model:&control_language_structure::StructureModel,semantic:&control_language_structure::semantic_graph::SemanticGraphModel,result:&Value,memory:u64,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{
    if !matches!(s.language.as_str(),"auto"|"en")||result["structure"]["sentenceRoots"].as_array().is_some_and(|r|r.len()!=1){return Ok(false);}
    let lattice=control_language_structure::joint_structure::analyze_hypotheses(model,&s.text,6,8,memory/4,cancel)?;if lattice["actualQualifiedRoleConditionedGrammarSearch"].is_object(){s.objective_analysis["actualQualifiedRoleConditionedGrammarSearch"]=lattice["actualQualifiedRoleConditionedGrammarSearch"].clone();}
    let bank=joint_meaning::bank(s,model)?;let admitted=s.learning.source_semantic.admitted();
    let mut aggregate=None::<Value>;let mut accepted=vec![];let mut evaluated=0usize;let mut dedup=BTreeSet::new();
    for row in lattice["hypotheses"].as_array().into_iter().flatten(){
        if cancel.load(std::sync::atomic::Ordering::Acquire){return Err("E_CANCELLED: joint source-meaning recovery".into());}
        let graph=&row["graph"];
        let same=graph["tokens"].as_array().zip(result["structure"]["tokens"].as_array()).is_some_and(|(a,b)|a.len()==b.len()&&a.iter().zip(b).all(|(x,y)|["tag","head","relation"].iter().all(|&key|x[key]==y[key])));
        if same{continue;}
        let annotation=control_language_structure::discourse::annotate_document(semantic,model,&s.text,graph,memory,cancel)?;
        let aliases=joint_meaning::source_aliases(s,model,&s.text,graph,memory,cancel)?;
        let readings=control_language_structure::meaning::interpret_graph_admitted(model,bank,&s.model,&s.text,graph,&annotation,&aliases,&admitted,memory,cancel)?;
        evaluated+=1;
        if aggregate.is_none(){let mut base=readings.clone();base["jointHypotheses"]=json!([]);aggregate=Some(base);}
        for reading in readings["jointHypotheses"].as_array().into_iter().flatten(){
            if reading["ownerConfirmable"]!=true&&reading["ownerReviewablePartial"]!=true{continue;}
            // Preserve the distinct textual role and coverage proof. Scores
            // from different dependency candidates are not calibrated; do
            // not combine them with structural score into false certainty.
            let key=digest("control.joint-source-role-candidate",&json!({"meaning":reading["meaningHypothesis"],"roles":reading["resolvedRoles"],"unrepresented":reading["unrepresentedConstraints"]}))?;
            if dedup.insert(key){let mut reading=reading.clone();if graph["actualQualifiedRoleSearchEvidence"].is_object(){reading["actualNativeRoleConditionedGrammarProposal"]=graph["actualQualifiedRoleSearchEvidence"].clone();if reading["meaningHypothesis"].is_object(){reading["meaningHypothesis"]["actualNativeRoleConditionedGrammarProposal"]=graph["actualQualifiedRoleSearchEvidence"].clone();}}reading["jointStructuralAlternative"]=json!({"candidateRank":evaluated,"tagLogScore":row["tagLogScore"],"transitionLogScore":row["transitionLogScore"],"originalSha256":lattice["originalSha256"],"independentActivationEstablished":false});accepted.push(reading);}
        }
    }
    accepted.sort_by(|a,b|b["ownerConfirmable"].as_bool().cmp(&a["ownerConfirmable"].as_bool()).then_with(||b["jointScore"].as_i64().cmp(&a["jointScore"].as_i64())));
    s.objective_analysis["jointStructureRecovery"]=json!({"tagAssignments":lattice["retainedTagAssignments"],"evaluatedAlternativeStructures":evaluated,"sourceRoleCandidates":accepted.len(),"priorGreedyMeaningUnresolved":true,"automaticAdmission":false});
    let Some(mut hypotheses)=aggregate else{return open_dialogue::recover_with_grant(s,model,&result["structure"],&lattice,memory,Some(grant),cancel);};hypotheses["jointHypotheses"]=json!(accepted);
    let mut local_grant=grant.clone();local_grant["memoryBytes"]=json!(grant["memoryBytes"].as_u64().unwrap_or(memory).min(memory));if joint_meaning::offer_review_with_invariance(s,&hypotheses,&local_grant,cancel)?{s.objective_analysis["jointStructureRecovery"]["ownerReviewOffered"]=json!(s.phase=="blocked");return Ok(true);}open_dialogue::recover_with_grant(s,model,&result["structure"],&lattice,memory,Some(grant),cancel)
}
/// A pure original-scope parser for each independent unresolved question.
/// It is not a miniature action agent: only native interpretation routines
/// run in a disposable state; no effect, assertion, proof execution,
/// context revision or learned update is committed to the current world.
fn independent_original_question_for_source(s:&Interaction,source:&str,language:&str,original:&str,offset:u64,model:&control_language_structure::StructureModel,graph:Option<&Value>,memory:u64,grant:&Value,c:&AtomicBool)->Result<(Option<Value>,Value),String>{
 let mut temp=s.clone();temp.source=source.into();temp.language=language.into();if source!=s.source{temp.executive=None;}temp.text=original.into();temp.source_text_origin_offset=offset;temp.meaning=Value::Null;temp.interpretations=Value::Null;temp.pending=None;temp.responses.clear();temp.answers=Value::Null;temp.blocker=Value::Null;temp.phase="parse-native".into();temp.objective_analysis=Value::Null;temp.objective_analysis_authorized=false;temp.objective_catalog=Value::Null;temp.integration_catalog=Value::Null;temp.operators.clear();temp.compound=Value::Null;temp.meaning_memory_grant=memory;
 let mut local=grant.clone();local["memoryBytes"]=json!(memory);
 if source!=s.source{temp.discourse.as_object_mut().map(|d|{d.remove("pendingOpenDialogueFrame");});}
 let mut handled=false;
 if matches!(temp.language.as_str(),"auto"|"fr"|"de"|"ja"|"en"){
  handled=dialogue::interlingual_class_first(&mut temp,&local,c)?||dialogue::japanese_case_first(&mut temp,&local,c)?||dialogue::conversation_graph_foreign_first(&mut temp,&local,c)?||dialogue::foreign_first(&mut temp,&local,c)?;
 }
 if !handled&&source!=s.source&&matches!(language,"fr"|"de"|"ja"){if let Some(row)=dialogue::frontier_foreign_original_reading(&temp,original,language,&local,c)?{if row["sourceEvidence"]["completeSourceCoverage"]==true&&compound::is_read_only(&row["meaning"]){temp.meaning=row["meaning"].clone();temp.interpretations=json!([{"meaning":temp.meaning,"originalForeignStructure":row,"actualIndependentForeignSourceReadOnly":true,"externalEffectsAuthorized":false}]);temp.phase="interpret".into();handled=true;}}}
 if !handled&&matches!(temp.language.as_str(),"en"|"auto"){handled=dialogue::conversation_graph_first(&mut temp,&local,c)?||open_dialogue::scoped_query_first(&mut temp,&local,c)?;}
 if !handled&&matches!(temp.language.as_str(),"en"|"auto"){
  let direct=if let Some(g)=graph{g.clone()}else{control_language_structure::analyze(model,original,memory,c)?};
  let lattice=control_language_structure::joint_structure::analyze_hypotheses(model,original,6,8,memory/4,c)?;
  handled=open_dialogue::recover_with_grant(&mut temp,model,&direct,&lattice,memory,Some(&local),c)?;
 }
 let source_coverage=temp.meaning["openSourceAdmission"]["uniqueInterpretableProposition"]==true&&temp.meaning["openSourceAdmission"]["completeSourceCoverage"]==true||
  temp.meaning["foreignRoleShape"]["completeSourceCoverage"]==true||
  temp.meaning["originalForeignClassEvidence"]["completeSourceCoverage"]==true||
  temp.meaning["conversationIntent"]["originalSourceTokenCoverage"]==true&&temp.meaning["conversationIntent"]["contentIsAssertion"]==false||
  temp.meaning["actualAllRoleFactorsResolvedWithoutAnswerSelection"]==true||
  {let scope=&temp.meaning["actualSourceScopedPredication"];scope["actualOriginalSource"]==source&&scope["actualOriginalSourceTextSha256"]==asterion_store::persistence::hash(original.as_bytes())&&scope["actualOriginalSourceOffset"].as_u64()==Some(offset)&&scope["actualCompleteOriginalSourceTokenCoverage"]==true&&temp.meaning["atoms"].as_array().is_some_and(|rows|rows.len()==1&&rows[0]==scope["actualOriginalCanonicalScopedAtom"])&&temp.meaning["act"]=="query"}||
  {let joint=&temp.meaning["actualFactorizedJointDiscourse"];joint["originalSource"]==source&&joint["originalTextSha256"]==asterion_store::persistence::hash(original.as_bytes())&&joint["actualNoCartesianExpansion"]==true&&joint["actualSelectedSourceClauseFactors"].as_array().is_some_and(|rows|!rows.is_empty()&&rows.iter().all(|r|r["completeSourceCoverage"]==true))};
 let accepted=handled&&temp.phase=="interpret"&&temp.compound.is_null()&&compound::is_read_only(&temp.meaning)&&source_coverage&&temp.meaning["supersedesFact"].is_null()&&temp.meaning["supersedesFacts"].is_null();
 let competing=if !accepted&&handled&&source!=s.source{open_dialogue::frontier_complete_original_readings(&temp)?}else{None};
 let evidence=json!({"actualCompleteOriginalReadOnlyCandidatePortfolio":competing,"actualOriginalQuestionSha256":asterion_store::persistence::hash(original.as_bytes()),"actualOriginalQuestionAbsoluteSpan":[offset,offset.saturating_add(original.len()as u64)],"actualNativeIndependentSourceParserHandled":handled,"actualNativeQuestionInterpretationAdmitted":accepted,"actualNativeSourceParserPhase":temp.phase,"actualNativeSourceParserReportedWork":temp.total_work.saturating_sub(s.total_work),"actualCandidateMeaning":temp.meaning,"actualCandidateInterpretations":temp.interpretations,"actualUnknownSourceScopeRetained":!accepted,"worldFactsAsserted":false,"externalEffectsAuthorized":false});
 if accepted{return Ok((Some(json!({"meaning":temp.meaning,"actualOriginalScopeAcquisition":evidence,"actualOriginalClauseSha256":asterion_store::persistence::hash(original.as_bytes()),"actualNativeSourceLanguage":temp.language,"actualIndependentSourceStructureComplete":true,"originalReadOnlyScopeIndependentlyAdmitted":true})),evidence));}
 Ok((None,evidence))
}
fn independent_original_question(s:&Interaction,original:&str,offset:u64,model:&control_language_structure::StructureModel,graph:Option<&Value>,memory:u64,grant:&Value,c:&AtomicBool)->Result<(Option<Value>,Value),String>{independent_original_question_for_source(s,&s.source,&s.language,original,offset,model,graph,memory,grant,c)}
/// Reopen an earlier original question using the same disposable,
/// independently source-covered native question interpreter. This API
/// cannot run an assertion, goal, connector, tool or external operation.
pub(super) fn reopen_frontier_read_only(s:&Interaction,source:&str,language:&str,original:&str,offset:u64,grant:&Value,c:&AtomicBool)->Result<Option<Value>,String>{
 if !super::meaning_context::contextual_owner_source(s,source)||source==s.source||original.trim().is_empty(){return Ok(None);}
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let held=crate::cognition::workspace::serialized_extent(s)?.saturating_mul(8);let working=memory.saturating_sub(held);if working<2<<20{return Ok(None);}
 let model=if matches!(language,"en"|"auto"){match control_language_structure::embedded::model(working){Ok(m)=>m,Err(e)if e.starts_with("E_RESOURCE")=>return Ok(None),Err(e)=>return Err(e)}}else{match control_language_structure::multilingual_pack::get(language,working){Ok(Some(p))=>&p.model,Ok(None)=>return Ok(None),Err(e)if e.starts_with("E_RESOURCE")=>return Ok(None),Err(e)=>return Err(e)}};
 let mut local=grant.clone();local["memoryBytes"]=json!(working);match independent_original_question_for_source(s,source,language,original,offset,model,None,working,&local,c){Ok((Some(result),_))=>Ok(Some(json!({"actualReadOnlySourcePortfolio":[result],"actualCompleteOriginalCandidatePortfolio":true}))),Ok((None,evidence))=>{let Some(rows)=evidence["actualCompleteOriginalReadOnlyCandidatePortfolio"].as_array()else{return Ok(None);};let portfolio=rows.iter().map(|r|{let mut witnessed=evidence.clone();witnessed.as_object_mut().map(|r|r.remove("actualCompleteOriginalReadOnlyCandidatePortfolio"));witnessed["actualOriginalCandidatePortfolioDigest"]=json!(digest("control.frontier.original-read-portfolio",&json!(rows)).ok());witnessed["actualCandidateInterpretations"]=json!([r]);witnessed["actualIndependentCompleteOriginalCandidate"]=json!(true);witnessed["actualCompleteOriginalCandidatePortfolioNotYetSelected"]=json!(true);json!({"meaning":r["meaning"],"actualOriginalScopeAcquisition":witnessed,"actualNativeSourceLanguage":language,"actualIndependentSourceStructureComplete":true,"originalReadOnlyScopeIndependentlyAdmitted":false,"actualOriginalMeaningNotAdmittedUntilInvariantSourceSelection":true})}).collect::<Vec<_>>();Ok(Some(json!({"actualReadOnlySourcePortfolio":portfolio,"actualCompleteOriginalCandidatePortfolio":true})))},Err(e)if e.starts_with("E_RESOURCE")=>Ok(None),Err(e)=>Err(e)}
}

/// Reuse the actual selected source language's structural model instead of
/// decoding a foreign original objective with the English structure pack.
/// Its English capability descriptions are a *separate* source graph,
/// aligned through original cross-language lexical sense identities.
fn foreign_advance(s:&mut Interaction,language:&str,grant:&Value,cancel:&AtomicBool)->Result<(),String>{
    use control_language_structure::{embedded,embedded_boundary,discourse,multilingual_pack};
    let available=grant["memoryBytes"].as_u64().unwrap_or(64<<20);
    let own=crate::cognition::engineering::serialized_resident_bytes(s)?.saturating_mul(2);
    let load=multilingual_pack::required_memory(language)?.ok_or("E_SCOPE: original language pack unavailable")?;
    let required=own.saturating_add(load).saturating_add((s.text.len() as u64).saturating_mul(32)).saturating_add(2<<20);
    if required>available{
        s.blocker=json!({"kind":"memory","minimumMemoryBytes":required,"requestBasis":"actual original language structural model and exact objective scope"});
        return Ok(());
    }
    let old=s.objective_analysis.clone();
    let reconsideration=old.get("reconsideration").cloned();
    let catalog=if reconsideration.is_some(){None}else{catalog(s)?.cloned()};
    let already_loaded=multilingual_pack::loaded(language);
    let pack=multilingual_pack::get(language,available.saturating_sub(own))?.ok_or("E_SCOPE: native original language model absent")?;
    let model=&pack.model;
    if s.language=="auto"{s.language=language.to_owned();}
    let foreign_resident=if already_loaded{0}else{control_language_structure::resident_bytes(model)};
    let working=available.saturating_sub(own).saturating_sub(foreign_resident);
    let boundary=embedded_boundary::model(working/4).ok();
    // Reconstruct metadata from current exact retained capability identities.
    // The ordered inventory includes the later-acquired skills, not its first
    // arbitrary 24 entries. It contains no executable authority.
    let mut descriptors=catalog.as_ref().and_then(|r|r["descriptors"].as_array()).cloned().unwrap_or_default();
    if reconsideration.is_none(){
        let skills=project_competence_dialogue::skills(s);
        let mut ids=descriptors.iter().filter_map(|r|r["id"].as_str().map(str::to_owned)).collect::<BTreeSet<_>>();
        for(name,cap)in skills.as_object().into_iter().flatten(){
            if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: current foreign capability inventory".into());}
            if !ids.insert(name.clone()){continue;}
            let capability=crate::cognition::goal_workflow_discovery::capability(name,cap)?;
            descriptors.push(json!({"id":capability.id,"title":capability.title,
                "description":format!("{} Produces typed roles {}.",capability.purpose,capability.outputs.iter().map(|p|p.path.as_str()).collect::<Vec<_>>().join(", ")),
                "inputFields":["objective"],"sourceKind":"exact-reviewed-native-skill","pure":true,"publicationAuthorized":false,
                "actualOriginalRetainedCapsuleDigest":cap["digest"]}));
        }
    }
    let catalog_pin=digest("control.current-foreign-source-capability-inventory",&json!(descriptors))?;
    let request_pin=asterion_store::persistence::hash(s.text.as_bytes());
    let saved=&old["actualForeignObjectiveWorkingGraph"];
    let valid=saved["actualOriginalSource"]==s.source&&saved["actualOriginalObjectiveSha256"]==request_pin&&
        saved["actualForeignStructureRevision"]==model.revision&&saved["actualCapabilityInventoryDigest"]==catalog_pin&&
        saved["actualBoundaryRevision"]==json!(boundary.map(|b|&b.revision))&&saved["actualWorkingGraphDigest"].as_str().is_some_and(|pin|
            digest("control.foreign-objective-working-graph",&saved["structure"]).is_ok_and(|v|v==pin))&&
        saved["actualAccumulatedHypothesesDigest"].as_str().is_some_and(|pin|digest("control.foreign-objective-hypotheses",&saved["hypotheses"]).is_ok_and(|v|v==pin));
    let linguistic=super::source_requested_operation::linguistic_source_text(&s.text).to_owned();
    let graph=if valid{saved["structure"].clone()}else if let Some(b)=boundary{
        discourse::analyze_document(model,b,&linguistic,working/2,cancel)?
    }else{control_language_structure::analyze(model,&linguistic,working/2,cancel)?};
    let mut contract=control_language_structure::objective::source_contract_from_graph(model,&linguistic,&graph,&Value::Null)?;
    let retained=super::source_requested_operation::cached_contract_for_current_grant(s,working);
    control_language_structure::discourse::complete_original_request_contract_from_graph(model,&graph,&linguistic,&mut contract,retained,working,cancel)?;
    super::source_requested_operation::bind_structured_source_contract(&s.text,&mut contract)?;
    super::source_requested_operation::retain_analyzed_request_contract(s,&model.revision,&contract);
    contract["actualOriginalRequestSentenceSegments"]=if graph["sentenceSegments"].is_array(){graph["sentenceSegments"].clone()}else{json!([{"segment":0,"kind":"sentence-hypothesis","byteSpan":[0,linguistic.len()],"root":graph["root"],"questionPunctuation":graph["questionPunctuation"]}])};
    super::objective_executive::reconcile_analyzed_contract(s,&contract)?;
    let mut hypotheses=if valid{saved["hypotheses"].as_array().cloned().unwrap_or_default()}else{vec![]};
    let start=if valid{saved["nextDescriptor"].as_u64().and_then(|v|usize::try_from(v).ok()).filter(|v|*v<=descriptors.len()).unwrap_or(0)}else{0};
    let mut next=start;let mut deferred=Value::Null;
    let work=grant["work"].as_u64().unwrap_or(4096);let descriptor_work=work.saturating_sub(work/3);let work_before=s.total_work;
    if start<descriptors.len(){
        // Loading an unrelated English source semantic network is not
        // necessary. Its separate structural model is only used to read
        // the capability descriptions, not reinterpret the owner's words.
        let english_required=embedded::required_memory();
        if english_required<=working{
            let english_loaded=embedded::loaded();
            let english=embedded::model(working)?;
            let extra=if english_loaded{0}else{control_language_structure::resident_bytes(english)};
            let retrieval_memory=working.saturating_sub(extra);
            if retrieval_memory>0&&descriptor_work>0{
                let page=control_language_structure::objective::multilingual_retrieval::page(model,english,boundary,&linguistic,&graph,&descriptors,start,descriptor_work,retrieval_memory,cancel)?;
                next=page["nextDescriptor"].as_u64().and_then(|v|usize::try_from(v).ok()).ok_or("E_INTEGRITY: foreign objective descriptor cursor")?;
                if next<start||next>descriptors.len(){return Err("E_INTEGRITY: foreign objective descriptor cursor extent".into());}
                hypotheses.extend(page["hypotheses"].as_array().cloned().unwrap_or_default());
                deferred=page["deferred"].clone();
                s.total_work=s.total_work.saturating_add(page["actualSourceDescriptorWorkExtent"].as_u64().unwrap_or(0).min(work));
            }else{deferred=json!({"reason":"actual-current-lexical-search-grant"});}
        }else{deferred=json!({"reason":"separate-capability-description-structural-memory","minimumMemoryBytes":own.saturating_add(foreign_resident).saturating_add(english_required)});}
    }
    if next<descriptors.len()&&next>start&&deferred.is_null(){
        // Renew using the exact current source graph and accumulated actual
        // retrieval hypotheses; prior positive rows are not refit or rescored.
        let checkpoint=json!({"actualOriginalSource":s.source,"actualOriginalObjectiveSha256":request_pin,
            "actualForeignStructureRevision":model.revision,"actualCapabilityInventoryDigest":catalog_pin,"actualBoundaryRevision":boundary.map(|b|&b.revision),
            "structure":graph,"actualWorkingGraphDigest":digest("control.foreign-objective-working-graph",&graph)?,
            "hypotheses":hypotheses,"actualAccumulatedHypothesesDigest":digest("control.foreign-objective-hypotheses",&json!(hypotheses))?,
            "nextDescriptor":next,"actualNoEffectAuthority":true});
        let retained=crate::cognition::engineering::resident_bytes(&checkpoint)?.saturating_mul(2);
        if retained.saturating_add(own)<=available.saturating_mul(3)/4{
            s.objective_analysis["actualForeignObjectiveWorkingGraph"]=checkpoint;
            s.phase="objective-understand".into();s.blocker=Value::Null;return Ok(());
        }
        deferred=json!({"reason":"actual-renewable-objective-checkpoint-residence","bytes":retained});
    }
    if next<descriptors.len(){for h in &mut hypotheses{h["actualOriginalDescriptorSearchIncomplete"]=json!(true);h["actualReviewableBeforeCompleteDescriptorSearch"]=h["readyForReview"].clone();h["readyForReview"]=json!(false);}}
    hypotheses.sort_by(|a,b|b["score"].as_f64().unwrap_or(0.).total_cmp(&a["score"].as_f64().unwrap_or(0.)).then(a["capability"].as_str().cmp(&b["capability"].as_str())));
    let lexical_work=work.saturating_sub(s.total_work.saturating_sub(work_before));
    let lexical=match control_language_structure::contextual_sense::annotate_foreign_graph(model,&graph,&linguistic,working/3,lexical_work,cancel){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")=>json!({"state":"deferred","actualOriginalForeignLanguage":language,"detail":e,"contextualMeaningEstablished":false}),Err(e)=>return Err(e)};s.total_work=s.total_work.saturating_add(lexical["actualWorkConsumed"].as_u64().unwrap_or(0).min(lexical_work));
    let mut result=json!({"schema":"asterion.control.objective-understanding/1","modelRevision":model.revision,"actualOriginalSourceLanguage":language,"originalContextualSenseGraph":lexical,
        "originalObjective":s.text,"originalSha256":request_pin,"structure":graph,"semanticGraph":Value::Null,"sourceObligationContract":contract,
        "hypotheses":hypotheses,"actualForeignOriginalClauseStructureNotEnglishSubstitution":true,"actualOriginalCapabilityDescriptorInventoryDigest":catalog_pin,
        "actualExaminedOriginalCapabilityDescriptorCount":next,"actualOriginalCapabilityDescriptorCount":descriptors.len(),
        "actualCompleteCurrentCapabilityDescriptorSearch":next==descriptors.len(),"actualDeferredCapabilitySearch":deferred,
        "actualCrossLanguageConceptOverlapNotIntentProof":true,"meaningEstablished":false,"candidateSelectionRequired":true,"externalEffectsAuthorized":false});
    let structured=super::source_requested_operation::structured_literal_receipt(&s.text);
    if let Some(receipt)=&structured{result["actualOriginalLinguisticPrefixSha256"]=receipt["actualOriginalNaturalLanguageSha256"].clone();result["actualOriginalStructuredLiteralSource"]=receipt.clone();result["actualFullLinguisticScopeNotClaimedByPrefix"]=json!(true);}
    if old["acquiredCompoundReceipt"].is_object(){result["priorAcquiredCompoundEvidence"]=old["acquiredCompoundReceipt"].clone();}
    s.objective_analysis=result.clone();experience(s,"language.general-objective-analysis",1,None,Value::Null);
    if structured.is_some()&&project_competence_dialogue::skills(s).as_object().is_some_and(|m|!m.is_empty()){
        if autonomous_goal_dialogue::consider(s,&result,grant,cancel)?{return Ok(());}
    }
    // Exact cross-language candidate identity is never treated as authority.
    // Use the ordinary authenticated catalog confirmation, not a second
    // foreign action mechanism.
    if let Some(catalog)=catalog{
        let options=ready(&result,&catalog,&s.text);
        if !options.is_empty()&&next==descriptors.len(){
            let mut dependencies=catalog["sourceRoots"].as_array().unwrap().clone();dependencies.push(json!(s.source));
            let body=json!({"schema":SCHEMA,"originalSource":s.source,"originalTextSha256":request_pin,
                "catalogDigest":digest("control.general-objective-catalog",&catalog)?,"modelRevision":s.model["revision"],
                "structureRevision":model.revision,"actualForeignStructureLanguage":language,
                "contextualSemanticRevision":Value::Null,"discourseBoundaryRevision":boundary.map(|b|&b.revision),
                "sourceDependencies":dependencies,"options":options});
            let pin=digest("control.general-objective-confirmation",&body)?;
            if !s.discourse.is_object(){s.discourse=json!({});}
            semantic_choice::clear(s);goal_input::clear(s);lexical_context::clear_pending(s);
            s.discourse[PENDING]=json!({"body":body,"digest":pin});
            let options=options.iter().enumerate().map(|(i,r)|json!({"option":i+1,"label":r["label"]})).collect::<Vec<_>>();
            s.answers=json!({"status":"native-objective-proposal","options":options,"originalObjectivePreserved":true,
                "actualOriginalCrossLanguageCandidateRequiresReview":true,"meaningEstablished":false,"externalEffectsAuthorized":false});
            s.responses.clear();s.response_meanings.clear();s.response_index=0;s.meaning=Value::Null;s.interpretations=Value::Null;
            let response=match language{"fr"=>"J’ai trouvé des possibilités pour l’objectif original. Choisissez le travail prévu avant que j’utilise la source autorisée. Aucune modification n’a été effectuée.",
                "de"=>"Ich habe mögliche Ansätze für das ursprüngliche Ziel gefunden. Wählen Sie die beabsichtigte Arbeit aus, bevor ich die geprüfte Quelle verwende. Es wurden keine Änderungen vorgenommen.",
                "ja"=>"元の目的に対する候補が見つかりました。確認済みの情報源を使用する前に、意図した作業を選択してください。変更は行っていません。",
                _=>"I found possible approaches to the original objective. Select the intended work before I use the reviewed source. No changes were made."};
            s.responses.push(json!({"text":response}));
            reject(s,"native-objective-confirmation",json!({"originalObjectivePreserved":true,"structureRevision":model.revision}));return Ok(());
        }
    }
    if let Some(prior)=reconsideration{return restore_reconsideration(s,&prior);}
    if dialogue::conceptual_turn(s,grant,cancel)?{return Ok(());}
    if autonomous_goal_dialogue::consider(s,&result,grant,cancel)?{return Ok(());}
    let _=super::meaning_context::admit(s)?;
    if super::meaning_frontier::communicate(s,grant,cancel)?{return Ok(());}
    reject(s,"linguistic-or-formal-evidence",json!({"actualOriginalLanguageStructureAvailable":true,
        "actualOriginalCapabilitySearchComplete":next==descriptors.len(),"actualMeaningKnown":false,
        "actualDeferredCapabilitySearch":deferred}));Ok(())
}
pub(super) fn advance(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<(),String>{
    let available=grant["memoryBytes"].as_u64().unwrap_or(64<<20);
    use control_language_structure::{embedded,embedded_semantic,embedded_boundary,discourse};
    let reconsideration=s.objective_analysis.get("reconsideration").cloned();
    let structured_source=super::source_requested_operation::structured_literal_receipt(&s.text);
    let mut compound_receipt=if reconsideration.is_none()&&structured_source.is_none(){s.objective_analysis.get("compoundReadOnlyRecovery").cloned().or_else(||s.objective_analysis.get("acquiredCompoundReceipt").cloned()).filter(|row|compound::eligible_read_only_recovery(s,row))}else{None};
    if compound_receipt.is_none()&&structured_source.is_none()&&reconsideration.is_none()&&social_act::recover(s,grant,cancel)?{return Ok(());}
    if compound_receipt.as_ref().is_some_and(|r|r["clauses"].as_array().is_some_and(|rows|rows.iter().all(|row|row["verifiedSingleMeaning"]==true||row["sourceInferredSingleMeaning"]==true||row["actualIndependentMeaningRecoveryAttempted"]==true))){
        let mut receipt=compound_receipt.take().unwrap();let complete=receipt["clauses"].as_array().is_some_and(|rows|rows.iter().all(|row|(row["verifiedSingleMeaning"]==true||row["sourceInferredSingleMeaning"]==true)&&row["interpretations"].as_array().is_some_and(|r|r.len()==1)&&compound::is_read_only(&row["interpretations"][0]["meaning"])));
        receipt["allReadOnlyClausesInterpretable"]=json!(complete);receipt["containsSourceInferredReadings"]=json!(receipt["clauses"].as_array().is_some_and(|rows|rows.iter().any(|r|r["sourceInferredSingleMeaning"]==true)));receipt["actualAllIndependentOriginalScopeRecoveryAttemptsComplete"]=json!(true);
        if !super::visual_render_review::recover_compound_source(s,&receipt,grant,cancel)?{compound::retain_partial(s,receipt)?;}return Ok(());
    }
    if compound_receipt.is_none(){
        let candidate=super::source_requested_operation::language_for_structure(s,grant)?;
        if matches!(candidate.as_str(),"fr"|"de"|"ja"){return foreign_advance(s,&candidate,grant,cancel);}
    }
    let source_bank_active=matches!(s.language.as_str(),"auto"|"en")&&s.learning.source_semantic.active_independent_bank(&s.model["revision"]);
    // A pure independent original read-only scope does not require
    // loading unrelated objective/learned-semantic/boundary components.
    let own=crate::cognition::engineering::serialized_resident_bytes(s)?.saturating_mul(2);
    let required=if compound_receipt.is_some()&&!source_bank_active{own.saturating_add(embedded::required_memory()).saturating_add((s.text.len()as u64).saturating_mul(32)).saturating_add(4<<20)}else{memory(s)?};
    if required>available{s.blocker=json!({"kind":"memory","minimumMemoryBytes":required,"requestBasis":"measured resident native structure component and original objective workspace"});return Ok(());}
    let model_resident=if embedded::loaded(){0}else{embedded::RESIDENT_BYTES};let analyzer_memory=available.saturating_sub(own);
    let model=embedded::model(analyzer_memory)?;
    if let Some(mut receipt)=compound_receipt{
            let next=receipt["clauses"].as_array().unwrap().iter().position(|row|row["verifiedSingleMeaning"]!=true&&row["sourceInferredSingleMeaning"]!=true&&row["actualIndependentMeaningRecoveryAttempted"]!=true);
            if let Some(index)=next{
                let original=receipt["clauses"][index]["text"].as_str().ok_or("E_LANGUAGE_INVARIANT: original read-only clause")?.to_owned();
                let start=receipt["clauses"][index]["startByte"].as_u64().ok_or("E_LANGUAGE_INVARIANT: original independent question span")?;let end=receipt["clauses"][index]["endByte"].as_u64().ok_or("E_LANGUAGE_INVARIANT: original independent question span")?;
                if s.text.get(start as usize..end as usize)!=Some(original.as_str()){return Err("E_INTEGRITY: independent original question bytes changed".into());}
                let offset=s.source_text_origin_offset.checked_add(start).ok_or("E_RESOURCE: independent question source coordinate")?;
                let mut inferred=None;let mut original_graph=None;let mut analyzed=original.split_whitespace().count().max(1)as u64;let mut learned_evidence=Value::Null;
                if source_bank_active{
                    let semantic=embedded_semantic::model(model,analyzer_memory.saturating_sub(model_resident))?;let boundary=embedded_boundary::model(analyzer_memory.saturating_sub(model_resident))?;
                    let required=model.semantic.as_ref().map_or(0,control_language_structure::morphology::required_bytes);
                    if required>analyzer_memory{s.blocker=json!({"kind":"memory","minimumMemoryBytes":available.saturating_add(required-analyzer_memory).saturating_add(1<<20)});return Ok(());}
                    let graph=discourse::analyze_document(model,boundary,&original,analyzer_memory,cancel)?;
                    let annotation=discourse::annotate_document(semantic,model,&original,&graph,analyzer_memory,cancel)?;
                    let aliases=joint_meaning::source_aliases(s,model,&original,&graph,analyzer_memory,cancel)?;
                    let bank=joint_meaning::bank(s,model)?;let admitted=s.learning.source_semantic.admitted();
                    let readings=control_language_structure::meaning::interpret_graph_admitted(model,bank,&s.model,&original,&graph,&annotation,&aliases,&admitted,analyzer_memory,cancel)?;
                    inferred=joint_meaning::independent_read_only_clause(s,&original,&readings)?;
                    analyzed=graph["tokens"].as_array().map_or(1,|rows|rows.len().max(1))as u64;
                    learned_evidence=json!({"actualOriginalSourceStructuralDigest":digest("control.independent-question-original-structure",&graph)?,"actualOriginalSemanticAlternativesDigest":digest("control.independent-question-original-semantic-readings",&readings)?,"actualCompetingRoleCandidateCount":readings["jointHypotheses"].as_array().map_or(0,Vec::len),"actualQualifiedIndependentFrame":inferred.is_some()});
                    original_graph=Some(graph);
                }
                let native_attempt=if inferred.is_none(){match independent_original_question(s,&original,offset,model,original_graph.as_ref(),analyzer_memory,grant,cancel){
                    Ok((native,evidence))=>{analyzed=analyzed.max(evidence["actualNativeSourceParserReportedWork"].as_u64().unwrap_or(0));Some((native,evidence))},
                    Err(e) if e.starts_with("E_RESOURCE")||e.starts_with("E_CANCELLED")=>{s.objective_analysis["acquiredCompoundReceipt"]=receipt;s.blocker=json!({"kind":if e.starts_with("E_CANCELLED"){"interrupted"}else if e.to_lowercase().contains("memory"){"memory"}else{"primitive-grant"},"detail":e,"actualPendingIndependentOriginalScopePreserved":true});return Ok(());},
                    Err(e)=>return Err(e)
                }}else{None};
                let row=&mut receipt["clauses"][index];
                if let Some(interpretation)=inferred{
                    row["state"]=json!("source-inferred-query");row["sourceInferredSingleMeaning"]=json!(true);row["verifiedSingleMeaning"]=json!(false);row["interpretations"]=json!([interpretation]);
                }else if let Some((native,evidence))=native_attempt{
                    if let Some(interpretation)=native{row["state"]=json!("understood");row["verifiedSingleMeaning"]=json!(true);row["sourceInferredSingleMeaning"]=json!(false);row["interpretations"]=json!([interpretation]);}
                    if crate::cognition::workspace::serialized_extent(&evidence)?.saturating_mul(4)<=available/8{row["actualIndependentOriginalQuestionRecoveryEvidence"]=evidence;}else{row["actualIndependentOriginalQuestionRecoveryEvidence"]=json!({"actualExactNativeOriginalScopeReceiptDigest":digest("control.independent-original-question-recovery",&evidence)?,"actualNativeQuestionInterpretationAdmitted":row["verifiedSingleMeaning"],"actualOriginalScopePreserved":true,"sourceCandidateReceiptTooLargeForDuplicateRetention":true});}
                }
                row["actualIndependentMeaningRecoveryAttempted"]=json!(true);row["actualIndependentOriginalLearnedMeaningEvidence"]=learned_evidence;
                // Failure in one original scope never cancels independent
                // interpretation of later requests in the same utterance.
                s.total_work=s.total_work.checked_add(analyzed).ok_or("E_RESOURCE: compound source analysis work counter")?;
                s.objective_analysis["acquiredCompoundReceipt"]=receipt;if let Some(state)=s.objective_analysis.as_object_mut(){state.remove("compoundReadOnlyRecovery");}
                s.blocker=Value::Null;return Ok(());
            }else{
                let complete=receipt["clauses"].as_array().is_some_and(|rows|rows.iter().all(|row|(row["verifiedSingleMeaning"]==true||row["sourceInferredSingleMeaning"]==true)&&row["interpretations"].as_array().is_some_and(|r|r.len()==1)&&compound::is_read_only(&row["interpretations"][0]["meaning"])));
                receipt["allReadOnlyClausesInterpretable"]=json!(complete);receipt["containsSourceInferredReadings"]=json!(receipt["clauses"].as_array().is_some_and(|rows|rows.iter().any(|r|r["sourceInferredSingleMeaning"]==true)));receipt["actualAllIndependentOriginalScopeRecoveryAttemptsComplete"]=json!(true);
                if !super::visual_render_review::recover_compound_source(s,&receipt,grant,cancel)?{compound::retain_partial(s,receipt)?;}return Ok(());
            }
    }
    let semantic=embedded_semantic::model(model,analyzer_memory.saturating_sub(model_resident))?;let boundary=embedded_boundary::model(analyzer_memory.saturating_sub(model_resident))?;
    let catalog=if reconsideration.is_some(){None}else{catalog(s)?.cloned()};
    let mut descriptors=catalog.as_ref().and_then(|r|r["descriptors"].as_array()).cloned().unwrap_or_default();
    if reconsideration.is_none(){
        let skills=project_competence_dialogue::skills(s);
        for(name,cap)in skills.as_object().into_iter().flatten().take(24){
            let capability=crate::cognition::goal_workflow_discovery::capability(name,cap)?;
            if descriptors.iter().any(|d|d["id"]==name.as_str()){continue;}
            descriptors.push(json!({"id":capability.id,"title":capability.title,"description":format!("{} Produces typed roles {}.",capability.purpose,capability.outputs.iter().map(|p|p.path.as_str()).collect::<Vec<_>>().join(", ")),
              "inputFields":["objective"],"sourceKind":"exact-reviewed-native-skill","pure":true,"publicationAuthorized":false}));
        }
    }
    let linguistic=super::source_requested_operation::linguistic_source_text(&s.text).to_owned();
    let mut result=if !descriptors.is_empty(){control_language_structure::objective::formulate_document(model,Some(semantic),Some(boundary),&linguistic,&descriptors,analyzer_memory,cancel)?}
        else{let graph=discourse::analyze_document(model,boundary,&linguistic,analyzer_memory,cancel)?;
            let annotation=discourse::annotate_document(semantic,model,&linguistic,&graph,analyzer_memory,cancel)?;
            let mut contract=control_language_structure::objective::source_contract_from_graph(model,&linguistic,&graph,&annotation)?;
            let retained=super::source_requested_operation::cached_contract_for_current_grant(s,analyzer_memory);
            control_language_structure::discourse::complete_original_request_contract_from_graph(model,&graph,&linguistic,&mut contract,retained,analyzer_memory,cancel)?;
            json!({"schema":"asterion.control.objective-understanding/1","modelRevision":model.revision,"structure":graph,"semanticGraph":annotation,"hypotheses":[],"sourceObligationContract":contract,"originalObjective":s.text,"meaningEstablished":false,"externalEffectsAuthorized":false})};
    // Reconcile the actual independent source graph before any route can
    // terminate; exact sentence scopes must accompany its clause proposals.
    if let Some(receipt)=&structured_source{
        result["originalObjective"]=json!(s.text);result["actualOriginalLinguisticPrefixSha256"]=receipt["actualOriginalNaturalLanguageSha256"].clone();result["originalSha256"]=receipt["actualOriginalObjectiveSha256"].clone();result["actualOriginalStructuredLiteralSource"]=receipt.clone();
        result["actualFullLinguisticScopeNotClaimedByPrefix"]=json!(true);
        super::source_requested_operation::bind_structured_source_contract(&s.text,&mut result["sourceObligationContract"])?;
    }
    if result["sourceObligationContract"].is_object(){
        let segments=result["structure"]["sentenceSegments"].clone();
        if segments.is_array(){result["sourceObligationContract"]["actualOriginalRequestSentenceSegments"]=segments;}
        super::source_requested_operation::retain_analyzed_request_contract(s,&model.revision,&result["sourceObligationContract"]);
        super::objective_executive::reconcile_analyzed_contract(s,&result["sourceObligationContract"])?;
    }
    // Retain original source-token sense hypotheses from the independently
    // assessed native contextual learner alongside the existing structural
    // and semantic graph, never as asserted user intent.
    match control_language_structure::contextual_sense::annotate_graph(model,&result["structure"],analyzer_memory/3,cancel){
        Ok(graph)=>result["originalContextualSenseGraph"]=graph,
        Err(error)if error.starts_with("E_RESOURCE")=>result["originalContextualSenseGraph"]=json!({"state":"deferred","reason":"physical-memory-grant","detail":error,"contextualMeaningEstablished":false}),
        Err(error)=>return Err(error),
    }
    match control_language_structure::phrase_boundary::annotate_graph(&result["structure"],&linguistic,analyzer_memory/4,cancel){
        Ok(graph)=>result["originalPhraseBoundaries"]=graph,
        Err(error)if error.starts_with("E_RESOURCE")=>result["originalPhraseBoundaries"]=json!({"state":"deferred","reason":"physical-memory-grant","detail":error,"meaningEstablished":false}),
        Err(error)=>return Err(error),
    }
    let old=s.objective_analysis.clone();
    if old["acquiredCompoundReceipt"].is_object(){result["priorAcquiredCompoundEvidence"]=old["acquiredCompoundReceipt"].clone();}
    s.objective_analysis=result.clone();experience(s,"language.general-objective-analysis",1,None,Value::Null);
    if structured_source.is_some()&&project_competence_dialogue::skills(s).as_object().is_some_and(|m|!m.is_empty()){
        if autonomous_goal_dialogue::consider(s,&result,grant,cancel)?{return Ok(());}
    }
    if old["openCorrectionOnly"]==true{
        let lattice=control_language_structure::joint_structure::analyze_hypotheses(model,&s.text,6,8,analyzer_memory/4,cancel)?;
        if open_dialogue::recover(s,model,&result["structure"],&lattice,analyzer_memory,cancel)?{return Ok(());}
        reject(s,"open-correction-unresolved",json!({"priorFactPreserved":true,"originalCorrectionNotUnderstood":true}));return Ok(());
    }
    let early_question=catalog.is_some()&&likely_read_only_question(&result);
    if early_question{
        match try_source_meaning(s,model,&result,analyzer_memory,reconsideration.as_ref(),cancel){
            Ok(true)=>return Ok(()),Ok(false)=>{},Err(error) if error.starts_with("E_RESOURCE")=>{
                let required=model.semantic.as_ref().map_or(0,control_language_structure::morphology::required_bytes);
                if required>analyzer_memory{s.objective_analysis=old.clone();s.blocker=json!({"kind":"memory","minimumMemoryBytes":available.saturating_add(required-analyzer_memory).saturating_add(1<<20)});return Ok(());}
            },Err(error)=>return Err(error),
        }
    }
    if reconsideration.is_none()&&!early_question&&product_dialogue::propose(s,model,semantic,boundary,analyzer_memory,cancel)?{return Ok(());}
    if let Some(catalog)=catalog{
        let options=ready(&result,&catalog,&s.text);
        if !options.is_empty(){
            let mut dependencies=catalog["sourceRoots"].as_array().unwrap().clone();dependencies.push(json!(s.source));
            let body=json!({"schema":SCHEMA,"originalSource":s.source,"originalTextSha256":asterion_store::persistence::hash(s.text.as_bytes()),
                "catalogDigest":digest("control.general-objective-catalog",&catalog)?,"modelRevision":s.model["revision"],"structureRevision":model.revision,"contextualSemanticRevision":semantic.revision,"discourseBoundaryRevision":boundary.revision,"sourceDependencies":dependencies,"options":options});
            let pin=digest("control.general-objective-confirmation",&body)?;if !s.discourse.is_object(){s.discourse=json!({});}
            semantic_choice::clear(s);goal_input::clear(s);lexical_context::clear_pending(s);
            s.discourse[PENDING]=json!({"body":body,"digest":pin});
            let options=options.iter().enumerate().map(|(n,row)|json!({"option":n+1,"label":row["label"]})).collect::<Vec<_>>();
            s.answers=json!({"status":"native-objective-proposal","options":options,"originalObjectivePreserved":true,"meaningEstablished":false,"externalEffectsAuthorized":false});
            s.responses.clear();s.response_meanings.clear();s.response_index=0;s.meaning=Value::Null;s.interpretations=Value::Null;
            s.responses.push(json!({"text":"I found possible ways to undertake this original objective. Select the intended work before I use the reviewed source. No changes were made."}));
            reject(s,"native-objective-confirmation",json!({"originalObjectivePreserved":true,"structureRevision":model.revision}));return Ok(());
        }
    }
    if !early_question{
        match try_source_meaning(s,model,&result,analyzer_memory,reconsideration.as_ref(),cancel){
            Ok(true)=>return Ok(()),Ok(false)=>{},Err(error) if error.starts_with("E_RESOURCE")=>{
                let required=model.semantic.as_ref().map_or(0,control_language_structure::morphology::required_bytes);
                if required>analyzer_memory{s.objective_analysis=old.clone();s.blocker=json!({"kind":"memory","minimumMemoryBytes":available.saturating_add(required-analyzer_memory).saturating_add(1<<20)});return Ok(());}
                s.objective_analysis["sourceSemanticAdmission"]=json!({"state":"deferred","reason":"physical-memory-grant","detail":error});
            },Err(error)=>return Err(error),
        }
    }
    if reconsideration.is_none()&&old["acquiredCompoundReceipt"].is_null(){
        match try_joint_source_meaning(s,model,semantic,&result,analyzer_memory,grant,cancel){
            Ok(true)=>return Ok(()),Ok(false)=>{},Err(error) if error.starts_with("E_RESOURCE")=>{s.objective_analysis["jointStructureRecovery"]=json!({"state":"deferred","detail":error,"automaticAdmission":false});},Err(error)=>return Err(error),
        }
    }
    if let Some(prior)=reconsideration{restore_reconsideration(s,&prior)?;return Ok(());}
    if old["acquiredCompoundReceipt"].is_object(){let receipt=old["acquiredCompoundReceipt"].clone();if !super::visual_render_review::recover_compound_source(s,&receipt,grant,cancel)?{compound::retain_partial(s,receipt)?;}return Ok(());}
    if dialogue::conceptual_turn(s,grant,cancel)?{return Ok(());}
    if autonomous_goal_dialogue::consider(s,&result,grant,cancel)?{return Ok(());}
    // Retain every unresolved source role and competing acquired concept in
    // the same native meaning/experience graph; no action or world fact is
    // inferred until the original scope is independently interpreted.
    let _=super::meaning_context::admit(s)?;
    if super::meaning_frontier::communicate(s,grant,cancel)?{return Ok(());}
    // Analysis is useful evidence even without a reviewed capability scope;
    // preserve any exact prior gap rather than advertising semantic mastery.
    if old["reviewedFirst"]==true{
        reject(s,"linguistic-or-formal-evidence",json!({"generalStructureAvailable":true,"actualMeaningKnown":false}));
    }else{s.phase="blocked".into();s.blocker=old["priorBlocker"].clone();}
    Ok(())
}
fn current_confirmation_structure(body:&Value,grant:&Value)->Result<bool,String>{
    if let Some(language)=body["actualForeignStructureLanguage"].as_str(){
        if !matches!(language,"fr"|"de"|"ja"){return Ok(false);}
        let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);
        return Ok(control_language_structure::multilingual_pack::get(language,memory/2)?.is_some_and(|p|body["structureRevision"]==p.model.revision));
    }
    Ok(body["structureRevision"]==control_language_structure::embedded::MODEL_REVISION)
}
pub(super) fn choose(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{
    let Some(record)=s.discourse.get(PENDING).cloned()else{return Ok(false);};
    let titles=labels(&record);let index=if confirm(&s.text)&&titles.len()==1{Some(0)}else{dialogue::select_option(&s.text,&titles)};
    let Some(index)=index else{if let Some(row)=s.discourse.as_object_mut(){row.remove(PENDING);}return Ok(false);};
    let body=&record["body"];let Some(catalog)=catalog(s)?else{reject(s,"native-objective-source-revoked",json!({"needsReviewedRepository":true}));clear(s);return Ok(true);};
    if s.objective_parent.as_deref()!=Some(digest("control.general-objective-parent",&record)?.as_str())||
        record["digest"]!=digest("control.general-objective-confirmation",body)?||body["schema"]!=SCHEMA||body["modelRevision"]!=s.model["revision"]||
        !current_confirmation_structure(body,grant)?||(!body["contextualSemanticRevision"].is_null()&&body["contextualSemanticRevision"]!=control_language_structure::embedded_semantic::MODEL_REVISION)||(!body["discourseBoundaryRevision"].is_null()&&body["discourseBoundaryRevision"]!=control_language_structure::embedded_boundary::MODEL_REVISION)||body["catalogDigest"]!=digest("control.general-objective-catalog",catalog)?{
        clear(s);reject(s,"native-objective-source-revoked",json!({"needsNewRequest":true}));return Ok(true);
    }
    let selected=body["options"][index]["plan"].clone();let original=selected["inputs"]["objective"].as_str().ok_or("E_SCOPE: original objective text")?;
    if body["originalTextSha256"]!=asterion_store::persistence::hash(original.as_bytes())||plan(selected["capability"].as_str().unwrap_or(""),&selected["inputs"],catalog,original)!=Some(selected.clone()){
        return Err("E_SCOPE: confirmed objective plan changed".into());
    }
    let needed=crate::cognition::engineering::serialized_resident_bytes(s)?.saturating_mul(4);if needed>grant["memoryBytes"].as_u64().unwrap_or(64<<20){s.blocker=json!({"kind":"memory","minimumMemoryBytes":needed});return Ok(true);}
    let confirmation=json!({"schema":SCHEMA,"source":body["originalSource"],"referenceSources":body["sourceDependencies"],"confirmationSource":s.source,"planDigest":digest("control.general-objective-plan",&selected)?,"sourceTextSha256":body["originalTextSha256"],"catalogDigest":body["catalogDigest"],"structureRevision":body["structureRevision"],"contextualSemanticRevision":body["contextualSemanticRevision"],"discourseBoundaryRevision":body["discourseBoundaryRevision"],"externalEffectsAuthorized":false});
    if let Some(row)=s.discourse.as_object_mut(){row.remove(PENDING);}
    s.meaning=json!({"act":"invoke","arguments":selected});calls::interpret_acquired(s,cancel)?;
    if s.phase=="awaiting-action"&&s.plan==selected{s.meaning["objectiveConfirmation"]=confirmation.clone();s.meaning["clarifiedBy"]=confirmation.clone();s.interpretations=json!([{"meaning":s.meaning,"surfaceReplayed":false,"ownerConfirmedGeneralObjective":true,"originalSource":body["originalSource"]}]);}
    Ok(true)
}
