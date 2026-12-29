//! Shared executive handoff from the ordinary native original-source read.
//! A requested scope, a candidate interpretation and a supported answer
//! are different objects. Match exact original source bytes and native
//! meaning before accepting any observer result. Keep full compatible
//! binding tuples and original occurrence identities; never infer
//! completion from row counts, nearby source captions, or label equality.
use super::*;
use crate::cognition::semantic::Atom;

const VERSION:&str="asterion.control.native-original-source-obligation-outcomes/1";
fn digest(v:&Value)->String{
 use sha2::{Digest,Sha256};
 struct Sink(Sha256);
 impl std::io::Write for Sink{fn write(&mut self,bytes:&[u8])->std::io::Result<usize>{self.0.update(bytes);Ok(bytes.len())}fn flush(&mut self)->std::io::Result<()>{Ok(())}}
 let mut sink=Sink(Sha256::new());if serde_json::to_writer(&mut sink,v).is_err(){return String::new();}format!("{:x}",sink.0.finalize())
}
fn sha(s:&str)->String{asterion_store::persistence::hash(s.as_bytes())}
fn valid_digest(v:&Value)->bool{v.as_str().is_some_and(|s|s.len()==64&&s.bytes().all(|b|b.is_ascii_hexdigit()))}
fn occurrence(scene:&Value,id:&str)->bool{
 let o=&scene["occurrences"][id];o["id"]==id&&o["scope"].is_object()&&o["sourceRoot"].as_str().is_some_and(|v|!v.is_empty())&&o["sourceFacts"].as_array().is_some_and(|a|!a.is_empty())
}
fn relation(scene:&Value,id:&str)->bool{
 let r=&scene["relations"][id];r["id"]==id&&r["from"].as_str().is_some_and(|v|occurrence(scene,v))&&r["to"].as_str().is_some_and(|v|occurrence(scene,v))&&r["sourceFacts"].as_array().is_some_and(|v|!v.is_empty())
}
fn collect_values(scene:&Value,v:&Value,out:&mut BTreeSet<String>){
 match v{Value::String(id)=>{if occurrence(scene,id){out.insert(id.clone());}},Value::Array(a)=>for x in a{collect_values(scene,x,out);},Value::Object(o)=>for x in o.values(){collect_values(scene,x,out);},_=>{}}
}
/// Materialize exact original source identities in the canonical proof
/// demand, including tuple roles whose identity is never a text label.
pub(super) fn binding_identity_selection(scene:&Value,row:&Value,occ:&mut BTreeSet<String>,rels:&mut BTreeSet<String>){
 for p in row["actualSourceBindingProofAlternatives"].as_array().into_iter().flatten(){
  collect_values(scene,&p["actualConsistentOriginalConstantSourceBindings"],occ);collect_values(scene,&p["actualOriginalConstantSourceMentionBindings"],occ);
  for x in p["actualJointSourceVariableBindings"].as_array().into_iter().flatten(){collect_values(scene,&x["actualSourceBinding"],occ);}
  for x in p["actualOriginalJointSourceAtomWitnesses"].as_array().into_iter().flatten(){collect_values(scene,&x["actualConditionalBoundSourceAtom"]["arguments"],occ);
   let w=&x["actualOriginalSourceProof"];let mut stack=vec![w];while let Some(v)=stack.pop(){match v{Value::Object(m)=>{
     for key in ["actualOriginalSourceRelationId","actualSceneRelationId","actualOriginalSceneRelationId"]{if let Some(id)=m.get(key).and_then(Value::as_str).filter(|id|relation(scene,id)){rels.insert(id.into());}}
     for key in ["actualOriginalSourceRelationIds","actualSourceRelationIds","actualRequiredOriginalSourceRelationIds","actualSupportingOriginalRelationIds"]{for id in m.get(key).and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_str).filter(|id|relation(scene,id)){rels.insert(id.into());}}
     stack.extend(m.values());},Value::Array(a)=>stack.extend(a),_=>{}}}
  }
 }
 for id in rels.clone(){let r=&scene["relations"][&id];for k in ["from","to"]{if let Some(v)=r[k].as_str().filter(|v|occurrence(scene,v)){occ.insert(v.into());}}}
}
fn identity(scene:&Value,id:&str,live:&BTreeSet<String>)->Option<Value>{
 if !occurrence(scene,id){return None;}let o=&scene["occurrences"][id];let root=o["sourceRoot"].as_str()?;if !live.contains(root){return None;}
 let refs=o["sourceFacts"].as_array()?;if refs.is_empty()||refs.iter().any(|r|!r["sourceRoot"].as_str().is_some_and(|v|live.contains(v))||!(valid_digest(&r["sourceFactDigest"])&&r["sourceFactId"].is_string()||valid_digest(&r["sourceArtifactSha256"])&&valid_digest(&r["sourceByteSpanDigest"])&&r["sourceByteSpan"].is_array())){return None;}
 let body=json!([o["sourceRoot"],o["sourceNode"],o["scope"],o["sourceFacts"],o["normalizedBounds"],o["sourceInterval"]]);
 Some(json!({"actualOriginalSourceOccurrenceId":id,"actualSourceOccurrenceDigest":digest(&body),"actualOriginalSourceRoot":root,"actualOriginalSourceNode":o["sourceNode"],"actualOriginalSourceCoordinateScope":o["scope"],"actualOriginalProjectedBounds":o["normalizedBounds"],"actualOriginalSourceInterval":o["sourceInterval"],"actualExactOriginalSourceFactReferenceDigest":digest(&o["sourceFacts"]),"actualSourceObservationIdentityNotPhysicalObjectEquality":true}))
}
fn exact_span(s:&Interaction,v:&Value,clause:&Value,hash:&Value)->Option<(usize,usize)>{
 let (a,b)=span(v)?;let raw=s.text.get(a..b)?;if raw.is_empty()||clause!=raw||hash!=sha(raw){return None;}Some((a,b))
}
fn atom_set(v:&Value)->Option<Vec<String>>{
 let rows=v.as_array()?;if rows.is_empty(){return None;}let mut out=Vec::new();for row in rows{let atom=serde_json::from_value::<Atom>(row.clone()).ok()?;if atom.validate(false).is_err(){return None;}out.push(atom.key());}out.sort();Some(out)
}
fn selected_ids(scene:&Value,row:&Value)->(BTreeSet<String>,BTreeSet<String>){
 let mut o=row["actualSelectedSourceOccurrenceIds"].as_array().into_iter().flatten().filter_map(Value::as_str).filter(|v|occurrence(scene,v)).map(str::to_owned).collect();let mut r=row["actualSelectedSourceRelationIds"].as_array().into_iter().flatten().filter_map(Value::as_str).filter(|v|relation(scene,v)).map(str::to_owned).collect();binding_identity_selection(scene,row,&mut o,&mut r);(o,r)
}
fn uuid_scope(s:&Interaction,p:(usize,usize),native:&Value,kind:&str)->String{
 digest(&json!([s.source,[p.0,p.1],sha(s.text.get(p.0..p.1).unwrap_or("")),digest(native),kind]))
}
#[derive(Clone)]struct Obligation{span:(usize,usize),meaning:Value,kind:String,operations:BTreeSet<String>,unrecognized:bool,negative:bool,parse_deferred:bool}
fn obligations(s:&Interaction,reading:&Value)->Vec<Obligation>{
 let prepared=&reading["actualPreparedOriginalNativeSourceGoalScopes"];let mut out=Vec::new();let mut seen=BTreeSet::new();
 if prepared["schema"]=="asterion.control.prepared-original-native-source-goal-scopes/1"&&prepared["actualOriginalObjectiveSource"]==s.source&&prepared["actualOriginalObjectiveSha256"]==sha(&s.text){
  for r in prepared["actualOriginalSourceNativeClauseScopes"].as_array().into_iter().flatten(){let Some(p)=exact_span(s,&r["actualOriginalObjectiveSpan"],&r["actualOriginalObjectiveClause"],&r["actualOriginalObjectiveClauseSha256"])else{continue};let m=r["actualOriginalNativeClauseMeaning"].clone();let ops=r["actualNativeOperationCandidateWitnesses"].as_array().into_iter().flatten().filter_map(|x|x["operationId"].as_str()).map(str::to_owned).collect::<BTreeSet<_>>();
   let negative=r["actualOriginalNegativeDirective"]==true;let unrecognized=r["actualOriginalUnrecognizedScope"]==true||m.is_null();let kind=if negative{"original-negative-directive"}else if unrecognized{"original-source-scope-unrecognized"}else if matches!(m["act"].as_str(),Some("query"|"count-query"|"alternative-query"))&&atom_set(&m["atoms"]).is_some(){"native-conjunctive-source-query"}else if m["act"]=="counterfactual-query"{"source-native-counterfactual"}else{"native-source-operation"};
   let key=uuid_scope(s,p,&m,kind);if seen.insert(key){out.push(Obligation{span:p,meaning:m,kind:kind.into(),operations:ops,unrecognized,negative,parse_deferred:r["actualOriginalNativeScopeParseResourceDeferred"]==true});}
  }
 }
 // The original native compound parser and independent operation grounding
 // may retain an exact narrower unresolved scope. A broader nearby answer
 // cannot silently certify that source obligation.
 for row in reading["actualIndependentSourceObligationAnswers"].as_array().into_iter().flatten().filter(|r|r["actualOriginalNativeUnresolvedOperationScope"].is_object()||r["actualPriorOriginalCompoundClauseScope"].is_object()){
  let Some(p)=exact_span(s,&row["actualOriginalObjectiveSpan"],&row["actualOriginalObjectiveClause"],&row["actualOriginalObjectiveClauseSha256"])else{continue};if out.iter().any(|r|r.span==p&&r.unrecognized){continue;}
  let meaning=Value::Null;let kind="original-source-operation-scope-unresolved";let key=uuid_scope(s,p,&meaning,kind);if seen.insert(key){out.push(Obligation{span:p,meaning,kind:kind.into(),operations:BTreeSet::new(),unrecognized:true,negative:false,parse_deferred:false});}
 }
 // No valid prepared source inventory is itself an unresolved obligation,
 // not evidence that the source reader had nothing to answer.
 if out.is_empty()&&!s.text.is_empty(){out.push(Obligation{span:(0,s.text.len()),meaning:Value::Null,kind:"original-source-scope-unrecognized".into(),operations:BTreeSet::new(),unrecognized:true,negative:false,parse_deferred:false});}
 out.sort_by_key(|r|(r.span.0,r.span.1,r.kind.clone()));out
}
fn query_matches(o:&Obligation,row:&Value)->(bool,bool){
 if row["actualAcquiredObligationKind"]!="native-conjunctive-source-query"{return (false,false);}
 if o.unrecognized&&!o.negative{let continuation=&row["actualOriginalNativeReferenceContinuation"];let proof=&continuation["actualOriginalSourceContinuationEvidence"];let candidate=&continuation["actualConditionalNativeFollowupMeaning"];let exact_prior=valid_digest(&proof["actualExactPreviousJointSourceBindingTupleDigest"])&&proof["actualPriorOriginalQueryScope"].is_object()&&proof["actualPriorOriginalQuerySource"].is_object();let inherited=proof["actualInheritedOriginalQueryRelationPredicate"]==true&&proof["actualCurrentConditionalSourceOccurrence"].is_string()&&proof["actualRevalidatedPriorSourceOccurrence"].is_string()||proof["actualInheritedExactNativeQueryNoNewPredicate"]==true&&proof["actualCurrentOriginalNativeDeicticRoleWitnesses"].as_array().is_some_and(|v|!v.is_empty());
  return (exact_prior&&inherited&&candidate==&row["actualOriginalNativeClauseMeaning"]&&atom_set(&candidate["atoms"])==atom_set(&row["actualNativeQueryAtoms"]),false);
 }
 if o.kind!="native-conjunctive-source-query"{return (false,false);}let Some(original)=atom_set(&o.meaning["atoms"])else{return (false,false);};
 if row["actualSourceObligationState"]=="conditional-common-native-source-proof"{
  let common=&row["actualIndependentlyQualifiedCommonNativeSourceProof"];return (common["actualOriginalNativeSourceClauseNotReparsed"]==true&&atom_set(&common["actualOriginalNativeSourceQuery"]).as_ref()==Some(&original),false);
 }
 let Some(actual)=atom_set(&row["actualNativeQueryAtoms"])else{return (false,false);};let matching=actual==original&&row["actualOriginalNativeClauseMeaning"]["act"]==o.meaning["act"];
 if matching{return (true,true);}
 let continuation=&row["actualOriginalNativeReferenceContinuation"];let proof=&continuation["actualOriginalSourceContinuationEvidence"];let candidate=&continuation["actualConditionalNativeFollowupMeaning"];
 let derived=continuation.is_object()&&candidate==&row["actualOriginalNativeClauseMeaning"]&&atom_set(&candidate["atoms"]).as_ref()==Some(&actual)&&
 (proof["actualOriginalNativeReferenceBindings"].as_object().is_some_and(|x|!x.is_empty())||proof["actualInheritedOriginalQueryRelationPredicate"]==true||proof["actualInheritedExactNativeQueryNoNewPredicate"]==true);
 (derived,false)
}
fn tuples(scene:&Value,row:&Value,live:&BTreeSet<String>,work:&mut u64,memory:&mut u64,c:&AtomicBool)->Result<(Vec<Value>,BTreeSet<String>,bool,bool),String>{
 let mut out=vec![];let mut selected=BTreeSet::new();let mut seen=BTreeSet::new();let mut complete=true;let mut conflict=false;
 let queries=atom_set(&row["actualNativeQueryAtoms"]);
 for p in row["actualSourceBindingProofAlternatives"].as_array().into_iter().flatten(){if c.load(Ordering::Acquire){return Err("E_CANCELLED: native source obligation binding outcomes".into());}if *work==0{complete=false;break;}*work-=1;
  let witnesses=p["actualOriginalJointSourceAtomWitnesses"].as_array().map(Vec::as_slice).unwrap_or(&[]);let reported=atom_set(&json!(witnesses.iter().map(|w|&w["actualNativeQueryAtom"]).collect::<Vec<_>>()));
  if queries.is_none()||queries!=reported||witnesses.iter().any(|w|!w["actualConditionalBoundSourceAtom"].is_object()||!w["actualOriginalSourceProof"].is_object()){complete=false;continue;}
  let constants=&p["actualConsistentOriginalConstantSourceBindings"];let mentions=&p["actualOriginalConstantSourceMentionBindings"];let vars=p["actualJointSourceVariableBindings"].as_array().map(Vec::as_slice).unwrap_or(&[]);let bindings=vars.iter().filter_map(|v|Some((v["actualNativeVariable"].as_str()?.to_owned(),v.get("actualSourceBinding")?.clone()))).collect::<BTreeMap<_,_>>();if bindings.len()!=vars.len(){complete=false;continue;}
  let mut roles=BTreeSet::new();collect_values(scene,constants,&mut roles);collect_values(scene,mentions,&mut roles);for v in bindings.values(){collect_values(scene,v,&mut roles);}for w in witnesses{collect_values(scene,&w["actualConditionalBoundSourceAtom"]["arguments"],&mut roles);}
  let identities=roles.iter().filter_map(|id|identity(scene,id,live)).collect::<Vec<_>>();if identities.len()!=roles.len()||roles.is_empty(){complete=false;continue;}
  let opposing=p["actualOpposingSourceRelationWitnesses"].as_array().is_some_and(|x|!x.is_empty());conflict|=opposing;let world=p["actualConditionalSceneInterpretationId"].clone();let domains=p["actualCompatibleSourceReferenceInterpretationIds"].clone();
  let key=digest(&json!([constants,mentions,bindings,world,domains]));if !seen.insert(key.clone()){continue;}
  let tuple=json!({"actualOriginalCompatibleSourceBindingTupleId":key,"constantSourceBindings":constants,"originalConstantSourceMentionBindings":mentions,"variableSourceBindings":bindings,"conditionalSceneInterpretationId":world,"compatibleSourceReferenceInterpretationIds":domains,"canonicalSourceOccurrenceIds":roles,"canonicalSourceOccurrenceIdentities":identities,"actualOriginalSourceBindingProofDigest":digest(p),"actualCompleteOriginalNativeQueryAtomWitnessDigests":witnesses.iter().map(digest).collect::<Vec<_>>(),"actualOpposingOriginalSourceEvidenceRetained":opposing,"actualJointBindingNotMarginalReferentCrossProduct":true});let cost=crate::cognition::engineering::resident_bytes(&tuple)?.saturating_mul(2);if cost>*memory{complete=false;break;}*memory-=cost;selected.extend(roles);out.push(tuple);
 }
 if row["actualDeferredSourceBindingProofPresentations"].as_u64().unwrap_or(0)>0{complete=false;}Ok((out,selected,complete,conflict))
}
fn count_complete(row:&Value)->bool{
 if row["actualOriginalNativeClauseMeaning"]["act"]!="count-query"{return true;}let c=&row["actualNativeSourceCountProof"];
 c["actualNativeCountTargetUnresolved"]!=true&&c["actualNativeCountTargetVariable"].is_string()&&c["actualSourceCountSearchCompleteForAdmittedWorlds"]==true&&c["actualCurrentSourceCountBindingMembershipComplete"]==true&&c["actualProjectionComparisonCompleteForAllMatchingBindings"]==true&&c["actualExactSameProjectionDeduplicatedCountsAcrossAdmittedWorlds"].as_array().is_some_and(|x|x.len()==1)&&c["actualConditionalProjectionWitnessCountsAcrossAdmittedWorlds"]==c["actualExactSameProjectionDeduplicatedCountsAcrossAdmittedWorlds"]
}
fn common_supported(row:&Value)->bool{
 let proof=&row["actualIndependentlyQualifiedCommonNativeSourceProof"];let receipt=&proof["actualCommonSourceProofAnswer"];receipt["schema"]=="asterion.control.ordinary-source-rule-dialogue/1"&&receipt["actualIndependentConditionalSourceAnswers"].as_array().is_some_and(|rows|!rows.is_empty()&&rows.iter().any(|p|p["actualCompleteConditionalSourceRuleProofs"].as_array().is_some_and(|r|!r.is_empty()&&r.iter().all(|w|w["sourceSupport"]=="conditionally-supported"))))
}
pub(super) fn build(s:&Interaction,scene:&Value,reading:&Value,grant:&Value,c:&AtomicBool)->Result<Value,String>{
 let reqs=obligations(s,reading);let rows=reading["actualIndependentSourceObligationAnswers"].as_array().map(Vec::as_slice).unwrap_or(&[]);let live=s.evidence.roots().map(str::to_owned).collect::<BTreeSet<_>>();let mut work=grant["work"].as_u64().unwrap_or(10000)/6;let mut memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20)/12;let count=reqs.len();let mut out=Vec::new();
 for (ordinal,o)in reqs.into_iter().enumerate(){if c.load(Ordering::Acquire){return Err("E_CANCELLED: original source obligation outcomes".into());}let raw=s.text.get(o.span.0..o.span.1).unwrap_or("");let id=uuid_scope(s,o.span,&o.meaning,&o.kind);let mut tuple_rows=vec![];let mut occ=BTreeSet::new();let mut rel=BTreeSet::new();let mut evidence=BTreeSet::new();let mut indices=BTreeSet::new();let mut exact_query_fulfilled=false;let mut contextually_recovered=false;let mut qualified_operations=BTreeSet::new();let mut conditional=false;let mut disputed=false;let mut resource=false;let mut provisional=false;
  for (i,row)in rows.iter().enumerate(){if span(&row["actualOriginalObjectiveSpan"])!=Some(o.span)||row["actualOriginalObjectiveClause"]!=raw{continue;}if work==0{resource=true;break;}work-=1;let status=row["actualSourceObligationState"].as_str().unwrap_or("unresolved");let canonical=row["actualCanonicalSourceDependencyClosureAvailable"]==true;let kind=row["actualAcquiredObligationKind"].as_str().unwrap_or("");let (query,exact)=query_matches(&o,row);
   let operation=o.operations.contains(kind);let ordinary_context=matches!(kind,"source-whole-scene-contextual-meaning"|"source-contextual-explanation"|"source-native-counterfactual")&&o.kind!="native-conjunctive-source-query";if !query&&!operation&&!ordinary_context{continue;}
   indices.insert(i);let (ids,relations)=selected_ids(scene,row);occ.extend(ids.iter().cloned());rel.extend(relations);if row["actualCanonicalOriginalSourceDependencyProof"].is_object(){evidence.insert(digest(&row["actualCanonicalOriginalSourceDependencyProof"]));}
   if status=="conditional-common-native-source-proof"{if query&&common_supported(row){conditional=true;evidence.insert(digest(&row["actualIndependentlyQualifiedCommonNativeSourceProof"]));}continue;}
   let(t,ids,tcomplete,opposed)=tuples(scene,row,&live,&mut work,&mut memory,c)?;let current_tuple_nonempty=!t.is_empty();occ.extend(ids);disputed|=opposed||status=="conditional-source-interpretation-contradicted-by-qualified-rule"||row["actualCanonicalOriginalSourceDependencyProof"]["actualIndependentSourceRuleContraryEvidence"]==true;for p in &t{if let Some(h)=p["actualOriginalSourceBindingProofDigest"].as_str(){evidence.insert(h.into());}}tuple_rows.extend(t);
   let retained=row["actualOriginalSourceWitnesses"].as_array().is_some_and(|v|!v.is_empty());
   if query&&matches!(status,"conditional-source-joint-binding"|"conditional-source-reference-interpretation-alternative"){
    let unambiguous=row["actualOriginalNativeReferenceContinuation"]["actualCompetingReferenceScopeRetained"]!=true&&status=="conditional-source-joint-binding";let complete=row["actualSourceBindingSearchComplete"]==true&&row["actualOriginalSourceConstantMentionIdentityComplete"]!=false&&tcomplete&&count_complete(row);resource|=!complete;
    let direct_scoped=row["actualSourceBindingProofAlternatives"].as_array().is_some_and(|rs|!rs.is_empty()&&rs.iter().all(|p|p["actualOriginalJointSourceAtomWitnesses"].as_array().is_some_and(|ws|!ws.is_empty()&&ws.iter().all(|w|matches!(w["actualSourceQualifier"].as_str(),Some("source-coordinate-measured-relation"|"conditional-qualified-original-observer-relative-source-relationship"|"exact-original-observed-source-role-context-path"))))));
    if canonical&&current_tuple_nonempty&&!disputed{conditional=true;contextually_recovered|=o.unrecognized;if exact&&unambiguous&&complete&&direct_scoped{exact_query_fulfilled=true;}}
    else{provisional|=retained;}
   }else if operation&&status=="source-qualified"&&canonical&&retained{
    let native=row.get("actualOriginalNativeClauseMeaning").or_else(||row.get("actualNativeClauseMeaning"));if native.is_some_and(|v|v==&o.meaning){qualified_operations.insert(kind.to_owned());}conditional=true;
   }
   else if canonical&&retained&&matches!(status,"conditional-source-contextual-explanation"|"conditional-source-counterfactual"|"source-qualified"){conditional=true;}
   else if retained{provisional=true;}
   if status.contains("deferred")||row["actualDeferredSourceBindingProofPresentations"].as_u64().unwrap_or(0)>0{resource=true;}
  }
  let identities=occ.iter().filter_map(|v|identity(scene,v,&live)).collect::<Vec<_>>();let identity_complete=identities.len()==occ.len();let world_alts=tuple_rows.iter().map(|t|digest(&t["conditionalSceneInterpretationId"])).collect::<BTreeSet<_>>();let reference_alts=tuple_rows.iter().map(|t|digest(&t["compatibleSourceReferenceInterpretationIds"])).collect::<BTreeSet<_>>();
  let joint=&scene["actualJointSceneInference"];let domain_complete=tuple_rows.iter().all(|t|t["conditionalSceneInterpretationId"].is_null()&&t["compatibleSourceReferenceInterpretationIds"].is_null())||joint["exactBestForAdmittedSourceFactors"]==true&&joint["allAlternativeDomainsIndependentlyExcludedAndSolved"]==true&&joint["actualAlternativeInterpretationsDeferredFromPresentation"].as_u64()==Some(0);
  let exact_source_query_answer=exact_query_fulfilled&&domain_complete&&scene["actualOriginalSourceSceneResourceProjectionIncomplete"]!=true&&world_alts.len()<=1&&reference_alts.len()<=1&&!tuple_rows.is_empty()&&identity_complete&&!disputed&&!resource;
  let operation_fulfilled=o.kind=="native-source-operation"&&!o.operations.is_empty()&&o.operations.is_subset(&qualified_operations)&&identity_complete&&!occ.is_empty()&&!disputed&&!resource;
  let state=if o.unrecognized&&contextually_recovered&&!disputed{"conditional"}else if o.parse_deferred&&o.unrecognized{"deferred"}else if o.unrecognized||o.negative{"unresolved"}else if disputed{"conflicting"}else if exact_source_query_answer||operation_fulfilled{"fulfilled"}else if conditional{"conditional"}else if resource{"deferred"}else{"unresolved"};
  let mut row=json!({"obligationId":id,"originalSpan":[o.span.0,o.span.1],"originalClause":raw,"originalClauseSha256":sha(raw),"nativeMeaningDigest":digest(&o.meaning),"originalObligationKind":o.kind,"originalRequestedNativeOperationIds":o.operations,"state":state,"canonicalSourceOccurrenceIds":occ,"canonicalSourceRelationIds":rel,"canonicalSourceOccurrenceIdentities":identities,"compatibleBindingTuples":tuple_rows,"originalEvidenceDigests":evidence,"proofRowIndices":indices,"actualOriginalSourceRoleBindingSearchResourceDeferred":resource||o.parse_deferred,"actualProvisionalSourceInterpretationEvidenceRetained":provisional,"actualOriginalSourceClauseMeaningRecognized":!o.unrecognized,"actualOriginalSourceScopeRecoveredThroughExactPriorJointReference":contextually_recovered,"actualOriginalNegativeDirectiveRetained":o.negative,"actualSourceScopedRequestOutcomeNotPhysicalWorldTruth":true});
  let cost=crate::cognition::engineering::resident_bytes(&row)?.saturating_mul(2);if cost>memory{
   row["state"]=json!(if disputed{"conflicting"}else{"deferred"});row["canonicalSourceOccurrenceIdentities"]=json!([]);row["compatibleBindingTuples"]=json!([]);row["actualOriginalSourceOutcomePresentationResourceDeferred"]=true.into();
  }else{memory-=cost;}row["originalObligationOrdinal"]=json!(ordinal);out.push(row);
 }
 let complete_source_admission=scene["actualOrdinarySharedPerceptualSourceAcquisition"]["actualSourceGraphNotAdmittedOrInsufficient"]!=true&&scene["actualOriginalSourceSceneResourceProjectionIncomplete"]!=true;let all=count>0&&out.len()==count&&out.iter().all(|r|r["state"]=="fulfilled")&&complete_source_admission;let states=out.iter().fold(BTreeMap::<String,usize>::new(),|mut m,r|{*m.entry(r["state"].as_str().unwrap_or("unresolved").into()).or_default()+=1;m});
 Ok(json!({"schema":VERSION,"actualOriginalObjectiveSource":s.source,"actualOriginalObjectiveSha256":sha(&s.text),"actualOriginalSourceObligationOutcomes":out,"actualOriginalSourceOutcomeStateCounts":states,"actualAllOriginalSourceObligationsFulfilled":all,"actualOriginalSourceAdmissionSufficientForFullObjective":complete_source_admission,"actualOriginalSourceRequestCoverageNotRawObserverRowCount":true,"physicalWorldIdentityCausationOrTruthEstablished":false,"externalEffectsAuthorized":false}))
}

