//! Reuse a previously independently qualified finite recurrent mechanism
//! in ordinary native reasoning. The owned finite closure and separate
//! source-local temporal proof graph must agree on every current query
//! result. No intermediate derived atom is inserted into world memory.
use super::super::*;
use crate::cognition::semantic::Belief;
use serde::{Deserialize,Serialize};
use serde_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet};
use std::sync::atomic::{AtomicBool,Ordering};
type R<T>=Result<T,String>;
fn hash(v:&Value)->String{asterion_store::persistence::hash(v.to_string().as_bytes())}
#[derive(Clone,Serialize,Deserialize)]
pub(super) struct CurrentProof{
 pub conclusion:Atom,pub bindings:Bindings,pub native:Value,pub support:Vec<Value>,pub contrary:Vec<Value>,pub validity:Vec<Interval>,pub verified:bool,
}
pub(super) struct Study{pub proofs:Vec<CurrentProof>,pub disposition:Value,pub checkpoint:Value,pub scope:String,pub mechanism:String}
fn incomplete(scope:&str,mechanism:&str,kind:&str,detail:Value)->Study{Study{proofs:vec![],checkpoint:Value::Null,scope:scope.into(),mechanism:mechanism.into(),disposition:json!({"state":kind,"actualSourceRecurrenceProofComplete":false,"actualResourceOrProofBlocker":detail,"absenceIsFalse":false,"worldTruthEstablished":false})}}
#[derive(Clone,Serialize,Deserialize)]
struct TraceResult{trace:Value,support:Vec<Value>,contrary:Vec<Value>,validity:Interval}
#[derive(Clone,Default,Serialize,Deserialize)]
struct TraceCursor{
 target:usize,phase:u8,pending:Vec<usize>,visited:BTreeSet<usize>,original:BTreeSet<String>,conflict:Option<(usize,usize)>,contrary:BTreeMap<String,Value>,
 emit:Vec<usize>,emit_at:usize,depth:BTreeMap<usize,usize>,nodes:Vec<Value>,support_ids:Vec<String>,support_at:usize,support:Vec<Value>,resident:u64,
}
impl TraceCursor{fn new(target:usize)->Self{Self{target,pending:vec![target],..Self::default()}}}
enum TraceProgress{Complete(TraceResult),Suspended(Value)}
fn source_trace(beliefs:&[Option<Belief>],t:&mut TraceCursor,facts:&BTreeMap<String,&Fact>,by_atom:&BTreeMap<String,Vec<&Fact>>,work:&mut u64,memory:u64,c:&AtomicBool)->R<TraceProgress>{
 let target=beliefs.get(t.target).and_then(Option::as_ref).ok_or("E_INTEGRITY: recurrent proof target not present")?;
 let wait=|reason:&str,min:u64|TraceProgress::Suspended(json!({"kind":reason,"actualMinimumTraceMemoryBytes":min}));
 loop{
  if c.load(Ordering::Acquire){return Err("E_CANCELLED: current recurrent source proof trace".into());}
  if *work==0{return Ok(wait("work",0));}
  if t.resident>memory{return Ok(wait("memory",t.resident));}
  if t.phase==0{
   if let Some((at,next))=t.conflict{
    let b=beliefs.get(at).and_then(Option::as_ref).ok_or("E_INTEGRITY: recurrent proof contrary node absent")?;
    let key=b.atom.opposite().key();let rows=by_atom.get(&key).map(Vec::as_slice).unwrap_or(&[]);
    if let Some(f)=rows.get(next){*work-=1;if f.valid.intersect(&b.valid).and_then(|v|v.intersect(&target.valid)).is_some(){
      let row=json!({"currentPremise":b.atom,"actualCurrentContrarySourceWitnesses":[{"actualFactId":f.id,"sourceDependencies":f.sources,"nativeEpistemicState":f.epistemic,"nativeValidity":f.valid}]});
      if !t.contrary.contains_key(&f.id){let need=t.resident.saturating_add(crate::cognition::engineering::resident_bytes(&row)?.saturating_mul(2));if need>memory{return Ok(wait("memory",need));}t.resident=need;t.contrary.insert(f.id.clone(),row);}
    }t.conflict=Some((at,next+1));continue;}t.conflict=None;continue;
   }
   if let Some(at)=t.pending.pop(){if !t.visited.insert(at){continue;}*work-=1;
    let b=beliefs.get(at).and_then(Option::as_ref).ok_or("E_INTEGRITY: recurrent proof source node absent")?;
    if b.rule.is_none(){t.original.extend(b.bases.iter().cloned());}
    if b.parents.iter().any(|p|*p>=at){return Err("E_INTEGRITY: recurrent proof parent not prior".into());}
    t.pending.extend(b.parents.iter().copied());t.conflict=Some((at,0));continue;
   }
   t.emit=t.visited.iter().copied().collect();t.support_ids=t.original.iter().cloned().collect();t.phase=1;continue;
  }
  if t.phase==1{
   if let Some(at)=t.emit.get(t.emit_at).copied(){*work-=1;let b=beliefs.get(at).and_then(Option::as_ref).ok_or("E_INTEGRITY: recurrent proof source node absent")?;
    let d=if b.rule.is_some(){1+b.parents.iter().filter_map(|i|t.depth.get(i)).copied().max().unwrap_or(0)}else{0};
    let row=json!({"actualCurrentProofBeliefDigest":hash(&json!([b.id,b.atom,b.sources,b.valid])),"actualCurrentGroundedConditionalAtom":b.atom,"actualExactNativeRuleId":b.rule,"actualPriorProofParentDigests":b.parents.iter().map(|i|beliefs[*i].as_ref().map(|p|hash(&json!([p.id,p.atom,p.sources,p.valid])))).collect::<Vec<_>>(),"actualOriginalSourceFactIds":if b.rule.is_none(){json!(b.bases)}else{Value::Null},"actualCurrentValidity":b.valid,"actualDerivationDepth":d,"actualDerivedAtomNotWorldObservation":b.rule.is_some()});
    let need=t.resident.saturating_add(crate::cognition::engineering::resident_bytes(&row)?.saturating_mul(2));if need>memory{return Ok(wait("memory",need));}
    t.resident=need;t.depth.insert(at,d);t.nodes.push(row);t.emit_at+=1;continue;
   }t.phase=2;continue;
  }
  if t.phase==2{
   if let Some(id)=t.support_ids.get(t.support_at){*work-=1;let f=facts.get(id).copied().ok_or("E_INTEGRITY: recurrent proof base not original source fact")?;
    let row=json!({"currentPremise":f.atom,"actualCurrentSourceWitnesses":[{"actualFactId":f.id,"sourceDependencies":f.sources,"nativeEpistemicState":f.epistemic,"nativeValidity":f.valid}]});
    let need=t.resident.saturating_add(crate::cognition::engineering::resident_bytes(&row)?.saturating_mul(2));if need>memory{return Ok(wait("memory",need));}t.resident=need;t.support.push(row);t.support_at+=1;continue;
   }
   if t.nodes.is_empty()||t.original.is_empty(){return Err("E_INTEGRITY: recurrent proof has no original source leaves".into());}
   let body=json!({"schema":"asterion.control.current-source-recurrent-proof-dag/1","actualCurrentConclusion":target.atom,"actualCurrentOriginalSourceFacts":t.original,"actualCurrentProofNodes":t.nodes,"actualCurrentRecurrentDerivationDepth":t.depth.get(&t.target),"actualOriginalSourcePremiseTimeIntersection":target.valid,"actualIntermediateAtomsAreConditionalDerivations":true,"actualExactNativeSemanticProofReplayed":true,"worldTruthEstablished":false,"externalEffectsAuthorized":false});
   return Ok(TraceProgress::Complete(TraceResult{trace:json!({"digest":hash(&body),"body":body}),support:t.support.clone(),contrary:t.contrary.values().cloned().collect(),validity:target.valid.clone()}));
  }
  return Err("E_INTEGRITY: recurrent proof trace phase".into());
 }
}
#[derive(Clone,Default,Serialize,Deserialize)]
struct Cursor{
 schema:String,scope:String,context:String,mechanism:String,historical_evidence_digest:String,source_dependencies:BTreeSet<String>,source_content_pins:BTreeSet<String>,actual_source_fact_witnesses:BTreeMap<String,String>,phase:u8,
 native_vm:Value,native:Value,temporal_state:Value,proof_beliefs:Value,verifier:Value,verification_digest:String,targets:Vec<(Atom,Vec<usize>)>,proof_row_count:usize,
 target_at:usize,candidate_at:usize,trace:Option<TraceCursor>,choice:Option<TraceResult>,completed:Vec<CurrentProof>,#[serde(default)]completed_bytes:u64,
}
fn pending(cursor:&Cursor,kind:&str,detail:Value,memory:u64)->R<Study>{
 let body=json!(cursor);let size=crate::cognition::engineering::resident_bytes(&body)?.saturating_mul(2);
 let mut s=incomplete(&cursor.scope,&cursor.mechanism,kind,detail);s.disposition["actualCurrentRenewableProofPhase"]=json!(cursor.phase);
 if size<=memory{s.checkpoint=json!({"digest":hash(&body),"body":body});s.disposition["actualExactCurrentSourceContinuationRetained"]=json!(true);}
 else{s.disposition["actualExactCurrentSourceContinuationRetained"]=json!(false);s.disposition["actualMinimumContinuationTransportBytes"]=json!(size);}
 Ok(s)
}
fn open_cursor(priors:&[Value],scope:&str,context:&str,mechanism:&str,historical:&str,deps:&BTreeSet<String>,pins:&BTreeSet<String>,facts:&BTreeMap<String,String>)->R<Cursor>{
 let Some(row)=priors.iter().find(|r|r["body"]["scope"]==scope)else{return Ok(Cursor{schema:"asterion.control.current-source-recurrence-continuation/1".into(),scope:scope.into(),context:context.into(),mechanism:mechanism.into(),historical_evidence_digest:historical.into(),source_dependencies:deps.clone(),source_content_pins:pins.clone(),actual_source_fact_witnesses:facts.clone(),..Cursor::default()});};
 let b=&row["body"];if row["digest"]!=hash(b){return Err("E_INTEGRITY: retained recurrent current proof continuation changed".into());}
 let state:Cursor=serde_json::from_value(b.clone()).map_err(|e|e.to_string())?;
 if state.schema!="asterion.control.current-source-recurrence-continuation/1"||state.scope!=scope||state.context!=context||state.mechanism!=mechanism||state.historical_evidence_digest!=historical||state.source_dependencies!=*deps||state.source_content_pins!=*pins||state.actual_source_fact_witnesses!=*facts||state.phase>3{return Err("E_SCOPE: retained recurrent original proof source context changed".into());}
 Ok(state)
}
pub(super) fn execute(rule:&Rule,query:&Atom,facts:&[&Fact],exact:&BTreeMap<String,Value>,lease:&BTreeSet<String>,evidence:&Value,time:Option<i64>,context:&str,live_pins:&BTreeMap<String,BTreeSet<String>>,priors:&[Value],work:&mut u64,memory:u64,c:&AtomicBool)->R<Option<Study>>{
 if evidence["actualIndependentRecurrentBehaviorQualified"]!=true||!evidence["actualSourceQualifiedRecurrenceBasis"].is_object()||*work==0||memory==0||lease.is_empty(){return Ok(None);}
 let Ok((program,basis))=crate::cognition::goal_competence_acquisition::compile_current_relational_recurrence(rule,true)else{return Ok(None);};
 let historical=&evidence["actualSourceQualifiedRecurrenceBasis"];
 if historical["schema"]!="asterion.control.source-finite-relational-recurrence-basis/1"||historical["actualEveryHeadVariableRangeRestrictedToWholePremiseArgument"]!=true||basis["actualOriginalSignedRecurrentPremisePositions"].as_array().is_none_or(Vec::is_empty){return Ok(None);}
 let relation_roles=std::iter::once(&rule.conclusion).chain(rule.premises.iter()).flat_map(|a|[a.index_key(),a.opposite().index_key()]).collect::<BTreeSet<_>>();
 let facts=facts.iter().filter(|f|relation_roles.contains(&f.atom.index_key())&&f.atom.validate(true).is_ok()&&f.valid.contains(time)&&(matches!(f.epistemic,Epistemic::Observed|Epistemic::Trusted)||exact.contains_key(&f.id))).map(|f|(**f).clone()).collect::<Vec<_>>();if facts.is_empty(){return Ok(None);}
 let source_pins=facts.iter().flat_map(|f|f.sources.iter()).filter_map(|root|live_pins.get(root)).flatten().cloned().collect::<BTreeSet<_>>();
 let fact_witnesses=facts.iter().map(|f|(f.id.clone(),hash(&json!(f)))).collect::<BTreeMap<_,_>>();
 let input_atoms=facts.iter().map(|f|f.atom.clone()).collect::<Vec<_>>();let input=json!({"facts":input_atoms,"query":query});
 let input_digest=hash(&input);let relation_digest=semantic::original_relational_input_pin(&input_atoms)?;
 let digest=asterion_store::operative::digest("control.inductive.relational.recurrence",&program).map_err(|e|e.to_string())?;
 let mut current_rule=rule.clone();current_rule.sources=lease.iter().cloned().collect();current_rule.epistemic=Epistemic::Hypothesis;
 let mut deps=lease.clone();for f in &facts{deps.extend(f.sources.iter().cloned());}
 let historical_digest=hash(evidence);let mechanism=hash(&json!([digest,query,lease,historical_digest]));let scope=hash(&json!([context,mechanism,input_digest,facts,current_rule,time,source_pins]));let mut cursor=open_cursor(priors,&scope,context,&mechanism,&historical_digest,&deps,&source_pins,&fact_witnesses)?;
 if cursor.phase==0{
  if cursor.native_vm.is_null(){cursor.native_vm=crate::cognition::continuation::start(&program,&input)?;}
  else if cursor.native_vm["state"]["program"]!=program||cursor.native_vm["state"]["input"]!=input{return Err("E_INTEGRITY: retained recurrent current executable or original input changed".into());}
  let allowance=(*work/3).max(1).min(*work);let native=match crate::cognition::continuation::resume(&cursor.native_vm,&json!({"steps":allowance,"memoryBytes":memory/2}),c){Ok(r)=>r,Err(e)if e.starts_with("E_CANCELLED")=>return Err(e),Err(e)=>return Ok(Some(incomplete(&scope,&mechanism,"current-finite-recurrence-execution-unresolved",json!(e))))};
  *work=work.saturating_sub(native["receipt"]["stepsThisGrant"].as_u64().unwrap_or(allowance));
  if native["state"]!="completed"{if native["state"]=="suspended"&&native["checkpoint"].is_object(){cursor.native_vm=native["checkpoint"].clone();return Ok(Some(pending(&cursor,"current-finite-recurrence-execution-unresolved",native["blocker"].clone(),memory)?));}return Ok(Some(incomplete(&scope,&mechanism,"current-finite-recurrence-execution-unresolved",native["blocker"].clone())));}
  cursor.native=json!({"result":native["result"],"receipt":native["receipt"]});cursor.native_vm=Value::Null;cursor.phase=1;
 }
 let outcomes=cursor.native["result"].as_array().ok_or("E_INTEGRITY: native recurrent query enumeration output")?;
 let mut native_atoms=BTreeMap::<String,Atom>::new();for v in outcomes{let a:Atom=serde_json::from_value(v.clone()).map_err(|e|e.to_string())?;if a.validate(true).is_err()||!semantic::unify_atom(query,&a,&mut Bindings::new())?||native_atoms.insert(a.key(),a).is_some(){return Err("E_INTEGRITY: recurrent query returned invalid/duplicate ground result".into());}}
 if cursor.phase==1{
  let mut state=if cursor.temporal_state.is_null(){ReasonState::new(facts.clone(),vec![current_rule.clone()])?}else{
   let state:ReasonState=serde_json::from_value(cursor.temporal_state.clone()).map_err(|e|e.to_string())?;state.validate_resume()?;
   if state.bases!=facts||state.rules!=vec![current_rule.clone()]{return Err("E_SCOPE: retained temporal recurrence source inputs changed".into());}state
  };
  let allowance=(work.saturating_mul(2)/3).max(1).min(*work);if allowance==0{return Ok(Some(pending(&cursor,"current-temporal-source-proof-grant-exhausted",Value::Null,memory)?));}
  let progress=state.advance_native(allowance,memory/2,std::slice::from_ref(query),c)?;
  *work=work.saturating_sub(progress["progress"]["workThisGrant"].as_u64().unwrap_or(allowance));
  if progress["complete"]!=true{cursor.temporal_state=json!(state);return Ok(Some(pending(&cursor,"current-temporal-source-proof-unresolved",progress["suspensionReason"].clone(),memory)?));}
  cursor.proof_beliefs=json!(state.beliefs);cursor.temporal_state=Value::Null;cursor.phase=2;
 }
 if cursor.phase==2{
  let beliefs=if cursor.verifier.is_object(){cursor.verifier["beliefs"].clone()}else{cursor.proof_beliefs.clone()};
  if !beliefs.is_array(){return Err("E_INTEGRITY: current temporal proof certificates missing".into());}
  let mut request=json!({"operation":"cognition.semantic.verify","facts":facts,"rules":[current_rule],"beliefs":beliefs,"workGrant":*work,"memoryBytes":memory/2});if cursor.verifier.is_object(){request["checkpoint"]=cursor.verifier.clone();}
  let proof=semantic::execute_cancelable(&request,c)?;*work=work.saturating_sub(proof["progress"]["workThisGrant"].as_u64().unwrap_or(0));
  if proof["verified"]!=true{if proof["state"]=="suspended"&&proof["checkpoint"].is_object(){cursor.verifier=proof["checkpoint"].clone();cursor.proof_beliefs=Value::Null;return Ok(Some(pending(&cursor,"current-source-temporal-derivation-verification-unresolved",proof["blocker"].clone(),memory)?));}return Ok(Some(incomplete(&scope,&mechanism,"current-source-temporal-derivation-verification-unresolved",proof["blocker"].clone())));}
  cursor.verification_digest=hash(&json!({"state":proof["state"],"derived":proof["derived"],"actualVerifiedSemanticResult":proof["verified"],"checkpointRevision":proof["checkpoint"]["revision"]}));cursor.verifier=Value::Null;cursor.proof_beliefs=beliefs;
  let verified:Vec<Option<Belief>>=serde_json::from_value(cursor.proof_beliefs.clone()).map_err(|e|e.to_string())?;
  let mut proof_targets=BTreeMap::<String,Vec<usize>>::new();for(i,b)in verified.iter().enumerate(){let Some(b)=b.as_ref()else{continue;};if b.rule.is_none()||!b.epistemic.conditional()||!b.valid.contains(time)||!semantic::unify_atom(query,&b.atom,&mut Bindings::new())?{continue;}proof_targets.entry(b.atom.key()).or_default().push(i);}
  if native_atoms.keys().collect::<BTreeSet<_>>()!=proof_targets.keys().collect::<BTreeSet<_>>(){return Ok(Some(incomplete(&scope,&mechanism,"current-native-recurrence-and-temporal-proof-disagree",json!({"actualOwnedClosureGroundResultCount":native_atoms.len(),"actualVerifiedConditionalGroundResultCount":proof_targets.len(),"actualTemporalOrSourceScopeRequiresReview":true}))));}
  cursor.proof_row_count=proof_targets.values().map(Vec::len).sum();for(key,conclusion)in &native_atoms{let mut candidates=proof_targets.remove(key).unwrap_or_default();candidates.sort_by_key(|i|verified[*i].as_ref().map(|b|(b.bases.len(),b.parents.len(),*i)).unwrap_or((usize::MAX,usize::MAX,*i)));cursor.targets.push((conclusion.clone(),candidates));}
  cursor.phase=3;
 }
 if cursor.phase!=3||cursor.targets.len()!=native_atoms.len()||cursor.completed.len()!=cursor.target_at||cursor.target_at>cursor.targets.len(){return Err("E_INTEGRITY: current recurrent proof target continuation changed".into());}
 let verified:Vec<Option<Belief>>=serde_json::from_value(cursor.proof_beliefs.clone()).map_err(|e|e.to_string())?;
 for(a,indices)in &cursor.targets{if !native_atoms.contains_key(&a.key())||indices.is_empty()||indices.iter().any(|i|verified.get(*i).and_then(Option::as_ref).is_none_or(|b|b.atom!=*a||b.rule.is_none()||!b.epistemic.conditional()||!b.valid.contains(time))){return Err("E_INTEGRITY: retained current verified recurrence targets changed".into());}}
 let result_digest=hash(&cursor.native["result"]);let original_by_id=facts.iter().map(|f|(f.id.clone(),f)).collect::<BTreeMap<_,_>>();let mut original_by_atom=BTreeMap::<String,Vec<&Fact>>::new();for f in &facts{original_by_atom.entry(f.atom.key()).or_default().push(f);}
 while cursor.target_at<cursor.targets.len(){
  if *work==0{return Ok(Some(pending(&cursor,"current-source-recurrence-proof-trace-resource-unresolved",json!({"kind":"work"}),memory)?));}
  let(conclusion,candidates)=&cursor.targets[cursor.target_at];
  if cursor.candidate_at<candidates.len(){
   let index=candidates[cursor.candidate_at];if cursor.trace.is_none(){cursor.trace=Some(TraceCursor::new(index));}
   let t=cursor.trace.as_mut().unwrap();if t.target!=index{return Err("E_INTEGRITY: recurrent proof trace target changed".into());}
   match source_trace(&verified,t,&original_by_id,&original_by_atom,work,memory/8,c)?{
    TraceProgress::Suspended(blocker)=>return Ok(Some(pending(&cursor,"current-source-recurrence-proof-trace-resource-unresolved",blocker,memory)?)),
    TraceProgress::Complete(trace)=>{let clear=trace.contrary.is_empty();if cursor.choice.is_none()||clear{cursor.choice=Some(trace);}cursor.trace=None;cursor.candidate_at=if clear{candidates.len()}else{cursor.candidate_at+1};continue;}
   }
  }
  let Some(trace)=cursor.choice.as_ref().cloned()else{return Err("E_INTEGRITY: recurrent verified result lacks source derivation".into());};
  let mut bindings=Bindings::new();if !semantic::unify_atom(query,conclusion,&mut bindings)?{return Err("E_INTEGRITY: current recurrent proof query binding".into());}
  let native_receipt=json!({"actualCurrentNativeSourceRecurrenceProof":true,"actualCurrentNativeQueryEnumerationProof":true,"actualCurrentExecutableProgramDigest":digest,"actualCurrentProgramIsExactQualifiedIncumbent":false,"actualCurrentOriginalQueryInputDigest":input_digest,"actualCurrentOriginalInputRelationDigest":relation_digest,"actualCurrentActualInputSourceRoots":facts.iter().flat_map(|f|f.sources.iter().cloned()).collect::<BTreeSet<_>>(),"actualCurrentEnumerationResultsDigest":result_digest,"actualCurrentEnumerationDistinctConclusionCount":native_atoms.len(),"actualCurrentEnumerationProofRowCount":cursor.proof_row_count,"actualCurrentGroundedConclusionWitnessDigest":hash(&json!(conclusion)),"actualCurrentConditionalPremisesSupported":trace.contrary.is_empty(),"actualOwnedNativeConditionalPrediction":true,"actualCurrentInputFactTimeScopeDigest":semantic::relational_context_identity::fact_snapshot_pin(&facts),"actualCurrentExecutionReceipt":cursor.native["receipt"],"actualVerifiedCurrentTemporalProofReplayDigest":cursor.verification_digest,"actualExactCurrentSourceRecurrenceProof":trace.trace,"actualCurrentSourceRecurrenceBasis":basis,"actualOriginalSourceRecurrenceIndependentlyQualified":true,"absenceIsNotAnObservedNegative":true,"actualCurrentIndependentOutcomeStillRequired":true});
  let row=CurrentProof{conclusion:conclusion.clone(),bindings,native:native_receipt,support:trace.support,verified:trace.contrary.is_empty(),contrary:trace.contrary,validity:vec![trace.validity]};
  let need=cursor.completed_bytes.saturating_add(crate::cognition::engineering::resident_bytes(&json!(row))?.saturating_mul(2));
  if need>memory/2{return Ok(Some(pending(&cursor,"current-source-recurrence-complete-output-memory-unresolved",json!({"kind":"memory","actualMinimumCompleteProofOutputBytes":need}),memory)?));}
  cursor.completed_bytes=need;cursor.choice=None;cursor.completed.push(row);cursor.target_at+=1;cursor.candidate_at=0;cursor.trace=None;
 }
 // A grounded completed closure with no proof is a measured
 // behavioral prediction of no support. Only a separate independent
 // original outcome can qualify it as a match or refute it. No negative
 // world fact or fabricated proof leaf is created.
 if native_atoms.is_empty()&&query.validate(true).is_ok(){
  let native_receipt=json!({"actualCurrentNativeSourceRecurrenceProof":true,"actualCurrentNativeQueryEnumerationProof":true,"actualCurrentExecutableProgramDigest":digest,"actualCurrentProgramIsExactQualifiedIncumbent":false,"actualCurrentOriginalQueryInputDigest":input_digest,"actualCurrentOriginalInputRelationDigest":relation_digest,"actualCurrentActualInputSourceRoots":facts.iter().flat_map(|f|f.sources.iter().cloned()).collect::<BTreeSet<_>>(),"actualCurrentEnumerationResultsDigest":result_digest,"actualCurrentEnumerationDistinctConclusionCount":0,"actualCurrentEnumerationProofRowCount":0,"actualCurrentConditionalPremisesSupported":false,"actualOwnedNativeConditionalPrediction":false,"actualCurrentInputFactTimeScopeDigest":semantic::relational_context_identity::fact_snapshot_pin(&facts),"actualCurrentExecutionReceipt":cursor.native["receipt"],"actualVerifiedCurrentTemporalProofReplayDigest":cursor.verification_digest,"actualCurrentSourceRecurrenceBasis":basis,"actualOriginalSourceRecurrenceIndependentlyQualified":true,"actualCurrentNativeSourceRecurrenceProofCompleteNoSupport":true,"absenceIsNotAnObservedNegative":true,"actualCurrentIndependentOutcomeStillRequired":true});
  cursor.completed.push(CurrentProof{conclusion:query.clone(),bindings:Bindings::new(),native:native_receipt,support:vec![],contrary:vec![],validity:vec![],verified:false});
 }
 Ok(Some(Study{proofs:cursor.completed,scope,mechanism,checkpoint:Value::Null,disposition:json!({"state":"complete-current-source-recurrent-conditional-proof","actualSourceRecurrenceProofComplete":true,"actualCurrentNativeAndTemporalProofResultsAgree":true,"actualCurrentConditionalResultCount":native_atoms.len(),"worldTruthEstablished":false})}))
}
