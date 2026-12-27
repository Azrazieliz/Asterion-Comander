//! Reuse a previously independently qualified finite recurrent mechanism
//! in ordinary native reasoning. The owned finite closure and separate
//! source-local temporal proof graph must agree on every current query
//! result. No intermediate derived atom is inserted into world memory.
use super::super::*;
use serde_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet};
use std::sync::atomic::{AtomicBool,Ordering};
type R<T>=Result<T,String>;
fn hash(v:&Value)->String{asterion_store::persistence::hash(v.to_string().as_bytes())}
#[derive(Clone)]
pub(super) struct CurrentProof{
 pub conclusion:Atom,pub bindings:Bindings,pub native:Value,pub support:Vec<Value>,pub contrary:Vec<Value>,pub validity:Vec<Interval>,pub verified:bool,
}
pub(super) struct Study{pub proofs:Vec<CurrentProof>,pub disposition:Value}
fn incomplete(kind:&str,detail:Value)->Study{Study{proofs:vec![],disposition:json!({"state":kind,"actualSourceRecurrenceProofComplete":false,"actualResourceOrProofBlocker":detail,"absenceIsFalse":false,"worldTruthEstablished":false})}}
fn source_trace(state:&ReasonState,index:usize,facts:&BTreeMap<String,&Fact>,by_atom:&BTreeMap<String,Vec<&Fact>>,work:&mut u64,memory:u64,c:&AtomicBool)->R<Option<(Value,Vec<Value>,Vec<Value>,Interval)>>{
 let Some(target)=state.beliefs.get(index).and_then(Option::as_ref)else{return Ok(None);};
 let mut pending=vec![index];let mut visited=BTreeSet::new();let mut original=BTreeSet::new();let mut depth=BTreeMap::<usize,usize>::new();let mut nodes=Vec::new();let mut contrary=BTreeMap::<String,Value>::new();let mut resident=0u64;
 while let Some(at)=pending.pop(){if !visited.insert(at){continue;}if *work==0||c.load(Ordering::Acquire){return Ok(None);}*work-=1;
  let Some(b)=state.beliefs.get(at).and_then(Option::as_ref)else{return Ok(None);};
  if b.rule.is_none(){original.extend(b.bases.iter().cloned());}
  if b.parents.iter().any(|p|*p>=at){return Err("E_INTEGRITY: recurrent proof parent not prior".into());}pending.extend(b.parents.iter().copied());
  for f in by_atom.get(&b.atom.opposite().key()).into_iter().flatten(){if *work==0{return Ok(None);}*work-=1;if f.valid.intersect(&b.valid).and_then(|v|v.intersect(&target.valid)).is_some(){contrary.insert(f.id.clone(),json!({"currentPremise":b.atom,"actualCurrentContrarySourceWitnesses":[{"actualFactId":f.id,"sourceDependencies":f.sources,"nativeEpistemicState":f.epistemic,"nativeValidity":f.valid}]}));}}
 }
 for at in visited{let b=state.beliefs[at].as_ref().ok_or("E_INTEGRITY: recurrent proof source node absent")?;
  let d=if b.rule.is_some(){1+b.parents.iter().filter_map(|i|depth.get(i)).copied().max().unwrap_or(0)}else{0};depth.insert(at,d);
  let row=json!({"actualCurrentProofBeliefDigest":hash(&json!([b.id,b.atom,b.sources,b.valid])),"actualCurrentGroundedConditionalAtom":b.atom,"actualExactNativeRuleId":b.rule,"actualPriorProofParentDigests":b.parents.iter().map(|i|state.beliefs[*i].as_ref().map(|p|hash(&json!([p.id,p.atom,p.sources,p.valid])))).collect::<Vec<_>>(),"actualOriginalSourceFactIds":if b.rule.is_none(){json!(b.bases)}else{Value::Null},"actualCurrentValidity":b.valid,"actualDerivationDepth":d,"actualDerivedAtomNotWorldObservation":b.rule.is_some()});
  resident=resident.saturating_add(crate::cognition::engineering::resident_bytes(&row)?.saturating_mul(2));if resident>memory{return Ok(None);}nodes.push(row);
 }
 if nodes.is_empty()||original.is_empty(){return Ok(None);}
 let mut support=Vec::new();for id in &original{let Some(f)=facts.get(id).copied()else{return Err("E_INTEGRITY: recurrent proof base not original source fact".into());};support.push(json!({"currentPremise":f.atom,"actualCurrentSourceWitnesses":[{"actualFactId":f.id,"sourceDependencies":f.sources,"nativeEpistemicState":f.epistemic,"nativeValidity":f.valid}]}));}
 let body=json!({"schema":"asterion.control.current-source-recurrent-proof-dag/1","actualCurrentConclusion":target.atom,"actualCurrentOriginalSourceFacts":original,"actualCurrentProofNodes":nodes,"actualCurrentRecurrentDerivationDepth":depth.get(&index),"actualOriginalSourcePremiseTimeIntersection":target.valid,"actualIntermediateAtomsAreConditionalDerivations":true,"actualExactNativeSemanticProofReplayed":true,"worldTruthEstablished":false,"externalEffectsAuthorized":false});
 Ok(Some((json!({"digest":hash(&body),"body":body}),support,contrary.into_values().collect(),target.valid.clone())))
}
pub(super) fn execute(rule:&Rule,query:&Atom,facts:&[&Fact],lease:&BTreeSet<String>,evidence:&Value,time:Option<i64>,work:&mut u64,memory:u64,c:&AtomicBool)->R<Option<Study>>{
 if evidence["actualIndependentRecurrentBehaviorQualified"]!=true||!evidence["actualSourceQualifiedRecurrenceBasis"].is_object()||*work==0||memory==0||lease.is_empty(){return Ok(None);}
 let Ok((program,basis))=crate::cognition::goal_competence_acquisition::compile_current_relational_recurrence(rule,true)else{return Ok(None);};
 let historical=&evidence["actualSourceQualifiedRecurrenceBasis"];
 // Recurrent dependency remains present after current source role
 // adaptation. Exact earlier source vocabulary or stored answers play
 // no role in this fresh local proof.
 if historical["schema"]!="asterion.control.source-finite-relational-recurrence-basis/1"||historical["actualEveryHeadVariableRangeRestrictedToWholePremiseArgument"]!=true||basis["actualOriginalSignedRecurrentPremisePositions"].as_array().is_none_or(Vec::is_empty){return Ok(None);}
 let facts=facts.iter().filter(|f|f.atom.validate(true).is_ok()&&f.valid.contains(time)&&matches!(f.epistemic,Epistemic::Observed|Epistemic::Trusted)).map(|f|(**f).clone()).collect::<Vec<_>>();if facts.is_empty(){return Ok(None);}
 let input_atoms=facts.iter().map(|f|f.atom.clone()).collect::<Vec<_>>();let input=json!({"facts":input_atoms,"query":query});
 let input_digest=hash(&input);let relation_digest=semantic::original_relational_input_pin(&input_atoms)?;
 let digest=asterion_store::operative::digest("control.inductive.relational.recurrence",&program).map_err(|e|e.to_string())?;
 let allowance=(*work/3).max(1);let native=match crate::cognition::continuation::run(&program,&input,&json!({"steps":allowance,"memoryBytes":memory/2}),c){Ok(r)=>r,Err(e)if e.starts_with("E_CANCELLED")=>return Err(e),Err(e)=>return Ok(Some(incomplete("current-finite-recurrence-execution-unresolved",json!(e))))};
 *work=work.saturating_sub(native["receipt"]["stepsThisGrant"].as_u64().unwrap_or(allowance));
 if native["state"]!="completed"{return Ok(Some(incomplete("current-finite-recurrence-execution-unresolved",native["blocker"].clone())));}
 let outcomes=native["result"].as_array().ok_or("E_INTEGRITY: native recurrent query enumeration output")?;
 let mut native_atoms=BTreeMap::<String,Atom>::new();for v in outcomes{let a:Atom=serde_json::from_value(v.clone()).map_err(|e|e.to_string())?;if a.validate(true).is_err()||!semantic::unify_atom(query,&a,&mut Bindings::new())?||native_atoms.insert(a.key(),a).is_some(){return Err("E_INTEGRITY: recurrent query returned invalid/duplicate ground result".into());}}
 let mut current_rule=rule.clone();current_rule.sources=lease.iter().cloned().collect();current_rule.epistemic=Epistemic::Hypothesis;
 let mut state=ReasonState::new(facts.clone(),vec![current_rule.clone()])?;
 let reason_allowance=(work.saturating_mul(2)/3).max(1).min(*work);if reason_allowance==0{return Ok(Some(incomplete("current-temporal-source-proof-grant-exhausted",Value::Null)));}
 let progress=state.advance_native(reason_allowance,memory/2,std::slice::from_ref(query),c)?;
 *work=work.saturating_sub(progress["progress"]["workThisGrant"].as_u64().unwrap_or(reason_allowance));if progress["complete"]!=true{return Ok(Some(incomplete("current-temporal-source-proof-unresolved",progress["suspensionReason"].clone())));}
 let proof=semantic::execute_cancelable(&json!({"operation":"cognition.semantic.verify","facts":facts,"rules":[current_rule],"beliefs":state.beliefs,"workGrant":*work,"memoryBytes":memory/2}),c)?;
 *work=work.saturating_sub(proof["progress"]["workThisGrant"].as_u64().unwrap_or(0));if proof["verified"]!=true{return Ok(Some(incomplete("current-source-temporal-derivation-verification-unresolved",proof["blocker"].clone())));}
 let mut proof_targets=BTreeMap::<String,Vec<usize>>::new();for(i,b)in state.beliefs.iter().enumerate(){let Some(b)=b.as_ref()else{continue;};if b.rule.is_none()||!b.epistemic.conditional()||!b.valid.contains(time)||!semantic::unify_atom(query,&b.atom,&mut Bindings::new())?{continue;}proof_targets.entry(b.atom.key()).or_default().push(i);}
 if native_atoms.keys().collect::<BTreeSet<_>>()!=proof_targets.keys().collect::<BTreeSet<_>>(){return Ok(Some(incomplete("current-native-recurrence-and-temporal-proof-disagree",json!({"actualOwnedClosureGroundResultCount":native_atoms.len(),"actualVerifiedConditionalGroundResultCount":proof_targets.len(),"actualTemporalOrSourceScopeRequiresReview":true}))));}
 let result_digest=hash(&native["result"]);let verification_digest=hash(&json!({"state":proof["state"],"derived":proof["derived"],"actualVerifiedSemanticResult":proof["verified"],"checkpointRevision":proof["checkpoint"]["revision"]}));
 let proof_row_count=proof_targets.values().map(Vec::len).sum::<usize>();let original_by_id=facts.iter().map(|f|(f.id.clone(),f)).collect::<BTreeMap<_,_>>();let mut original_by_atom=BTreeMap::<String,Vec<&Fact>>::new();for f in &facts{original_by_atom.entry(f.atom.key()).or_default().push(f);}
 let mut rows=Vec::new();for(key,conclusion)in native_atoms{
  let mut candidates=proof_targets.remove(&key).unwrap_or_default();candidates.sort_by_key(|i|state.beliefs[*i].as_ref().map(|b|(b.bases.len(),b.parents.len(),*i)).unwrap_or((usize::MAX,usize::MAX,*i)));
  let mut chosen=None;for index in candidates{let Some(trace)=source_trace(&state,index,&original_by_id,&original_by_atom,work,memory/8,c)?else{continue;};let clear=trace.2.is_empty();if chosen.is_none()||clear{chosen=Some(trace);}if clear{break;}}
  let Some((trace,support,contrary,validity))=chosen else{return Ok(Some(incomplete("current-source-recurrence-proof-trace-resource-unresolved",Value::Null)));};
  let mut bindings=Bindings::new();if !semantic::unify_atom(query,&conclusion,&mut bindings)?{return Err("E_INTEGRITY: current recurrent proof query binding".into());}
  let native_receipt=json!({"actualCurrentNativeSourceRecurrenceProof":true,"actualCurrentNativeQueryEnumerationProof":true,"actualCurrentExecutableProgramDigest":digest,"actualCurrentProgramIsExactQualifiedIncumbent":false,"actualCurrentOriginalQueryInputDigest":input_digest,"actualCurrentOriginalInputRelationDigest":relation_digest,"actualCurrentEnumerationResultsDigest":result_digest,"actualCurrentEnumerationDistinctConclusionCount":outcomes.len(),"actualCurrentEnumerationProofRowCount":proof_row_count,"actualCurrentGroundedConclusionWitnessDigest":hash(&json!(conclusion)),"actualCurrentConditionalPremisesSupported":contrary.is_empty(),"actualCurrentExecutionReceipt":native["receipt"],"actualVerifiedCurrentTemporalProofReplayDigest":verification_digest,"actualExactCurrentSourceRecurrenceProof":trace,"actualCurrentSourceRecurrenceBasis":basis,"actualOriginalSourceRecurrenceIndependentlyQualified":true,"absenceIsNotAnObservedNegative":true,"actualCurrentIndependentOutcomeStillRequired":true});
  rows.push(CurrentProof{conclusion,bindings,native:native_receipt,support,verified:contrary.is_empty(),contrary,validity:vec![validity]});
 }
 Ok(Some(Study{proofs:rows,disposition:json!({"state":"complete-current-source-recurrent-conditional-proof","actualSourceRecurrenceProofComplete":true,"actualCurrentNativeAndTemporalProofResultsAgree":true,"actualCurrentConditionalResultCount":outcomes.len(),"worldTruthEstablished":false})}))
}
