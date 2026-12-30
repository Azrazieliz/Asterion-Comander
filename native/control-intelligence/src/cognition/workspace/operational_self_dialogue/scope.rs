//! Genuine current self-inquiry scope. A second-person controller of an
//! arbitrary desired action is not the subject of a capability inventory
//! question. Use the existing exact source contract, acquired role concepts
//! and common modal/request-force graph rather than flat word co-occurrence.
use super::*;

// These are the existing host inventory semantic domains, not word-trigger
// dispatch. Acquired multilingual source-role witnesses qualify their use.
const FACETS:&[&str]=&["capability","ability","architecture","resource","memory","identity","state","permission","voice","tool","qualification","limitation","function","runtime","source","health","connector","plugin"];
const READ:&[&str]=&["describe","explain","identify","inspect","know","report","list","show","verify","understand"];
const STATE:&[&str]=&["be","have","possess","exist","contain"];
const OPEN_ACTION:&[&str]=&["do","perform","act","work","reason"];
const OP:&str="query-current-operational-self-evidence";
fn same_span(a:&Value,b:&Value)->bool{!a.is_null()&&a==b}
fn self_name(t:&Value)->bool{t["partOfSpeech"]=="PROPN"&&t["originalText"].as_str().is_some_and(|v|["asterion","control","elysium"].iter().any(|name|v.eq_ignore_ascii_case(name)))}
fn person(t:&Value)->bool{let tag=t["observedStructuralTag"].as_str().unwrap_or("");(t["partOfSpeech"]=="PRON"||t["partOfSpeech"]=="DET")&&tag.contains("Person=2")}
fn wh(t:&Value)->bool{t["observedStructuralTag"].as_str().is_some_and(|s|s.contains("PronType=Int")||s.contains("Mood=Int"))}
fn own_possession(t:&Value)->bool{person(t)&&(t["observedStructuralTag"].as_str().is_some_and(|s|s.contains("Poss=Yes"))||t["dependentRole"].as_str().is_some_and(|r|r.contains(":poss")))}
pub(super) fn role_head<'a>(tokens:&'a[Value],role:&Value)->Option<&'a Value>{tokens.iter().find(|t|same_span(&t["originalSpan"],&role["originalSpan"]))}
pub(super) fn role_self(tokens:&[Value],role:&Value)->bool{
 role_head(tokens,role).is_some_and(|t|person(t)&&!own_possession(t)||self_name(t))
}
pub(super) fn subject_role(r:&Value)->bool{r["role"].as_str().is_some_and(|v|v.starts_with("nsubj")||v=="subject")}
pub(super) fn nominal_role(r:&Value)->bool{r["role"].as_str().is_some_and(|v|matches!(v,"obj"|"object"|"iobj"|"obl"|"obl:arg"|"nsubj"|"subject"|"nmod")||v.starts_with("obl:")||v.starts_with("nsubj:"))}
fn concept(w:&Value)->Option<&str>{w["nativeOntologyConcept"].as_str().filter(|_|w["sharedOriginalLexicalConceptIds"].as_array().is_some_and(|v|!v.is_empty())&&w["actualOriginalRoleAttachment"]!="competing-original-structural-role-head"&&(w["exactSourceConceptLabel"]==true||w["uniqueOriginalSourceSense"]==true))}
fn facet_witness(w:&Value)->bool{concept(w).is_some_and(|v|FACETS.contains(&v))&&w["nativeOntologyPartOfSpeech"]=="n"}
fn actual_self_qualification(tokens:&[Value],scope:&Value,roles:&[Value],facet:&Value)->Option<Value>{
 let span=&facet["actualOriginalRoleSpan"];let head=tokens.iter().find(|t|same_span(&t["originalSpan"],span))?;let id=head["tokenId"].as_u64()?;
 // A possessive must attach to this exact inventory property head. A
 // different second-person participant elsewhere is not its owner.
 let qualifiers=tokens.iter().filter(|t|t["predictedParent"].as_u64()==Some(id)&&(own_possession(t)||self_name(t)&&t["dependentRole"].as_str().is_some_and(|r|r.starts_with("nmod")||r=="compound"))).cloned().collect::<Vec<_>>();
 if !qualifiers.is_empty(){return Some(json!({"actualInventoryFacet":facet,"actualExactSelfPossessiveAttachment":qualifiers,"actualSelfIdentityNotControllerOnly":true}));}
 let self_subjects=roles.iter().filter(|r|subject_role(r)&&role_self(tokens,r)).cloned().collect::<Vec<_>>();
 if self_subjects.len()==1&&scope["actualSameClauseReadOnlyStateQuery"]==true{return Some(json!({"actualInventoryFacet":facet,"actualExactSelfStateSubjectRole":self_subjects[0]}));}
 if scope["actualAdjacentInventoryReference"].is_object()&&scope["actualOriginalStandaloneFacetFragment"]==true{return Some(json!({"actualInventoryFacet":facet,"actualExactRetainedSelfInventoryReference":scope["actualAdjacentInventoryReference"],"actualFreshSelfReferenceNotInferredFromDistantTopic":true}));}
 None
}
pub(super) fn demanded_scope(contract:&Value,id:&Value)->Vec<Value>{contract["originalStructuralScopeGraph"]["actualScopedPragmaticDemandGraph"]["actualExactIndependentDemandOccurrences"].as_array().into_iter().flatten().filter(|r|r["actualNearestOriginalClauseTokenId"]==*id||r["actualEmbeddedDemandContentOfOriginalPrimaryRequestCandidate"]["actualPrimaryRequestClauseTokenId"]==*id).cloned().collect()}
fn demand_families(rows:&[Value])->BTreeSet<&str>{rows.iter().flat_map(|r|r["actualDemandMeaningAlternatives"]["candidateSemanticOperatorFamilies"].as_array().into_iter().flatten().filter_map(Value::as_str)).collect()}
fn previous_inventory(s:&Interaction)->Option<Value>{
 let record=&s.discourse[LAST];let root=record["sourceRoot"].as_str()?;let digest=record["snapshotDigest"].as_str().filter(|v|v.len()==64&&v.bytes().all(|b|b.is_ascii_hexdigit()))?;if !super::super::dialogue::exact_adjacent_prior_source(s,root){return None;}Some(json!({"actualOriginalAdjacentInventorySource":root,"actualRetainedOperationalSnapshotDigest":digest,"actualSameProjectScope":true,"actualPreviousSnapshotNotCurrentOperationalEvidence":true}))
}
pub(super) fn direct_roles(contract:&Value,clause:&Value)->Vec<Value>{
 contract["originalStructuralScopeGraph"]["clauses"].as_array().into_iter().flatten().find(|r|r["clauseTokenId"]==clause["clauseId"]).into_iter().flat_map(|r|r["argumentRoleWitnesses"].as_array().into_iter().flatten()).map(|r|json!({"role":r["actualRoleHead"]["predictedDependencyRole"],"originalSpan":r["actualRoleHead"]["originalSpan"],"actualOriginalRoleHead":r["actualRoleHead"],"actualOriginalRoleQualifierTokenIds":r["sourceRoleScopeTokenIds"],"actualOriginalRoleScope":r})).collect()
}
fn anchor_rows()->Vec<Value>{let mut a=vec![];for lemma in READ.iter().chain(STATE).chain(OPEN_ACTION){a.push(json!({"lemma":lemma,"partOfSpeech":"v","sourceRole":"predicate"}));}for lemma in FACETS{for role in ["predicate","argument"]{a.push(json!({"lemma":lemma,"partOfSpeech":"n","sourceRole":role}));}}a}

