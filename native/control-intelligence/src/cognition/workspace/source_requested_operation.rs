//! Shared request act admission. Lexical concepts inside an explanation,
//! noun phrase, quoted source or hypothetical premise can contextualize the
//! ordinary meaning, but do not by themselves request a specialized action.
use super::*;
const FIELD:&str="actualNativeRequestedOperationContract";
fn pin(text:&str)->String{asterion_store::persistence::hash(text.as_bytes())}
fn value_pin(value:&Value)->Result<String,String>{
 use sha2::{Digest,Sha256};
 struct Sink(Sha256);impl std::io::Write for Sink{fn write(&mut self,bytes:&[u8])->std::io::Result<usize>{self.0.update(bytes);Ok(bytes.len())}fn flush(&mut self)->std::io::Result<()>{Ok(())}}
 let mut sink=Sink(Sha256::new());serde_json::to_writer(&mut sink,value).map_err(|e|e.to_string())?;Ok(format!("{:x}",sink.0.finalize()))
}
const FAILED_CONTRACT:&str="actualNativeRequestedOperationUnresolvedAcquisition";

/// A terminal exact JSON object/array is original literal source data. Keep
/// the entire owner request, and acquire its preceding natural-language
/// meaning separately from the literal payload. Decoding the literal does
/// not confer action, registration, publication, or connector authority.
pub(super) fn structured_literal_tail(text:&str)->Option<(usize,Value)>{crate::cognition::goal_workflow_discovery::original_structured_literal_tail(text)}
pub(super) fn linguistic_source_text(text:&str)->&str{structured_literal_tail(text).and_then(|(at,_)|text.get(..at)).unwrap_or(text)}
pub(super) fn structured_literal_receipt(text:&str)->Option<Value>{let(at,value)=structured_literal_tail(text)?;let end=text.trim_end().len();let raw=text.get(at..end)?;Some(json!({"schema":"asterion.control.original-structured-literal-source/1","actualOriginalObjectiveSha256":pin(text),"actualOriginalNaturalLanguageSpan":[0,at],"actualOriginalNaturalLanguageSha256":pin(text.get(..at)?),"actualOriginalLiteralSpan":[at,end],"actualOriginalLiteralSha256":pin(raw),"actualLiteralValueKind":if value.is_object(){"object"}else{"array"},"actualLiteralIsNotAnIndependentNaturalLanguageDirective":true,"externalEffectsAuthorized":false}))}
/// Rebind an independently acquired linguistic-prefix contract to the exact
/// whole original objective with its separate immutable structured operand.
/// The literal is evidence/data, never an omitted linguistic clause.
pub(super) fn bind_structured_source_contract(text:&str,contract:&mut Value)->Result<(),String>{
 let Some(receipt)=structured_literal_receipt(text)else{return Ok(());};
 if !contract.is_object(){return Ok(());}
 let full=pin(text);let prefix=pin(linguistic_source_text(text));
 if contract["originalObjective"]==text&&contract["originalSha256"]==full&&contract["actualOriginalStructuredLiteralSource"]==receipt{return Ok(());}
 if contract["originalSha256"]!=prefix||contract["originalObjective"]!=linguistic_source_text(text){return Err("E_INTEGRITY: original linguistic prefix or structured source contract changed".into());}
 contract["actualOriginalLinguisticPrefixSha256"]=json!(prefix);contract["originalObjective"]=json!(text);contract["originalSha256"]=json!(full);contract["actualOriginalStructuredLiteralSource"]=receipt;contract["actualFullLinguisticScopeNotClaimedByPrefix"]=json!(true);Ok(())
}
pub(super) fn primary_scope(o:&Value,rows:&[Value])->bool{
 let mut current=o;let mut seen=BTreeSet::new();
 loop{
  if current["predictedParent"].as_u64()==Some(0)||current["parentRelation"]=="root"{return true;}
  if !matches!(current["parentRelation"].as_str(),Some("conj"|"parataxis")){return false;}
  let Some(p)=current["predictedParent"].as_u64()else{return false;};if !seen.insert(p){return false;}
  let Some(parent)=rows.iter().find(|r|r["clauseId"].as_u64()==Some(p)&&r["sentence"]==o["sentence"])else{return false;};current=parent;
 }
}
const LANGUAGE:&str="actualNativeCurrentRequestLanguageSelection";
/// One independently source-attested language candidate per exact request.
/// Explicit owner language is preserved; only a qualified long/clear
/// native identification changes the candidate for structural retrieval.
/// This is not a translation or an asserted owner choice.
pub(super) fn language_for_structure(s:&mut Interaction,grant:&Value)->Result<String,String>{
 let explicit=s.language.split(['-','_']).next().unwrap_or("").to_owned();if matches!(explicit.as_str(),"fr"|"de"|"ja"){return Ok(explicit);}
 if !matches!(explicit.as_str(),"en"|"auto"){return Ok(explicit);}
 let sha=pin(&s.text);let cached=&s.discourse[LANGUAGE];let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);
 if cached["actualOriginalRequestSha256"]==sha&&cached["actualOriginalRequestSource"]==s.source&&
    (cached["actualLanguageEvidenceAcquisitionDeferred"]!=true||cached["actualLanguageEvidenceMemoryGrant"].as_u64().is_some_and(|n|n>=memory/4)){if let Some(language)=cached["actualCandidateSourceLanguage"].as_str(){return Ok(language.to_owned());}}
 let(evidence,deferred)=match control_language_structure::language_id_runtime::identify(linguistic_source_text(&s.text),memory/4){Ok(v)=>(v,false),Err(e)if e.starts_with("E_RESOURCE")=>(Value::Null,true),Err(e)=>return Err(e)};
 let language=evidence["bestCandidate"].as_str().filter(|v|matches!(*v,"fr"|"de"|"ja")&&evidence["relativeSourceEvidenceQualified"]==true&&evidence["sourceEvidenceQualified"]==true&&!matches!(evidence["sourceCalibrationLengthClass"].as_str(),Some("short"|"very-short"))).unwrap_or("en").to_owned();
 if !s.discourse.is_object(){s.discourse=json!({});}s.discourse[LANGUAGE]=json!({"actualOriginalRequestSha256":sha,"actualOriginalRequestSource":s.source,"actualCandidateSourceLanguage":language,"actualNativeSourceLanguageEvidence":evidence,"actualLanguageEvidenceAcquisitionDeferred":deferred,"actualLanguageEvidenceMemoryGrant":memory/4,"actualOwnerLanguageChoiceInferred":false});Ok(language)
}
const PRAGMATIC_PROFILE:&str="native-source-pragmatic-composition/4";
fn current_pragmatic_profile(contract:&Value)->bool{
 contract["actualSourceDiscourseSegmentationProfile"]=="native-original-sentence-local-contract/3"&&
 contract["actualSourcePragmaticCompositionProfile"]==PRAGMATIC_PROFILE&&
 contract["actualSourceAdaptiveAlternativeCoverageProfile"]=="native-source-adaptive-structural-alternatives/1"
}
fn reusable_pragmatic_profile(contract:&Value,memory:u64)->bool{
 current_pragmatic_profile(contract)&&(!contract["actualPragmaticDemandAcquisitionDeferred"].is_object()||
   contract["actualPragmaticDemandAcquisitionGrantBytes"].as_u64().is_some_and(|previous|previous>=memory/2))&&
   (!contract["structuralAlternativeCoverage"]["unexaminedSourceSpans"].as_array().is_some_and(|v|!v.is_empty())||
    contract["actualStructuralAlternativeAcquisitionGrantBytes"].as_u64().is_some_and(|previous|previous>=memory))
}
fn cached_contract(s:&Interaction,revision:&str,memory:u64)->Option<Value>{
 let previous=&s.discourse[FIELD];let valid=previous["actualOriginalRequestSha256"]==pin(&s.text)&&previous["actualOriginalSource"]==s.source&&previous["actualNativeStructureRevision"]==revision&&value_pin(&previous["actualOriginalRequestContract"]).is_ok_and(|v|previous["actualOriginalRequestContractSha256"]==v);
 (valid&&reusable_pragmatic_profile(&previous["actualOriginalRequestContract"],memory)).then(||previous["actualOriginalRequestContract"].clone())
}
/// Existing exact current-source contract only; this read does not run
/// structural acquisition or confer operation/act authority.
pub(super) fn cached_current_contract(s:&Interaction)->Option<&Value>{
 let row=&s.discourse[FIELD];let contract=&row["actualOriginalRequestContract"];if row["actualOriginalRequestSha256"]==pin(&s.text)&&row["actualOriginalSource"]==s.source&&row["actualNativeStructureRevision"].is_string()&&current_pragmatic_profile(contract)&&value_pin(contract).is_ok_and(|v|row["actualOriginalRequestContractSha256"]==v){Some(contract)}else{None}
}
/// Admit the deeper analyst's exact common contract, so ordinary, document
/// and subsequent reasoning paths do not rebuild identical source scope.
pub(super) fn retain_analyzed_request_contract(s:&mut Interaction,revision:&str,contract:&Value){
 if contract["originalObjective"]==s.text&&contract["originalSha256"]==pin(&s.text)&&contract["sourceStructureRevision"]==revision&&current_pragmatic_profile(contract){
  store_contract(s,revision,contract);
 }
}
pub(super) fn cached_contract_for_current_grant(s:&Interaction,memory:u64)->Option<&Value>{
 cached_current_contract(s).filter(|contract|reusable_pragmatic_profile(contract,memory))
}
fn store_contract(s:&mut Interaction,revision:&str,contract:&Value){
 if !s.discourse.is_object(){s.discourse=json!({});}let Ok(hash)=value_pin(contract)else{return;};s.discourse[FIELD]=json!({"actualOriginalRequestSha256":pin(&s.text),"actualOriginalSource":s.source,"actualNativeStructureRevision":revision,"actualOriginalRequestContractSha256":hash,"actualOriginalRequestContract":contract});if let Some(o)=s.discourse.as_object_mut(){o.remove(FAILED_CONTRACT);}
}
/// Share the same exact native structural acquisition between terminal
/// operation selection, ordinary source obligation interpretation and
/// original-document retrieval. Cache identity always includes source
/// bytes and native source-language structure revision.
pub(super) fn request_contract(s:&mut Interaction,model:&control_language_structure::StructureModel,memory:u64,c:&AtomicBool)->Result<Value,String>{
 if let Some(contract)=cached_contract(s,&model.revision,memory){return Ok(contract);}
 if c.load(Ordering::Acquire){return Err("E_CANCELLED: native original source structure".into());}
 // The ordinary executive independently selected this model and source.
 // Reuse an exact completed source-observer structural pass only when its
 // foreground invocation, source bytes, lease and model revision coincide.
 if s.source.starts_with("transient:")&&s.source_text_origin_offset==0{
  if let Some(lease)=s.evidence.source_packet_lease(){
   if let Some(contract)=super::super::source_live_observation_demand::retained_contract(lease,&s.id,&s.source,&s.text,model,memory).filter(|v|reusable_pragmatic_profile(v,memory)){
    store_contract(s,&model.revision,&contract);
    if s.discourse[FIELD].is_object(){s.discourse[FIELD]["actualForegroundExactSourceObserverStructuralContractReused"]=json!(true);}
    if s.answers.is_object(){s.answers["actualExactForegroundSourceStructureReused"]=json!({"actualOriginalSource":s.source,"actualStructureRevision":model.revision,"actualExistingSourceObserverContractRevalidated":true,"independentCurrentMeaningOrExternalAuthorityEstablished":false});}
    return Ok(contract);
   }
  }
 }
 let source_sha=pin(&s.text);let prior=&s.discourse[FAILED_CONTRACT];
 // An unsuccessful structural acquisition is itself an exact shared
 // result for the current model/source/grant; a second specialist cannot
 // improve it by repeating the same computation. A new source or model,
 // or a greater physical grant, reopens the original acquisition.
 if prior["actualSourcePragmaticCompositionProfile"]==PRAGMATIC_PROFILE&&prior["actualOriginalRequestSha256"]==source_sha&&prior["actualOriginalSource"]==s.source&&prior["actualNativeStructureRevision"]==model.revision&&prior["actualAttemptedMemoryGrant"].as_u64().is_some_and(|n|n>=memory){return Ok(Value::Null);}
 let(mut contract,gap)=match control_language_structure::discourse::original_request_contract(model,linguistic_source_text(&s.text),memory,c){Ok(v)=>(v,None),Err(e)if e.starts_with("E_CANCELLED")=>return Err(e),Err(e)=>(Value::Null,Some(e))};
 bind_structured_source_contract(&s.text,&mut contract)?;
 if contract.is_null(){
    if !s.discourse.is_object(){s.discourse=json!({});}s.discourse[FAILED_CONTRACT]=json!({"actualSourcePragmaticCompositionProfile":PRAGMATIC_PROFILE,"actualOriginalRequestSha256":source_sha,"actualOriginalSource":s.source,"actualNativeStructureRevision":model.revision,"actualAttemptedMemoryGrant":memory,"actualNativeAcquisitionGap":gap,"actualOriginalStructureEstablished":false,"actualRenewableAcquisition":true});return Ok(Value::Null);
 }
 store_contract(s,&model.revision,&contract);Ok(contract)
}
pub(super) fn retain_document_request_contract(s:&mut Interaction,plan:&Value){
 if plan["originalQuestionSha256"]!=pin(&s.text){return;}let Some(revision)=plan["sourceStructureRevision"].as_str()else{return;};let contract=&plan["actualOriginalRequestContract"];
 if contract["originalObjective"]!=s.text||!current_pragmatic_profile(contract)||!contract["sourceTokens"].as_array().is_some_and(|tokens|tokens.iter().all(|t|t["originalSpan"][0].as_u64().zip(t["originalSpan"][1].as_u64()).and_then(|(a,b)|s.text.get(a as usize..b as usize)).is_some_and(|v|t["originalText"]==v))){return;}
 // The public focused acquisition result is accepted only from the actual
 // native document reader after its original source identity is validated.
 store_contract(s,revision,contract);
}
/// Share the *acquired* connective / operator meaning with the actual
/// native event and conditional reasoners. Existing direct source identity
/// is reused instead of repeatedly rebuilding lexical models. Alternative
/// grammar hypotheses may inherit only an identical original marker and
/// its complete local modifier witnesses, never the older clause binding.
pub(super) fn semantic_scope_for_graph(s:&Interaction,model:&control_language_structure::StructureModel,graph:&Value,offset:u64,memory:u64,acquire_if_missing:bool,c:&AtomicBool)->Result<Value,String>{
 let linguistic=linguistic_source_text(&s.text);let scoped=if graph["originalSha256"]==pin(linguistic){linguistic}else{&s.text};
 let mut local=control_language_structure::conceptual_roles::structural_scope(model,graph,scoped,offset)?;
 let acquired=cached_current_contract(s).into_iter().flat_map(|contract|std::iter::once(&contract["originalStructuralScopeGraph"]).chain(contract["actualAlternativeOriginalStructuralScopeGraphs"].as_array().into_iter().flatten().map(|row|&row["actualProjectedOriginalScopeGraph"]))).filter(|scope|
     scope["schema"]=="asterion.control.original-scoped-role-graph/1"&&scope["sourceStructureRevision"]==model.revision&&
     scope["originalSourceSha256"]==local["originalSourceSha256"]&&scope["originalSourceOffset"].as_u64()==Some(offset)&&
     scope["actualScopedPragmaticDemandGraph"]["actualOriginalSourceSha256"]==scope["originalSourceSha256"]&&scope["externalEffectsAuthorized"]==false).min_by_key(|scope|if scope["originalSourceTokens"]==local["originalSourceTokens"]{0}else{1});
 if let Some(acquired)=acquired{
   if acquired["originalSourceTokens"]==local["originalSourceTokens"]{return Ok(acquired.clone());}
   let mut original=BTreeMap::<u64,Vec<&Value>>::new();
   for row in acquired["scopeEdges"].as_array().into_iter().flatten().flat_map(|edge|edge["originalOperatorMarkers"].as_array().into_iter().flatten()){
      if let Some(id)=row["originalMarker"]["tokenId"].as_u64(){original.entry(id).or_default().push(row);}
   }
   let rebind=|row:&mut Value|{
      let Some(id)=row["originalMarker"]["tokenId"].as_u64()else{return;};
      let Some(candidates)=original.get(&id)else{return;};
      let matching=candidates.iter().copied().filter(|old|old["originalMarker"]==row["originalMarker"]&&old["originalMarkerModifiers"]==row["originalMarkerModifiers"]&&old["actualCompositionalSourceOperatorReading"].is_object()).collect::<Vec<_>>();
      if matching.is_empty()||matching.iter().any(|m|m["candidateOperatorMeanings"]!=matching[0]["candidateOperatorMeanings"]||m["actualCompositionalSourceOperatorReading"]!=matching[0]["actualCompositionalSourceOperatorReading"]){return;}
      let selected=matching[0];
      row["candidateOperatorMeanings"]=selected["candidateOperatorMeanings"].clone();
      row["actualCompositionalSourceOperatorReading"]=selected["actualCompositionalSourceOperatorReading"].clone();
      row["actualOriginalUncomposedMarkerAlternatives"]=selected["actualOriginalUncomposedMarkerAlternatives"].clone();
      row["actualOperatorMeaningReusedWithoutPreviousClauseAttachment"]=json!(true);
   };
   for edge in local["scopeEdges"].as_array_mut().into_iter().flatten(){for row in edge["originalOperatorMarkers"].as_array_mut().into_iter().flatten(){rebind(row);}}
   for clause in local["clauses"].as_array_mut().into_iter().flatten(){for row in clause["originalClauseMarkers"].as_array_mut().into_iter().flatten(){rebind(row);}}
   let missing=local["scopeEdges"].as_array().into_iter().flatten().flat_map(|edge|edge["originalOperatorMarkers"].as_array().into_iter().flatten()).any(|row|!row["actualCompositionalSourceOperatorReading"].is_object());
   if !acquire_if_missing||!missing{return Ok(local);}
 }
 // Only direct evidence-bearing clauses can justify extra lexical
 // computation; unqualified alternatives stay source hypotheses.
 if acquire_if_missing&&local["scopeEdges"].as_array().is_some_and(|edges|edges.iter().any(|edge|edge["originalOperatorMarkers"].as_array().is_some_and(|m|!m.is_empty()))){
   match control_language_structure::conceptual_roles::interpret_structural_scope(model,graph,scoped,offset,memory,c){
      Ok(scope) if scope["originalSourceSha256"]==local["originalSourceSha256"]&&scope["sourceStructureRevision"]==model.revision&&scope["originalSourceOffset"].as_u64()==Some(offset)=>return Ok(scope),
      Ok(_)=>return Err("E_INTEGRITY: native connective scope changed original source".into()),
      Err(error) if error.starts_with("E_CANCELLED")||error.starts_with("E_INTEGRITY")=>return Err(error),
      Err(_)=>{}
   }
 }
 Ok(local)
}
const OPERATION_FRONTIERS:&str="actualNativeOriginalOperationGroundingFrontiers";
/// These exact native acquisition states are renewable only in the
/// current Interaction checkpoint, not historical conversation memory.
pub(super) fn ephemeral_current_acquisition_field(field:&str)->bool{
 matches!(field,FIELD|FAILED_CONTRACT|LANGUAGE|OPERATION_FRONTIERS|super::source_activity_lifecycle_context::CURRENT)
}
pub(super) fn retire_completed_frontiers(s:&mut Interaction){
 if let Some(fields)=s.discourse.as_object_mut(){fields.remove(OPERATION_FRONTIERS);}
}