/// The learning/history signal is the independently fulfilled original
/// request *as delivered*, not graph acquisition or presence of an answer.
/// An incomplete or conditional result is useful evidence of a gap, never
/// a resolved invocation; legacy non-ledger surfaces remain unassessed.
pub(super) fn delivered_experience(s:&Interaction,scene:&Value,reading:&Value,recovery:bool,surfaced:bool)->(Option<bool>,Value){
 let ledger=&reading["actualOriginalSourceObligationOutcomeLedger"];let scope=ledger["schema"]==VERSION&&ledger["actualOriginalObjectiveSource"]==s.source&&ledger["actualOriginalObjectiveSha256"]==sha(&s.text);
 let outcomes=ledger["actualOriginalSourceObligationOutcomes"].as_array();let surface=&reading["actualVisualExplanatoryCommunicativeProgram"];let surface_rows=surface["actualOriginalSourceObligationSurfaceOutcomes"].as_array();
 let complete_surface=outcomes.zip(surface_rows).is_some_and(|(o,p)|!o.is_empty()&&o.len()==p.len()&&o.iter().all(|r|p.iter().any(|v|v["obligationId"]==r["obligationId"]&&v["originalSpan"]==r["originalSpan"]&&v["originalClauseSha256"]==r["originalClauseSha256"]&&v["state"]=="fulfilled"&&v["actualOriginalObligationSourceAnswerSurfaced"]==true)))&&surface["actualDeferredDistinctSourceSurfaceSentenceCount"].as_u64()==Some(0);
 let source_complete=scene["actualOrdinarySharedPerceptualSourceAcquisition"]["actualSourceGraphNotAdmittedOrInsufficient"]!=true&&scene["actualOriginalSourceSceneResourceProjectionIncomplete"]!=true;
 let full=scope&&ledger["actualAllOriginalSourceObligationsFulfilled"]==true&&complete_surface&&source_complete&&!recovery&&surfaced;
 let resolved=if full{Some(true)}else if scope||recovery||!source_complete{Some(false)}else{None};
 let receipt=json!({"actualOriginalObjectiveSource":s.source,"actualOriginalObjectiveSha256":sha(&s.text),"actualOriginalSourceOutcomeLedgerVerified":scope,"actualOriginalSourceObligationOutcomeStateCounts":ledger["actualOriginalSourceOutcomeStateCounts"],"actualOriginalUnfulfilledSourceObligations":outcomes.into_iter().flatten().filter(|r|r["state"]!="fulfilled").map(|r|json!({"obligationId":r["obligationId"],"originalSpan":r["originalSpan"],"state":r["state"]})).collect::<Vec<_>>(),"actualOriginalSourceGraphAdmissionSufficient":source_complete,"actualOriginalCompoundRecoveryStillUnresolved":recovery,"actualDeliveredCompleteOriginalSourceAnswerSurface":complete_surface&&surfaced,"actualWholeOriginalObjectiveResolvedForMechanismHistory":full,"actualNativeSourceEvidenceAcquisitionOrPartialAnswerNotResolvedCompetency":true,"actualIndependentlyDemonstratedGeneralizedCompetency":false});
 (resolved,receipt)
}