/// The operational catalog is only a contributor to a genuinely self-bound
/// read-only state question. A concrete desired performance (including
/// modal questions or owner-volitional complement) remains in the ordinary
/// common objective. Return all exact source force and target distinctions
/// in the plan, preserving the original interrogative/qualifier scope.
pub(super) fn acquire(s:&mut Interaction,model:&control_language_structure::StructureModel,contract:&Value,grant:&Value,c:&AtomicBool)->Result<Option<Value>,String>{
 if contract.is_null()||contract["originalSha256"]!=asterion_store::persistence::hash(s.text.as_bytes()){return Ok(None);}let rows=contract["candidateObligations"].as_array().map(Vec::as_slice).unwrap_or(&[]);let tokens=contract["sourceTokens"].as_array().map(Vec::as_slice).unwrap_or(&[]);
 let selected=rows.iter().filter_map(|row|{let force=control_language_structure::discourse::original_clause_request_force(contract,row);(force["actualPositiveOriginalRequestForceCandidate"]==true).then_some((row,force))}).collect::<Vec<_>>();if selected.is_empty(){return Ok(None);}let prior=previous_inventory(s);if !tokens.iter().any(|t|person(t)||self_name(t))&&prior.is_none(){return Ok(None);}
 let ontology=json!([{"operationId":OP,"requiresOriginalArgumentRole":false,"anchorConcepts":anchor_rows()}]);let mut proof=super::super::source_requested_operation::select(s,model,&ontology,grant,c)?;if proof["actualOriginalOperationGroundingComplete"]!=true||proof["actualOtherPrimaryRequestedOperationPresent"]!=false||proof["actualOtherPrimaryDirectivePresent"]!=false{return Ok(None);}let operation_scopes=proof["actualQualifiedRequestedOperationScopes"].as_array().map(Vec::as_slice).unwrap_or(&[]);if operation_scopes.len()!=selected.len(){return Ok(None);}
 let mut admitted=vec![];for (clause,force) in selected{if c.load(Ordering::Acquire){return Err("E_CANCELLED: native original self-inquiry scope".into());}let id=&clause["clauseId"];let Some(operation)=operation_scopes.iter().find(|r|r["actualRequestedNativeOperation"]==OP&&r["actualOriginalSourceOwnedOperationScope"]["originalClauseId"]==*id)else{return Ok(None);};let raw=&operation["actualOriginalSourceOwnedOperationScope"];let Some(candidate)=raw["candidateOperations"].as_array().into_iter().flatten().find(|v|v["operationId"]==OP)else{return Ok(None);};let witnesses=candidate["originalAcquiredRoleWitnesses"].as_array().map(Vec::as_slice).unwrap_or(&[]);
  let predicates=witnesses.iter().filter(|w|w["actualSourceRole"]=="predicate").filter_map(concept).collect::<BTreeSet<_>>();let facet_predicate=witnesses.iter().any(|w|w["actualSourceRole"]=="predicate"&&facet_witness(w));let read=predicates.iter().any(|v|READ.contains(v));let state=facet_predicate||predicates.iter().any(|v|STATE.contains(v));let generic=predicates.iter().any(|v|OPEN_ACTION.contains(v));let demands=demanded_scope(contract,id);let families=demand_families(&demands);let modal=families.iter().any(|v|matches!(*v,"demand-capability"|"demand-capability-or-method-scope"|"demand-capability-authority-or-modal-condition"|"demand-authority-or-permitted-scope"));let interrogative=force["actualStructuralRequestForce"]=="structural-interrogative";let roles=direct_roles(contract,clause);let self_subject=roles.iter().filter(|r|subject_role(r)&&role_self(tokens,r)).cloned().collect::<Vec<_>>();
  // The actual role inventory must account for every substantive argument.
  // A wh nominal, a directly self-owned property or a native capability
  // category is not an executable object. Any other concrete object is a
  // potentially intended outcome; leave it to the common intelligence.
  let wh_facet=|w:&Value|tokens.iter().find(|t|same_span(&t["originalSpan"],&w["actualOriginalRoleSpan"])).is_some_and(|head|wh(head)||tokens.iter().any(|t|t["predictedParent"]==head["tokenId"]&&wh(t)));
  let standalone_facet=interrogative&&facet_predicate&&roles.iter().all(|r|!nominal_role(r)||role_head(tokens,r).is_some_and(wh));
  let facet_proofs=witnesses.iter().filter(|w|facet_witness(w)).filter_map(|w|{let same_clause=json!({"actualSameClauseReadOnlyStateQuery":state&&interrogative||modal&&interrogative&&wh_facet(w),"actualAdjacentInventoryReference":prior,"actualOriginalStandaloneFacetFragment":standalone_facet});actual_self_qualification(tokens,&same_clause,&roles,w)}).collect::<Vec<_>>();let exact_wh_inventory_facet=facet_proofs.iter().any(|r|wh_facet(&r["actualInventoryFacet"]));
  let mut unaccounted=vec![];let mut interrogative_roles=vec![];
  for role in roles.iter().filter(|r|nominal_role(r)){let Some(head)=role_head(tokens,role)else{unaccounted.push(role.clone());continue;};if role_self(tokens,role)&&subject_role(role){continue;}if wh(head){interrogative_roles.push(role.clone());continue;}
   // The inventory facet itself may be a nominal predicate or argument, but
   // no unqualified sibling participant may borrow its possession evidence.
   let facet=facet_proofs.iter().any(|r|same_span(&r["actualInventoryFacet"]["actualOriginalRoleSpan"],&role["originalSpan"]));let recipient=read&&matches!(role["role"].as_str(),Some("iobj"|"obj"))&&!facet_proofs.is_empty()&&head["observedStructuralTag"].as_str().is_some_and(|v|v.contains("Person=1"));if !facet&&!recipient{unaccounted.push(role.clone());}
  }
  let pure_generic=interrogative&&self_subject.len()==1&&generic&&unaccounted.is_empty()&&(modal&&!interrogative_roles.is_empty()||families.contains("demand-method-or-manner")&&!roles.iter().any(|r|nominal_role(r)&&!subject_role(r)));
  let inventory_state=!facet_proofs.is_empty()&&unaccounted.is_empty()&&(read||state||interrogative&&modal&&exact_wh_inventory_facet);
  // A dependent source condition, hypothetical world, relative outcome or
  // new requested action is not covered by the static present inventory.
  // Even a uniquely read-only matrix does not authorize or erase it.
  let attached=operation["actualAttachedOriginalDependentContent"].as_array().map(Vec::as_slice).unwrap_or(&[]);if !attached.is_empty()||!pure_generic&&!inventory_state{return Ok(None);}
  admitted.push(json!({"actualOriginalSelfInventoryScope":id,"actualOriginalPredicateSpan":clause["predicateSpan"],"actualOriginalStructuralRequestForce":force,"actualOriginalDemandOccurrences":demands,"actualOriginalSelfSubjectRoles":self_subject,"actualSourceBoundInventoryFacetProofs":facet_proofs,"actualCompleteOriginalRoleQualifierScopes":roles,"actualOpenSelfCapabilityOrMethodQuestionWithoutConcreteOutcome":pure_generic,"actualWhRestrictedCapabilityInventoryFacet":exact_wh_inventory_facet,"actualConcreteOutcomeNotInterpretedAsInventory":true,"actualOriginalModalityNotPermissionOrPerformance":true,"actualOriginalOperationScope":operation,"externalEffectsAuthorized":false}));
 }
 proof.as_object_mut().map(|r|r.remove("actualOriginalRequestContract"));let body=json!({"schema":"asterion.control.original-operational-self-inquiry-scope/1","actualOriginalOwnerSource":s.source,"actualOriginalSourceSha256":asterion_store::persistence::hash(s.text.as_bytes()),"actualOriginalSourceLanguage":model.language,"actualOriginalStructureRevision":model.revision,"actualOriginalRequestContract":contract,"actualOriginalInventoryInquiryScopes":admitted,"actualOriginalDemandScopeFullyAccountedForByReadOnlyInventory":true,"actualOriginalWholeRequestNotFulfilledBySelection":true,"actualNoOtherOriginalOutcomeAbsorbed":true,"actualSelfInventoryOperationEvidence":proof,"externalEffectsAuthorized":false});let signature=digest("control.current-operational-self-scope",&body)?;Ok(Some(json!({"body":body,"digest":signature})))
}
