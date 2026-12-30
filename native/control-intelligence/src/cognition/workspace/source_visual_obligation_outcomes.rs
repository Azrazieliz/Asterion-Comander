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
 fn selected_reference_dependencies(scene:&Value,w:&Value,occ:&mut BTreeSet<String>,rels:&mut BTreeSet<String>){
  let mut stack=vec![w];while let Some(v)=stack.pop(){match v{Value::Object(m)=>{
   for key in ["actualOriginalSourceOccurrenceId","actualSelectedOriginalSourceOccurrenceId","actualOriginalOcrSourceOccurrenceId"]{if let Some(id)=m.get(key).and_then(Value::as_str).filter(|id|occurrence(scene,id)){occ.insert(id.into());}}
   for key in ["actualOriginalSourceOccurrenceIds","actualSourceOccurrenceIds","actualRequiredOriginalSourceOccurrenceIds"]{for id in m.get(key).and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_str).filter(|id|occurrence(scene,id)){occ.insert(id.into());}}
   for key in ["actualOriginalSourceRelationId","actualSceneRelationId","actualOriginalSceneRelationId","actualOriginalCrossModalSourceRelationId"]{if let Some(id)=m.get(key).and_then(Value::as_str).filter(|id|relation(scene,id)){rels.insert(id.into());}}
   for key in ["actualOriginalSourceRelationIds","actualSourceRelationIds","actualRequiredOriginalSourceRelationIds","actualSupportingOriginalRelationIds"]{for id in m.get(key).and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_str).filter(|id|relation(scene,id)){rels.insert(id.into());}}
   stack.extend(m.values());},Value::Array(a)=>stack.extend(a),_=>{}}}
 }
 for p in row["actualSourceBindingProofAlternatives"].as_array().into_iter().flatten(){
  collect_values(scene,&p["actualConsistentOriginalConstantSourceBindings"],occ);collect_values(scene,&p["actualOriginalConstantSourceMentionBindings"],occ);
  for x in p["actualJointSourceVariableBindings"].as_array().into_iter().flatten(){collect_values(scene,&x["actualSourceBinding"],occ);}
  for x in p["actualOriginalJointSourceAtomWitnesses"].as_array().into_iter().flatten(){collect_values(scene,&x["actualConditionalBoundSourceAtom"]["arguments"],occ);
   selected_reference_dependencies(scene,&x["actualOriginalSourceProof"],occ,rels);
   // The original native constant's occurrence can be conditional on a
   // separate exact source-role/attachment witness. An atom's relational
   // proof alone cannot qualify that source-reference substitution.
   selected_reference_dependencies(scene,&x["actualOriginalConstantSourceReferenceBindings"],occ,rels);
  }
 }
 // Earlier native reference resolution may have substituted occurrences
 // before atom binding. Retain the witnesses for THIS conditional tuple,
 // never the entire unrelated competing mention-domain inventory.
 let continuation=&row["actualOriginalNativeReferenceContinuation"]["actualOriginalSourceContinuationEvidence"];
 selected_reference_dependencies(scene,&continuation["actualSelectedOriginalNativeMentionReferenceWitnesses"],occ,rels);
 for id in rels.clone(){let r=&scene["relations"][&id];for k in ["from","to"]{if let Some(v)=r[k].as_str().filter(|v|occurrence(scene,v)){occ.insert(v.into());}}}
}

