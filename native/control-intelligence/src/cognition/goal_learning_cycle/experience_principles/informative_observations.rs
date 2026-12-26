//! Active evidence selection for competing source role correspondences.
//! Counterfactuals are explicitly conditional on a mapping; the score is
//! separation of candidates, never a truth probability or automatic selection.
use super::*;
fn separation(counts:impl Iterator<Item=usize>)->usize{let mut seen=0usize;let mut pairs=0usize;for n in counts{pairs=pairs.saturating_add(seen.saturating_mul(n));seen+=n;}pairs}
fn candidate_key(mapping:&[Value])->String{sha(&json!(mapping).to_string())}
/// A source-identity observation splits alternatives by the actual source
/// field bound to an abstract role; selection is independent of observed
/// relation agreement, so favorable outcomes cannot select their own mapping.
fn identity_queries(mappings:&[&Vec<Value>])->Vec<Value>{let width=mappings.first().map_or(0,|m|m.len());let mut out=Vec::new();for i in 0..width{
 let mut groups=BTreeMap::<String,(Value,Vec<String>)>::new();for m in mappings{let Some(role)=m.get(i)else{continue;};let key=role.to_string();groups.entry(key).or_insert_with(||(role.clone(),Vec::new())).1.push(candidate_key(m));}
 let score=separation(groups.values().map(|(_,m)|m.len()));if score==0{continue;}
 out.push(json!({"observationKind":"independent-current-role-identity","abstractRoleOrdinal":i,"candidateAnswerPartitions":groups.into_values().map(|(role,mappings)|json!({"possibleCurrentRoleWitness":role,"compatibleCounterfactualMappingIds":mappings})).collect::<Vec<_>>(),"distinguishedHypothesisPairs":score,"requiresOriginalRoleIdentityEvidence":true,"relationOutcomeUsedToChooseMapping":false}));}
 out
}
/// Real currently observed relation evaluations can show why role identity
/// matters: under A the observed relation is supported; under B contradicted.
/// Both are counterfactual interpretations, not a basis for choosing A or B.
fn outcome_queries(tables:&[Table],family:&str,relation:&str,mappings:&[&Vec<Value>])->Vec<Value>{let mut out=Vec::new();let mut outcomes=BTreeMap::<String,Vec<String>>::new();for m in mappings{let state=fresh_assessment(tables,family,relation,m).and_then(|e|e["state"].as_str().map(str::to_owned)).unwrap_or_else(||"insufficient-current-observation-variation".into());outcomes.entry(state).or_default().push(candidate_key(m));}
 let scored=separation(outcomes.values().map(Vec::len));if scored>0{out.push(json!({"observationKind":"conditional-current-relation-disagreement","candidateAnswerPartitions":outcomes.into_iter().map(|(state,m)|json!({"actualCurrentOutcomeConditionalOnMapping":state,"compatibleCounterfactualMappingIds":m})).collect::<Vec<_>>(),"distinguishedHypothesisPairs":scored,"relationOutcomeUsedToChooseMapping":false,"independentRoleIdentityRequiredBeforeUsingOutcome":true}));}
 // More precise discrimination on actual row indices for binary relations.
 if family!="binary"||!OPS[..5].contains(&relation){return out;}
 let Some(first)=mappings.first().and_then(|m|m.first()).and_then(|r|table_for(tables,r))else{return out;};if mappings.iter().any(|m|m.len()!=2||m.iter().any(|r|table_for(tables,r)!=Some(first))){return out;}
 let table=&tables[first];for(i,row)in table.rows.iter().enumerate(){let mut partitions=BTreeMap::<String,Vec<String>>::new();for m in mappings{let(Some(a),Some(b))=(m[0]["currentRolePointer"].as_str(),m[1]["currentRolePointer"].as_str())else{continue;};let state=relation_result(relation,&row[a],&row[b]);partitions.entry(state.into()).or_default().push(candidate_key(m));}
  let score=separation(partitions.values().map(Vec::len));if score>0{out.push(json!({"observationKind":"original-record-contrast-discriminator","sourceId":table.source,"sourceSha256":table.pin,"sourceScopeDigest":table.scope,"recordCollectionPointer":table.path,"originalRecordOrdinal":i,"candidateAnswerPartitions":partitions.into_iter().map(|(state,m)|json!({"observedPairRelationAssumingMapping":state,"compatibleCounterfactualMappingIds":m})).collect::<Vec<_>>(),"distinguishedHypothesisPairs":score,"requiresIndependentOriginalRoleIdentity":true,"relationOutcomeUsedToChooseMapping":false}));}}
 out
}
fn relation_result(op:&str,a:&Value,b:&Value)->&'static str{match super::relation(op,a,b){Some(true)=>"relation-holds-under-mapping",Some(false)=>"relation-fails-under-mapping",None=>"relation-not-defined-under-mapping"}}
pub(super) fn proposals(tables:&[Table],family:&str,relation:&str,groups:&BTreeMap<String,Vec<&Vec<Value>>>)->Vec<Value>{let mut out=Vec::new();for (source,mappings) in groups{if mappings.len()<2{continue;}if mappings.len()>64{out.push(json!({"sourceSha256":source,"competingHypothesisCount":mappings.len(),"state":"bounded-role-candidate-reduction-required","observationProposals":[],"externalEffectsAuthorized":false}));continue;}
 let mut candidates=identity_queries(mappings);candidates.extend(outcome_queries(tables,family,relation,mappings));candidates.sort_by_key(|r|(std::cmp::Reverse(r["distinguishedHypothesisPairs"].as_u64().unwrap_or(0)),std::cmp::Reverse(r["observationKind"]=="independent-current-role-identity")));candidates.truncate(8);
 let body=json!({"sourceSha256":source,"competingHypothesisCount":mappings.len(),"counterfactualRoleMappings":mappings.iter().map(|m|json!({"mappingId":candidate_key(m),"conditionalRoleAssignment":m,"semanticRoleIdentityEstablished":false})).collect::<Vec<_>>(),"observationProposals":candidates,"bestObservationReducesHypothesisPairsNotTruthProbability":true,"relationOutcomeMayNotSelectItsOwnMapping":true,"newSourceReadOrExternalEffectsAuthorized":false});out.push(json!({"body":body,"digest":sha(&body.to_string())}));}
 out
}
/// Distinguish possible contextual restriction from mapping uncertainty or
/// a genuinely rejected rule. No proposed restriction is activated merely
/// because a current counterexample exists.
pub(super) fn counterexample_proposals(assessments:&[Value],relation:&str)->Vec<Value>{let mut out=Vec::new();for e in assessments.iter().filter(|e|e["state"]=="contradicted-on-current-observations"){
 let actual=&e["actualCurrentObservationRelationAssessment"];let source=actual["sourceSha256"].clone();out.push(json!({"relation":relation,"contradictingCurrentSource":source,"observedCounterexampleDigest":sha(&actual.to_string()),"competingHypotheses":[{"hypothesis":"abstract-relation-too-broad","distinguishingObservation":"independently selected source cases with the same structural roles and different context constraints"},{"hypothesis":"unobserved-precondition-or-context","distinguishingObservation":"paired observations that vary one independently established context role while preserving the other role identities"},{"hypothesis":"wrong-role-correspondence","distinguishingObservation":"independent source witness of the intended source role, not the relation outcome itself"}],"revisionRequiresIndependentContrastEvidence":true,"causalInterventionEstablished":false,"newSourceReadOrExternalEffectsAuthorized":false}));}out
}
#[cfg(test)]
mod tests{use super::*;#[test]fn identity_discriminator_counts_competing_pairs_without_selecting(){let a=vec![json!({"currentRolePointer":"/a"}),json!({"currentRolePointer":"/x"})];let b=vec![json!({"currentRolePointer":"/b"}),json!({"currentRolePointer":"/x"})];let c=vec![json!({"currentRolePointer":"/b"}),json!({"currentRolePointer":"/y"})];let rows=identity_queries(&[&a,&b,&c]);assert_eq!(rows.len(),2);assert_eq!(rows[0]["distinguishedHypothesisPairs"],2);assert_eq!(rows[0]["relationOutcomeUsedToChooseMapping"],false);}}
