//! Native conversation-level composition rather than isolated question
//! patterns. Independent original sentence spans are admitted as ordinary
//! speech acts, then sequentially evaluated against the evolving, owned
//! knowledge/discourse. A statement can establish the referent used by a
//! later question in the same natural turn. Computational goals and calls
//! are deliberately not admitted through this ordinary conversation path.
use super::*;
#[path="interaction_sequence/response_plan.rs"] mod response_plan;
#[path="interaction_sequence/subgoal_synthesis.rs"] mod subgoal_synthesis;
#[path="interaction_sequence/coordination.rs"] mod coordination;
#[path="interaction_sequence/semantic_cohort.rs"] mod semantic_cohort;
const SCHEMA:&str="asterion.control.conversational-sequence/1";
#[derive(Clone,Serialize,Deserialize)]
struct Span{start:usize,end:usize,text:String,#[serde(default)] independent_question_arm:bool}
#[derive(Clone,Serialize,Deserialize)]
struct Cursor{spans:Vec<Span>,position:usize,child:Option<Value>,results:Vec<Value>,source:String,#[serde(default)] language_context:Value,#[serde(default)] live_scope:Value}
/// Entire ordinary turn and each exact source span must share the same
/// original foreground packet, not a second registered source or new
/// capture/action authorization. Registered conversation retains its
/// existing semantics; this extension is volatile only.
fn live_scope(s:&Interaction)->Option<Value>{
 let lease=super::super::meaning_context::ephemeral_elysium_context(s)?;let generation=s.evidence.source_packet_generation()?;
 let roots=s.evidence.roots().map(str::to_owned).collect::<BTreeSet<_>>();
 if !s.evidence.source_packet_generation_current()||!super::super::evidence::packet_source_allowed(lease,generation,&s.source)||roots.iter().any(|r|!super::super::evidence::packet_source_allowed(lease,generation,r)){return None;}
 Some(json!({"actualOriginalOwnerSource":s.source,"actualOriginalOwnerTextSha256":asterion_store::persistence::hash(s.text.as_bytes()),"actualOriginalTextOriginOffset":s.source_text_origin_offset,"actualActiveSourcePacketLease":lease,"actualSourcePacketGeneration":generation,"actualReviewedSourceRoots":roots,"actualChildOriginalSourceSlicesOnly":true,"durableLearningOrExternalExecutionAuthorized":false}))
}
fn sequence_scope(s:&Interaction)->bool{registered_utterance(&s.source)||live_scope(s).is_some()}
fn child_scope_current(parent:&Interaction,child:&Interaction)->bool{
 if registered_utterance(&parent.source){return true;}
 let Some(scope)=live_scope(parent)else{return false;};
 child.evidence.source_packet_lease()==scope["actualActiveSourcePacketLease"].as_str()&&child.evidence.source_packet_generation()==scope["actualSourcePacketGeneration"].as_u64()&&
 child.evidence.source_packet_generation_current()&&scope["actualReviewedSourceRoots"]==json!(child.evidence.roots().map(str::to_owned).collect::<BTreeSet<_>>())
}
fn segments(source:&str)->Option<Vec<Span>>{
 let mut result=vec![];let mut pos=0;let mut quotes=Vec::<char>::new();let mut nesting=Vec::<char>::new();
 for (i,c) in source.char_indices(){
  if quotes.last()==Some(&c){quotes.pop();continue;}
  if let Some(close)=match c{'"'=>Some('"'),'“'=>Some('”'),'«'=>Some('»'),'„'=>Some('“'),'‘'=>Some('’'),'「'=>Some('」'),'『'=>Some('』'),_=>None}{quotes.push(close);continue;}
  if !quotes.is_empty(){continue;}
  if let Some(close)=match c{'('=>Some(')'), '['=>Some(']'),'{' =>Some('}'),_=>None}{nesting.push(close);continue;}
  if matches!(c,')'|']'|'}'){if nesting.pop()!=Some(c){return None;}continue;}
  if !nesting.is_empty()||!matches!(c,'.'|'?'|'!'|'。'|'？'|'！'){continue;}
  let end=i+c.len_utf8();if matches!(c,'.'|'?'|'!')&&source.get(end..)?.chars().next().is_some_and(|c|!c.is_whitespace()){continue;}
  let raw=source.get(pos..end)?;let text=raw.trim();let start=pos+raw.len()-raw.trim_start().len();if text.is_empty(){return None;}result.push(Span{start,end,text:text.into(),independent_question_arm:false});pos=end;
 }
 if !quotes.is_empty()||!nesting.is_empty(){return None;}
 let raw=source.get(pos..)?;let text=raw.trim();if !text.is_empty(){let start=pos+raw.len()-raw.trim_start().len();result.push(Span{start,end:start+text.len(),text:text.into(),independent_question_arm:false});}
 (result.len()>=2).then_some(result)
}
fn boundary_in_protected_scope(source:&str,end:usize)->bool{
 let Some(prefix)=source.get(..end)else{return true;};let mut quotes=Vec::<char>::new();let mut nesting=Vec::<char>::new();
 for c in prefix.chars(){if quotes.last()==Some(&c){quotes.pop();continue;}if let Some(close)=match c{'"'=>Some('"'),'“'=>Some('”'),'«'=>Some('»'),'„'=>Some('“'),'‘'=>Some('’'),'「'=>Some('」'),'『'=>Some('』'),_=>None}{quotes.push(close);continue;}if !quotes.is_empty(){continue;}
  if let Some(close)=match c{'('=>Some(')'), '['=>Some(']'),'{' =>Some('}'),_=>None}{nesting.push(close);}else if matches!(c,')'|']'|'}')&&nesting.pop()!=Some(c){return true;}}
 !quotes.is_empty()||!nesting.is_empty()
}
/// Consume the actual shared sentence-local native request contract. A
/// sentence span is only a source boundary; its semantic act must be
/// independently admitted by the same native child language pathway.
fn contract_segments(source:&str,contract:&Value)->Option<(Vec<Span>,Value)>{
 if contract["originalObjective"]!=source||contract["actualSourceDiscourseSegmentationProfile"]!="native-original-sentence-local-contract/3"||contract["originalSha256"]!=asterion_store::persistence::hash(source.as_bytes()){return None;}
 let rows=contract["actualOriginalRequestSentenceSegments"].as_array()?;let mut spans=Vec::new();let mut end=0;
 for row in rows{let a=row["byteSpan"][0].as_u64()?as usize;let b=row["byteSpan"][1].as_u64()?as usize;if a!=end||a>b{return None;}let raw=source.get(a..b)?;end=b;
  if row["kind"]=="sentence-hypothesis"&&raw.chars().any(|c|c.is_alphanumeric()){let text=raw.trim();let start=a+raw.find(text)?;spans.push(Span{start,end:start+text.len(),text:text.into(),independent_question_arm:false});}
  else if !raw.trim().is_empty(){return None;}
 }
 if end!=source.len()||spans.len()<2{return None;}
 // A learned boundary may merge punctuation used in an abbreviation.
 // Only exact original protected quote/bracket scope vetoes a split.
 if spans.iter().take(spans.len().saturating_sub(1)).any(|span|boundary_in_protected_scope(source,span.end)){return None;}
 let evidence=json!({"actualSharedOriginalSentenceLocalContract":contract,"actualNativeSentenceBoundaryModelRevision":contract["actualNativeSentenceBoundaryModelRevision"],"actualOriginalSentenceSpans":spans,"sourceDiscoursePlanBeforeSingleActRoutes":true,"allOriginalBytesPreserved":true,"childSemanticAdmissionStillRequired":true});
 Some((spans,evidence))
}
fn acquired_segments(source:&str,memory:u64,cancel:&AtomicBool)->Option<(Vec<Span>,Value)>{
 let boundary=control_language_structure::embedded_boundary::model(memory/4).ok()?;
 let rows=control_language_structure::boundary::segments(boundary,source,cancel).ok()?;let mut spans=vec![];let mut end=0;
 for row in &rows{let a=row["byteSpan"][0].as_u64()?as usize;let b=row["byteSpan"][1].as_u64()?as usize;let raw=source.get(a..b)?;if a!=end||row["originalText"]!=raw{return None;}end=b;
  if row["kind"]=="sentence-hypothesis"{let text=raw.trim();let start=a+raw.find(text)?;if !text.is_empty(){spans.push(Span{start,end:start+text.len(),text:text.into(),independent_question_arm:false});}}
  else if !raw.trim().is_empty(){return None;}
 }
 if end!=source.len()||spans.len()<2{return None;}
 Some((spans,json!({"acquiredBoundaryRevision":boundary.revision,"sourceSegments":rows,"allOriginalBytesPreserved":true})))
}
fn interrogative_graph_spans(source:&str,g:&Value,language:&str)->Option<(Vec<Span>,Value)>{
 let nodes=g["tokens"].as_array()?;
 let original=nodes.iter().map(|t|json!({"tokenId":t["id"],"predictedParent":t["head"],"dependentRole":t["relation"],"partOfSpeech":t["partOfSpeech"],"observedStructuralTag":t["tag"],"originalText":t["surface"],"originalSpan":t["byteSpan"]})).collect::<Vec<_>>();
 if let Some(focus)=control_language_structure::discourse::read_only_interrogative_arms(source,&original){
  let spans=focus["actualOriginalInterrogativeArms"].as_array()?.iter().map(|a|{let lo=a["actualOriginalArmSpan"][0].as_u64()?as usize;let hi=a["actualOriginalArmSpan"][1].as_u64()?as usize;let text=source.get(lo..hi)?;if a["actualExactOriginalArmText"]!=text{return None;}Some(Span{start:lo,end:hi,text:text.into(),independent_question_arm:true})}).collect::<Option<Vec<_>>>()?;
  if spans.len()>1{return Some((spans,json!({"actualReconciledOriginalInterrogativeArms":focus,"sourceDependencyGraph":g,"independentClauseValidationRequired":true,"originalSourcePreserved":true})));}}
 let connectors=nodes.iter().filter(|n|super::composed_scope::original_operator(language,n)==Some("all")).collect::<Vec<_>>();if connectors.is_empty(){return None;}
 let mut spans=vec![];let mut witnesses=vec![];let mut start=0;
 let bounds=connectors.iter().map(|n|Some((n["byteSpan"][0].as_u64()?as usize,n["byteSpan"][1].as_u64()?as usize))).collect::<Option<Vec<_>>>()?;
 for(a,b)in bounds.into_iter().chain(std::iter::once((source.len(),source.len()))){let raw=source.get(start..a)?;let text=raw.trim();let lo=start+raw.find(text)?;let hi=lo+text.len();start=b;
  let local=nodes.iter().filter(|n|n["byteSpan"][0].as_u64().is_some_and(|v|v>=lo as u64)&&n["byteSpan"][1].as_u64().is_some_and(|v|v<=hi as u64)).collect::<Vec<_>>();
  let wh=local.iter().filter(|n|n["tag"].as_str().is_some_and(|v|v.contains("PronType=Int")||v.contains("PronType=Rel"))&&matches!(n["partOfSpeech"].as_str(),Some("PRON"|"ADV"|"DET"))).collect::<Vec<_>>();
  if text.is_empty()||wh.len()!=1||!local.iter().any(|n|n["partOfSpeech"]=="VERB"){return None;}witnesses.push(json!({"sourceSpan":[lo,hi],"originalInterrogativeSpan":wh[0]["byteSpan"],"independentAnswerVariableScope":true}));spans.push(Span{start:lo,end:hi,text:text.into(),independent_question_arm:true});}
 (spans.len()>=2).then(||(spans,json!({"originalInterrogativeCoordinationWitnesses":witnesses,"sourceDependencyGraph":g,"independentClauseValidationRequired":true,"originalSourcePreserved":true})))
}
fn interrogative_coordination(source:&str,language:&str,memory:u64,cancel:&AtomicBool)->Option<(Vec<Span>,Value)>{
 if !source.trim_end().ends_with(['?','？']){return None;}let model=if language=="en"{control_language_structure::embedded::model(memory).ok()?}else{&control_language_structure::multilingual_pack::get(language,memory).ok().flatten()?.model};let graph=control_language_structure::analyze(model,source,memory,cancel).ok()?;
 // A whole-source graph already witnessing every independent WH arm and
 // conjunction supplies a boundary, not a semantic interpretation. Each
 // arm is still independently admitted and reasoned; avoid reparsing the
 // entire turn merely to reproduce those exact original boundaries.
 if let Some((spans,mut evidence))=interrogative_graph_spans(source,&graph,language){evidence["directSourceBoundaryFastPath"]=json!(true);return Some((spans,evidence));}
 let lattice=control_language_structure::joint_structure::analyze_hypotheses(model,source,6,8,memory/4,cancel).ok()?;let mut readings=BTreeMap::<String,(Vec<Span>,Value)>::new();for row in lattice["hypotheses"].as_array().into_iter().flatten(){if let Some((spans,witness))=interrogative_graph_spans(source,&row["graph"],language){readings.entry(json!(&spans).to_string()).or_insert((spans,witness));}}
 if readings.len()==1{return readings.into_values().next();}if !readings.is_empty(){return None;}
 // Wrong whole-turn POS/attachments must not erase a clear independently
 // interrogative arm. Use only actual top source tag alternatives over
 // exact original spans; the child must still establish its own meaning.
 let tags=lattice["tagLattice"].as_array()?;let plausible=|row:&Value,wanted:&dyn Fn(&str)->bool|row["tagAlternatives"].as_array().or_else(||row["coarseAlternatives"].as_array()).is_some_and(|v|v.iter().take(6).filter_map(|r|r["tag"].as_str()).any(wanted));
 let connectors=tags.iter().filter(|r|r["surface"].as_str().is_some_and(|v|super::composed_scope::original_operator(language,&json!({"surface":v,"partOfSpeech":"CCONJ","relation":"cc"}))==Some("all"))&&plausible(r,&|t|t.split('|').next()==Some("CCONJ"))).collect::<Vec<_>>();if connectors.is_empty(){return None;}
 let bounds=connectors.iter().map(|n|Some((n["sourceSpan"][0].as_u64()?as usize,n["sourceSpan"][1].as_u64()?as usize))).collect::<Option<Vec<_>>>()?;let mut start=0;let mut spans=vec![];let mut witnesses=vec![];
 for(a,b)in bounds.into_iter().chain(std::iter::once((source.len(),source.len()))){let raw=source.get(start..a)?;let text=raw.trim();let lo=start+raw.find(text)?;let hi=lo+text.len();start=b;let local=tags.iter().filter(|r|r["sourceSpan"][0].as_u64().is_some_and(|v|v>=lo as u64)&&r["sourceSpan"][1].as_u64().is_some_and(|v|v<=hi as u64)).collect::<Vec<_>>();let wh=local.iter().filter(|r|plausible(r,&|t|matches!(t.split('|').next(),Some("DET"|"PRON"|"ADV"))&&(t.contains("PronType=Int")||t.contains("PronType=Rel")))).collect::<Vec<_>>();if text.is_empty()||wh.len()!=1||!local.iter().any(|r|plausible(r,&|t|t.split('|').next()==Some("VERB"))){return None;}witnesses.push(json!({"sourceSpan":[lo,hi],"actualInterrogativeTagAlternatives":wh[0],"independentChildMeaningAdmissionRequired":true}));spans.push(Span{start:lo,end:hi,text:text.into(),independent_question_arm:true});}
 (spans.len()>=2).then(||(spans,json!({"actualSourceTagLatticeBoundaryWitnesses":witnesses,"sourceStructureAmbiguityRetained":true,"independentClauseValidationRequired":true,"originalSourcePreserved":true})))
}
fn allowed(act:&Value)->bool{
 matches!(act.as_str(),Some("assert"|"query"|"rule"|"count-query"|"alternative-query"|"counterfactual-query"|"topic-summary"|"pattern-discovery"|"concept-induction"|"source-social-act"|"communication-preference"|"owner-reported-state"|"judgment-comparison"|"goal-deliberation"|"creative-narrative"|"quantified-existence-attributed"|"semantic-long-form-synthesis"|"general-hypothesis-formation"|"scoped-quantified-query"|"source-context-review"|"source-conceptual-conversation"|"source-conversation-clarification"|"source-event-relation-query"|"source-context-comparison"|"source-modal-conversation"|"source-structural-analogy"|"source-owner-lexical-definition"|"source-knowledge-change-review"|"source-deferred-computational-objective"|"source-typed-role-query"|"source-grounded-document-explanation"|"source-meaning-invariant-query"|"source-proposition-discourse-query"|"source-composed-scope-query"|"source-composed-conditional-declaration"|"source-conditional-goal-assessment"|"formal-computation"|"translate"))
}
/// Authorized ordinary semantic phases, not just the first interpret
/// stage. Exact native explanations, hypothesis proof and source class
/// realization may already have advanced beyond interpretation before a
/// sentence becomes a child. Planning/external action transitions remain
/// outside this read-only conversational sequence.
fn ordinary_phase(c:&Interaction)->bool{matches!(c.phase.as_str(),"interpret"|"reason"|"verify"|"answer"|"answer-reviewed-source"|"typed-source-query-evaluate"|"source-owner-definition-evaluate"|"source-context-contrast"|"source-proposition-proof"|"source-revision-impact"|"source-composed-proof"|"source-structural-analogy"|"source-structural-analogy-inference"|"counterfactual"|"causal-evaluate"|"semantic-discourse-realize"|"multilingual-event-realize"|"native-source-morphological-realize"|"formulate"|"explain"|"formal"|"translate"|"realize"|"done"|"blocked")}
const ACQUISITION:&str="nativeConversationChildAcquisition";
fn acquisition_receipt(c:&Interaction,dispatch:&Value,stage:&str)->Value{json!({"actualOriginalSource":c.source,"actualOriginalTextSha256":asterion_store::persistence::hash(c.text.as_bytes()),"actualOriginalAbsoluteSourceSpan":[c.source_text_origin_offset,c.source_text_origin_offset.saturating_add(c.text.len()as u64)],"actualNativeSourceDispatch":dispatch,"stage":stage,"actualPriorSourceRoutesNotRepeated":true,"externalEffectsAuthorized":false})}
fn acquisition_stage(c:&Interaction)->Result<Option<String>,String>{let r=&c.discourse[ACQUISITION];if r.is_null(){return Ok(None);}let stage=r["stage"].as_str().filter(|v|matches!(*v,"native-parse"|"fallback")).ok_or("E_SCOPE: ordinary child acquisition stage")?;if c.phase!="parse-native"||!c.meaning.is_null()||r!=&acquisition_receipt(c,&r["actualNativeSourceDispatch"],stage){return Err("E_INTEGRITY: original conversation child acquisition scope changed".into());}Ok(Some(stage.into()))}
/// Use the actual resumable native parser rather than interpreting a
/// physical suspension as lack of meaning. The parser continuation belongs
/// to this exact original source span; no new content or authority enters.
fn native_child_parse(c:&mut Interaction,grant:&Value,cancel:&AtomicBool,dispatch:&Value)->Result<bool,String>{
 let mut request=json!({"model":c.model,"text":c.text,"grant":grant});if c.language!="auto"{request["language"]=json!(c.language);}if let Some(cp)=&c.pending{request["checkpoint"]=cp.clone();}
 let result=match language::parse(&request,cancel){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")||e.starts_with("E_CANCELLED")=>{c.phase="parse-native".into();let receipt=acquisition_receipt(c,dispatch,"native-parse");c.discourse[ACQUISITION]=receipt;c.blocker=json!({"kind":if e.starts_with("E_CANCELLED"){"interrupted"}else{"resource"},"detail":e,"actualOriginalChildAcquisitionRetained":true});return Ok(false);},Err(e)if !e.starts_with("E_LANGUAGE_CHECKPOINT")=>{c.pending=None;c.discourse.as_object_mut().map(|m|m.remove(ACQUISITION));c.interpretations=json!({"actualNativeParserFailure":e,"actualOriginalSourceRetained":true});return Ok(false);},Err(e)=>return Err(e)};
 let used=result["progress"]["grantWork"].as_u64().unwrap_or(0);experience(c,"language.native-sequence-grammar",used,None,Value::Null);
 if result["state"]=="suspended"{c.pending=result.get("checkpoint").filter(|v|!v.is_null()).cloned();c.phase="parse-native".into();let receipt=acquisition_receipt(c,dispatch,"native-parse");c.discourse[ACQUISITION]=receipt;c.blocker=json!({"kind":result["suspension"],"actualOriginalChildAcquisitionRetained":true,"detail":result["verificationDiagnostic"]});return Ok(false);}
 c.pending=None;c.blocker=Value::Null;c.discourse.as_object_mut().map(|m|m.remove(ACQUISITION));
 if result["state"]=="understood"&&result["interpretations"].as_array().is_some_and(|v|v.len()==1){let reading=&result["interpretations"][0];if allowed(&reading["meaning"]["act"])||matches!(reading["meaning"]["act"].as_str(),Some("goal"|"action"|"computation")){c.meaning=reading["meaning"].clone();c.interpretations=result["interpretations"].clone();if c.language=="auto"{if let Some(language)=reading["tree"]["nodes"].as_array().into_iter().flatten().find(|r|r["id"]==reading["tree"]["root"]).and_then(|r|r["features"]["language"].as_str()){c.language=language.into();}}c.phase="interpret".into();return Ok(true);}}
 else if result["state"]=="ambiguous"&&semantic_choice::offer_with_context(c,&result,grant,cancel)?{if c.meaning["act"]!="source-meaning-invariant-query"{c.meaning=json!({"act":"source-conversation-clarification","originalUtteranceSource":c.source,"originalReadingAmbiguous":true});}return Ok(true);}
 Ok(false)
}
fn defer_computational_goal(c:&mut Interaction,span:&Span)->bool{if !matches!(c.meaning["act"].as_str(),Some("goal"|"action"|"computation")){return false;}let original=c.meaning.clone();let language=c.language.clone();let text=match language.as_str(){"fr"=>format!("J’ai compris cet objectif distinct : « {} ». Je ne l’ai pas exécuté dans cette réponse.",span.text),"de"=>format!("Dieses separate Ziel habe ich erkannt: „{}“. Ich habe es nicht ausgeführt.",span.text),"ja"=>format!("別の目標として認識しました：「{}」。この応答では実行していません。",span.text),_=>format!("I identified a separate objective: “{}”. I haven't executed it as part of this conversational response.",span.text)};c.meaning=json!({"act":"source-deferred-computational-objective","originalAdmittedGoalMeaning":original,"originalOwnerSource":c.source,"originalUtteranceByteSpan":[span.start,span.end],"objectiveExecutionNotAuthorizedByConversationSequence":true,"externalEffectsAuthorized":false});c.answers=json!({"status":"deferred-objective-understood","actionExecuted":false,"originalObjectiveReceipt":original,"externalEffectsAuthorized":false});c.responses.push(json!({"text":text,"basis":"source-deferred-computational-objective"}));c.phase="done".into();c.pending=None;c.blocker=Value::Null;true}
fn source_language_context(s:&Interaction)->Value{
 let explicit=s.language.split(['-','_']).next().unwrap_or("");let record=&s.discourse["actualNativeCurrentRequestLanguageSelection"];let sha=asterion_store::persistence::hash(s.text.as_bytes());
 if matches!(explicit,"fr"|"de"|"ja"){return json!({"actualOriginalParentSource":s.source,"actualOriginalParentTextSha256":sha,"actualParentLanguageCandidate":explicit,"actualParentExplicitLanguage":true});}
 if record["actualOriginalRequestSource"]==s.source&&record["actualOriginalRequestSha256"]==sha&&matches!(record["actualCandidateSourceLanguage"].as_str(),Some("fr"|"de"|"ja"))&&record["actualNativeSourceLanguageEvidence"]["relativeSourceEvidenceQualified"]==true{
  return json!({"actualOriginalParentSource":s.source,"actualOriginalParentTextSha256":sha,"actualParentLanguageCandidate":record["actualCandidateSourceLanguage"],"actualParentNativeLanguageEvidence":record["actualNativeSourceLanguageEvidence"],"actualParentExplicitLanguage":false});
 }Value::Null
}
fn child(s:&Interaction,span:&Span,grant:&Value,cancel:&AtomicBool,language_context:&Value,measured:&mut u64)->Result<Option<Interaction>,String>{
 let q=json!({"text":span.text,"sourceId":s.source,"sourceTextOriginOffset":s.source_text_origin_offset.saturating_add(span.start as u64),"projectIntentContinuity":s.project_intent_continuity,"language":s.language,"model":s.model,"knowledge":s.knowledge,"discourse":s.discourse,"nativeLearning":s.learning,"selfModel":s.experiences,"operators":s.operators,"time":s.time,"objectiveAnalysisAuthorized":false});
 let mut c=open(&q,cancel)?;c.meaning_memory_grant=grant["memoryBytes"].as_u64().unwrap_or(64<<20);if language_context["actualOriginalParentSource"]==s.source&&language_context["actualOriginalParentTextSha256"]==asterion_store::persistence::hash(s.text.as_bytes()){c.discourse["actualParentSentenceLanguageContext"]=json!({"actualParentSourceContext":language_context,"actualChildOriginalSource":s.source,"actualChildSourceSpan":[c.source_text_origin_offset,c.source_text_origin_offset.saturating_add(c.text.len()as u64)],"actualChildTextSha256":asterion_store::persistence::hash(c.text.as_bytes()),"actualCandidateLanguageNotOwnerInstruction":true});}
 // Keep the original utterance's exact authorized source evidence, with
 // independent query cursors and no reacquisition or new authority.
 let Some(child_evidence)=s.evidence.conversational_child_scope()else{*measured=c.total_work;return Ok(None);};c.evidence=child_evidence;if let Some(pin)=s.input_bindings.get("reviewedSources"){c.input_bindings.insert("reviewedSources".into(),pin.clone());}
 if !child_scope_current(s,&c){*measured=c.total_work;return Ok(None);}
 if !registered_utterance(&s.source){
  let Some(scope)=live_scope(s)else{return Ok(None);};c.discourse["actualOriginalEphemeralParentConversationScope"]=json!({"actualParentSourceScope":scope,"actualChildOriginalSourceSpan":[span.start,span.end],"actualChildAbsoluteSourceSpan":[c.source_text_origin_offset,c.source_text_origin_offset.saturating_add(c.text.len()as u64)],"actualExactChildTextSha256":asterion_store::persistence::hash(c.text.as_bytes()),"actualNoSeparateOwnerTurnOrCapture":true,"externalEffectsAuthorized":false});
 }
 if span.independent_question_arm{
  let parent=&s.discourse["actualCurrentNativeIndependentQuestionArms"];
  if parent["actualOriginalParentSource"]==s.source&&parent["actualOriginalParentTextSha256"]==asterion_store::persistence::hash(s.text.as_bytes()){
   if let Some(arm)=parent["actualOriginalInterrogativeArms"].as_array().into_iter().flatten().find(|r|r["actualOriginalArmSpan"]==json!([span.start,span.end])&&r["actualExactOriginalArmText"]==span.text){
    let marker=&arm["actualOriginalInterrogativeToken"];
    if let Some((a,z))=marker["originalSpan"][0].as_u64().zip(marker["originalSpan"][1].as_u64()).and_then(|(a,z)|Some((usize::try_from(a).ok()?,usize::try_from(z).ok()?))).filter(|(a,z)|span.start<=*a&&*z<=span.end&&a<z){
     if s.text.get(a..z).is_some_and(|v|marker["originalText"]==v){
      c.discourse["actualInheritedSourceInterrogativeForce"]=json!({"actualOriginalParentSource":s.source,"actualOriginalParentTextSha256":parent["actualOriginalParentTextSha256"],"actualExactOriginalChildSha256":asterion_store::persistence::hash(c.text.as_bytes()),"actualOriginalAbsoluteChildOffset":c.source_text_origin_offset,"actualOriginalArmSourceSpan":[span.start,span.end],"actualOriginalLocalMarkerSpan":[a-span.start,z-span.start],"actualOriginalArmInterrogativeToken":marker,"actualOriginalArmFinitePredicateTokens":arm["actualOriginalFinitePredicateTokens"],"actualIndependentQuestionForceFromExactParent":true,"externalEffectsAuthorized":false});
     }
    }
   }
  }
 }
 let dispatch=discourse_plan::arm(&c,grant,cancel,span.independent_question_arm)?;
 if span.independent_question_arm{
  // Resolve source-bound prior objectives before attempting unrelated
  // open predicates. Independent modal/correction and exact proof routes
  // still validate their own meaning and preserve the ordinary fallback.
  let context=dispatch["tryContextFirst"]==true&&intent_context::resume(&mut c,grant,cancel)?;
  if !context&&!cross_context_correction::begin_continuation(&mut c,grant,cancel)?&&!composed_scope::begin(&mut c,grant,cancel)?&&!discourse_proposition_context::begin(&mut c,grant,cancel)?&&!source_revision_discourse::begin(&mut c,grant,cancel,true)?&&!modal_context::begin(&mut c,grant,cancel)?&&!event_reasoning::begin_scoped_question(&mut c,grant,cancel)?&&!foreign_roles::independent_question_arm(&mut c,grant,cancel)?&&!open_dialogue::independent_question_arm(&mut c,grant,cancel)?&&!super::super::document_question_dialogue::answer_scoped_question(&mut c,grant,cancel)?{
   // A specialized read did not understand the exact child. Continue
   // through the normal native parse/recovery path instead of discarding
   // the original question arm. No new effect/action admission follows.
   let acquired=native_child_parse(&mut c,grant,cancel,&dispatch)?;
   if acquisition_stage(&c)?.is_some(){*measured=c.total_work;return Ok(Some(c));}
   return finish_child_acquisition(c,span,grant,cancel,dispatch,acquired,0,measured);
  }
  if !cross_context_correction::admitted_continuation_pending(&c)&&(!allowed(&c.meaning["act"])||!ordinary_phase(&c)){*measured=c.total_work;return Ok(None);}c.interpretations=json!([{"meaning":c.meaning,"originalInterpretations":c.interpretations,"originalOwnerSource":s.source,"originalUtteranceByteSpan":[span.start,span.end],"requestLocalDiscoursePlan":dispatch,"externalEffectsAuthorized":false}]);*measured=c.total_work;return Ok(Some(c));
 }
 // Reuse all native independent language routes; no manual relation or
 // question answer is supplied to the child. Admission is checked before
 // any semantic state update or evaluation step.
 let selected=discourse_proposition_context::choose(&mut c,grant,cancel)?||conversation_graph::choose(&mut c)?||foreign_roles::choose_reference(&mut c,grant,cancel)?||intent_context::choose_resume(&mut c,grant,cancel)?||intent_context::choose_review(&mut c,grant,cancel)?||cross_context_correction_first(&mut c,grant,cancel)?||explanation_purpose_first(&mut c)?||semantic_choice::choose(&mut c,grant)?||open_dialogue::choose(&mut c,grant,cancel)?;
 let context_attempt=dispatch["tryContextFirst"]==true;let modal_attempt=dispatch["tryModalFirst"]==true;
 let prioritized=if selected{true}else if context_attempt{intent_context::resume(&mut c,grant,cancel)?}else if modal_attempt{modal_context::begin(&mut c,grant,cancel)?}else{false};
 let acquired=prioritized||composed_scope::begin(&mut c,grant,cancel)?||modal_context::predicative_foreign_first(&mut c,grant,cancel)?||conversation_graph::begin_foreign(&mut c,grant,cancel)?||japanese_case_first(&mut c,grant,cancel)?||source_lexeme_context::begin(&mut c,grant,cancel)?||pragmatic_first(&mut c,grant,cancel)?||foreign_first(&mut c,grant,cancel)?||narrative_first(&mut c,grant,cancel)?||goal_deliberation_first(&mut c,grant,cancel)?||source_revision_discourse::begin(&mut c,grant,cancel,false)?||!context_attempt&&intent_context::resume(&mut c,grant,cancel)?||discourse_proposition_context::begin(&mut c,grant,cancel)?||concept_context::begin(&mut c,grant,cancel)?||intent_context::review(&mut c,grant,cancel)?||author_adaptation_first(&mut c,grant,cancel)?||judgment_first(&mut c,grant,cancel)?||structural_analogy::begin(&mut c,grant,cancel)?||scenario_first(&mut c,grant,cancel)?||event_reasoning::begin(&mut c,grant,cancel)?||super::super::document_question_dialogue::answer(&mut c,grant,cancel,true)?||concept_induction_first(&mut c,grant,cancel)?||topic_first(&mut c,grant,cancel)?||pattern_first(&mut c)?||general_hypothesis_first(&mut c,grant,cancel)?||long_form_first(&mut c,grant,cancel)?||conversation_graph::begin(&mut c,grant,cancel)?||open_dialogue::scoped_query_first(&mut c,grant,cancel)?||!modal_attempt&&modal_context::begin(&mut c,grant,cancel)?||
  open_dialogue::rule_first(&mut c,grant,cancel)?||open_dialogue::structural_priority(&mut c,grant,cancel)?||
  open_dialogue::elliptical_query(&mut c)?;
 let mut acquired=acquired;
 if !acquired&&c.meaning.is_null(){let mut parse_grant=grant.clone();parse_grant["work"]=json!(grant["work"].as_u64().unwrap_or(10000).saturating_sub(c.total_work)/3);acquired=native_child_parse(&mut c,&parse_grant,cancel,&dispatch)?;if acquisition_stage(&c)?.is_some(){*measured=c.total_work;return Ok(Some(c));}}
 finish_child_acquisition(c,span,grant,cancel,dispatch,acquired,0,measured)
}
fn finish_child_acquisition(mut c:Interaction,span:&Span,grant:&Value,cancel:&AtomicBool,dispatch:Value,mut acquired:bool,work_before:u64,measured:&mut u64)->Result<Option<Interaction>,String>{
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let remaining=grant["work"].as_u64().unwrap_or(0).saturating_sub(c.total_work.saturating_sub(work_before));
 if !acquired&&c.meaning.is_null()&&remaining==0{let receipt=acquisition_receipt(&c,&dispatch,"fallback");c.discourse[ACQUISITION]=receipt;c.phase="parse-native".into();c.pending=None;c.blocker=json!({"kind":"renewable-work-grant","actualOriginalChildAcquisitionRetained":true});*measured=c.total_work.saturating_sub(work_before);return Ok(Some(c));}
 let mut local=grant.clone();local["work"]=json!(remaining);
 // The independently parsed original sentence has exhausted its native
 // grammar. Continue the existing semantic recovery, not an unrestricted
 // child objective/action dispatcher. Renewable resource failure preserves
 // the exact exhausted parser boundary rather than repeating it.
 let recovered=(||->Result<(),String>{
  if !acquired&&c.meaning.is_null(){acquired=interpret(&mut c,&local,cancel)?;}
  if !acquired&&c.meaning.is_null()&&super::original_grammar_permitted(&c,"en"){let model=match control_language_structure::embedded::model(memory){Ok(m)=>m,Err(e)=>return Err(e)};let graph=control_language_structure::analyze(model,&c.text,memory,cancel)?;let lattice=control_language_structure::joint_structure::analyze_hypotheses(model,&c.text,6,8,memory/4,cancel)?;let _=open_dialogue::recover_with_grant(&mut c,model,&graph,&lattice,memory,Some(&local),cancel)?;}
  if c.meaning.is_null()&&!cross_context_correction::admitted_continuation_pending(&c){let _=turn_synthesis::conceptual(&mut c,&local,cancel)?;}
  if c.meaning.is_null()&&!cross_context_correction::admitted_continuation_pending(&c){let _=social_act::recover(&mut c,&local,cancel)?;}
  Ok(())
 })();if let Err(e)=recovered{if (e.starts_with("E_RESOURCE")||e.starts_with("E_CANCELLED"))&&cross_context_correction::admitted_continuation_pending(&c){*measured=c.total_work.saturating_sub(work_before);return Ok(Some(c));}if (e.starts_with("E_RESOURCE")||e.starts_with("E_CANCELLED"))&&c.meaning.is_null(){c.phase="parse-native".into();c.pending=None;let receipt=acquisition_receipt(&c,&dispatch,"fallback");c.discourse[ACQUISITION]=receipt;c.blocker=json!({"kind":if e.starts_with("E_CANCELLED"){"interrupted"}else{"resource"},"detail":e,"actualExhaustedNativeParserBoundaryRetained":true});*measured=c.total_work.saturating_sub(work_before);return Ok(Some(c));}return Err(e);}
 c.discourse.as_object_mut().map(|m|m.remove(ACQUISITION));
 if !cross_context_correction::admitted_continuation_pending(&c)&&!goal_deliberation::adopt_semantic_goal(&mut c,&local,cancel)?{let _=defer_computational_goal(&mut c,span);}
 if !cross_context_correction::admitted_continuation_pending(&c)&&(!allowed(&c.meaning["act"])||!ordinary_phase(&c)){*measured=c.total_work.saturating_sub(work_before);return Ok(None);}
 c.interpretations=json!([{"meaning":c.meaning,"originalInterpretations":c.interpretations,"originalOwnerSource":c.source,"originalUtteranceByteSpan":[span.start,span.end],"actualAbsoluteOriginalUtteranceByteSpan":[c.source_text_origin_offset,c.source_text_origin_offset.saturating_add(c.text.len()as u64)],"requestLocalDiscoursePlan":dispatch,"externalEffectsAuthorized":false}]);*measured=c.total_work.saturating_sub(work_before);Ok(Some(c))
}
fn resume_child_acquisition(mut c:Interaction,span:&Span,grant:&Value,cancel:&AtomicBool,measured:&mut u64)->Result<Option<Interaction>,String>{c.meaning_memory_grant=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let stage=acquisition_stage(&c)?.ok_or("E_SCOPE: ordinary child acquisition continuation missing")?;let dispatch=c.discourse[ACQUISITION]["actualNativeSourceDispatch"].clone();let before=c.total_work;let acquired=if stage=="native-parse"{native_child_parse(&mut c,grant,cancel,&dispatch)?}else{c.discourse.as_object_mut().map(|m|m.remove(ACQUISITION));false};if acquisition_stage(&c)?.is_some(){*measured=c.total_work.saturating_sub(before);return Ok(Some(c));}finish_child_acquisition(c,span,grant,cancel,dispatch,acquired,before,measured)}
pub(super) fn begin(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{
 if !sequence_scope(s)||!s.meaning.is_null()||!matches!(s.language.as_str(),"en"|"auto"|"fr"|"de"|"ja"){return Ok(false);}
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let language=super::super::source_requested_operation::language_for_structure(s,grant)?;let cached=super::super::source_requested_operation::cached_current_contract(s).and_then(|contract|contract_segments(&s.text,contract));let (spans,boundary_evidence)=if let Some(planned)=cached{planned}else if let Some(spans)=segments(&s.text){(spans,json!({"explicitSourcePunctuationBoundary":true}))}else if let Some((spans,evidence))=interrogative_coordination(&s.text,&language,memory,cancel){(spans,evidence)}else if let Some((spans,evidence))=coordination::split(&s.text,&language,memory,cancel){(spans,evidence)}else if let Some((spans,evidence))=acquired_segments(&s.text,memory,cancel){(spans,evidence)}else{return Ok(false);};
 let arms=&boundary_evidence["actualReconciledOriginalInterrogativeArms"];
 if arms["actualOriginalInterrogativeArms"].is_array()&&arms["externalEffectsAuthorized"]==false{
  if s.discourse.is_null(){s.discourse=json!({});}
  s.discourse["actualCurrentNativeIndependentQuestionArms"]=json!({"actualOriginalParentSource":s.source,"actualOriginalParentTextSha256":asterion_store::persistence::hash(s.text.as_bytes()),"actualOriginalInterrogativeArms":arms["actualOriginalInterrogativeArms"],"actualCompleteOriginalMeaningNotInferred":true,"externalEffectsAuthorized":false});
 }
 if let Some(frame)=boundary_evidence["actualReconciledOriginalInterrogativeArms"]["actualOriginalPrefatoryDiscourseScope"].as_object(){let frame=Value::Object(frame.clone());if frame["externalEffectsAuthorized"]==false{if s.discourse.is_null(){s.discourse=json!({});}s.discourse["actualCurrentNativeReadOnlyTopicFrame"]=json!({"actualOriginalParentSource":s.source,"actualOriginalParentTextSha256":asterion_store::persistence::hash(s.text.as_bytes()),"actualOriginalParentText":s.text,"actualOriginalReadOnlyTopicFrame":frame,"actualTopicIsNotAWorldAssertion":true,"externalEffectsAuthorized":false});}}
 admit(s,grant,cancel,spans,boundary_evidence)
}
/// The early sentence-local path admits an actual ordinary multi-sentence
/// conversational turn, including declarative context and corrections
/// preceding a question. Independent directives and computational
/// objectives remain on whole-objective admission paths. Source scope is
/// retained for every sentence even if one is not understood.
/// A source nominal framing phrase can govern a following finite statement
/// across a visible colon. Preserve the framing and all original bytes,
/// but use the independently scoped finite predicate's speech force when
/// deciding whether this is an ordinary conversational turn.
fn framed_finite_root<'a>(span:&Span,contract:&'a Value)->Option<&'a Value>{
 let tokens=contract["sourceTokens"].as_array()?;
 let local=tokens.iter().filter(|t|t["originalSpan"][0].as_u64().is_some_and(|a|a>=span.start as u64)&&t["originalSpan"][1].as_u64().is_some_and(|b|b<=span.end as u64)).collect::<Vec<_>>();
 let colons=local.iter().filter(|t|t["originalText"]==":"||t["originalText"]=="：").collect::<Vec<_>>();let [colon]=colons.as_slice()else{return None;};let cut=colon["originalSpan"][1].as_u64()?;
 if local.iter().filter(|t|t["originalSpan"][1].as_u64().is_some_and(|z|z<cut)).any(|t|matches!(t["partOfSpeech"].as_str(),Some("VERB"|"AUX"))&&t["observedStructuralTag"].as_str().is_some_and(|v|v.contains("VerbForm=Fin")||v.contains("Mood=Imp"))){return None;}
 let roots=contract["candidateObligations"].as_array()?.iter().filter(|r|r["predicateSpan"][0].as_u64().is_some_and(|a|a>=cut)&&r["predicateSpan"][1].as_u64().is_some_and(|z|z<=span.end as u64)&&r["directiveMorphology"]==false&&r["negativeDirectiveSignal"]==false&&local.iter().any(|t|t["tokenId"]==r["clauseId"]&&t["partOfSpeech"]=="VERB"&&t["observedStructuralTag"].as_str().is_some_and(|v|v.contains("Mood=Ind")||v.contains("VerbForm=Fin")&&v.contains("Tense=")))&&r["originalArgumentRoles"].as_array().into_iter().flatten().any(|a|a["role"].as_str().is_some_and(|v|v.starts_with("nsubj")||v=="subject"))).collect::<Vec<_>>();
 let [root]=roots.as_slice()else{return None;};Some(*root)
}
pub(super) fn begin_planned(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{
 if !sequence_scope(s)||!s.meaning.is_null()||!matches!(s.language.as_str(),"en"|"auto"|"fr"|"de"|"ja")||s.discourse["clarification"].is_object(){return Ok(false);}
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let explicit=segments(&s.text);
 let contract=if let Some(cached)=super::super::source_requested_operation::cached_current_contract(s){cached.clone()}
 else{if explicit.is_none(){return Ok(false);}let language=super::super::source_requested_operation::language_for_structure(s,grant)?;let model=if language=="en"{match control_language_structure::embedded::model(memory){Ok(m)=>m,Err(e)if e.starts_with("E_RESOURCE")=>return Ok(false),Err(e)=>return Err(e)}}else{match control_language_structure::multilingual_pack::get(&language,memory){Ok(Some(p))=>&p.model,Ok(None)=>return Ok(false),Err(e)if e.starts_with("E_RESOURCE")=>return Ok(false),Err(e)=>return Err(e)}};super::super::source_requested_operation::request_contract(s,model,memory,cancel)?};
 let planned=contract_segments(&s.text,&contract);let learned_boundaries=planned.is_some();let (spans,boundary_evidence)=if let Some(pair)=planned{pair}else{let Some(spans)=explicit else{return Ok(false);};if !spans.iter().all(|span|span.text.ends_with(['?','？'])){return Ok(false);}let evidence=json!({"explicitSourcePunctuationBoundary":true,"allOriginalSentenceScopesExplicitlyInterrogative":true});(spans,evidence)};
 let question=|span:&Span|span.text.ends_with(['?','？'])||contract["sourceTokens"].as_array().into_iter().flatten().any(|r|r["originalSpan"][0].as_u64().is_some_and(|a|a>=span.start as u64)&&r["originalSpan"][1].as_u64().is_some_and(|b|b<=span.end as u64)&&r["observedStructuralTag"].as_str().is_some_and(|v|v.contains("PronType=Int")||v.contains("Mood=Int"))&&(r["predictedParent"]==0||contract["candidateObligations"].as_array().into_iter().flatten().any(|o|(o["predictedParent"]==0||o["parentRelation"]=="root")&&r["predictedParent"]==o["clauseId"])));
 let mut independently_scoped=spans.iter().filter(|span|question(span)).count();if independently_scoped==0&&!learned_boundaries{return Ok(false);}
 let roots=contract["candidateObligations"].as_array().into_iter().flatten().filter(|r|r["predictedParent"]==0||r["parentRelation"]=="root").collect::<Vec<_>>();
 for span in spans.iter().filter(|span|!question(span)){
  let local=roots.iter().filter(|r|r["predicateSpan"][0].as_u64().is_some_and(|a|a>=span.start as u64)&&r["predicateSpan"][1].as_u64().is_some_and(|b|b<=span.end as u64)).collect::<Vec<_>>();
  // A fragment may be a genuine social/reporting move or an unresolved
  // source span. It cannot confer imperative/whole-objective authority.
  // Retain it beside independently scoped sentences only if its actual
  // native lexical roles do not indicate an omitted verbal directive.
  if local.is_empty(){let tokens=contract["sourceTokens"].as_array().into_iter().flatten().filter(|t|t["originalSpan"][0].as_u64().is_some_and(|a|a>=span.start as u64)&&t["originalSpan"][1].as_u64().is_some_and(|b|b<=span.end as u64)).collect::<Vec<_>>();if tokens.is_empty()||tokens.iter().any(|t|matches!(t["partOfSpeech"].as_str(),Some("VERB"|"AUX"))||t["observedStructuralTag"].as_str().is_some_and(|v|v.contains("Mood=Imp"))){return Ok(false);}continue;}
  let [original_root]=local.as_slice()else{return Ok(false);};let root=if contract["sourceTokens"].as_array().into_iter().flatten().find(|t|t["tokenId"]==original_root["clauseId"]).is_some_and(|t|matches!(t["partOfSpeech"].as_str(),Some("NOUN"|"PROPN"|"ADJ"))){framed_finite_root(span,&contract).unwrap_or(*original_root)}else{*original_root};if root["directiveMorphology"]==true||root["negativeDirectiveSignal"]==true{return Ok(false);}let lexical_root=contract["sourceTokens"].as_array().into_iter().flatten().find(|t|t["tokenId"]==root["clauseId"]);let explicit_subject=root["originalArgumentRoles"].as_array().into_iter().flatten().any(|r|r["role"].as_str().is_some_and(|v|v.starts_with("nsubj")||v=="subject"));let native_indicative=lexical_root.is_some_and(|t|t["observedStructuralTag"].as_str().is_some_and(|v|v.contains("Mood=Ind")||v.contains("Tense=")&&v.contains("VerbForm=Fin")));if !explicit_subject&&!native_indicative{return Ok(false);}independently_scoped+=1;
  // Noninterrogative addressed directives are possible whole objectives,
  // not automatically sequential owner assertions.
  let addressed=root["originalArgumentRoles"].as_array().into_iter().flatten().filter(|r|r["role"].as_str().is_some_and(|v|v.starts_with("nsubj")||v=="subject")).any(|r|contract["sourceTokens"].as_array().into_iter().flatten().any(|t|t["originalSpan"]==r["originalSpan"]&&t["observedStructuralTag"].as_str().is_some_and(|v|v.contains("Person=2"))));
  if addressed{return Ok(false);}let embedded_addressed=root["originalArgumentRoles"].as_array().into_iter().flatten().filter(|r|matches!(r["role"].as_str(),Some("obj"|"iobj"|"obl"))).any(|r|contract["sourceTokens"].as_array().into_iter().flatten().any(|t|t["originalSpan"]==r["originalSpan"]&&t["observedStructuralTag"].as_str().is_some_and(|v|v.contains("Person=2"))))&&contract["candidateObligations"].as_array().into_iter().flatten().any(|r|r["predictedParent"]==root["clauseId"]&&matches!(r["parentRelation"].as_str(),Some("xcomp"|"ccomp")));if embedded_addressed{return Ok(false);}
 }
 if independently_scoped==0{return Ok(false);}
 let cursor=Cursor{spans,position:0,child:None,results:vec![],source:s.source.clone(),language_context:source_language_context(s),live_scope:live_scope(s).unwrap_or(Value::Null)};let required=crate::cognition::workspace::serialized_extent(s)?.saturating_add(crate::cognition::workspace::serialized_extent(&cursor)?).saturating_mul(8);if required>memory{s.blocker=json!({"kind":"memory","minimumMemoryBytes":required});return Ok(true);}
 s.meaning=json!({"act":"conversation-sequence","composition":SCHEMA,"clauseCount":cursor.spans.len(),"originalUtteranceSource":s.source,"actualSentenceLocalConversationPlan":true,"externalEffectsAuthorized":false});
 s.interpretations=json!([{"meaning":s.meaning,"originalSentenceSpans":cursor.spans,"sourceBoundaryEvidence":boundary_evidence,"sequentialDiscourseComposition":true,"actualOriginalScopeForceNotInferredFromOtherSentences":true}]);s.pending=Some(encode(&cursor)?);s.phase="conversation-sequence".into();s.blocker=Value::Null;Ok(true)
}
fn admit(s:&mut Interaction,grant:&Value,cancel:&AtomicBool,spans:Vec<Span>,boundary_evidence:Value)->Result<bool,String>{
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);
 let held=crate::cognition::workspace::serialized_extent(s)?.saturating_mul(8);
 if held>=memory{return Ok(false);}
 let mut child_grant=grant.clone();child_grant["memoryBytes"]=json!(memory-held);
 let mut first=None;let mut results=vec![];let mut position=0;let mut actual_work=0u64;let language_context=source_language_context(s);
 // An independently understood later inquiry is not discarded merely
 // because the opening source sentence was unclear. Keep that gap exact.
 for span in &spans{if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: native conversation sequence admission".into());}let remaining=grant["work"].as_u64().unwrap_or(0).saturating_sub(actual_work);if remaining==0{break;}child_grant["work"]=json!(remaining);let mut spent=0;let candidate=child(s,span,&child_grant,cancel,&language_context,&mut spent)?;actual_work=actual_work.saturating_add(spent.max(1));
  if let Some(c)=candidate{if position>0&&acquisition_stage(&c)?.is_none()&&!matches!(c.meaning["act"].as_str(),Some("query"|"count-query"|"alternative-query"|"source-conceptual-conversation"|"source-context-review"|"source-context-comparison"|"source-event-relation-query"|"source-social-act"|"communication-preference"|"owner-reported-state"|"source-conversation-clarification"|"source-knowledge-change-review"|"source-modal-conversation"|"source-deferred-computational-objective"|"source-typed-role-query"|"source-grounded-document-explanation"|"source-meaning-invariant-query"|"source-proposition-discourse-query"|"source-composed-scope-query")){experience(s,"language.conversation-sequence-admission",actual_work.max(1),None,Value::Null);return Ok(false);}first=Some(c);break;}
  results.push(json!({"originalText":span.text,"sourceSpan":[span.start,span.end],"answered":false,"state":"unresolved","externalEffectsAuthorized":false}));position+=1;
 }
 let Some(first)=first else{if actual_work>0{experience(s,"language.conversation-sequence-admission",actual_work,None,Value::Null);}return Ok(false);};
 let acquiring=acquisition_stage(&first)?.is_some();let force_compatible=!incompatible_inherited_question(&spans[position],&first);let child_blocker=first.blocker.clone();let cursor=Cursor{spans,position,child:Some(seal(&first)?),results,source:s.source.clone(),language_context,live_scope:live_scope(s).unwrap_or(Value::Null)};
 s.meaning=json!({"act":"conversation-sequence","composition":SCHEMA,"clauseCount":cursor.spans.len(),"originalUtteranceSource":s.source,"externalEffectsAuthorized":false});
 s.interpretations=json!([{"meaning":s.meaning,"originalSentenceSpans":cursor.spans,"sourceBoundaryEvidence":boundary_evidence,"sequentialDiscourseComposition":true}]);
 s.pending=Some(encode(&cursor)?);s.phase="conversation-sequence".into();s.blocker=child_blocker;
 experience(s,"language.conversation-sequence-admission",actual_work.max(1),(!acquiring).then_some(force_compatible),Value::Null);Ok(true)
}
fn merge_context(s:&mut Interaction,result:&Value)->Result<(),String>{
 let context=&result["context"];
 let knowledge=decode::<ReasonState>(&context["knowledge"],"conversation child owned context")?;knowledge.validate_resume()?;
 if context["modelRevision"]!=s.model["revision"]{return Err("E_REVISION: conversation child language model changed without a transferable source revision".into());}
 let learning=decode(&context["nativeLearning"],"conversation child native learning")?;
 let experiences=decode::<BTreeMap<String,CapabilityExperience>>(&context["selfModel"],"conversation child capability observations")?;
 for (name,child) in experiences{
  let retained=s.experiences.entry(name).or_default();
  if child.invocations>retained.invocations{retained.last_gap=child.last_gap;}
  retained.invocations=retained.invocations.max(child.invocations);retained.work=retained.work.max(child.work);
  retained.resolved=retained.resolved.max(child.resolved);retained.unresolved=retained.unresolved.max(child.unresolved);
  retained.dependencies.extend(child.dependencies);
 }
 if !registered_utterance(&s.source){
  if live_scope(s).is_none()||result["grounding"]["utteranceSource"]!=s.source||result["grounding"]["worldEffectsExecuted"]!=false{return Err("E_SCOPE: ephemeral conversation child authority changed".into());}
 }
 s.knowledge=knowledge;s.discourse=context["discourse"].clone();
 // A volatile clause may enrich the same lease's next interpretation,
 // but cannot replace durable native learning or active model state.
 if registered_utterance(&s.source){s.learning=learning;}else if let Some(record)=s.discourse.as_object_mut(){record.remove("actualOriginalEphemeralParentConversationScope");}
 Ok(())
}
fn finish(s:&mut Interaction,cursor:Cursor,grant:&Value,cancel:&AtomicBool)->Result<(),String>{
 let all=cursor.results.iter().all(|r|r["answered"]==true);
 let(text,plan)=response_plan::compose(s,&cursor.results,grant,cancel)?;
 if plan["actualJointRouteSearchContinuationPending"]==true{s.answers=json!({"status":"conversation-sequence-joint-source-reasoning-pending","actualAlreadyDerivedChildAnswerCount":cursor.results.len(),"actualAlreadyDerivedChildAnswers":cursor.results.iter().map(|r|json!({"sourceSpan":r["sourceSpan"],"answer":r["answer"],"answered":r["answered"]})).collect::<Vec<_>>(),"allIndependentClausesEvaluated":true,"actualWholeTurnSemanticSubgoalPlan":plan["actualWholeTurnSemanticSubgoalPlan"],"externalEffectsAuthorized":false});s.blocker=plan["actualWholeTurnSemanticSubgoalPlan"]["actualNativeJointRouteSearch"]["actualJointRouteSearchBlocker"].clone();if s.blocker.is_null(){s.blocker=json!({"kind":"renewable-work-grant"});}s.pending=Some(encode(&cursor)?);return Ok(());}
 if let Some(language)=plan["speechPresentation"]["homogeneousLanguage"].as_str(){s.language=language.into();}
 s.responses.push(json!({"text":text,"basis":"native-independent-dialogue-turn-realization"}));
 s.answers=json!({"status":"conversation-sequence-complete","clauses":cursor.results,"allAnswered":all,"clauseCount":cursor.spans.len(),"sequentialContextRetained":true,"coherentTurnRealization":plan,"externalEffectsAuthorized":false});
 s.meaning["sequentialContextRetained"]=json!(true);s.phase="done".into();s.pending=None;s.blocker=Value::Null;Ok(())
}
fn incompatible_inherited_question(span:&Span,child:&Interaction)->bool{
 if !span.independent_question_arm{return false;}
 match child.meaning["act"].as_str(){
  Some("assert"|"rule"|"source-composed-conditional-declaration"|"source-owner-lexical-definition"|"owner-reported-state"|"communication-preference")=>true,
  Some("source-modal-conversation")=>child.meaning["modalReading"]["originalQuestion"]!=true,
  _=>false
 }
}
pub(super) fn advance(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<(),String>{
 let mut cursor=decode::<Cursor>(s.pending.as_ref().ok_or("E_STATE: conversation sequence checkpoint")?,"conversation sequence cursor")?;
 if !sequence_scope(s)||cursor.live_scope!=live_scope(s).unwrap_or(Value::Null)||cursor.source!=s.source||cursor.position>cursor.spans.len()||cursor.results.len()!=cursor.position||cursor.spans.iter().any(|span|s.text.get(span.start..span.end)!=Some(span.text.as_str())){return Err("E_INTEGRITY: original conversation sequence source changed".into());}
 if cursor.position==cursor.spans.len(){return finish(s,cursor,grant,cancel);}
 let span=&cursor.spans[cursor.position];
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let held=crate::cognition::workspace::serialized_extent(s)?.saturating_mul(8);
 if held>=memory{s.blocker=json!({"kind":"memory","minimumMemoryBytes":held.saturating_add(1)});return Ok(());}
 let mut child_grant=grant.clone();child_grant["memoryBytes"]=json!(memory-held);
 if cursor.child.is_none(){
  let mut spent=0;let acquired=child(s,span,&child_grant,cancel,&cursor.language_context,&mut spent)?;
  if let Some(child)=acquired{
   let acquiring=acquisition_stage(&child)?.is_some();let force_compatible=!incompatible_inherited_question(span,&child);experience(s,"language.conversation-sequence-clause",spent.max(1),(!acquiring).then_some(force_compatible),Value::Null);s.blocker=child.blocker.clone();cursor.child=Some(seal(&child)?);
   s.pending=Some(encode(&cursor)?);return Ok(());
  }else{
   cursor.results.push(json!({"originalText":span.text,"sourceSpan":[span.start,span.end],"answered":false,"state":"unresolved","externalEffectsAuthorized":false}));cursor.position+=1;
   s.pending=Some(encode(&cursor)?);s.blocker=Value::Null;experience(s,"language.conversation-sequence-clause",spent.max(1),Some(false),Value::Null);return Ok(());
  }
 }
 let cp=cursor.child.as_ref().ok_or("E_STATE: conversation child checkpoint")?;
 let child_state=open(&json!({"checkpoint":cp}),cancel)?;
 if !child_scope_current(s,&child_state)||child_state.source!=s.source||child_state.text!=span.text||child_state.source_text_origin_offset!=s.source_text_origin_offset.saturating_add(span.start as u64){return Err("E_INTEGRITY: original conversation child source scope changed".into());}
 if acquisition_stage(&child_state)?.is_some(){let mut spent=0;match resume_child_acquisition(child_state,span,&child_grant,cancel,&mut spent)?{Some(next)=>{experience(s,"language.native-conversation-child-acquisition",spent.max(1),None,Value::Null);s.blocker=next.blocker.clone();cursor.child=Some(seal(&next)?);s.pending=Some(encode(&cursor)?);return Ok(());},None=>{cursor.results.push(json!({"originalText":span.text,"sourceSpan":[span.start,span.end],"answered":false,"state":"unresolved","actualOriginalNativeAcquisitionCompleted":true,"externalEffectsAuthorized":false}));cursor.position+=1;cursor.child=None;s.pending=Some(encode(&cursor)?);s.blocker=Value::Null;experience(s,"language.native-conversation-child-acquisition",spent.max(1),Some(false),Value::Null);return Ok(());}}}
 if !allowed(&child_state.meaning["act"])&&!cross_context_correction::admitted_continuation_pending(&child_state){return Err("E_INTEGRITY: inadmissible conversation child".into());}
 if incompatible_inherited_question(span,&child_state){
  // A fallback grammar cannot turn an independently identified source
  // question into an asserted world proposition or modal statement.
  // Never evaluate or merge the child's incompatible interpretation.
  cursor.results.push(json!({"originalText":span.text,"sourceSpan":[span.start,span.end],"answered":false,"state":"unresolved","meaning":{"act":"source-conversation-clarification","actualOriginalQuestionForceRetained":true,"actualRejectedIncompatibleAssertionPreserved":child_state.meaning},"answer":"I couldn't resolve this part of your question from the available context.","actualNoChildAssertionExecutedOrMerged":true,"externalEffectsAuthorized":false}));
  cursor.position+=1;cursor.child=None;s.pending=Some(encode(&cursor)?);s.blocker=Value::Null;experience(s,"language.inherited-question-force-preservation",1,Some(false),Value::Null);return Ok(());
 }
 let result=super::super::execute_cancelable(&json!({"checkpoint":cp,"grant":child_grant}),cancel)?;
 let used=result["progress"]["workThisGrant"].as_u64().unwrap_or(0);
 experience(s,"language.conversation-sequence-evaluation",used.max(1),None,Value::Null);
 if matches!(result["state"].as_str(),Some("suspended"|"in_progress")){
  cursor.child=Some(result["checkpoint"].clone());s.pending=Some(encode(&cursor)?);s.blocker=result["blocked"].clone();
  if s.blocker.is_null(){s.blocker=json!({"kind":"renewable-work-grant"});}return Ok(());
 }
 if !registered_utterance(&s.source)&&live_scope(s).as_ref()!=Some(&cursor.live_scope){return Err("E_STALE: foreground conversational source retired".into());}
 let accepted=allowed(&result["meaning"]["act"])&&result["state"]!="awaiting-action"&&(registered_utterance(&s.source)||result["grounding"]["worldEffectsExecuted"]==false&&result["grounding"]["utteranceSource"]==s.source);
 let factual_admitted=matches!(result["meaning"]["act"].as_str(),Some("assert"|"rule"|"source-composed-conditional-declaration"))&&(result["answers"]["closureComplete"]==true||result["answers"]["status"]=="attributed-rule-retained"||result["answers"]["status"]=="source-conditional-declaration-retained"&&result["answers"]["actualConditionalSourceMeaningRetained"]==true);
 let clarification_only=accepted&&result["state"]=="blocked"&&result["meaning"]["act"]=="source-conversation-clarification"&&result["context"]["knowledge"]["revision"]==s.knowledge.revision;
 if accepted&&(result["state"]=="answered"||factual_admitted||clarification_only){merge_context(s,&result)?;}
 let actual_rule_scope_pin=discourse_purpose::proof_context_pin(s)?;
 cursor.results.push(json!({"originalText":span.text,"sourceSpan":[span.start,span.end],"actualAnswerSourceRuleScopePin":actual_rule_scope_pin,"meaning":result["meaning"],"answer":result["answer"],"answerReceipt":result["answers"],"answerTime":child_state.time,"answerKnowledgeRevision":result["context"]["knowledge"]["revision"],"answerLanguage":result["responseLanguage"].as_str().unwrap_or(&child_state.language),"answered":accepted&&result["state"]=="answered"&&result["meaning"]["act"]!="source-deferred-computational-objective","state":result["state"],"externalEffectsAuthorized":false}));
 cursor.position+=1;cursor.child=None;s.pending=Some(encode(&cursor)?);s.blocker=Value::Null;
 if cursor.position==cursor.spans.len(){finish(s,cursor,grant,cancel)?;}Ok(())
}

#[path="interaction_sequence/proof_synthesis.rs"] mod proof_synthesis;

pub(super) fn compose_evaluated_scopes(s:&mut Interaction,rows:&[Value],grant:&Value,c:&AtomicBool)->Result<(String,Value),String>{response_plan::compose(s,rows,grant,c)}

#[path="interaction_sequence/revision_synthesis.rs"] mod revision_synthesis;