fn identity(scene:&Value,id:&str,live:&BTreeSet<String>)->Option<Value>{
 if !occurrence(scene,id){return None;}let o=&scene["occurrences"][id];let root=o["sourceRoot"].as_str()?;if !live.contains(root){return None;}
 let refs=o["sourceFacts"].as_array()?;if refs.is_empty()||refs.iter().any(|r|!r["sourceRoot"].as_str().is_some_and(|v|live.contains(v))||!(valid_digest(&r["sourceFactDigest"])&&r["sourceFactId"].is_string()||valid_digest(&r["sourceArtifactSha256"])&&valid_digest(&r["sourceByteSpanDigest"])&&r["sourceByteSpan"].is_array())){return None;}
 let body=json!([o["sourceRoot"],o["sourceNode"],o["scope"],o["sourceFacts"],o["normalizedBounds"],o["sourceInterval"]]);
 Some(json!({"actualOriginalSourceOccurrenceId":id,"actualSourceOccurrenceDigest":digest(&body),"actualOriginalSourceRoot":root,"actualOriginalSourceNode":o["sourceNode"],"actualOriginalSourceCoordinateScope":o["scope"],"actualOriginalProjectedBounds":o["normalizedBounds"],"actualOriginalSourceInterval":o["sourceInterval"],"actualExactOriginalSourceFactReferenceDigest":digest(&o["sourceFacts"]),"actualSourceObservationIdentityNotPhysicalObjectEquality":true}))
}
fn exact_span(s:&Interaction,v:&Value,clause:&Value,hash:&Value)->Option<(usize,usize)>{
 let (a,b)=span(v)?;let raw=s.text.get(a..b)?;if raw.is_empty()||clause!=raw||hash.as_str()!=Some(sha(raw).as_str()){return None;}Some((a,b))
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
/// Revalidate the identity join actually used by each complete conjunctive
/// tuple, retaining original atom operands and distinct source occurrences.
fn role_join_witnesses(scene:&Value,proof:&Value,witnesses:&[Value],live:&BTreeSet<String>)->Option<Vec<Value>>{
 let mut out=vec![];let world=&proof["actualConditionalSceneInterpretationId"];
 for w in witnesses{
    let p=&w["actualOriginalSourceProof"];let Some(map)=p["actualCurrentSourceRoleJoinCanonicalKeys"].as_object()else{continue;};
    if p["actualOriginalSourceAtomRetainedAcrossRoleJoin"]!=w["actualConditionalBoundSourceAtom"]{return None;}
    let groups=p["actualExactCurrentSourceRoleJoinWitnesses"].as_array()?;
    for (from,to) in map{
        let to=to.as_str()?;if identity(scene,from,live).is_none()||identity(scene,to,live).is_none(){return None;}
        let group=groups.iter().find(|g|g["actualCurrentSourceJoinWorld"]==*world&&g["actualCanonicalSourceJoinOccurrence"]==to&&g["actualSourceOccurrenceIds"].as_array().is_some_and(|ids|ids.iter().any(|id|id==from)&&ids.iter().any(|id|id==to)))?;
        let valid=match group["actualOriginalSourceRoleJoinKind"].as_str(){
            Some("exact-same-source-projection")=>group["actualExactSameProjectionNotPhysicalObjectIdentity"]==true&&group["actualCompletePairwiseOriginalSourceProjectionJoinWitnesses"].as_array().is_some_and(|a|!a.is_empty())&&scene["occurrences"][from]["scope"]==scene["occurrences"][to]["scope"],
            Some("conditional-cross-source-role-correspondence")=>group["actualCrossSourceRoleJoinNotProjectionEqualityOrSharedCoordinateScope"]==true&&group["physicalObjectIdentityEstablished"]==false&&group["actualCompletePairwiseOriginalCrossSourceRoleCorrespondenceWitnesses"].as_array().is_some_and(|a|!a.is_empty()&&a.iter().all(|w|w["actualExactCurrentIdentifierAndContextRevalidated"]==true&&w["actualOriginalSourceRoleCorrespondenceRelationId"].as_str().is_some_and(|id|relation(scene,id)))),
            _=>false
        };
        if !valid{return None;}if !out.contains(group){out.push(group.clone());}
    }
 }
 Some(out)
}
fn tuples(scene:&Value,row:&Value,live:&BTreeSet<String>,work:&mut u64,memory:&mut u64,c:&AtomicBool)->Result<(Vec<Value>,BTreeSet<String>,bool,bool),String>{
 let mut out=Vec::<Value>::new();let mut selected=BTreeSet::new();let mut seen=BTreeMap::<String,usize>::new();let mut complete=true;let mut conflict=false;
 let queries=atom_set(&row["actualNativeQueryAtoms"]);
 for p in row["actualSourceBindingProofAlternatives"].as_array().into_iter().flatten(){if c.load(Ordering::Acquire){return Err("E_CANCELLED: native source obligation binding outcomes".into());}if *work==0{complete=false;break;}*work-=1;
  let witnesses=p["actualOriginalJointSourceAtomWitnesses"].as_array().map(Vec::as_slice).unwrap_or(&[]);let reported=atom_set(&json!(witnesses.iter().map(|w|&w["actualNativeQueryAtom"]).collect::<Vec<_>>()));
  if queries.is_none()||queries!=reported||witnesses.iter().any(|w|!w["actualConditionalBoundSourceAtom"].is_object()||!w["actualOriginalSourceProof"].is_object()){complete=false;continue;}
  let Some(identity_joins)=role_join_witnesses(scene,p,witnesses,live)else{complete=false;continue;};
  let constants=&p["actualConsistentOriginalConstantSourceBindings"];let mentions=&p["actualOriginalConstantSourceMentionBindings"];let vars=p["actualJointSourceVariableBindings"].as_array().map(Vec::as_slice).unwrap_or(&[]);let bindings=vars.iter().filter_map(|v|Some((v["actualNativeVariable"].as_str()?.to_owned(),v.get("actualSourceBinding")?.clone()))).collect::<BTreeMap<_,_>>();if bindings.len()!=vars.len(){complete=false;continue;}
  let mut roles=BTreeSet::new();collect_values(scene,constants,&mut roles);collect_values(scene,mentions,&mut roles);for v in bindings.values(){collect_values(scene,v,&mut roles);}for w in witnesses{collect_values(scene,&w["actualConditionalBoundSourceAtom"]["arguments"],&mut roles);}
  let identities=roles.iter().filter_map(|id|identity(scene,id,live)).collect::<Vec<_>>();if identities.len()!=roles.len()||roles.is_empty(){complete=false;continue;}
  let opposing=p["actualOpposingSourceRelationWitnesses"].as_array().is_some_and(|x|!x.is_empty());conflict|=opposing;let world=p["actualConditionalSceneInterpretationId"].clone();let domains=p["actualCompatibleSourceReferenceInterpretationIds"].clone();
  let key=digest(&json!([constants,mentions,bindings,world,domains]));
  let route=json!({"actualOriginalSourceBindingProofDigest":digest(p),"actualOriginalRouteSourceOccurrenceIds":roles,"actualCompleteOriginalNativeQueryAtomWitnessDigests":witnesses.iter().map(digest).collect::<Vec<_>>(),"actualOriginalRouteSourceRoleIdentityJoinWitnesses":identity_joins,"actualOpposingOriginalSourceEvidenceRetained":opposing});
  if let Some(i)=seen.get(&key).copied(){
      let t=&mut out[i];
      if t["actualIndependentOriginalSourceBindingProofRoutes"].as_array().is_some_and(|r|r.contains(&route)){continue;}
      let cost=crate::cognition::engineering::resident_bytes(&json!([&route,&identities]))?.saturating_mul(2);if cost>*memory{complete=false;break;}*memory-=cost;
      if let Some(r)=t["actualIndependentOriginalSourceBindingProofRoutes"].as_array_mut(){r.push(route);}
      let mut all=t["canonicalSourceOccurrenceIds"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect::<BTreeSet<_>>();all.extend(roles.clone());t["canonicalSourceOccurrenceIds"]=json!(all);
      if let Some(r)=t["canonicalSourceOccurrenceIdentities"].as_array_mut(){for v in identities{if !r.contains(&v){r.push(v);}}}
      if let Some(r)=t["actualOriginalCurrentWorldRoleIdentityJoinWitnesses"].as_array_mut(){for v in identity_joins{if !r.contains(&v){r.push(v);}}}
      if opposing{t["actualOpposingOriginalSourceEvidenceRetained"]=true.into();}selected.extend(roles);continue;
  }
  let tuple=json!({"actualOriginalCompatibleSourceBindingTupleId":key,"constantSourceBindings":constants,"originalConstantSourceMentionBindings":mentions,"variableSourceBindings":bindings,"conditionalSceneInterpretationId":world,"compatibleSourceReferenceInterpretationIds":domains,"canonicalSourceOccurrenceIds":roles,"canonicalSourceOccurrenceIdentities":identities,"actualOriginalSourceBindingProofDigest":digest(p),"actualIndependentOriginalSourceBindingProofRoutes":[route],"actualOriginalCurrentWorldRoleIdentityJoinWitnesses":identity_joins,"actualSourceRoleJoinCanonicalKeyNotNewObservationOrPhysicalObject":true,"actualCompleteOriginalNativeQueryAtomWitnessDigests":witnesses.iter().map(digest).collect::<Vec<_>>(),"actualOpposingOriginalSourceEvidenceRetained":opposing,"actualJointBindingNotMarginalReferentCrossProduct":true});let cost=crate::cognition::engineering::resident_bytes(&tuple)?.saturating_mul(2);if cost>*memory{complete=false;break;}*memory-=cost;selected.extend(roles);seen.insert(key,out.len());out.push(tuple);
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
fn current_world_ids(scene:&Value)->BTreeSet<String>{
 let mut ids=scene["actualJointSceneInference"]["actualCompetingWholeSceneInterpretations"].as_array().into_iter().flatten().filter_map(|w|w["conditionalSceneInterpretationId"].as_str()).map(str::to_owned).collect::<BTreeSet<_>>();
 if ids.is_empty(){ids.insert("measured-source-only".into());}ids
}
fn tuple_worlds(t:&Value,worlds:&BTreeSet<String>)->BTreeSet<String>{
 let mut out=worlds.clone();if let Some(w)=t["conditionalSceneInterpretationId"].as_str(){out.retain(|v|v==w);}
 if let Some(refs)=t["compatibleSourceReferenceInterpretationIds"].as_array(){out.retain(|w|refs.iter().any(|r|r==w));}out
}
fn tuple_value_key(t:&Value)->String{digest(&json!([t["constantSourceBindings"],t["originalConstantSourceMentionBindings"],t["variableSourceBindings"]]))}
/// Identical complete answers in every independently retained source world
/// remain meaningful even if unrelated contextual alternatives differ.
fn complete_world_binding_agreement(tuples:&[Value],worlds:&BTreeSet<String>)->bool{
 if tuples.is_empty(){return false;}
 let mut by_world=worlds.iter().map(|w|(w.clone(),BTreeSet::<String>::new())).collect::<BTreeMap<_,_>>();
 for t in tuples{let key=tuple_value_key(t);for w in tuple_worlds(t,worlds){if let Some(v)=by_world.get_mut(&w){v.insert(key.clone());}}}
 let Some(first)=by_world.values().next()else{return false;};!first.is_empty()&&by_world.values().all(|v|v==first)
}
fn original_mention_assignments(t:&Value,s:&Interaction)->Option<BTreeMap<String,Value>>{
 let mut bindings=BTreeMap::new();for m in t["originalConstantSourceMentionBindings"].as_array().into_iter().flatten(){
    let original=&m["actualOriginalNativeSourceMention"];if original["identity_qualified"]!=true{continue;}
    let Some((a,b))=span(&original["source_span"])else{continue;};
    let raw=s.text.get(a..b)?;let role=original["source_role"].as_str()?;
    let id=m["actualOriginalSourceOccurrenceId"].as_str()?;
    // Only the same exact current original grammatical mention is shared.
    // Repeated labels and local variable names never create cross-clause
    // identity requirements by themselves.
    let key=digest(&json!([s.source,a,b,sha(raw),role]));
    if bindings.get(&key).is_some_and(|x|x!=id){return None;}bindings.insert(key,json!(id));
 }Some(bindings)
}
/// Joint original-objective coverage must be realizable in a coherent
/// source interpretation, not just independently fulfillable clauses
/// whose proof worlds or exact reference assignments disagree.
fn coherent_objective_assignments(s:&Interaction,scene:&Value,rows:&[Value],work:&mut u64,memory:&mut u64,c:&AtomicBool)->Result<Value,String>{
 let worlds=current_world_ids(scene);let mut constrained=vec![];let mut occurrence_frequency=BTreeMap::<String,usize>::new();let mut deferred=false;
 for row in rows.iter().filter(|r|r["state"]=="fulfilled"){
    let Some(tuples)=row["compatibleBindingTuples"].as_array().filter(|r|!r.is_empty())else{continue;};
    let mut options=vec![];let mut keys=BTreeSet::<String>::new();
    for t in tuples{
        if c.load(Ordering::Acquire){return Err("E_CANCELLED: coherent original source objective assignments".into());}if *work==0{deferred=true;break;}*work-=1;
        let Some(binding)=original_mention_assignments(t,s)else{deferred=true;continue;};let compatible=tuple_worlds(t,&worlds);
        if compatible.is_empty(){continue;}
        keys.extend(binding.keys().cloned());
        options.push((t["actualOriginalCompatibleSourceBindingTupleId"].clone(),compatible,binding));
    }
    for k in keys{*occurrence_frequency.entry(k).or_default()+=1;}
    constrained.push((row["obligationId"].clone(),options));
 }
 let shared=occurrence_frequency.into_iter().filter(|(_,count)|*count>1).map(|(key,_)|key).collect::<BTreeSet<_>>();
 if constrained.is_empty()&&!deferred{return Ok(json!({"actualOriginalObjectiveCompatibleSourceAssignments":[],"actualOriginalFulfilledObligationWorldAndReferenceConstraints":0,"actualOriginalSharedExactMentionConstraintCount":0,"actualCompleteOriginalObjectiveSourceAssignmentSearch":true,"actualCompatibleWholeOriginalObjectiveSourceAssignmentExists":true,"actualNoAdditionalJointTupleConstraintsAcquired":true,"actualIndependentlyQualifiedSourceObligationsNotInterchangeable":true}));}
 let mut assignments=vec![];
 for world in worlds{
    if *work==0{deferred=true;break;}
    // State is only the exact shared mention assignment and one retained
    // witness route for that coherent assignment. Local bindings are kept
    // in the original per-obligation proofs rather than multiplied here.
    let mut states=BTreeMap::<String,(BTreeMap<String,Value>,Vec<Value>)>::from([(String::new(),(BTreeMap::new(),vec![]))]);let mut valid=true;
    for (obligation,options) in &constrained{
        let mut next=BTreeMap::<String,(BTreeMap<String,Value>,Vec<Value>)>::new();
        'alternatives:for (_, (binding,route)) in &states{for (tuple,compatible,mention) in options{
            if c.load(Ordering::Acquire){return Err("E_CANCELLED: coherent original objective source proof join".into());}if *work==0{deferred=true;break 'alternatives;}*work-=1;
            if !compatible.contains(&world){continue;}
            let mut merged=binding.clone();let mut conflict=false;for(k,v)in mention.iter().filter(|(k,_)|shared.contains(*k)){if merged.get(k).is_some_and(|x|x!=v){conflict=true;break;}merged.insert(k.clone(),v.clone());}if conflict{continue;}
            let signature=digest(&json!(merged));if next.contains_key(&signature){continue;}
            let mut proof=route.clone();proof.push(json!({"actualOriginalObligationId":obligation,"actualCompatibleOriginalJointSourceBindingTupleId":tuple}));
            let cost=crate::cognition::engineering::resident_bytes(&json!([&merged,&proof]))?.saturating_mul(2);if cost>*memory{deferred=true;break 'alternatives;}*memory-=cost;
            next.insert(signature,(merged,proof));
        }}
        if next.is_empty(){valid=false;break;}states=next;
    }
    if valid{for (_, (binding,route)) in states{assignments.push(json!({"actualCommonConditionalSourceWorld":world,"actualSharedExactOriginalMentionAssignments":binding,"actualCompatibleOriginalObligationProofRoutes":route,"actualSeparateSourceEvidenceNotPhysicalWorldTruth":true}));}}
 }
 Ok(json!({"actualOriginalObjectiveCompatibleSourceAssignments":assignments,"actualOriginalFulfilledObligationWorldAndReferenceConstraints":constrained.len(),"actualOriginalSharedExactMentionConstraintCount":shared.len(),"actualCompleteOriginalObjectiveSourceAssignmentSearch":!deferred,"actualCompatibleWholeOriginalObjectiveSourceAssignmentExists":!assignments.is_empty(),"actualIndependentlyQualifiedSourceObligationsNotInterchangeable":true}))
}
pub(super) fn build(s:&Interaction,scene:&Value,reading:&Value,grant:&Value,c:&AtomicBool)->Result<Value,String>{
 let reqs=obligations(s,reading);let rows=reading["actualIndependentSourceObligationAnswers"].as_array().map(Vec::as_slice).unwrap_or(&[]);let live=s.evidence.roots().map(str::to_owned).collect::<BTreeSet<_>>();let mut work=grant["work"].as_u64().unwrap_or(10000)/6;let mut memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20)/12;let count=reqs.len();let mut out=Vec::new();
 for (ordinal,o)in reqs.into_iter().enumerate(){if c.load(Ordering::Acquire){return Err("E_CANCELLED: original source obligation outcomes".into());}let raw=s.text.get(o.span.0..o.span.1).unwrap_or("");let id=uuid_scope(s,o.span,&o.meaning,&o.kind);let mut tuple_rows=vec![];let mut occ=BTreeSet::new();let mut rel=BTreeSet::new();let mut evidence=BTreeSet::new();let mut indices=BTreeSet::new();let mut exact_query_fulfilled=false;let mut contextually_recovered=false;let mut qualified_operations=BTreeSet::new();let mut conditional=false;let mut disputed=false;let mut resource=false;let mut provisional=false;
  for (i,row)in rows.iter().enumerate(){if span(&row["actualOriginalObjectiveSpan"])!=Some(o.span)||row["actualOriginalObjectiveClause"]!=raw{continue;}if work==0{resource=true;break;}work-=1;let status=row["actualSourceObligationState"].as_str().unwrap_or("unresolved");let canonical=row["actualCanonicalSourceDependencyClosureAvailable"]==true;let kind=row["actualAcquiredObligationKind"].as_str().unwrap_or("");
   // This is an independently replayed original source-time relationship,
   // not generic episode narration, a complete source query, or a world
   // event assertion. Retain the exact conditional original obligation only.
   if kind=="source-episode-multimodal-contextual-explanation"&&row["actualEvidenceQualification"]=="conditional-original-host-acoustic-frame-and-reviewed-visual-endpoint-clock"&&row["actualOriginalNativeClauseMeaning"]==o.meaning{
    indices.insert(i);let (ids,relations)=selected_ids(scene,row);occ.extend(ids);rel.extend(relations);
    if status=="conditional-source-contextual-explanation"&&source_visual_episode_discourse::replay_acoustic_constituent_temporal(s,scene,row,&reading["actualPreparedOriginalNativeSourceGoalScopes"],&mut work,memory,c)?{conditional=true;evidence.insert(digest(&row["actualOriginalSourceWitnesses"]));}
    else{provisional|=row["actualOriginalSourceWitnesses"].as_array().is_some_and(|v|!v.is_empty());resource|=work==0||row["actualOriginalSourceWitnesses"][0]["actualResourceDeferredTemporalComparisons"]==true;}
    continue;
   }
   let (query,exact)=query_matches(&o,row);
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
  let world_binding_agreement=domain_complete&&complete_world_binding_agreement(&tuple_rows,&current_world_ids(scene));let exact_source_query_answer=exact_query_fulfilled&&domain_complete&&scene["actualOriginalSourceSceneResourceProjectionIncomplete"]!=true&&world_binding_agreement&&!tuple_rows.is_empty()&&identity_complete&&!disputed&&!resource;
  let operation_fulfilled=o.kind=="native-source-operation"&&!o.operations.is_empty()&&o.operations.is_subset(&qualified_operations)&&identity_complete&&!occ.is_empty()&&!disputed&&!resource;
  let state=if o.unrecognized&&contextually_recovered&&!disputed{"conditional"}else if o.parse_deferred&&o.unrecognized{"deferred"}else if o.unrecognized||o.negative{"unresolved"}else if disputed{"conflicting"}else if exact_source_query_answer||operation_fulfilled{"fulfilled"}else if conditional{"conditional"}else if resource{"deferred"}else{"unresolved"};
  let mut row=json!({"obligationId":id,"originalSpan":[o.span.0,o.span.1],"originalClause":raw,"originalClauseSha256":sha(raw),"nativeMeaningDigest":digest(&o.meaning),"originalObligationKind":o.kind,"originalRequestedNativeOperationIds":o.operations,"state":state,"canonicalSourceOccurrenceIds":occ,"canonicalSourceRelationIds":rel,"canonicalSourceOccurrenceIdentities":identities,"compatibleBindingTuples":tuple_rows,"originalEvidenceDigests":evidence,"proofRowIndices":indices,"actualOriginalSourceRoleBindingSearchResourceDeferred":resource||o.parse_deferred,"actualProvisionalSourceInterpretationEvidenceRetained":provisional,"actualOriginalSourceClauseMeaningRecognized":!o.unrecognized,"actualOriginalSourceScopeRecoveredThroughExactPriorJointReference":contextually_recovered,"actualOriginalNegativeDirectiveRetained":o.negative,"actualCompleteCurrentSourceWorldRequestedBindingAgreement":world_binding_agreement,"actualRetainedConditionalSourceWorldAlternatives":world_alts.len(),"actualRetainedSourceReferenceScopeAlternatives":reference_alts.len(),"actualSourceScopedRequestOutcomeNotPhysicalWorldTruth":true});
  let cost=crate::cognition::engineering::resident_bytes(&row)?.saturating_mul(2);if cost>memory{
   row["state"]=json!(if disputed{"conflicting"}else{"deferred"});row["canonicalSourceOccurrenceIdentities"]=json!([]);row["compatibleBindingTuples"]=json!([]);row["actualOriginalSourceOutcomePresentationResourceDeferred"]=true.into();
  }else{memory-=cost;}row["originalObligationOrdinal"]=json!(ordinal);out.push(row);
 }
 let complete_source_admission=scene["actualOrdinarySharedPerceptualSourceAcquisition"]["actualSourceGraphNotAdmittedOrInsufficient"]!=true&&scene["actualOriginalSourceSceneResourceProjectionIncomplete"]!=true;let coherent=coherent_objective_assignments(s,scene,&out,&mut work,&mut memory,c)?;let all=count>0&&out.len()==count&&out.iter().all(|r|r["state"]=="fulfilled")&&complete_source_admission&&coherent["actualCompleteOriginalObjectiveSourceAssignmentSearch"]==true&&coherent["actualCompatibleWholeOriginalObjectiveSourceAssignmentExists"]==true;let states=out.iter().fold(BTreeMap::<String,usize>::new(),|mut m,r|{*m.entry(r["state"].as_str().unwrap_or("unresolved").into()).or_default()+=1;m});
 Ok(json!({"schema":VERSION,"actualOriginalObjectiveSource":s.source,"actualOriginalObjectiveSha256":sha(&s.text),"actualOriginalSourceObligationOutcomes":out,"actualOriginalSourceOutcomeStateCounts":states,"actualAllOriginalSourceObligationsFulfilled":all,"actualCoherentWholeOriginalObjectiveSourceBindingAgreement":coherent,"actualOriginalSourceAdmissionSufficientForFullObjective":complete_source_admission,"actualOriginalSourceRequestCoverageNotRawObserverRowCount":true,"physicalWorldIdentityCausationOrTruthEstablished":false,"externalEffectsAuthorized":false}))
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
