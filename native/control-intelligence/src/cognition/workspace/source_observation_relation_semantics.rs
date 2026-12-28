//! Typed semantics of qualified native original-source observer relationships.
//! The evidence is an admitted, exact source graph edge and, where available,
//! its two original operand receipts. Observer scope is never erased: a
//! visible membership/contour/recurrence is not a physical part, contact,
//! object identity, metric depth, cause, or an actionable affordance.
use serde_json::Value;

#[derive(Clone,Copy)]
pub(in crate::cognition::workspace) struct Meaning {
 pub predicate:&'static str,
 pub inverse:&'static str,
 pub state_family:&'static str,
 pub forward_state:&'static str,
 pub reverse_state:&'static str,
 pub cross_scope:bool,
 pub symmetric:bool,
}
fn meaning(predicate:&'static str,inverse:&'static str,state_family:&'static str,forward_state:&'static str,reverse_state:&'static str,cross_scope:bool,symmetric:bool)->Meaning{
 Meaning{predicate,inverse,state_family,forward_state,reverse_state,cross_scope,symmetric}
}
fn pin(v:&Value)->bool{v.as_str().is_some_and(|s|s.len()==64&&s.bytes().all(|c|c.is_ascii_hexdigit()))}
fn envelope<'a>(attrs:&'a[Value],kind:&str,a:&str,b:&str)->Option<&'a Value>{
 attrs.iter().find(|r|r["actualOriginalGraphLinkKind"]==kind&&r["actualOriginalSourceNodeEndpoints"][0]==a&&r["actualOriginalSourceNodeEndpoints"][1]==b&&r["actualOriginalSourceNodeEndpoints"].as_array().is_some_and(|v|v.len()==2)&&r["actualOriginalGraphLinkFactIds"].as_array().is_some_and(|v|!v.is_empty()&&v.iter().all(|x|x.as_str().is_some_and(|s|!s.is_empty())))&&pin(&r["actualOriginalNativeSourceGraphLinkDigest"])&&r["actualSourceNodeLinkNotPhysicalRelation"]==true)
}
fn witness(r:&Value,w:&Value)->bool{
 r["actualOriginalGraphMeasurementLocalizedToExactProjection"]==true&&pin(&r["actualCanonicalOriginalGraphMeasurementDigest"])&&w["actualOriginalGraphLinkFactIds"].as_array().is_some_and(|v|v.iter().any(|id|id==&r["actualCanonicalOriginalGraphMeasurementFactId"]))
}
fn pair(a:&[Value],b:&[Value],a_node:&str,b_node:&str,w:&Value,role_a:&str,role_b:&str)->bool{
 a.iter().filter(|x|witness(x,w)&&x["kind"]=="actual-original-cross-scale-source-region-pair-comparison"&&x["actualOtherSourceRegionNode"]==b_node&&x["actualCurrentSourceMembershipRole"]==role_a&&pin(&x["actualExactOriginalPairReceiptSha256"])&&pin(&x["actualOriginalSourceRasterSha256"])&&x["actualExactOriginalPairReceiptOrdinal"].is_u64()&&x["physicalIdentityEstablished"]==false).any(|x|b.iter().any(|y|witness(y,w)&&y["kind"]=="actual-original-cross-scale-source-region-pair-comparison"&&y["actualOtherSourceRegionNode"]==a_node&&y["actualCurrentSourceMembershipRole"]==role_b&&x["actualExactOriginalPairReceiptSha256"]==y["actualExactOriginalPairReceiptSha256"]&&x["actualExactOriginalPairReceiptOrdinal"]==y["actualExactOriginalPairReceiptOrdinal"]&&x["actualOriginalSourceRasterSha256"]==y["actualOriginalSourceRasterSha256"]&&x["actualSourceOrdinal"]==y["actualSourceOrdinal"]&&y["physicalIdentityEstablished"]==false))
}
fn qualified_pair(a:&[Value],b:&[Value],a_node:&str,b_node:&str,w:&Value,role_a:&str,role_b:&str,kind:&str,peer:&str,comparison:&str,predicate:impl Fn(&Value)->bool)->bool{
 a.iter().filter(|x|witness(x,w)&&x["kind"]==kind&&x[peer]==b_node&&pin(&x["actualOriginalRasterSha256"])&&x[comparison].as_str().is_some_and(|s|!s.is_empty())&&predicate(x)&&(role_a.is_empty()||x["actualRelativeSourceVisibleLayerRole"]==role_a)).any(|x|b.iter().any(|y|witness(y,w)&&y["kind"]==kind&&y[peer]==a_node&&x[comparison]==y[comparison]&&x["actualOriginalRasterSha256"]==y["actualOriginalRasterSha256"]&&predicate(y)&&(role_b.is_empty()||y["actualRelativeSourceVisibleLayerRole"]==role_b)))
}
fn projection_pin(attrs:&[Value],w:&Value)->Option<String>{
 attrs.iter().filter_map(|m|m.get("actualOriginalGraphProjectionGeometry")).find_map(|r|{let v=r["actualOriginalRasterSha256"].as_str()?;let valid=v.len()==64&&v.bytes().all(|c|c.is_ascii_hexdigit())&&w["actualOriginalGraphLinkFactIds"].as_array().is_some_and(|a|a.iter().any(|id|id==&r["sourceWitnessFactId"]));valid.then(||v.to_owned())})
}
pub(in crate::cognition::workspace) fn qualify(relation:&str,attrs:&[Value],a:&[Value],b:&[Value],a_node:&str,b_node:&str)->Option<Meaning>{
 if a_node==b_node{return None;}
 let shared_membership="actual-original-source-membership-bridge-comparison-not-physical-identity";
 let result=match relation{
  "conditional_source_membership_containing_extent_source_part"=>{let w=envelope(attrs,shared_membership,a_node,b_node)?;if !pair(a,b,a_node,b_node,w,"containing-other-observed-membership","partly-contained-by-other-observed-membership"){return None;}meaning("source_visible_membership_contains","source_visible_membership_part_of","visible-membership-direction","first-visible-membership-contains-second","second-visible-membership-contains-first",false,false)},
  "conditional_source_membership_bridge_connection"=>{let w=envelope(attrs,shared_membership,a_node,b_node)?;if !pair(a,b,a_node,b_node,w,"source-colour-bridge-connected-membership","source-colour-bridge-connected-membership"){return None;}meaning("source_visible_membership_bridge","source_visible_membership_bridge","visible-membership-direction","source-colour-bridge-connects-observed-memberships","source-colour-bridge-connects-observed-memberships",false,true)},
  "conditional_same_visible_source_membership_recurrence"=>{let w=envelope(attrs,shared_membership,a_node,b_node)?;if !pair(a,b,a_node,b_node,w,"recurring-overlapping-observed-membership","recurring-overlapping-observed-membership"){return None;}meaning("source_visible_membership_overlap","source_visible_membership_overlap","visible-membership-direction","recurring-overlapping-observed-membership","recurring-overlapping-observed-membership",false,true)},
  "distinct-observed-membership-alternative"=>{let w=envelope(attrs,shared_membership,a_node,b_node)?;if !pair(a,b,a_node,b_node,w,"distinct-from-other-observed-membership","distinct-from-other-observed-membership"){return None;}meaning("source_distinct_visible_memberships","source_distinct_visible_memberships","visible-membership-direction","distinct-observed-memberships","distinct-observed-memberships",false,true)},
  "conditional_source_membership_assembly_source_part"=>{let w=envelope(attrs,"source-grouping-not-physical-part-membership",a_node,b_node)?;if !a.iter().filter(|x|witness(x,w)&&x["kind"]=="conditional-original-source-cross-scale-region-assembly"&&x["physicalObjectIdentityOrCompleteExtentEstablished"]==false&&pin(&x["actualOriginalSourceRasterSha256"])).any(|x|b.iter().any(|y|witness(y,w)&&y["kind"]=="actual-original-cross-scale-source-region-membership-context"&&y["physicalObjectExtentEstablished"]==false&&x["actualOriginalSourceRasterSha256"]==y["actualOriginalSourceRasterSha256"]&&x["actualSourceOrdinal"]==y["actualSourceOrdinal"]&&y["actualClassIndependentSourceRegionCandidateReceipt"]["actualSourceRegionCandidateId"].is_u64()&&x["actualOriginalSourceAssemblyInterpretation"]["conditionalSourceAssemblyMemberCandidateIds"].as_array().is_some_and(|v|v.iter().any(|id|id==&y["actualClassIndependentSourceRegionCandidateReceipt"]["actualSourceRegionCandidateId"])))){return None;}meaning("source_visible_assembly_contains","source_visible_assembly_member_of","visible-assembly-direction","first-assembly-groups-second-membership","second-assembly-groups-first-membership",false,false)},
  "conditional_joint_source_visible_layer_order"=>{let w=envelope(attrs,"source-multiple-held-contour-witnesses-not-physical-depth",a_node,b_node)?;if !qualified_pair(a,b,a_node,b_node,w,"conditional-foreground-visible-membership","conditional-behind-terminating-visible-contour-membership","actual-original-joint-visible-layer-role","actualOtherSourceVisibleLayerRoleNode","actualJointOriginalLayerOrderComparisonNode",|x|x["physicalDepthOrObjectIdentityEstablished"]==false&&x["actualJointOriginalLayerOrderState"]=="conditional-multi-junction-visible-layer-order-supported"){return None;}meaning("source_visible_foreground_of","source_visible_behind","visible-layer-order","first-visible-in-front-of-second","second-visible-in-front-of-first",false,false)},
  "conditional_visible_source_fragment_contour_continuation"=>{let w=envelope(attrs,"source-visible-contour-conditional-recurrence-not-object-identity",a_node,b_node)?;if !qualified_pair(a,b,a_node,b_node,w,"","","actual-original-visible-fragment-role-relation-context","actualOtherVisibleFragmentSourceRegionNode","actualVisibleContourComparisonNode",|x|x["unseenPixelOrPhysicalIdentityEstablished"]==false&&x["conditionalVisibleFragmentContinuationState"].as_str().is_some_and(|s|s.starts_with("conditional-visible-contour")||s.starts_with("projected-visible-contour"))){return None;}meaning("source_visible_contour_continuation","source_visible_contour_continuation","visible-contour-continuation","visible-contour-fragments-compatible","visible-contour-fragments-compatible",false,true)},
  "actual_sampled_subregion_containment"=>{let w=envelope(attrs,"source-raster-subdivision-not-physical-object-membership",a_node,b_node).or_else(||envelope(attrs,"direct-original-source-raster-subdivision-not-object-membership",a_node,b_node))?;if projection_pin(a,w)?!=projection_pin(b,w)?{return None;}let(subroot,_) = b_node.rsplit_once(":measured-part:")?;let aroot=a_node.rsplit_once(":measured-part:").map_or(a_node,|(r,_)|r);if subroot!=aroot{return None;}meaning("source_sampled_subregion_contains","source_sampled_subregion_of","visible-sampled-subdivision","first-source-sample-encloses-second-subdivision","second-source-sample-encloses-first-subdivision",false,false)},
  "conditional_direct_original_structure_role_recurrence"|"conditional_direct_original_structure_persistence_without_unique_correspondence"=>{let w=envelope(attrs,"source-structure-conditional-role-persistence-not-physical-identity",a_node,b_node).or_else(||envelope(attrs,"source-structure-conditional-role-recurrence-not-physical-identity",a_node,b_node))?;let(p,x)=a_node.rsplit_once(":original-resolution-view:")?;let(q,y)=b_node.rsplit_once(":original-resolution-view:")?;if p!=q||x.parse::<u64>().ok()? >= y.parse::<u64>().ok()?{return None;}let _=(projection_pin(a,w)?,projection_pin(b,w)?);if relation=="conditional_direct_original_structure_role_recurrence"{meaning("source_original_role_recurrence","source_original_role_recurrence","original-source-role-correspondence","conditionally-reciprocal-source-role-recurrence","conditionally-reciprocal-source-role-recurrence",true,true)}else{meaning("source_original_structure_persistence_without_unique_identity","source_original_structure_persistence_without_unique_identity","original-source-structure-persistence","partial-source-structure-persistence-original-role-unresolved","partial-source-structure-persistence-original-role-unresolved",true,true)}},
  _=>return None
 };Some(result)
}
/// A guarded native recording projection has actual source evidence, but
/// it remains a conditional estimated role-centre relationship. Native
/// track recurrence is supported only on adjacent independently observed
/// original sample entries; matching a role identifier alone is not enough.
pub(in crate::cognition::workspace) fn qualify_recording(relation:&str,attrs:&[Value],a:&Value,b:&Value,root:&str,an:&str,bn:&str)->Option<Meaning>{
 use super::source_native_recording_frame_projection as projection;
 let (w,m)=match relation{
  "source-conditional-native-direct-highres-structure-role-reobservation"=>{if an!=bn{return None;}let w=super::source_native_highres_recording_projection::direct_recurrence(a,b,root,an)?;(w,meaning("source_original_direct_highres_role_reobservation","source_original_direct_highres_role_reobservation","original-source-role-correspondence","conditional-direct-original-highres-role-reobservation","conditional-direct-original-highres-role-reobservation",true,true))},
  "source-conditional-native-held-invariant-cross-epoch-role-recurrence"=>{let w=projection::invariant_epoch(a,b,root,an,bn)?;if w["actualCurrentComparisonKind"]!="different-independent-held-source-pair"{return None;}(w,meaning("source_original_invariant_role_reobservation","source_original_invariant_role_reobservation","original-source-role-correspondence","conditional-invariant-source-role-reobserved-across-unresolved-interval","conditional-invariant-source-role-reobserved-across-unresolved-interval",true,true))},
  "source-conditional-native-held-shared-sample-role-correspondence"=>{let w=projection::shared_epoch(a,b,root,an,bn)?;let cross=a["sourceCoordinateSpace"]!=b["sourceCoordinateSpace"];(w,meaning("source_original_shared_sample_role_correspondence","source_original_shared_sample_role_correspondence","original-source-role-correspondence","conditional-same-original-sample-role-correspondence-between-epochs","conditional-same-original-sample-role-correspondence-between-epochs",cross,true))},
  "source-conditional-native-adjacent-original-track-role-recurrence"=>{if an!=bn{return None;}let w=projection::adjacent(a,b,root,an)?;(w,meaning("source_original_track_role_recurrence","source_original_track_role_recurrence","original-source-role-correspondence","conditional-adjacent-original-source-track-role-recurrence","conditional-adjacent-original-source-track-role-recurrence",true,true))},
  "source-conditional-native-guarded-projected-role-center-left-of"=>{let w=projection::center_receipt(a,b,root,an,bn,0)?;(w,meaning("source_guarded_projected_role_center_left_of","source_guarded_projected_role_center_right_of","guarded-native-projected-horizontal-center-order","first-estimated-source-centre-left-of-second-under-guard","second-estimated-source-centre-left-of-first-under-guard",false,false))},
  "source-conditional-native-guarded-projected-role-center-above"=>{let w=projection::center_receipt(a,b,root,an,bn,1)?;(w,meaning("source_guarded_projected_role_center_above","source_guarded_projected_role_center_below","guarded-native-projected-vertical-center-order","first-estimated-source-centre-above-second-under-guard","second-estimated-source-centre-above-first-under-guard",false,false))},
  _=>return None};
 attrs.contains(&w).then_some(m)
}
pub(in crate::cognition::workspace) fn cross_scope_relation(relation:&str,authority:&str)->bool{
 relation=="conditional_direct_original_structure_persistence_without_unique_correspondence"&&authority=="source-structure-conditional-role-persistence-not-physical-identity"
}
/// These are observer predicates, not arbitrary vocabulary aliases. They
/// can be offered to acquired native rules as conditional scoped premises.
pub(in crate::cognition::workspace) fn describe(predicate:&str,a:&str,b:&str)->Option<String>{
 Some(match predicate{
 "source_guarded_projected_role_center_left_of"=>format!("the estimated centre of {a} lies to the left of {b}, even under their original localization guards"),
 "source_guarded_projected_role_center_above"=>format!("the estimated centre of {a} lies above {b}, even under their original localization guards"),
 "source_visible_membership_contains"=>format!("visible source membership {a} contains parts of {b}"),
 "source_visible_membership_bridge"=>format!("an observed continuity of colour-supported membership bridges {a} and {b}"),
 "source_visible_membership_overlap"=>format!("the observed memberships of {a} and {b} recur over the same source area"),
 "source_distinct_visible_memberships"=>format!("{a} and {b} retain distinct observed membership support"),
 "source_visible_assembly_contains"=>format!("the candidate visible assembly {a} groups membership {b}"),
 "source_visible_foreground_of"=>format!("the visible membership {a} lies in front of the terminating visible contour of {b}"),
 "source_visible_contour_continuation"=>format!("visible contours at {a} and {b} support a continuation across the intervening membership"),
 "source_sampled_subregion_contains"=>format!("original sampled source extent {a} contains subdivision {b}"),
 "source_preview_region_exact_pixels_reobserved"=>format!("the exact original sampled pixels of the same reviewed source viewport region are unchanged between {a} and {b}; prior source evidence is retained conditionally"),
 "source_preview_same_scope_region_content_changed"=>format!("the reviewed source viewport region {a} has different actual sampled pixels in {b}; current direct reinspection remains distinct from prior class knowledge and does not establish a physical object or action"),
 "source_preview_same_scope_region_previous_content_differs"=>format!("the original earlier source region {b} has different actual sampled pixels from the reviewed current same-scope region {a}"),
 "source_original_direct_highres_role_reobservation"=>format!("the actual original high-resolution observations {a} and {b} conditionally re-observe corresponding independently aligned local role structure; physical identity and intervening visibility are unresolved"),
 "source_original_invariant_role_reobservation"=>format!("the source observations {a} and {b} conditionally re-observe the same visual role through independently validated invariant original parts across an unresolved source interval"),
 "source_original_shared_sample_role_correspondence"=>format!("the source observations {a} and {b} conditionally represent the same original sampled role across independently tracked source windows, supported by held raw-pixel correspondences"),
 "source_original_track_role_recurrence"=>format!("the independently observed source positions {a} and {b} conditionally recur in the same native role track across adjacent original samples"),
 "source_original_role_recurrence"=>format!("the corresponding source structures at {a} and {b} have reciprocal observed recurrence support"),
 "source_original_structure_persistence_without_unique_identity"=>format!("part of the source structure persists from {a} to {b}, but the role correspondence remains non-unique"),
 _=>return None})
}

