//! Shared native contextual intent lifecycle. An owner-selected original
//! objective may stop being active without erasing its original meaning or
//! making it a different goal. Foreground-only transition receipts preserve
//! exact source and current lease; they never grant an effect or carry facts.
use super::*;
const FIELD:&str="sourceLiveSharedIntentLifecycle";
const SCHEMA:&str="asterion.control.source-live-shared-intent-lifecycle/1";
pub(super) fn field()->&'static str{FIELD}
fn scope(s:&Interaction)->Option<(&str,Option<String>)>{Some((super::super::super::meaning_context::ephemeral_elysium_context(s)?,super::super::super::meaning_context::project_identity(s)))}
fn sha(text:&str)->String{asterion_store::persistence::hash(text.as_bytes())}
fn seal(row:Value)->Result<Value,String>{let pin=digest("control.source-live-intent-lifecycle",&row)?;Ok(json!({"body":row,"digest":pin}))}
fn valid(s:&Interaction,row:&Value)->bool{
 let Some((lease,project))=scope(s)else{return false;};let b=&row["body"];let Some(source)=b["actualOriginalIntentSource"].as_str()else{return false;};let Some(operation)=b["actualOwnerOperationSource"].as_str()else{return false;};let Some(text)=b["actualOwnerOriginalOperationText"].as_str()else{return false;};
 b["schema"]==SCHEMA&&b["actualLiveSourcePacketLease"]==lease&&b["actualProjectIdentity"]==json!(project)&&matches!(b["actualResultingIntentLifecycleState"].as_str(),Some("active"|"paused"|"cancelled"))&&b["externalEffectsAuthorized"]==false&&row["digest"].as_str()==digest("control.source-live-intent-lifecycle",b).ok().as_deref()&&b["actualOwnerOriginalOperationTextSha256"]==sha(text)&&super::super::super::meaning_context::contextual_owner_source(s,source)&&super::super::super::meaning_context::contextual_owner_source(s,operation)&&!s.evidence.current_scope_revoked_roots().contains(source)&&!s.evidence.current_scope_revoked_roots().contains(operation)
}
fn rows(s:&Interaction)->Vec<Value>{s.discourse[FIELD].as_array().into_iter().flatten().filter(|r|valid(s,r)).cloned().collect()}
fn same_kind(a:&str,b:&str)->bool{a==b||matches!((a,b),("task","goal")|("goal","task"))}
fn desired_state(b:&Value)->&str{b["actualResultingIntentLifecycleState"].as_str().unwrap_or("active")}
fn matching<'a>(rows:&'a[Value],kind:&str,id:&str,source:&str,text_sha:Option<&str>)->Option<&'a Value>{
 rows.iter().rev().map(|r|&r["body"]).find(|b|b["actualOriginalIntentKind"].as_str().is_some_and(|v|same_kind(v,kind))&&(b["actualOriginalIntentIdentity"]==id||!id.is_empty()&&kind=="task"&&b["actualOriginalIntentSource"]==source&&text_sha.is_some_and(|x|b["actualOriginalIntentTextSha256"]==x)))
}
pub(super) fn status(s:&Interaction,kind:&str,id:&str,source:&str,text_sha:Option<&str>)->String{matching(&rows(s),kind,id,source,text_sha).map(desired_state).unwrap_or("active").into()}
pub(super) fn blocked(s:&Interaction,kind:&str,id:&str,source:&str,text_sha:Option<&str>)->bool{status(s,kind,id,source,text_sha)!="active"}
/// A retained source episode can have its own auxiliary id. Suspend it only
/// by the same independently identified original inquiry occurrence and
/// exact native query atoms, never by a generic topic or whole utterance.
pub(super) fn episode_blocked(s:&Interaction,source:&str,span:&Value,atoms:&Value)->bool{
 let Some(pin)=digest("control.source-live-inquiry-atom-scope",atoms).ok()else{return false;};
 rows(s).iter().rev().map(|r|&r["body"]).find(|b|b["actualOriginalIntentKind"]=="question"&&b["actualOriginalIntentSource"]==source&&b["actualOriginalInquiryScopeSpan"]==*span&&b["actualOriginalInquiryAtomScopeDigest"]==pin).is_some_and(|b|desired_state(b)!="active")
}
pub(super) fn roots(s:&Interaction)->BTreeSet<String>{let mut out=BTreeSet::new();for r in rows(s){let b=&r["body"];for k in ["actualOriginalIntentSource","actualOwnerOperationSource"]{if let Some(source)=b[k].as_str(){out.insert(source.into());}}}out}
pub(super) fn surviving(s:&Interaction,removed:&BTreeSet<String>)->Value{let kept=rows(s).into_iter().filter(|r|["actualOriginalIntentSource","actualOwnerOperationSource"].iter().all(|k|r["body"][*k].as_str().is_some_and(|v|!removed.contains(v)))).collect::<Vec<_>>();if kept.is_empty(){Value::Null}else{json!(kept)}}
pub(super) fn explicit(w:&Value)->bool{
 matches!(w["operation"].as_str(),Some("suspend-intent"|"cancel-intent"|"reactivate-intent"|"continue"))&&w["operation"]==w["actualPositiveMatrixOperation"]&&w["actualMatrixTokenScopeComplete"]==true&&w["actualMatrixNegated"]!=true&&w["actualMatrixNegationScopeUnresolved"]!=true&&w["actualOriginalContextImperativeForce"]==true&&w["actualOriginalContextQuestionForce"]!=true&&w["actualImplicitFragmentOperationUnchosen"]!=true&&w["actualMatrixOperationMeaningUnresolved"]!=true&&w["conditional"].is_null()&&w["operation"].as_str().is_some_and(|op|w["acquiredOperationWitnesses"][op]["originalSenseOverlap"].as_array().is_some_and(|v|!v.is_empty())&&w["acquiredOperationWitnesses"][op]["sourceSpan"].is_array())
}
pub(super) fn transition(s:&mut Interaction,target:&Value,witness:&Value,grant:&Value,c:&AtomicBool)->Result<Option<Value>,String>{
 if !explicit(witness)||c.load(Ordering::Acquire)||!s.meaning.is_null(){return Ok(None);}let Some((lease,project))=scope(s)else{return Ok(None);};let lease=lease.to_owned();
 let(Some(id),Some(kind),Some(source),Some(text),Some(text_sha))=(target["identity"].as_str(),target["kind"].as_str(),target["originalSource"].as_str(),target["originalText"].as_str(),target["originalTextSha256"].as_str())else{return Ok(None);};
 if !matches!(kind,"question"|"goal"|"task"|"conditional-goal")||source==s.source||text_sha!=sha(text)||target["actualOriginalProjectIdentity"]!=json!(project)||!["actualLiveInquiryLease","actualLiveGoalLease","actualLivePendingPureGoalLease","actualLiveConditionalGoalLease"].iter().any(|key|target[*key]==lease)||target["externalEffectsAuthorized"]!=false||!super::super::super::meaning_context::contextual_owner_source(s,source)||s.evidence.current_scope_revoked_roots().contains(source){return Ok(None);}
 let op=witness["operation"].as_str().unwrap_or("");let lexical=&witness["acquiredOperationWitnesses"][op];let contract=&witness["originalSourceObligationContract"];let Some((a,b))=lexical["sourceSpan"][0].as_u64().zip(lexical["sourceSpan"][1].as_u64())else{return Ok(None);};let Some(raw)=s.text.get(a as usize..b as usize)else{return Ok(None);};
 if contract["originalObjective"]!=s.text||contract["originalSha256"]!=sha(&s.text)||!witness["originalStructure"]["tokens"].as_array().into_iter().flatten().any(|token|token["byteSpan"]==lexical["sourceSpan"]&&token["surface"]==raw){return Ok(None);}
 let mut retained=rows(s);let before=matching(&retained,kind,id,source,Some(text_sha)).map(desired_state).unwrap_or("active").to_owned();
 let after=match op{"suspend-intent" if before!="cancelled"=>"paused","cancel-intent"=>"cancelled","reactivate-intent"=>"active","continue" if before=="paused"=>"active",_=>return Ok(None)};
 if after==before{return Ok(None);}
 let b=json!({"schema":SCHEMA,"actualLiveSourcePacketLease":lease,"actualProjectIdentity":project,"actualOriginalIntentKind":kind,"actualOriginalIntentIdentity":id,"actualOriginalIntentSource":source,"actualOriginalIntentTextSha256":text_sha,"actualOriginalInquiryScopeSpan":target["actualOriginalInquiryScopeSpan"],"actualOriginalInquiryAtomScopeDigest":if kind=="question"{json!(digest("control.source-live-inquiry-atom-scope",&target["actualOriginalRetainedQuery"]["atoms"])?) }else{Value::Null},"actualOwnerOperationSource":s.source,"actualOwnerOriginalOperationText":s.text,"actualOwnerOriginalOperationTextSha256":sha(&s.text),"actualOwnerExactOperationKind":op,"actualOriginalAcquiredOperationProofDigest":digest("control.source-live-owner-intent-operation",witness)?,"actualPriorIntentLifecycleState":before,"actualResultingIntentLifecycleState":after,"actualOriginalIntentHistoryPreserved":true,"actualNoExternalEffectOrNewAuthority":true,"externalEffectsAuthorized":false});
 let record=seal(b)?;let memory=grant["memoryBytes"].as_u64().unwrap_or(0);let required=crate::cognition::workspace::serialized_extent(&record)?.saturating_mul(4);if required>memory/8{return Err("E_RESOURCE: exact foreground intent lifecycle receipt".into());}
 // Keep exact source transition history in chronological order, not a
 // destructive status overwrite. Source withdrawal can recover the last
 // independently surviving owner disposition; no other goal is altered.
 let extent=crate::cognition::workspace::serialized_extent(&retained)?.saturating_mul(4);if extent.saturating_add(required)>memory/8{return Err("E_RESOURCE: foreground intent lifecycle history".into());}
 retained.push(record.clone());s.discourse[FIELD]=json!(retained);
 Ok(Some(record))
}
