//! Structural original-source evidence diversity is not equivalent to
//! having two source fact IDs. One pinned raster/document/event observer may
//! provide separate exact original projected region, stroke, or serialized
//! membership operands and source-attributed language. Revalidate those
//! channels without calling them independent statistical samples or
//! treating projected source structure as confirmation of physical class,
//! relation, action, or cause.
use super::*;

fn projected_geometry(r:&Relation,first:&Occurrence,second:&Occurrence)->Option<Value>{
 if r.status!=Status::Measured||first.scope!=second.scope||first.source_node==second.source_node{return None;}
 let (Some(a),Some(b))=(first.normalized_bounds,second.normalized_bounds)else{return None;};
 if a==b||a==[0.,0.,1.,1.]||b==[0.,0.,1.,1.]{return None;}
 if !matches!(r.relation,RelationKind::LeftOf|RelationKind::Above|RelationKind::Contains|RelationKind::Overlaps|RelationKind::Disjoint){return None;}
 if !geometry(a,b).iter().any(|(kind,reverse)|*kind==r.relation&&!*reverse){return None;}
 if !first.source_facts.iter().all(|f|r.source_facts.contains(f))||!second.source_facts.iter().all(|f|r.source_facts.contains(f)){return None;}
 Some(json!({"actualOriginalStructuralMeasurementChannel":"revalidated-exact-source-projected-region-geometry","actualOriginalProjectedRegionOperands":[first.id,second.id],"actualOriginalProjectedRegionBounds":[a,b],"actualOriginalProjectedGeometryRelation":r.relation,"actualProjectedExtentNotPhysicalObjectIdentity":true}))
}
fn projected_connector(r:&Relation,first:&Occurrence,second:&Occurrence)->Option<Value>{
 if r.relation!=RelationKind::SourceConnection||r.source_facts.is_empty(){return None;}
 let direction=super::super::super::source_direct_pixel_projection::original_connector_direction(&json!(r),&json!(first),&json!(second))?;
 let witness=r.source_attributes.iter().filter_map(|a|a.get("actualOriginalSourceConnectorWitness")).find(|v|v.is_object())?;
 Some(json!({"actualOriginalStructuralMeasurementChannel":"revalidated-actual-original-source-connector-strokes","actualOriginalConnectorWitnessDigest":fingerprint(witness),"actualOriginalConnectorEndpointOccurrences":[first.id,second.id],"actualConditionalOriginalArrowDirectionObserved":direction,"sourceConnectorNotPhysicalOrSemanticDependency":true}))
}
fn original_structural_relation(scene:&Scene,r:&Relation,first:&Occurrence,second:&Occurrence)->Option<Value>{
 if !matches!(r.relation,RelationKind::SourcePart|RelationKind::SourceConnection|RelationKind::EventParticipation)||first.source_node==second.source_node||first.scope!=second.scope{return None;}
 // The canonical hierarchy already revalidates original structured
 // membership witnesses. Only source-measured or source-serialized members,
 // never a circular selected model part hypothesis, corroborate structure.
 if let Some(w)=super::super::source_native_hierarchical_scene_units::original_membership_witness(scene,r){return Some(w);}
 if matches!(r.status,Status::Measured|Status::Attributed)&&r.derivation.is_empty(){
  let independent=r.source_attributes.iter().any(|a|a["actualOriginalSourceStructuralMembershipWitness"].is_object()||a["actualExactSerializedSourceElementWitness"].is_object()||a["actualOriginalSourceElementWitness"].is_object()||a["actualOriginalSourceEndpointAssignmentEvidence"].is_object());
  if independent{return Some(json!({"actualOriginalStructuralMeasurementChannel":"original-source-measured-or-serialized-structural-relation","actualOriginalStructuralRelationId":r.id,"actualOriginalStructuralRelationWitnessDigest":fingerprint(&r.source_attributes),"actualOriginalStructuralRoleOperands":[first.id,second.id],"sourceStructureNotPhysicalOrSemanticClassIdentity":true}));}
 }
 None
}
/// Order structurally different evidence channels before dense pairwise
/// geometry. One actual geometric witness establishes the projected context
/// channel; thousands of additional positional pairs do not amplify it.
pub(super) fn priority(r:&Relation)->u8{match r.relation{RelationKind::SourceConnection=>0,RelationKind::SourcePart=>1,RelationKind::EventParticipation=>2,RelationKind::Contains=>3,RelationKind::Overlaps=>4,RelationKind::LeftOf|RelationKind::Above|RelationKind::Disjoint=>5,_=>6}}
pub(super) fn family(r:&Relation)->u8{match r.relation{RelationKind::SourceConnection=>0,RelationKind::SourcePart=>1,RelationKind::EventParticipation=>2,RelationKind::Contains|RelationKind::Overlaps|RelationKind::LeftOf|RelationKind::Above|RelationKind::Disjoint=>3,_=>4}}
pub(super) fn structural_support(scene:&Scene,r:&Relation,claim_refs:&[SourceRef])->Option<Value>{
 if r.from==r.to||r.source_facts.is_empty(){return None;}let first=scene.occurrences.get(&r.from)?;let second=scene.occurrences.get(&r.to)?;
 if first.scope!=second.scope||first.source_facts.is_empty()||second.source_facts.is_empty(){return None;}
 let distinct_facts=r.source_facts.iter().filter(|x|!claim_refs.contains(x)).cloned().collect::<Vec<_>>();
 let channel=observed_relation_meaning(scene,r).filter(|m|!m.cross_scope).map(|m|json!({"actualOriginalStructuralMeasurementChannel":"revalidated-actual-native-original-source-observer-role-relation","actualOriginalObserverPredicate":m.predicate,"actualOriginalObserverInversePredicate":m.inverse,"actualOriginalObserverStateFamily":m.state_family,"actualOriginalObserverLinkRelationId":r.id,"actualOriginalObserverRoleOperands":[first.id,second.id],"actualOriginalSourceObserverRelationWitnessDigest":fingerprint(&r.source_attributes),"actualObserverRoleRelationNotPhysicalClassOrCausality":true})).or_else(||projected_geometry(r,first,second)).or_else(||projected_connector(r,first,second)).or_else(||original_structural_relation(scene,r,first,second))?;
 Some(json!({"actualOriginalStructuralEvidenceRelationId":r.id,"actualOriginalStructuralEvidenceRelationDigest":fingerprint(r),"actualExactOriginalSourceStructuralEvidenceChannel":channel,"actualOriginalStructuralSourceFactReferences":r.source_facts,"actualClaimSourceFactReferences":claim_refs,"actualStructuralEvidenceFactReferencesDistinctFromClaim":distinct_facts,"actualDistinctExactOriginalStructuralSubwitnessesInSharedSourcePermitted":true,"actualOriginalSourceMeasurementDiversityNotStatisticalIndependenceOrClassTruth":true}))
}