/// Explicit observer schema aliases for state keys. They are semantic
/// families of the actual observer, not user/object vocabulary.
pub(in crate::cognition::workspace) fn state_predicates(family:&str)->&'static[&'static str]{
 match family{
 "guarded-native-projected-horizontal-center-order"=>&["source_guarded_projected_role_center_left_of","source_guarded_projected_role_center_right_of","left_of","right_of"],
 "guarded-native-projected-vertical-center-order"=>&["source_guarded_projected_role_center_above","source_guarded_projected_role_center_below","above","below"],
 "visible-membership-direction"=>&["source_visible_membership_contains","source_visible_membership_part_of","source_visible_membership_bridge","source_visible_membership_overlap","source_distinct_visible_memberships"],
 "visible-assembly-direction"=>&["source_visible_assembly_contains","source_visible_assembly_member_of"],
 "visible-layer-order"=>&["source_visible_foreground_of","source_visible_behind"],
 "visible-contour-continuation"=>&["source_visible_contour_continuation"],
 "visible-sampled-subdivision"=>&["source_sampled_subregion_contains","source_sampled_subregion_of"],
 "original-source-role-correspondence"=>&["source_original_role_recurrence","source_original_track_role_recurrence","source_original_shared_sample_role_correspondence","source_original_invariant_role_reobservation","source_original_direct_highres_role_reobservation"],
 "original-preview-source-region-pixel-continuity"=>&["source_preview_region_exact_pixels_reobserved"],
 "original-preview-source-region-content-state"=>&["source_preview_same_scope_region_content_changed","source_preview_same_scope_region_previous_content_differs"],
 "original-source-structure-persistence"=>&["source_original_structure_persistence_without_unique_identity"],
 _=>&[]
 }
}