thread_local!{static ACTIVE_OPERATION_OWNER:std::cell::Cell<Option<&'static str>>=const{std::cell::Cell::new(None)};}
pub(super) struct OperationOwnerScope(Option<&'static str>);
pub(super) fn operation_owner_scope(owner:&'static str)->OperationOwnerScope{
 OperationOwnerScope(ACTIVE_OPERATION_OWNER.with(|cell|cell.replace(Some(owner))))
}
impl Drop for OperationOwnerScope{fn drop(&mut self){ACTIVE_OPERATION_OWNER.with(|cell|cell.set(self.0));}}
/// A producer's exact lexical/conceptual acquisition cursor is part of
/// its native source continuation. Other strategies remain available.
pub(super) fn grounding_cursor_identity(s:&Interaction,owner:&str)->Result<Option<String>,String>{
 let store=&s.discourse[OPERATION_FRONTIERS];
 if store["schema"]!="asterion.control.source-operation-frontiers/2"||store["actualOriginalSource"]!=s.source{return Ok(None);}
 let current_pin=pin(&s.text);
 let rows=store["frontiers"].as_object().into_iter().flatten().filter(|(_,r)|
    r["actualOriginalRequestSha256"]==current_pin&&r["actualOriginalSourceOffset"]==s.source_text_origin_offset&&
    r["actualOwnerMechanisms"].as_array().is_some_and(|v|v.iter().any(|x|x==owner))&&r["checkpoint"].is_object())
    .map(|(key,r)|json!([key,r["checkpoint"]["digest"],r["totalWork"]])).collect::<Vec<_>>();
 if rows.is_empty(){Ok(None)}else{Ok(Some(value_pin(&json!(rows))?))}
}
/// Resume the actual native original role/concept search rather than
/// repeatedly restarting it. Exact source, contract, operation ontology
/// and model revision bind every cursor. Completed source acquisitions
/// serve subsequent mechanisms without another lexical traversal.
fn acquire_original_operations(s:&mut Interaction,model:&control_language_structure::StructureModel,contract:&Value,ontology:&Value,grant:&Value,c:&AtomicBool)->Result<Value,String>{
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20)/2;
 let work=grant["work"].as_u64().unwrap_or(4096)/3;
 let contract_pin=value_pin(contract)?;
 let key=value_pin(&json!([s.source,s.source_text_origin_offset,model.revision,pin(&s.text),contract_pin,value_pin(ontology)?]))?;
 let source_hash=pin(&s.text);let owner=ACTIVE_OPERATION_OWNER.with(std::cell::Cell::get);
 if !s.discourse.is_object(){s.discourse=json!({});}
 let exact={let existing=&s.discourse[OPERATION_FRONTIERS];
    existing["schema"]=="asterion.control.source-operation-frontiers/2"&&existing["actualOriginalSource"]==s.source&&existing["frontiers"].is_object()};
 if !exact{s.discourse[OPERATION_FRONTIERS]=json!({"schema":"asterion.control.source-operation-frontiers/2","actualOriginalSource":s.source,"frontiers":{}});}
 // A temporary independent or compound clause has its own source span.
 // Switching between them must not discard an unchanged parent's
 // acquired mechanism. Invalidate only the exact current scope whose
 // source contract/model actually changed.
 let offset=s.source_text_origin_offset;
 if let Some(entries)=s.discourse[OPERATION_FRONTIERS]["frontiers"].as_object_mut(){
    entries.retain(|_,r|r["actualOriginalRequestSha256"]!=source_hash||r["actualOriginalSourceOffset"]!=offset||
       r["actualOriginalSelectedContractDigest"]==contract_pin&&r["actualNativeStructureRevision"]==model.revision);
 }
 let old_extent=super::json_wire_extent(&s.discourse[OPERATION_FRONTIERS]).saturating_mul(4);
 let mut owners;
 let mut result={
    // Borrow the prior checkpoint directly during native validation and
    // acquisition. Copying an entire ledger on each ordinary interaction
    // would spend more memory than the source computation itself.
    let previous=&s.discourse[OPERATION_FRONTIERS]["frontiers"][&key];
    if previous["complete"]==true{
       return Ok(json!({"complete":true,"actualNativeOperationReadings":previous["actualNativeOperationReadings"],"actualExactOriginalOperationGroundingReused":true}));
    }
    if previous["blocker"]["kind"]=="memory"&&previous["attemptMemoryBytes"].as_u64().is_some_and(|v|v>=memory){
       let summary=json!({"complete":false,"actualNativeOperationReadings":previous["actualNativeOperationReadings"],"actualExactOriginalOperationGroundingDeferred":true});
       s.blocker=json!({"kind":"memory-grant","detail":previous["blocker"],"minimumMemoryBytes":previous["blocker"]["minimumMemoryBytes"],"actualSourceMechanismPhysicalRefusal":true});
       return Ok(summary);
    }
    owners=previous["actualOwnerMechanisms"].as_array().cloned().unwrap_or_default();
    let checkpoint=previous.get("checkpoint").filter(|v|v.is_object());
    match control_language_structure::operation_grounding::acquire(model,&s.text,contract,ontology,checkpoint,work,memory,c){
       Ok(v)=>v,Err(e)if e.starts_with("E_CANCELLED")=>return Err(e),
       Err(e)if checkpoint.is_some()&&(e.starts_with("E_INTEGRITY")||e.starts_with("E_REVISION")||e.starts_with("E_CHECKPOINT"))=>return Err(e),
       Err(e)if e.starts_with("E_RESOURCE")=>{s.blocker=json!({"kind":"memory-grant","detail":e,"actualSourceMechanismPhysicalRefusal":true});return Ok(Value::Null);},
       Err(_)=>Value::Null,
    }
 };
 let used=result["actualWorkThisGrant"].as_u64().unwrap_or(0);
 if used>work{return Err("E_INVARIANT: native owner operation grounding exceeded physical work".into());}
 s.total_work=s.total_work.saturating_add(used);
 if result.is_null(){return Ok(result);}
 let complete=result["complete"]==true;
 let blocker=result["blocker"].clone();
 if let Some(owner)=owner{if !owners.iter().any(|v|v==owner){owners.push(json!(owner));}}
 // The returned native checkpoint is moved into the renewable state;
 // the immediate source selector only needs the original role receipts.
 let checkpoint=result["checkpoint"].take();
 let retained=json!({"complete":complete,"actualNativeOperationReadings":result["actualNativeOperationReadings"],
   "actualOriginalRequestSha256":source_hash,"actualOriginalSourceOffset":offset,"actualOriginalSelectedContractDigest":contract_pin,"actualNativeStructureRevision":model.revision,
   "checkpoint":checkpoint,"blocker":blocker,"totalWork":result["totalWork"],"attemptMemoryBytes":memory,
   "actualOwnerMechanisms":owners,"actualOriginalScopeAcquiredWithoutEffectAuthority":true});
 // Physical state budget; discard completed caches before abandoning
 // active independent operation acquisitions. The original owner meaning
 // remains available even if a single large frontier cannot fit.
 let reserved=super::interaction_admission_extent(s)?.saturating_mul(4).saturating_sub(old_extent);
 let capacity=grant["memoryBytes"].as_u64().unwrap_or(64<<20).saturating_sub(reserved).min(memory);
 let extent=super::json_wire_extent(&retained).saturating_mul(4);
 let entries=s.discourse[OPERATION_FRONTIERS]["frontiers"].as_object_mut().ok_or("E_INTEGRITY: original operation frontier map")?;
 let previous=entries.remove(&key).unwrap_or(Value::Null);
 let mut occupied=entries.values().map(super::json_wire_extent).fold(0u64,u64::saturating_add).saturating_mul(4);
 while occupied.saturating_add(extent)>capacity{
    let Some(evict)=entries.iter().find(|(_,v)|v["complete"]==true).map(|(k,_)|k.clone())else{break;};
    if let Some(row)=entries.remove(&evict){occupied=occupied.saturating_sub(super::json_wire_extent(&row).saturating_mul(4));}
 }
 let stored=occupied.saturating_add(extent)<=capacity;
 if stored{entries.insert(key,retained);}
 else if previous["checkpoint"].is_object()&&occupied.saturating_add(super::json_wire_extent(&previous).saturating_mul(4))<=capacity{
    entries.insert(key,previous); // keep the recoverable earlier valid cursor
 }
 if !complete{
    if c.load(Ordering::Acquire)||blocker["kind"]=="interrupted"{return Err("E_CANCELLED: native original operation grounding".into());}
    if blocker["kind"]=="memory"||!stored{
      s.blocker=json!({"kind":"memory-grant","detail":blocker,"minimumMemoryBytes":blocker["minimumMemoryBytes"].as_u64().unwrap_or(0).max(if stored{0}else{reserved.saturating_add(occupied).saturating_add(extent)}),
         "actualNativeGroundingCursorRetained":stored,"actualSourceMechanismPhysicalRefusal":true});
    }else{
      s.blocker=json!({"kind":"renewable-work-grant","detail":blocker,"actualNativeGroundingCursorRetained":true,"actualSourceMechanismPhysicalRefusal":true});
    }
 }
 Ok(result)
}
/// Reopen original dependency content rather than converting every
/// recognized predicate into an independent action. The acquired graph is
/// evidence about how the original requested outcome is constrained.
fn attached_content(contract:&Value,clause:&Value)->Vec<Value>{
 let rows=contract["candidateObligations"].as_array().map(Vec::as_slice).unwrap_or(&[]);
 let graph=&contract["originalStructuralScopeGraph"];
 let Some(root)=clause.as_u64()else{return vec![];};let by_id=rows.iter().filter_map(|r|Some((r["clauseId"].as_u64()?,r))).collect::<BTreeMap<_,_>>();
 let mut edges=BTreeMap::<u64,Vec<&Value>>::new();for edge in graph["scopeEdges"].as_array().into_iter().flatten(){if let Some(parent)=edge["parentClauseTokenId"].as_u64(){edges.entry(parent).or_default().push(edge);}}
 let mut seen=BTreeSet::from([root]);let mut frontier=vec![root];let mut out=vec![];
 while let Some(parent)=frontier.pop(){for edge in edges.get(&parent).into_iter().flatten(){
    let Some(child)=edge["childClauseTokenId"].as_u64()else{continue;};let Some(row)=by_id.get(&child).copied()else{continue;};
    if matches!(edge["actualPredictedAttachment"].as_str(),Some("conj"|"parataxis"))&&primary_scope(row,rows){continue;}
    if !seen.insert(child){continue;}frontier.push(child);
    out.push(json!({"actualOriginalDependentClause":row,"actualOriginalScopeAttachment":edge,
        "actualOriginalDependentContentMustRemainInMeaning":true,"actualIndependentOperationNotInferred":true,"actualSemanticRelationNotYetEstablished":true,"effectAuthorityGranted":false}));
 }}
 out
}
/// A question about the purpose, method, timing or capability of a
/// computation is not the same objective as performing that computation.
/// Only the exact same independent primary scope may make that distinction;
/// embedded “how/why” in a requested report is its content instead.
fn operation_purpose_demands(contract:&Value,clause:&Value)->Vec<Value>{
 let graph=&contract["originalStructuralScopeGraph"]["actualScopedPragmaticDemandGraph"];
 if graph["actualOriginalSharedRequestForceReconciled"]!=true||graph["actualOriginalSourceSha256"].as_str().is_none_or(|pin|Some(pin)!=control_language_structure::discourse::original_linguistic_scope_digest(contract))||graph["externalEffectsAuthorized"]!=false{return vec![];}
 graph["actualExactIndependentDemandOccurrences"].as_array().into_iter().flatten().filter(|row|{
    if row["actualNearestOriginalClauseTokenId"]!=*clause||row["actualIndependentOwnerRequestForceCandidate"]!=true{return false;}
    let Some(families)=row["actualDemandMeaningAlternatives"]["candidateSemanticOperatorFamilies"].as_array().filter(|v|!v.is_empty())else{return false;};
    families.iter().all(|v|matches!(v.as_str(),Some("demand-intended-purpose"|"demand-reported-explanation"|"demand-method-or-manner"|
        "demand-capability"|"demand-capability-or-method-scope"|"demand-authority-or-permitted-scope"|"demand-duration"|"demand-frequency"|"demand-temporal-relation")))
 }).cloned().collect()
}
pub(super) fn operation_is_explanatory_inquiry(scope:&Value)->bool{
 scope["actualOriginalOperationPurposeInquiries"].as_array().is_some_and(|v|!v.is_empty())&&scope["actualOriginalExecutionNotImpliedByPurposeInquiry"]==true
}
pub(super) fn select(s:&mut Interaction,model:&control_language_structure::StructureModel,ontology:&Value,grant:&Value,c:&AtomicBool)->Result<Value,String>{
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let contract=request_contract(s,model,memory,c)?;
 if contract.is_null(){return Ok(Value::Null);}
 let rows=contract["candidateObligations"].as_array().map(Vec::as_slice).unwrap_or(&[]);
 let forces=rows.iter().map(|row|control_language_structure::discourse::original_clause_request_force(&contract,row)).filter(|r|r["actualPrimaryClauseRoot"].is_number()||r["actualOriginalControlledOwnerOutcome"].is_object()).collect::<Vec<_>>();
 let primary_requests=forces.iter().filter(|r|r["actualPositiveOriginalRequestForceCandidate"]==true).map(|r|r["actualOriginalClauseId"].clone()).collect::<Vec<_>>();
 let constraints=rows.iter().filter(|o|o["negativeDirectiveSignal"]==true).map(|row|json!({"actualOriginalConstraint":row,"actualPrimaryConstraint":primary_scope(row,rows),"actualConstraintMustBePreserved":true,"actualConstraintNotIndependentExecution":true})).collect::<Vec<_>>();
 let primary_constraint=constraints.iter().any(|r|r["actualPrimaryConstraint"]==true);
 if primary_requests.is_empty(){return Ok(json!({"actualOriginalRequestContract":contract,"actualQualifiedRequestedOperationScopes":[],"actualOtherPrimaryRequestedOperationPresent":false,"actualOtherPrimaryDirectivePresent":primary_constraint,
    "actualRemainingOriginalRequestedOperationObligations":[],"actualOriginalConstraintObligations":constraints,"actualOriginalRequestForceWitnesses":forces,"actualEntireOriginalRequestGrounded":false,"actualOriginalOperationGroundingComplete":false,"effectAuthorityGranted":false}));}
 // Only the exact source fields consumed by native operation grounding
 // enter the computational checkpoint identity. A larger lexical grant
 // or a new diagnostic receipt cannot invalidate an unchanged role
 // program. The complete original objective contract is retained below.
 let mut selected_contract=json!({"schema":contract["schema"],"originalObjective":contract["originalObjective"],
    "originalSha256":contract["originalSha256"],"sourceStructureRevision":contract["sourceStructureRevision"],
    "sourceTokens":contract["sourceTokens"],"actualOriginalScopedQuantityCandidates":contract["actualOriginalScopedQuantityCandidates"]});
 // Ground negative source obligations using the same actual acquired
 // native operation vocabulary, but retain them as constraints, never
 // as action candidates. Positive operation identity alone cannot
 // establish what the owner explicitly excluded.
 let mut operation_scopes=rows.iter().filter(|o|primary_requests.contains(&o["clauseId"])).collect::<Vec<_>>();
 operation_scopes.extend(rows.iter().filter(|o|o["negativeDirectiveSignal"]==true));
 selected_contract["candidateObligations"]=json!(operation_scopes);
 let acquired=acquire_original_operations(s,model,&selected_contract,ontology,grant,c)?;
 let mut candidates=vec![];let mut negative_scopes=vec![];
 for r in acquired["actualNativeOperationReadings"].as_array().into_iter().flatten(){
  let negative=r["actualOriginalNegativeDirective"]==true;
  if !negative&&!primary_requests.contains(&r["originalClauseId"]){continue;}
  let Some(id)=r["uniquePredicateOperationReading"].as_str().or_else(||r["actualUniqueJointSourceScopeCandidate"].as_str())else{continue;};
  let Some(candidate)=r["candidateOperations"].as_array().into_iter().flatten().find(|x|x["operationId"]==id)else{continue;};
  let declaration=ontology.as_array().into_iter().flatten().find(|x|x["operationId"]==id);
  let required=declaration.and_then(|d|d["requiresOriginalArgumentRole"].as_bool()).unwrap_or(true);
  let witnesses=candidate["originalAcquiredRoleWitnesses"].as_array().map(Vec::as_slice).unwrap_or(&[]);
  let exact=|w:&Value|w["sharedOriginalLexicalConceptIds"].as_array().is_some_and(|a|!a.is_empty())&&w["actualOriginalRoleAttachment"]!="competing-original-structural-role-head";
  let predicate=witnesses.iter().any(|w|w["actualSourceRole"]=="predicate"&&exact(w));
  let object=witnesses.iter().any(|w|w["actualSourceRole"].as_str().is_some_and(|role|role!="predicate"&&role!="modifier"&&!role.starts_with("nsubj")&&role!="subject")&&exact(w));
  if predicate&&(!required||object){
     if negative{
        negative_scopes.push(json!({"actualOriginalProhibitedOrExcludedNativeOperationCandidate":id,
           "actualOriginalSourceOwnedOperationScope":r,"actualOriginalArgumentRoleGrounded":object,
           "actualOriginalConstraintNotIndependentExecution":true,"actualOriginalConstraintTargetIdentityNotAssumed":true,
           "actualAttachedOriginalDependentContent":attached_content(&contract,&r["originalClauseId"]),"externalEffectsAuthorized":false}));
        continue;
     }
     let purpose=operation_purpose_demands(&contract,&r["originalClauseId"]);
     candidates.push(json!({"actualRequestedNativeOperation":id,"actualOriginalSourceOwnedOperationScope":r,"actualOriginalArgumentRoleGrounded":object,"actualPrimarySourceRequestForceEstablished":true,
      "actualAttachedOriginalDependentContent":attached_content(&contract,&r["originalClauseId"]),"actualOriginalStructuralRequestForceWitness":forces.iter().find(|force|force["actualOriginalClauseId"]==r["originalClauseId"]),
      "actualOriginalExecutionNotImpliedByPurposeInquiry":!purpose.is_empty(),"actualOriginalOperationPurposeInquiries":purpose,"actualOriginalScopeQualificationNotWholeObjectiveProof":true}));
  }
 }
 let other=primary_requests.iter().any(|o|!candidates.iter().any(|r|r["actualOriginalSourceOwnedOperationScope"]["originalClauseId"]==*o));
 let remaining=rows.iter().filter(|o|primary_requests.contains(&o["clauseId"])&&!candidates.iter().any(|r|r["actualOriginalSourceOwnedOperationScope"]["originalClauseId"]==o["clauseId"])).map(|row|json!({"actualUnresolvedOriginalPrimaryRequest":row,"actualAttachedOriginalDependentContent":attached_content(&contract,&row["clauseId"]),"actualObjectiveStillRequiresMeaning":true})).collect::<Vec<_>>();
 let other_directive=primary_constraint||remaining.iter().any(|row|row["actualUnresolvedOriginalPrimaryRequest"]["directiveMorphology"]==true);
 let entire=acquired["complete"]==true&&!other&&constraints.is_empty()&&candidates.iter().all(|r|r["actualAttachedOriginalDependentContent"].as_array().is_some_and(Vec::is_empty));
 Ok(json!({"actualOriginalRequestContract":contract,"actualQualifiedRequestedOperationScopes":candidates,"actualOtherPrimaryRequestedOperationPresent":other,
     "actualOtherPrimaryDirectivePresent":other_directive,"actualRemainingOriginalRequestedOperationObligations":remaining,"actualOriginalConstraintObligations":constraints,
     "actualGroundedOriginalNegativeOperationScopes":negative_scopes,"actualOriginalRequestForceWitnesses":forces,
     "actualEntireOriginalRequestGrounded":entire,"actualOriginalOperationGroundingComplete":acquired["complete"],"effectAuthorityGranted":false}))
}
