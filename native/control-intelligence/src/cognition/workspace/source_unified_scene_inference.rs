//! Joint source-conditioned scene hypothesis inference using Control's
//! existing exact finite factor elimination. Unknown remains a first-class
//! domain state. Role labels, source recurrence and semantic relationships
//! are jointly evaluated against actual source evidence, never assumed
//! physical identity. Scores express heuristic evidence ordering, not
//! probabilities, calibrated confidence or independently established truth.
use super::*;
use crate::cognition::factor_graph;
#[path="source_scene_joint_execution.rs"]
mod source_scene_joint_execution;
#[derive(Clone,Serialize)]
enum Domain{Roles{occ:String,choices:Vec<String>},Recurrence{relation:String},CrossModal{relation:String},Meaning{group:String,choices:Vec<String>}}
#[derive(Clone,Serialize)]
struct FactorRow{vars:Vec<usize>,scores:Vec<Option<f64>>,kind:String,relations:Vec<String>,facts:Vec<SourceRef>}
struct Problem{vars:Vec<Domain>,sizes:Vec<usize>,factors:Vec<FactorRow>,remaining_factor_cells:usize,deferred:Vec<Value>}
impl Problem{
 fn new(cells:usize)->Self{Self{vars:vec![],sizes:vec![],factors:vec![],remaining_factor_cells:cells,deferred:vec![]}}
 fn var(&mut self,v:Domain,n:usize)->usize{let i=self.vars.len();self.vars.push(v);self.sizes.push(n);i}
 fn factor(&mut self,mut vars:Vec<usize>,kind:&str,mut facts:Vec<SourceRef>,relations:Vec<String>,value:impl Fn(&BTreeMap<usize,usize>)->Option<f64>){
  vars.sort();vars.dedup();let Some(size)=vars.iter().try_fold(1usize,|x,&v|x.checked_mul(self.sizes[v]))else{self.deferred.push(json!({"kind":kind,"actualDeferredDomainOrdinals":vars,"actualOriginalRelationReferences":relations,"state":"factor-address-extent"}));return;};if size>self.remaining_factor_cells||vars.is_empty(){self.deferred.push(json!({"kind":kind,"actualDeferredDomainOrdinals":vars,"actualOriginalRelationReferences":relations,"actualRequiredFactorCells":size}));return;}self.remaining_factor_cells-=size;
  facts.sort();facts.dedup();let mut scores=Vec::with_capacity(size);
  for mut i in 0..size{let mut assignment=BTreeMap::new();for &v in vars.iter().rev(){assignment.insert(v,i%self.sizes[v]);i/=self.sizes[v];}scores.push(value(&assignment));}
  self.factors.push(FactorRow{vars,scores,kind:kind.into(),relations,facts});
 }

}
fn set(v:&Value)->BTreeSet<String>{v.as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect()}
fn words0(s:&str)->BTreeSet<String>{token(s).into_iter().filter(|x|x.len()>1&&!matches!(x.as_str(),"the"|"and"|"with"|"from"|"source"|"region"|"actual"|"conditional")).collect()}
/// A held-qualified acquired relational composition proposes a conclusion
/// only under the exact original semantic premise choices. Its model
/// observer association alone is not the selected meaning of those roles.
pub(super) fn composition_dependencies(scene:&Scene,h:&SemanticHypothesis)->BTreeSet<String>{
 let mut out=BTreeSet::new();for rid in &h.model_source_evidence_relations{let Some(r)=scene.relations.get(rid)else{continue;};for w in &r.source_attributes{
  if w["conditionalQualifiedCurrentSourceModelRelationEvidence"]!=true||w["actualIndependentNativeVisualRelationalCompositionModelId"].as_str()!=h.prior_transfer_id.as_deref()||w["actualConditionalConclusionRoleOccurrences"]!=json!(h.subjects)||w["conditionalComposedSourceRelationPredicate"]!=h.predicate||w["conditionalComposedSourceRelationNegativePolarity"]!=h.negative||w["actualConditionalComposedSemanticHypothesisId"].as_str().is_some_and(|id|id!=h.id){continue;}
  out.extend(w["actualCurrentSourcePremiseHypothesisIds"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));
 }}out
}
pub(super) fn composition_world_qualified(scene:&Scene,world:&Value,h:&SemanticHypothesis)->bool{
 let selected=world["actualConditionalMeaningAssignments"].as_array().into_iter().flatten().filter_map(|x|x["conditionalChosenSemanticHypothesisId"].as_str()).collect::<BTreeSet<_>>();
 let mut pending=vec![h.id.clone()];let mut visited=BTreeSet::new();while let Some(id)=pending.pop(){if !visited.insert(id.clone()){continue;}let Some(p)=scene.hypotheses.iter().find(|h|h.id==id)else{return false;};for d in composition_dependencies(scene,p){if d==id||!selected.contains(d.as_str())||!scene.hypotheses.iter().any(|h|h.id==d){return false;}pending.push(d);}}
 true
}
fn concept_compatibility_refs(rows:&[&Value])->Vec<SourceRef>{let mut refs=rows.iter().flat_map(|r|r["actualOriginalSourceFactReferences"].as_array().into_iter().flatten().filter_map(|x|serde_json::from_value::<SourceRef>(x.clone()).ok())).collect::<Vec<_>>();refs.sort();refs.dedup();refs}
fn concept_compatibility_weight(r:&Value)->f64{r["actualSourceConceptGraphCompatibilityWeight"].as_f64().filter(|x|x.is_finite()&&*x>0.&&*x<=0.50).unwrap_or(0.)}
fn exact_role_phrase(a:&str,b:&str)->bool{token(a)==token(b)}
fn phrase_affinity(a:&str,b:&str)->f64{
 let av=token(a);let bv=token(b);if av.is_empty()||bv.is_empty(){return 0.;}if av==bv{return 1.;}
 let aa=words0(a);let bb=words0(b);if aa.is_empty()||bb.is_empty(){return 0.;}
 let av=av.into_iter().filter(|x|aa.contains(x)).collect::<Vec<_>>();let bv=bv.into_iter().filter(|x|bb.contains(x)).collect::<Vec<_>>();
 // A fully contained phrase preserves the named participant but may omit
 // an important modifier. A mere shared word cannot identify the role:
 // it can belong to distinct referents or to unlike predicates/qualifiers.
 if av.windows(bv.len()).any(|x|x==bv.as_slice())||bv.windows(av.len()).any(|x|x==av.as_slice()){0.45}
 else if aa==bb{0.20}else if aa.is_disjoint(&bb){-1.0}else{0.0}
}
// Localized visual role evidence needs to compete with the explicit unknown
// alternative. A generic model-class authority is not sufficient: the exact
// admitted original crop must have a contrast against other original views,
// or a previously acquired independent-source concept/qualifier assessment.
// Different crops of the same pixels are correlated; keep the strongest
// verified localization, never sum the number of views or source labels.
pub(super) fn localized_role_weight(scene:&Scene,c:&ConceptCandidate)->Option<f64>{
 let o=scene.occurrences.get(&c.occurrence)?;
 let Scope::Raster{pin,..}=&o.scope else{return None};let bounds=o.normalized_bounds?;
 let mut strongest:Option<f64>=None;
 let finite=|v:&Value|v.as_f64().filter(|x|x.is_finite());
 for a in &o.source_attributes{
  for r in a["actualNativeCompositionalCropRoleCandidates"].as_array().into_iter().flatten(){
   if !exact_role_phrase(r["conditionalSourceRolePhrase"].as_str().unwrap_or(""),&c.phrase)||
      r["conditionalLocallyDistinguishedSourceRole"]!=true||r["actualCurrentSourceQualifierContradictedByMemberPixels"]==true||
      r["actualOriginalSourceRasterSha256"]!=pin.as_str()||box4(&r["actualNormalizedSourceCropBox"])!=Some(bounds)||
      r["actualExactOriginalRoleCandidateReceiptSha256"].as_str().is_none_or(|v|!valid_pin(v))||
      r["actualIndependentFitAnalogueSupportCount"].as_u64().unwrap_or(0)<2{continue;}
   let crop=&a["actualOriginalSourceViewReceipt"];
   if crop["originalSourceRasterSha256"]!=pin.as_str()||crop["normalizedSourceCropBox"]!=r["actualNormalizedSourceCropBox"]||
      crop["actualCropRasterSha256"]!=r["actualDerivedSourceCropSha256"]||
      crop["actualCropRasterSha256"].as_str().is_none_or(|p|!valid_pin(p)){continue;}
   let contrast=finite(&r["actualContainingSourceCropContrast"]["actualLocalMinusParentAlignment"])
       .zip(finite(&r["actualDisjointSourceCropRival"]["actualLocalMinusRivalAlignment"]))
       .map(|(x,y)|x.min(y)).filter(|x|*x>0.015);
   let independent=finite(&r["actualCurrentSourceConceptContrast"])
       .zip(finite(&r["actualLeaveOneSourcePairOutAttributionOrderingRate"]))
       .filter(|(gain,held)|*gain>0.&&*held>=0.7&&r["actualCorpusConceptBasisSha256"].as_str().is_some_and(valid_pin));
   let qualifier=finite(&r["actualRoleConditionedOwnedVisualQualifierContrast"])
       .zip(finite(&r["actualRoleConditionedSourcePairHeldOrdering"]))
       .filter(|(gain,held)|*gain>0.&&*held>=0.7&&r["actualOriginalRoleLocalizedBySeparateSourceEvidence"]==true);
   let multiview=r["conditionalMultiViewSourceRoleConsistent"]==true&&r["actualSourceRoleLocalizationPreviouslySupported"]==true&&
       r["actualOriginalSourceQualifierCounterevidencePresent"]==false;
   // Dimensionless preference only: qualifying source localization nudges a
   // role beyond unknown; it does not yield an absolute class probability.
   let score=contrast.map(|v|0.54+0.20*v/(v+0.08)).into_iter()
       .chain(independent.map(|(v,h)|0.55+0.14*v/(v+0.08)+0.06*(h-0.7)/0.3))
       .chain(qualifier.map(|(v,h)|0.55+0.14*v/(v+0.08)+0.06*(h-0.7)/0.3))
       .chain(multiview.then_some(0.58)).fold(0.0f64,f64::max);
   if score>0.5{strongest=Some(strongest.unwrap_or(0.).max(score.min(0.78)));}
  }
 }strongest
}
fn cue_weight(scene:&Scene,c:&ConceptCandidate)->f64{
 let base=if c.qualified_prior_reference.is_some(){1.35}else if c.authority=="conditional-same-original-raster-localized-role-association"{0.78}else if c.authority.contains("enrolled-class-hypothesis"){0.20}else if c.authority=="conditional-source-symbol-attachment-role"{0.95}else if c.authority=="exact-same-lease-retained-native-class-hypothesis"{0.9}
 else if c.authority.contains("original-document-text-geometry")||c.authority=="exact-selected-serialized-source-text"{0.8}
 else if c.authority=="owner-attributed-exact-source-role-interpretation-not-observed-class"{0.5}else if c.authority.contains("class-hypothesis")||c.authority.contains("crop-conditional-phrase"){0.42}else{0.25};let base=localized_role_weight(scene,c).map_or(base,|w|w.max(base));let latest=scene.occurrences.get(&c.occurrence).into_iter().flat_map(|o|o.source_attributes.iter()).filter_map(|v|v.get("actualOwnerAttributedSourceRoleCorrection")).filter(|v|v["actualOwnerAttributedRolePhrase"].as_str().is_some_and(|p|token(p).join(" ")==token(&c.phrase).join(" "))).last();base+match latest{Some(r)if r["actualOwnerAttributedRoleNegativePolarity"]==true=>-1.0,Some(_)=>1.4,None=>0.}
}
fn roles(scene:&Scene,o:&str)->Vec<String>{
 let mut rows=scene.concepts.iter().filter(|c|c.occurrence==o&&c.authority!="conditional-native-learned-original-source-property-value").collect::<Vec<_>>();rows.sort_by(|a,b|cue_weight(scene,b).total_cmp(&cue_weight(scene,a)).then(a.id.cmp(&b.id)));
 let mut seen=BTreeSet::new();rows.into_iter().filter(|c|seen.insert(token(&c.phrase).join(" "))).map(|c|c.id.clone()).collect()
}
fn recurrence_support(r:&Relation)->f64{
 // This is a recurrence hypothesis from adjacent independently observed
 // original sample role geometries, supported by source patch arbitration.
 // The score is a structural inference preference, not identity probability.
 if r.source_relation=="source-conditional-native-preview-exact-source-role-unchanged"&&r.source_attributes.iter().any(|a|a["schema"]=="asterion.control.native-preview-exact-source-scope-transition/1"&&a["actualOriginalRegionPixelContinuityObserved"]==true&&a["actualPriorClassKnowledgeNotPromotedAfterChangedPixels"]==true&&a["physicalObjectIdentityStateChangeCauseOrInteractionEstablished"]==false){return 1.16;}
 if r.source_relation=="source-conditional-native-direct-highres-structure-role-reobservation"&&r.source_attributes.iter().any(|a|a["schema"]=="asterion.control.native-original-highres-direct-local-structure-role-reobservation/1"&&a["actualConditionalIndependentlyAlignedDirectOriginalSourceStructureRecurrence"]==true&&a["actualOriginalSourceTrackGeometryAndDirectStructureEvidenceSeparate"]==true&&a["physicalIdentityExtentOcclusionOrMotionEstablished"]==false){return 1.16;}
 if r.source_relation=="source-conditional-native-held-invariant-cross-epoch-role-recurrence"&&r.source_attributes.iter().any(|a|a["schema"]=="asterion.control.native-original-independent-invariant-epoch-role-recurrence/1"&&a["actualIndependentFitAndHeldNativeInvariantComparisonQualified"]==true&&a["actualCurrentComparisonKind"]=="different-independent-held-source-pair"&&a["actualUnobservedRoleVisibilityBetweenOriginalSourceObservationsNotInterpolated"]==true&&a["physicalIdentityOcclusionCauseOrActionEstablished"]==false){return 1.16;}
 if r.source_relation=="source-conditional-native-held-shared-sample-role-correspondence"&&r.source_attributes.iter().any(|a|(a["schema"]=="asterion.control.native-original-shared-sample-role-correspondence/1"||a["schema"]=="asterion.control.native-original-highres-projected-shared-role-correspondence/1")&&a["actualOriginalSampleUnusedForPairing"]==true&&a["actualSameOriginalSampleNotAdditionalIndependentObservation"]==true&&a["physicalObjectIdentityOrMotionEstablished"]==false){return 1.24;}
 if r.source_relation=="source-conditional-native-adjacent-original-track-role-recurrence"&&r.source_attributes.iter().any(|a|a["actualConditionalNativeOriginalRoleTrackSampleRecurrence"]==true&&a["actualMissingSourceSamplesNotInterpolated"]==true&&a["physicalObjectIdentityOrMotionEstablished"]==false){return 0.86;}

 if r.source_relation=="source-conditional-same-original-composite-panel-role-correspondence"&&r.source_attributes.iter().any(|a|a["conditionalMutuallyLeadingOriginalPanelRoleCorrespondence"]==true&&a["actualOriginalPanelCandidateComparisonsComplete"]==true){return 0.72;}
 if r.source_relation.contains("exact unchanged source region pixels"){return 1.6;}if r.source_relation=="source-conditional-cross-media-hierarchical-role-reference"&&r.source_attributes.iter().any(|a|a["conditionalHierarchicallyCorroboratedCrossSourceReference"]==true){return 0.9;}if r.source_relation=="source-conditional-cross-media-name-reference"{return 0.45;}if r.source_relation=="source-conditional-cross-media-relational-reference"&&r.source_attributes.iter().any(|a|a["conditionalMutuallyLeadingStructuralReference"]==true){return 0.78;}if r.source_relation=="source-conditional-cross-media-topological-role-analogy"{return 0.56;}if r.source_relation=="source-conditional-cross-media-anchor-free-structural-analogy"&&r.source_attributes.iter().any(|a|a["conditionalAnchorFreeStructuralAnalogySupported"]==true){return 0.68;}if r.source_relation=="source-conditional-cross-media-learned-relational-role-reference"&&r.source_attributes.iter().any(|a|a["conditionalMutuallyLeadingNativeLearnedStructuralRoleReference"]==true&&a["actualCompleteCurrentCropAndRetainedFitReferenceComparison"]==true){return 0.74;}
 if r.source_attributes.iter().any(|a|a["conditionalSourceTextureRecurrenceSupported"]==true||a["conditionalSourceDistinctTextureRecurrenceSupported"]==true){return 1.4;}
 if r.source_attributes.iter().any(|a|a["conditionalSourceTextureRecurrenceSupported"]==false||a["conditionalSourceDistinctTextureRecurrenceSupported"]==false){return -0.75;}
 if r.source_relation.contains("unresolved")||r.source_relation.contains("competing"){return -0.5;}
 // An actual native correspondence observation is useful structural
 // context, but alone is not independent physical identity evidence.
 if r.status==Status::Measured{0.5}else{0.15}
}
fn reference_dependencies(r:&Relation)->Vec<String>{r.source_attributes.iter().flat_map(|a|a["actualRequiredAnchorRoleReferenceIds"].as_array().into_iter().flatten().filter_map(Value::as_str)).map(str::to_owned).collect::<BTreeSet<_>>().into_iter().collect()}
fn reference_depth(r:&Relation)->u64{r.source_attributes.iter().filter_map(|a|a["actualSourceRoleCorrespondenceDepth"].as_u64()).max().unwrap_or(0)}
fn subject_terms(scene:&Scene,goal:&Value,h:&SemanticHypothesis)->Option<(String,String)>{
 let a=scene.occurrences.get(h.subjects.first()?)?;let b=scene.occurrences.get(h.subjects.get(1)?)?;
 for id in &h.model_source_evidence_relations{if let Some(r)=scene.relations.get(id){if r.from==a.id&&r.to==b.id{if let Some(v)=r.source_attributes.iter().find(|x|x["conditionalQualifiedCurrentSourceModelRelationEvidence"]==true){let e=&v["actualNativeCompositionalRelationWitness"];if let(Some(s),Some(o))=(e["actualConditionalFirstSourceRole"]["conditionalSourceRolePhrase"].as_str(),e["actualConditionalSecondSourceRole"]["conditionalSourceRolePhrase"].as_str()){return Some((s.into(),o.into()));}}}}}
 let ctx=&goal["actualPerceptualNativeSemanticPropositionContext"];
 for r in ctx["actualConditionalNativeSourcePropositionRoleBindings"].as_array().into_iter().flatten(){let p=&r["actualConditionallyBoundSourceParticipantRoleRelationWitness"];let st=&r["actualOriginalSourceNativeStatement"];
  if st["nativeSourcePredicate"]!=h.predicate||p["actualFirstSourceRoleNode"]!=a.source_node||p["actualSecondSourceRoleNode"]!=b.source_node||h.negative!=(st["nativeSourceNegativePolarity"]==true){continue;}
  if let Scope::Raster{pin,coordinates}=&a.scope{if p["actualSharedOriginalRasterSha256"]==*pin&&p["actualSharedSourceCoordinateScope"]==*coordinates{return Some((st["nativeSourceSubject"].as_str()?.into(),st["nativeSourceObject"].as_str()?.into()));}}
 }
 for r in ctx["conditionalPreviouslyQualifiedNativeSourceRelationTransfer"].as_array().into_iter().flatten(){if r["nativeSourcePredicate"]!=h.predicate||r["actualPriorSourceReferencesRevalidated"]!=true{continue;}if let Scope::Raster{pin,coordinates}=&a.scope{if r["actualCurrentOriginalSourceRasterSha256"]!=*pin||r["actualCurrentSourceCoordinateScope"]!=*coordinates{continue;}}else{continue;}
  for p in r["conditionalNativeSourcePropositionRoleBindings"].as_array().into_iter().flatten(){if p["conditionalSubjectSourceRoleNode"]==a.source_node&&p["conditionalObjectSourceRoleNode"]==b.source_node{let terms=|key:&str|p[key].as_array().into_iter().flatten().filter_map(Value::as_str).collect::<Vec<_>>().join(" ");return Some((terms("conditionalSubjectSourceCueTerms"),terms("conditionalObjectSourceCueTerms")));}}
 }
 None
}
fn active_occurrences(scene:&Scene,goal:&Value,response:&Value,objective:&str,max:usize)->Vec<String>{
 if max==0{return vec![];}
 let q=terms0(objective);let selected=set(&response["selectedOccurrenceIds"]);
 let prepared=goal["actualPreparedOriginalNativeSourceGoalScopes"]["actualOriginalSourceNativeClauseScopes"].as_array().map(Vec::as_slice).unwrap_or(&[]);
 let requested=|r:&Value,k:&str|r["actualOriginalNegativeDirective"]!=true&&r["actualNativeOperationCandidateWitnesses"].as_array().into_iter().flatten().any(|o|o["operationId"]==k);
 let overview=prepared.iter().any(|r|requested(r,"source-overview")||requested(r,"source-meaning-and-uncertainty")||requested(r,"source-topological-consequence"));
 let comparison=prepared.iter().any(|r|requested(r,"source-group-comparison")||r["actualOriginalNegativeDirective"]!=true&&matches!(r["actualOriginalNativeClauseMeaning"]["act"].as_str(),Some("compare-query"|"comparison-query")));
 // The world solver must actually include independently localized semantic
 // participants even for objectives that contain no object names. Budget
 // diversity across physical source scopes, regions and role meanings, not
 // the order of occurrence hashes or the first selected text spans.
 let mut roles=BTreeMap::<String,(usize,u64,String,bool)>::new();
 for x in &scene.concepts{if x.authority=="conditional-native-learned-original-source-property-value"||x.source_facts.is_empty(){continue;}
  let hits=terms0(&x.phrase).intersection(&q).count();let weight=(cue_weight(scene,x).max(0.)*1000.)as u64;
  let semantic=localized_role_weight(scene,x).is_some()||x.qualified_prior_reference.is_some()||x.authority.contains("owner-attributed")||x.authority.contains("learned-original-source-role");
  let e=roles.entry(x.occurrence.clone()).or_default();e.0=e.0.max(hits);e.3|=semantic;
  if weight>e.1{e.1=weight;e.2=token(&x.phrase).join(" ");}
 }
 let mut rels=BTreeMap::<String,usize>::new();for h in &scene.hypotheses{if h.source_facts.is_empty(){continue;}for id in &h.subjects{*rels.entry(id.clone()).or_default()+=1;}}
 let mut ids=BTreeSet::<String>::new();if comparison{let allowance=max.saturating_mul(2)/3;
  for r in scene.relations.values().filter(|r|r.source_relation=="source-conditional-same-original-composite-panel-role-correspondence"&&r.source_attributes.iter().any(|a|a["conditionalMutuallyLeadingOriginalPanelRoleCorrespondence"]==true&&a["actualOriginalPanelCandidateComparisonsComplete"]==true)){
   if ids.len().saturating_add(usize::from(!ids.contains(&r.from))+usize::from(!ids.contains(&r.to)))>allowance.max(2).min(max){continue;}ids.insert(r.from.clone());ids.insert(r.to.clone());}}
 let mut rank=scene.occurrences.values().filter(|o|roles.contains_key(&o.id)||rels.contains_key(&o.id)||selected.contains(&o.id)).map(|o|{
  let (hits,weight,phrase,semantic)=roles.get(&o.id).cloned().unwrap_or_default();let degree=rels.get(&o.id).copied().unwrap_or(0);
  let selected_role=selected.contains(&o.id);let physical_geometry=matches!(&o.scope,Scope::Raster{..})&&o.normalized_bounds.is_some();
  let region=o.normalized_bounds.map(|b|{let x=((b[0]+b[2])*2.).clamp(0.,3.)as u8;let y=((b[1]+b[3])*2.).clamp(0.,3.)as u8;let span=((b[2]-b[0])*(b[3]-b[1])).max(0.);(x,y,(span.sqrt()*4.).clamp(0.,3.)as u8)}).unwrap_or((4,4,4));
  (o,hits,weight,phrase,semantic,degree,selected_role,physical_geometry,region)
 }).collect::<Vec<_>>();
 let directed=rank.iter().any(|r|r.1>0);let broad=overview||!directed;
 rank.sort_by(|a,b|{let key=|r:&(&Occurrence,usize,u64,String,bool,usize,bool,bool,(u8,u8,u8))|if broad{(usize::from(r.4||r.5>0),r.1,r.5.min(4),usize::from(r.7),r.2,usize::from(r.6))}else{(r.1,usize::from(r.6),r.5.min(4),usize::from(r.4),r.2,usize::from(r.7))};key(b).cmp(&key(a)).then(a.0.id.cmp(&b.0.id))});
 let seed_limit=max.saturating_mul(2)/3;let mut coverage=BTreeSet::new();let mut regions=BTreeSet::new();
 // The first pass covers distinct roles/regions before spending the rest
 // on correlated alternative descriptions of a single area. This is only
 // resource allocation, not an assertion that distinct crops are objects.
 for r in &rank{if ids.len()>=seed_limit.max(1){break;}let scope=&r.0.scope;let role=(scope.clone(),r.3.clone());let region=(scope.clone(),r.8);
  let useful=r.1>0||r.4||r.5>0;let novel=(!r.3.is_empty()&&!coverage.contains(&role))||!regions.contains(&region);if !useful||!novel{continue;}
  ids.insert(r.0.id.clone());coverage.insert(role);regions.insert(region);
 }
 for r in &rank{if ids.len()>=seed_limit.max(1){break;}ids.insert(r.0.id.clone());}
 // Expand only actual interdependent source links, not arbitrary geometry.
 let mut linked=Vec::new();for r in scene.relations.values().filter(|r|matches!(r.relation,RelationKind::RoleRecurrence|RelationKind::SemanticProposition|RelationKind::EventParticipation)){
  if ids.contains(&r.from)^ids.contains(&r.to){let id=if ids.contains(&r.from){&r.to}else{&r.from};let priority=usize::from(r.relation==RelationKind::SemanticProposition)*3+usize::from(r.relation==RelationKind::EventParticipation)*2+usize::from(r.relation==RelationKind::RoleRecurrence);linked.push((priority,id.clone()));}}
 for h in &scene.hypotheses{if h.subjects.iter().any(|id|ids.contains(id)){for id in &h.subjects{linked.push((4,id.clone()));}}}
 linked.sort_by_key(|r|std::cmp::Reverse(r.0));for(_,id)in linked{if ids.len()>=max{break;}if scene.occurrences.contains_key(&id){ids.insert(id);}}
 for r in &rank{if ids.len()>=max{break;}ids.insert(r.0.id.clone());}ids.into_iter().collect()
}
fn build(scene:&Scene,goal:&Value,response:&Value,objective:&str,grant:&Value,c:&AtomicBool)->Result<Problem,String>{
 let work=grant["work"].as_u64().unwrap_or(10000);let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let cells=usize::try_from((work/2).min(memory/64)).unwrap_or(usize::MAX);let active_limit=usize::try_from((work/300).min(memory/4096)).unwrap_or(usize::MAX).max(2);let role_limit=((cells as f64/4.).sqrt()as usize).max(2);let mut p=Problem::new(cells);let mut lookup=BTreeMap::<String,usize>::new();let active=active_occurrences(scene,goal,response,objective,active_limit);let active_ids=active.iter().cloned().collect::<BTreeSet<_>>();let deferred=scene.occurrences.values().filter(|o|!active_ids.contains(&o.id)&&(!o.source_cues.is_empty()||scene.concepts.iter().any(|c|c.occurrence==o.id))).map(|o|json!({"actualSourceOccurrence":o.id,"actualSourceRoot":o.source_root})).collect::<Vec<_>>();if !deferred.is_empty(){p.deferred.push(json!({"kind":"source-role-scope-resource-admission","actualUnselectedSourceOccurrenceReferences":deferred}));}
 for occ in &active{stop(c)?;let mut choices=roles(scene,occ);if choices.len()>role_limit{p.deferred.push(json!({"kind":"role-domain-resource-admission","actualSourceOccurrence":occ,"actualDeferredRoleCandidateIds":choices.split_off(role_limit)}));}let size=choices.len()+1;let i=p.var(Domain::Roles{occ:occ.clone(),choices:choices.clone()},size);lookup.insert(occ.clone(),i);
  let rows=choices.iter().filter_map(|id|scene.concepts.iter().find(|c|c.id==*id)).collect::<Vec<_>>();let refs=rows.iter().flat_map(|x|x.source_facts.iter().cloned()).collect::<Vec<_>>();
  // Each source role alternative uses its strongest original cue; repeated
  // observations of the same pixels do not get stacked as separate votes.
  p.factor(vec![i],"competing-source-role-evidence",refs,vec![],|a|Some(if a[&i]==0{0.5}else{cue_weight(scene,rows[a[&i]-1])}));let compatibility=scene.occurrences[occ].source_attributes.iter().filter_map(|a|a.get("actualNativeSourceConceptGraphPropertyCompatibility")).filter(|r|r["actualCurrentSourceOccurrence"]==occ.as_str()&&r["actualNotANewVisualClassCandidateOrPhysicalFact"]==true&&r["actualNativeSourceConceptGraphRuleId"].as_str().is_some_and(valid_pin)).collect::<Vec<_>>();if !compatibility.is_empty(){let refs=concept_compatibility_refs(&compatibility);p.factor(vec![i],"source-qualified-concept-graph-existing-role-property-compatibility",refs,vec![],|v|{let a=v[&i];if a==0{return Some(0.);}let phrase=&rows[a-1].phrase;Some(compatibility.iter().filter(|r|r["conditionalExistingSourceRolePhrase"].as_str().is_some_and(|p|exact_role_phrase(p,phrase))).map(|r|concept_compatibility_weight(r)).fold(0.,f64::max))});}
 }
 // An independently sourced native rule applied to exact current original
 // visual measurements is a semantic alternative, not a crop category
 // score. Preserve actual opposing proofs and the unknown alternative.
 for (occ,i) in &lookup{let rows=scene.occurrences[occ].source_attributes.iter().filter_map(|x|x.get("actualNativeMeasuredSemanticRoleEvidence")).filter(|r|r["actualCurrentSourceOccurrence"]==occ.as_str()&&r["actualClassProofConditionalNotPhysicalIdentity"]==true&&r["actualNativeOriginalMeasurementRuleClassProof"]["actualOriginalSourceMeasurementAndIndependentRuleRequired"]==true).collect::<Vec<_>>();if rows.is_empty(){continue;}let choices=match &p.vars[*i]{Domain::Roles{choices,..}=>choices.clone(),_=>vec![]};let choices=choices.iter().filter_map(|id|scene.concepts.iter().find(|c|c.id==*id)).collect::<Vec<_>>();if choices.is_empty(){continue;}p.factor(vec![*i],"independent-native-rule-entailment-over-original-visual-measurement",concept_compatibility_refs(&rows),vec![],|a|{let v=a[i];if v==0{return Some(0.);}let label=&choices[v-1].phrase;let mut positive=false;let mut negative=false;for r in &rows{if !r["actualConditionalSourceRolePhrase"].as_str().is_some_and(|x|exact_role_phrase(x,label)){continue;}if r["actualOriginalClassNegativePolarity"]==true{negative=true;}else{positive=true;}if r["actualCompetingMeasuredRuleCounterProof"]==true{positive=true;negative=true;}}Some(match(positive,negative){(true,false)=>0.62,(false,true)=>-0.62,_=>0.})});}
 // Relational source schemas jointly constrain role alternatives. The
 // same original donor/alignment evidence never stacks as isolated label votes.
 let mut schemas=BTreeMap::<(String,String),Vec<&Value>>::new();for o in scene.occurrences.values(){for r in o.source_attributes.iter().filter_map(|x|x.get("actualNativeSourceRelationalSchemaCompatibility")){if r["actualNotPhysicalIdentityClassOrTargetSemanticClaim"]!=true||r["actualOriginalDonorSemanticPolarityCounterevidence"]==true||!r["actualNativeSourceRelationalSchemaId"].as_str().is_some_and(valid_pin){continue;}let args=&r["actualCurrentSourceRoleOccurrences"];let(Some(a),Some(b))=(args[0].as_str(),args[1].as_str())else{continue};if a==b||!lookup.contains_key(a)||!lookup.contains_key(b){continue;}schemas.entry((a.into(),b.into())).or_default().push(r);}}
 for((first,second),rows)in schemas{stop(c)?;let(a,b)=(lookup[&first],lookup[&second]);let aa=match &p.vars[a]{Domain::Roles{choices,..}=>choices.clone(),_=>vec![]};let bb=match &p.vars[b]{Domain::Roles{choices,..}=>choices.clone(),_=>vec![]};let aa=aa.iter().filter_map(|id|scene.concepts.iter().find(|c|c.id==*id)).collect::<Vec<_>>();let bb=bb.iter().filter_map(|id|scene.concepts.iter().find(|c|c.id==*id)).collect::<Vec<_>>();let refs=concept_compatibility_refs(&rows);let relations=rows.iter().flat_map(|r|r["actualOriginalCurrentRoleContextRelationshipIds"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned)).collect::<BTreeSet<_>>().into_iter().collect::<Vec<_>>();p.factor(vec![a,b],"independent-original-source-relational-schema-joint-role-compatibility",refs,relations,|v|{let(i,j)=(v[&a],v[&b]);if i==0||j==0{return Some(0.);}Some(rows.iter().filter(|r|r["conditionalJointSourceRolePhrases"][0].as_str().is_some_and(|x|exact_role_phrase(x,&aa[i-1].phrase))&&r["conditionalJointSourceRolePhrases"][1].as_str().is_some_and(|x|exact_role_phrase(x,&bb[j-1].phrase))).filter_map(|r|r["actualJointSourceSchemaRoleCompatibilityWeight"].as_f64().filter(|n|n.is_finite()&&*n>0.0&&*n<=0.60)).fold(0.,f64::max))});}
 // Conditional recurrence links introduce a separate unknown/association
 // variable, not an automatic merge of the two source occurrences.
 let mut links=scene.relations.values().filter(|r|r.relation==RelationKind::RoleRecurrence&&lookup.contains_key(&r.from)&&lookup.contains_key(&r.to)).collect::<Vec<_>>();
 links.sort_by(|a,b|reference_depth(a).cmp(&reference_depth(b)).then_with(||recurrence_support(b).abs().total_cmp(&recurrence_support(a).abs())));let mut used=BTreeSet::new();let mut reference_domains=BTreeMap::<String,usize>::new();
 for r in links.into_iter(){stop(c)?;let a=lookup[&r.from];let b=lookup[&r.to];if a==b||used.contains(&(a.min(b),a.max(b))){continue;}let deps=reference_dependencies(r);let needed=2usize.saturating_add(deps.len().saturating_mul(4));if p.remaining_factor_cells<needed||deps.iter().any(|id|!reference_domains.contains_key(id)){p.deferred.push(json!({"kind":"source-recurrence-and-required-anchor-reference","actualOriginalRelationReferences":[r.id],"actualRequiredAnchorReferenceRelationIds":deps,"actualRequiredFactorCells":needed}));continue;}used.insert((a.min(b),a.max(b)));let z=p.var(Domain::Recurrence{relation:r.id.clone()},2);reference_domains.insert(r.id.clone(),z);let support=recurrence_support(r);
  p.factor(vec![z],"source-recurrence-structural-evidence",r.source_facts.clone(),vec![r.id.clone()],|v|Some(if v[&z]==0{0.5}else{support}));
  for id in deps{let parent=reference_domains[&id];p.factor(vec![z,parent],"cross-source-topological-reference-requires-original-anchor-reference",r.source_facts.clone(),vec![r.id.clone(),id],|v|if v[&z]==1&&v[&parent]!=1{None}else{Some(0.)});}
  let aa=match &p.vars[a]{Domain::Roles{choices,..}=>choices.clone(),_=>vec![]};let bb=match &p.vars[b]{Domain::Roles{choices,..}=>choices.clone(),_=>vec![]};
  let ca=aa.iter().filter_map(|id|scene.concepts.iter().find(|c|c.id==*id)).collect::<Vec<_>>();let cb=bb.iter().filter_map(|id|scene.concepts.iter().find(|c|c.id==*id)).collect::<Vec<_>>();
  // Semantic similarity alone never enables the recurrence state. If
  // independently supported structural recurrence exists, role meanings
  // may cohere or conflict; unknown role remains viable.
  p.factor(vec![a,b,z],"joint-recurrence-role-compatibility",r.source_facts.clone(),vec![r.id.clone()],|v|{
   if v[&z]==0||v[&a]==0||v[&b]==0{return Some(0.0);}let x=ca[v[&a]-1];let y=cb[v[&b]-1];let affinity=phrase_affinity(&x.phrase,&y.phrase);
   Some(if support<=0.5{0.0}else if matches!(r.source_relation.as_str(),"source-conditional-native-held-invariant-cross-epoch-role-recurrence"|"source-conditional-native-held-shared-sample-role-correspondence"|"source-conditional-native-direct-highres-structure-role-reobservation"|"source-conditional-native-preview-exact-source-role-unchanged"|"source-conditional-cross-media-anchor-free-structural-analogy"){0.20*affinity.max(0.0)}else if affinity>=0.{0.7*affinity}else{0.45*affinity})
  });
 }
 // Temporal and cross-modal semantic associations are distinct from
 // source identity. The same candidate role assignments must explain
 // both, with exact comparable time bounds where available.
 let mut cross=scene.relations.values().filter(|r|matches!(r.relation,RelationKind::EventParticipation|RelationKind::SemanticProposition|RelationKind::SourceConnection)&&lookup.contains_key(&r.from)&&lookup.contains_key(&r.to)).collect::<Vec<_>>();
 cross.sort_by_key(|r|std::cmp::Reverse((usize::from(r.source_relation.contains("surviving native acoustic-prefix")||r.source_relation.contains("same-lease")),usize::from(r.relation==RelationKind::SemanticProposition),r.source_facts.len().min(4))));
 let mut used_cross=BTreeSet::new();let mut model_domains=BTreeMap::<String,usize>::new();for r in cross.into_iter(){stop(c)?;let a=lookup[&r.from];let b=lookup[&r.to];let proof_key=if r.source_attributes.iter().any(|a|a["actualRequiresAllExactCurrentSemanticPremisesInSameWorld"]==true){format!("{}:{}",r.source_relation,r.id)}else{r.source_relation.clone()};if a==b||!used_cross.insert((a.min(b),a.max(b),r.relation,proof_key)){continue;}let x=&scene.occurrences[&r.from];let y=&scene.occurrences[&r.to];
  let symbol=r.source_relation=="conditional original source text or symbol and projected region attachment";let lexical=r.relation==RelationKind::SemanticProposition&&(r.source_relation.contains("lexical")||r.source_relation.contains("attention")||symbol);
  let actual_overlap=if x.scope==y.scope{if let(Some(a),Some(b))=(&x.source_interval,&y.source_interval){let ga=i64::try_from(a.guard).unwrap_or(i64::MAX);let gb=i64::try_from(b.guard).unwrap_or(i64::MAX);if a.end.saturating_sub(ga)>b.start.saturating_add(gb)&&a.start.saturating_add(ga)<b.end.saturating_sub(gb){Some(true)}else if a.end.saturating_add(ga)<b.start.saturating_sub(gb)||b.end.saturating_add(gb)<a.start.saturating_sub(ga){Some(false)}else{None}}else{None}}else{None};
  let native_final_role=r.source_relation.starts_with("conditional final native parsed constituent and exact same-lease")&&r.source_attributes.iter().any(|a|a["actualFinalOriginalNativeRoleConstituent"].is_object()&&a["actualConditionalOriginalSourceRoleBindings"].as_array().is_some_and(|v|!v.is_empty())&&a["physicalReferenceEstablished"]==false);let native_timed_role=native_final_role&&r.source_attributes.iter().any(|a|a["actualConditionalVisualSampleWithinNativeRoleAcousticAlignment"]==true&&a["actualNativeRoleAcousticConstituentAlignment"]["nativeAcousticPathNotIndependentlyObservedWordTimingOrOwnerReference"]==true);let native_composition=matches!(r.source_relation.as_str(),"source-conditional-native-compositional-role-relation"|"source-conditional-native-compositional-role-relation-role-agnostic"|"source-conditional-native-semantic-part"|"source-conditional-native-independently-learned-relational-concept"|"source-conditional-native-independently-measured-rule-semantic-relation")&&r.source_attributes.iter().any(|a|a["conditionalQualifiedCurrentSourceModelRelationEvidence"]==true);let support=if native_timed_role{1.15}else if native_final_role{if r.source_attributes.iter().any(|a|a["actualCompetingSourceOccurrenceCount"].as_u64()==Some(1)){0.9}else{0.55}}else if native_composition{0.78}else if symbol{if r.source_attributes.iter().any(|a|a["conditionalUniqueStructurallyCorroboratedProjectedTarget"]==true){1.0}else{0.3}}else if r.source_relation.contains("overlap"){match actual_overlap{Some(true)=>1.15,Some(false)=>-1.6,None=>0.15}}else if lexical&&r.source_relation.contains("surviving native acoustic-prefix"){0.9}else if lexical{0.6}else if r.status==Status::Measured{0.7}else{0.2};
  if p.remaining_factor_cells<2{p.deferred.push(json!({"kind":"source-cross-modal","actualOriginalRelationReferences":[r.id]}));continue;}let z=p.var(Domain::CrossModal{relation:r.id.clone()},2);if native_composition{model_domains.insert(r.id.clone(),z);}p.factor(vec![z],"actual-source-scoped-cross-modal-relationship",r.source_facts.clone(),vec![r.id.clone()],|v|Some(if v[&z]==0{0.5}else{support}));
  if lexical{
   let aa=match &p.vars[a]{Domain::Roles{choices,..}=>choices.clone(),_=>vec![]};let bb=match &p.vars[b]{Domain::Roles{choices,..}=>choices.clone(),_=>vec![]};let aa=aa.iter().filter_map(|id|scene.concepts.iter().find(|c|c.id==*id)).collect::<Vec<_>>();let bb=bb.iter().filter_map(|id|scene.concepts.iter().find(|c|c.id==*id)).collect::<Vec<_>>();let mut shared=r.source_attributes.iter().flat_map(|x|x["actualSurvivingPrefixAndFinalCueTerms"].as_array().into_iter().flatten().filter_map(Value::as_str)).flat_map(words0).collect::<BTreeSet<_>>();if symbol{shared.extend(r.source_attributes.iter().filter_map(|x|x["conditionalOriginalSourceText"].as_str()).flat_map(words0));}
   p.factor(vec![a,b,z],"native-cross-modal-candidate-reference-role-constraint",r.source_facts.clone(),vec![r.id.clone()],|v|{if v[&z]==0{return Some(0.0);}let mut score=0.;for(state,choices)in [(v[&a],&aa),(v[&b],&bb)]{if state>0&&!shared.is_empty(){score+=if words0(&choices[state-1].phrase).is_disjoint(&shared){-0.45}else{0.5};}}Some(score)});
  }
 }
 let mut groups=BTreeMap::<String,Vec<&SemanticHypothesis>>::new();for h in &scene.hypotheses{if h.subjects.len()>=2&&h.subjects.iter().all(|id|lookup.contains_key(id)){let key=if h.alternative_group.starts_with("cross-media-current-source:")||h.alternative_group.starts_with("native-current-compositional-source:")||h.alternative_group.starts_with("native-current-discovered-schema-source:"){h.alternative_group.clone()}else if h.subjects.len()!=2{fingerprint(&(&h.alternative_group,&h.subjects,h.negative))}else if let Some(prior)=&h.prior_transfer_id{fingerprint(&(&h.alternative_group,prior,h.negative))}else if let Some((a,b))=subject_terms(scene,goal,h){fingerprint(&(&h.alternative_group,token(&a),token(&b),h.negative))}else{h.id.clone()};groups.entry(key).or_default().push(h);}}
 let mut meaning_domains=BTreeMap::<String,(usize,usize)>::new();let mut groups=groups.into_iter().collect::<Vec<_>>();groups.sort_by_key(|(_,r)|std::cmp::Reverse(r.iter().map(|h|h.support_relations.len()+h.counter_relations.len()).max().unwrap_or(0)));
 for(group,mut rows)in groups.into_iter(){stop(c)?;rows.sort_by_key(|h|std::cmp::Reverse((h.support_relations.len(),usize::MAX-h.counter_relations.len())));let mut dropped=Vec::new();rows.retain(|h|{let admitted=h.conditional_reference_relations.iter().all(|id|reference_domains.contains_key(id))&&h.model_source_evidence_relations.iter().all(|id|model_domains.contains_key(id));if !admitted{dropped.push(h.id.clone());}admitted});let limit=role_limit.min(p.remaining_factor_cells.saturating_sub(1));if rows.len()>limit{dropped.extend(rows.split_off(limit).into_iter().map(|h|h.id.clone()));}while !rows.is_empty(){let deps=rows.iter().flat_map(|h|h.conditional_reference_relations.iter().chain(&h.model_source_evidence_relations)).collect::<BTreeSet<_>>().len();let required=(rows.len()+1).saturating_mul(1usize.saturating_add(deps.saturating_mul(2)));if required<=p.remaining_factor_cells{break;}if let Some(h)=rows.pop(){dropped.push(h.id.clone());}}if !dropped.is_empty(){p.deferred.push(json!({"kind":"source-semantic-hypothesis-and-required-reference-domain","actualAlternativeGroup":group,"actualDeferredSemanticHypothesisIds":dropped}));}if rows.is_empty(){continue;}
  let z=p.var(Domain::Meaning{group,choices:rows.iter().map(|h|h.id.clone()).collect()},rows.len()+1);for(i,h)in rows.iter().enumerate(){meaning_domains.insert(h.id.clone(),(z,i+1));}
  let refs=rows.iter().flat_map(|h|h.source_facts.iter().cloned()).collect::<Vec<_>>();let proofs=rows.iter().flat_map(|h|h.support_relations.iter().chain(&h.counter_relations).chain(&h.model_source_evidence_relations).cloned()).collect::<Vec<_>>();
  p.factor(vec![z],"actual-source-semantic-proposition-and-counterevidence",refs,proofs,|v|{let i=v[&z];Some(if i==0{0.5}else{let h=rows[i-1];let support=usize::from(!h.support_relations.is_empty())as f64*1.5;let conflict=usize::from(!h.counter_relations.is_empty())as f64*2.;(if h.status==Status::Attributed||h.alternative_group.starts_with("native-source-event-localization-anchor:"){0.8}else{0.25})+support-conflict+if h.prior_transfer_id.is_some(){0.35}else{0.}+if !h.model_source_evidence_relations.is_empty(){0.55}else{0.}})});
  // A mapped source proposition is not a free premise: selecting that
  // hypothesis requires every exact source-role correspondence variable.
  let deps=rows.iter().flat_map(|h|h.conditional_reference_relations.iter().cloned()).collect::<BTreeSet<_>>();for id in deps{let d=reference_domains[&id];let relation=&scene.relations[&id];p.factor(vec![z,d],"required-cross-source-role-reference-for-native-proposition",relation.source_facts.clone(),vec![id.clone()],|v|{let i=v[&z];if i>0&&rows[i-1].conditional_reference_relations.contains(&id)&&v[&d]!=1{None}else{Some(0.)}});}
  let models=rows.iter().flat_map(|h|h.model_source_evidence_relations.iter().cloned()).collect::<BTreeSet<_>>();for id in models{let d=model_domains[&id];let relation=&scene.relations[&id];p.factor(vec![z,d],"required-current-native-compositional-model-source-evidence",relation.source_facts.clone(),vec![id.clone()],|v|{let i=v[&z];if i>0&&rows[i-1].model_source_evidence_relations.contains(&id)&&v[&d]!=1{None}else{Some(0.)}});}
  for(i,h)in rows.iter().enumerate(){
   // Higher-arity source relations preserve every exact participant. A
   // source context center cannot be discarded or confused with the second
   // outer role. Use role-wise native compatibility when an actual named
   // role witness exists; unnamed region operands remain valid conditional
   // source participants, not an invented class label.
   if h.subjects.len()!=2{let exact_witness=h.model_source_evidence_relations.iter().filter_map(|id|scene.relations.get(id)).flat_map(|r|r.source_attributes.iter().map(move |v|(&r.id,v))).filter_map(|(rid,v)|{if v["actualRevalidatedConnectedSourceInteractionContext"]!=true||v["conditionalQualifiedCurrentSourceModelRelationEvidence"]!=true{return None;}let e=&v["actualNativeCompositionalRelationWitness"];let subject=e["actualConditionalFirstSourceRole"]["conditionalSourceRolePhrase"].as_str()?;let object=e["actualConditionalSecondSourceRole"]["conditionalSourceRolePhrase"].as_str()?;if fingerprint(&(&h.alternative_group,&h.predicate,subject,object,&h.source_facts,rid,e))==h.id{Some(e)}else{None}}).next();for (ordinal,subject)in h.subjects.iter().enumerate(){let role_index=lookup[subject];let expected=exact_witness.and_then(|e|{let role=match ordinal{0=>&e["actualConditionalFirstSourceRole"],1=>&e["actualSharedOriginalSourceRole"],2=>&e["actualConditionalSecondSourceRole"],_=>return None};let name=role["conditionalSourceRolePhrase"].as_str()?;let index=role["actualSourceViewIndex"].as_u64()?;let o=&scene.occurrences[subject];if name.starts_with("unnamed original source region")||o.source_node!=format!("{}:actual-original-source-view:{index}",o.source_root)||o.normalized_bounds!=box4(&role["actualNormalizedSourceCropBox"]){return None;}Some(name.to_owned())});let Some(expected)=expected else{continue;};let choices=match &p.vars[role_index]{Domain::Roles{choices,..}=>choices.clone(),_=>vec![]};let candidates=choices.iter().filter_map(|id|scene.concepts.iter().find(|c|c.id==*id)).collect::<Vec<_>>();
    p.factor(vec![role_index,z],"native-source-ordered-multirole-semantic-compatibility",h.source_facts.clone(),h.model_source_evidence_relations.clone(),|v|{if v[&z]!=i+1||v[&role_index]==0{return Some(0.);}Some(0.65*phrase_affinity(&candidates[v[&role_index]-1].phrase,&expected))});}continue;}
   let a=lookup[&h.subjects[0]];let b=lookup[&h.subjects[1]];if a==b{continue;}
   let compatibility=scene.occurrences[&h.subjects[0]].source_attributes.iter().filter_map(|x|x.get("actualNativeSourceConceptGraphRelationCompatibility")).filter(|r|r["actualCurrentSemanticHypothesisId"]==h.id&&r["actualNotANewVisualClassCandidateOrPhysicalFact"]==true&&r["actualNativeSourceConceptGraphRuleId"].as_str().is_some_and(valid_pin)).collect::<Vec<_>>();
   if !compatibility.is_empty()&&p.sizes[a].saturating_mul(p.sizes[b]).saturating_mul(p.sizes[z])<=p.remaining_factor_cells/4{let aa=match &p.vars[a]{Domain::Roles{choices,..}=>choices.clone(),_=>vec![]};let bb=match &p.vars[b]{Domain::Roles{choices,..}=>choices.clone(),_=>vec![]};let aa=aa.iter().filter_map(|id|scene.concepts.iter().find(|c|c.id==*id)).collect::<Vec<_>>();let bb=bb.iter().filter_map(|id|scene.concepts.iter().find(|c|c.id==*id)).collect::<Vec<_>>();p.factor(vec![a,b,z],"source-qualified-concept-graph-existing-role-relation-compatibility",concept_compatibility_refs(&compatibility),h.model_source_evidence_relations.clone(),|v|{if v[&z]!=i+1{return Some(0.);}let(x,y)=(v[&a],v[&b]);Some(compatibility.iter().map(|r|{let roles=&r["conditionalExistingSourceRolePhrases"];let first=x>0&&roles[0].as_str().is_some_and(|s|exact_role_phrase(s,&aa[x-1].phrase));let second=y>0&&roles[1].as_str().is_some_and(|s|exact_role_phrase(s,&bb[y-1].phrase));if first&&second{concept_compatibility_weight(r)}else if first&&y==0||second&&x==0{concept_compatibility_weight(r)*0.20}else{0.}}).fold(0.,f64::max))});}
   let Some((subject,object))=subject_terms(scene,goal,h)else{continue;};
   let aa=match &p.vars[a]{Domain::Roles{choices,..}=>choices.clone(),_=>vec![]};let bb=match &p.vars[b]{Domain::Roles{choices,..}=>choices.clone(),_=>vec![]};let aa=aa.iter().filter_map(|id|scene.concepts.iter().find(|c|c.id==*id)).collect::<Vec<_>>();let bb=bb.iter().filter_map(|id|scene.concepts.iter().find(|c|c.id==*id)).collect::<Vec<_>>();
   p.factor(vec![a,b,z],"native-source-statement-joint-participant-meaning",h.source_facts.clone(),h.support_relations.iter().chain(&h.counter_relations).cloned().collect(),|v|{
    if v[&z]!=i+1{return Some(0.0);}let mut score=0.;for (state,candidates,terms)in [(v[&a],&aa,&subject),(v[&b],&bb,&object)]{if state>0&&!terms.trim().is_empty(){let affinity=phrase_affinity(&candidates[state-1].phrase,terms);score+=if affinity>=0.{0.65*affinity}else{0.60*affinity};}}Some(score)
   });
  }
 }
 // Domain-independent source relation schemas only constrain pairs of
 // existing, independently source-backed meaning alternatives. No absent
 // target relation is manufactured from an analogous donor arrangement.
 let mut relation_schemas=BTreeMap::<(usize,usize),Vec<(usize,usize,&Value)>>::new();for o in scene.occurrences.values(){for r in o.source_attributes.iter().filter_map(|x|x.get("actualNativeContextualRelationSchemaCompatibility")){if r["actualExistingCurrentSourceSemanticAlternativeOnly"]!=true||!r["actualNativeContextualRelationSchemaId"].as_str().is_some_and(valid_pin){continue;}let(Some(a),Some(b))=(r["actualCurrentSourceAnchoringSemanticHypothesisId"].as_str().and_then(|id|meaning_domains.get(id)),r["actualCurrentSourceCompanionSemanticHypothesisId"].as_str().and_then(|id|meaning_domains.get(id)))else{continue};if a.0==b.0{continue;}let(a,b)=if a.0<b.0{(a,b)}else{(b,a)};relation_schemas.entry((a.0,b.0)).or_default().push((a.1,b.1,r));}}
 for((a,b),rows)in relation_schemas{stop(c)?;let witnesses=rows.iter().map(|(_,_,r)|*r).collect::<Vec<_>>();let refs=concept_compatibility_refs(&witnesses);let relations=witnesses.iter().flat_map(|r|r["actualCurrentSourceStructuralConstraintRelationIds"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned)).collect::<BTreeSet<_>>().into_iter().collect::<Vec<_>>();p.factor(vec![a,b],"independent-original-source-contextual-relation-schema-meaning-compatibility",refs,relations,|v|Some(rows.iter().filter(|(i,j,_)|v[&a]==*i&&v[&b]==*j).filter_map(|(_,_,r)|r["actualCurrentContextualRelationSchemaCompatibilityWeight"].as_f64().filter(|x|x.is_finite()&&*x>0.0&&*x<=0.38)).fold(0.,f64::max)));}
 // The inferred schema slot is a new conditional alternative, not a
 // visual measurement. It may be jointly selected only with at least one
 // independent matching observed semantic anchor in this same world.
 for o in scene.occurrences.values(){for r in o.source_attributes.iter().filter_map(|x|x.get("actualNativeCrossSourceSchemaRelationPrediction")){
  let Some((v,state))=r["actualConditionalNovelSchemaRelationHypothesisId"].as_str().and_then(|id|meaning_domains.get(id)).copied()else{continue;};
  let anchors=r["actualCurrentSourceAnchoringSemanticHypothesisAlternatives"].as_array().into_iter().flatten().filter_map(Value::as_str).filter_map(|id|meaning_domains.get(id).copied()).filter(|(a,_)|*a!=v).collect::<BTreeSet<_>>();
  let vars=std::iter::once(v).chain(anchors.iter().map(|(a,_)|*a)).collect::<BTreeSet<_>>().into_iter().collect::<Vec<_>>();
  let refs=concept_compatibility_refs(&[r]);let relations=r["actualCurrentSourceStructuralConstraintRelationIds"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect::<Vec<_>>();
  let cells=vars.iter().fold(1usize,|x,i|x.saturating_mul(p.sizes[*i]));
  if anchors.is_empty()||cells>p.remaining_factor_cells{p.factor(vec![v],"deferred-schema-prediction-without-admitted-anchor",refs,relations,|x|if x[&v]==state{None}else{Some(0.)});continue;}
  p.factor(vars,"independent-original-source-schema-prediction-requires-observed-anchor",refs,relations,|x|if x[&v]!=state{Some(0.)}else if anchors.iter().any(|(a,b)|x[a]==*b){Some(0.35)}else{None});
 }}
 // Link every learned compositional conclusion to the exact selected
 // semantic premises, including the dependencies of earlier inferred
 // links. Each binary implication preserves the unknown alternative.
 for h in &scene.hypotheses{let Some((v,state))=meaning_domains.get(&h.id).copied()else{continue;};for d in composition_dependencies(scene,h){stop(c)?;
  let Some((pv,ps))=meaning_domains.get(&d).copied()else{p.factor(vec![v],"deferred-learned-composition-semantic-premise",h.source_facts.clone(),h.model_source_evidence_relations.clone(),|x|if x[&v]==state{None}else{Some(0.)});continue;};
  if pv==v&&ps!=state{p.factor(vec![v],"incompatible-learned-composition-same-semantic-domain",h.source_facts.clone(),h.model_source_evidence_relations.clone(),|x|if x[&v]==state{None}else{Some(0.)});continue;}
  if pv==v{continue;}p.factor(vec![v,pv],"exact-learned-composition-current-semantic-premise",h.source_facts.clone(),h.model_source_evidence_relations.clone(),|x|if x[&v]==state&&x[&pv]!=ps{None}else{Some(0.)});
 }}
 // A contextually acquired role is a genuine new alternative, but its
 // source relation and independently recognized neighbor witnesses cannot
 // be silently detached during the joint solve. At least one validated
 // complementary cue combination must be consistent in this same world.
 // Competing unknown and previously localized role alternatives remain.
 for (occ,&i) in &lookup{stop(c)?;let ids=match &p.vars[i]{Domain::Roles{choices,..}=>choices.clone(),_=>continue};
  for(j,id)in ids.iter().enumerate(){let Some(candidate)=scene.concepts.iter().find(|x|x.id==*id&&x.authority=="conditional-native-compositional-learned-original-source-role")else{continue;};
   let witnesses=scene.occurrences[occ].source_attributes.iter().filter_map(|a|a.get("actualNativeSourceContextualRoleProposal")).filter(|r|r["actualCurrentOriginalSourceOccurrence"]==occ.as_str()&&r["conditionalNewSourceRolePhrase"].as_str().is_some_and(|label|exact_role_phrase(label,&candidate.phrase))&&r["actualRoleCandidateRemainsConditionalAndCompetesWithUnknown"]==true&&r["actualCurrentOwnerSourceRoleCorrectionOpposesProposal"]!=true).collect::<Vec<_>>();
   let mut clauses=Vec::<(BTreeMap<usize,usize>,f64)>::new();let mut dependencies=BTreeSet::<String>::new();let mut facts=Vec::new();let mut deferred=false;
   for witness in witnesses{if !witness["actualOriginalSourceContextualRoleProposalId"].as_str().is_some_and(valid_pin){continue;}facts.extend(witness["actualOriginalSourceFactReferences"].as_array().into_iter().flatten().filter_map(|v|serde_json::from_value::<SourceRef>(v.clone()).ok()));
    for pair in witness["actualIndependentOrJointHeldSourceRoleCueCombinations"].as_array().into_iter().flatten(){stop(c)?;let models=set(&pair["actualFirstAndSecondHeldQualifiedAssociationIds"]);if models.len()!=2||!models.iter().all(|id|valid_pin(id))||pair["actualIndependentAssociationSourceBasesDisjoint"]!=true&&pair["actualJointIndependentHeldSourceConjunctionWitnesses"].as_array().is_none_or(|a|a.len()<2){continue;}
     let mut requirements=BTreeMap::<usize,usize>::new();let mut valid=true;
     for h in pair["actualRequiredCurrentConditionalSemanticHypothesisIds"].as_array().into_iter().flatten().filter_map(Value::as_str){let Some(&(v,state))=meaning_domains.get(h)else{deferred=true;valid=false;break;};if requirements.insert(v,state).is_some_and(|old|old!=state){valid=false;break;}if let Some(h)=scene.hypotheses.iter().find(|x|x.id==h){dependencies.extend(h.support_relations.iter().chain(&h.model_source_evidence_relations).chain(&h.conditional_reference_relations).cloned());}}
     if !valid{continue;}
     for partner in pair["actualOriginalLinkedPartnerRoleEvidence"].as_array().into_iter().flatten(){let(Some(id),Some(label))=(partner[0].as_str(),partner[1].as_str())else{continue;};let w=&partner[2];if !w.is_object()||w["actualIndependentPartnerRoleWitnesses"].as_array().is_some_and(|v|!v.is_empty()){continue;}
      // A printed original reference is already present in the source;
      // a *learned* neighboring role is conditional on its selected world.
      if w["actualIndependentPartnerLearnedRoleWitnesses"].as_array().is_none_or(Vec::is_empty){continue;}
      let Some(&v)=lookup.get(id)else{valid=false;deferred=true;break;};let Domain::Roles{choices,..}=&p.vars[v]else{valid=false;break;};
      let Some(state)=choices.iter().position(|cid|scene.concepts.iter().any(|c|c.id==*cid&&exact_role_phrase(label,&c.phrase))).map(|x|x+1)else{valid=false;deferred=true;break;};
      if requirements.insert(v,state).is_some_and(|old|old!=state){valid=false;break;}
     }
     if valid{let first=pair["actualPerAssociationIndependentHeldSelectionCounts"][0].as_u64().unwrap_or(0);let second=pair["actualPerAssociationIndependentHeldSelectionCounts"][1].as_u64().unwrap_or(0);let held=first.min(second)as f64;if held<2.0{continue;}let direct=pair["actualCurrentDirectSourceCueCount"].as_u64().unwrap_or(0).min(2)as f64;
      // This is a conservative relative source preference, not a class
      // probability. Multiple combinations on shared original pixels do
      // not accumulate as independent votes: only the strongest compatible
      // held-qualified conjunction contributes.
      let shared=pair["actualOriginalCurrentCueEvidenceSharedSourceFact"]==true;let weight=(0.30+0.14*held/(held+2.0)+0.03*direct-if shared{0.04}else{0.0}).min(0.50);
      if let Some((_,existing))=clauses.iter_mut().find(|(r,_)|r==&requirements){*existing=existing.max(weight);}else{clauses.push((requirements,weight));}
     }
    }
   }
   let role_state=j+1;
   // If a valid pair has no conditional relation/partner dependencies it
   // is directly available from original measured/attributed properties.
   // Otherwise restrict the conjunctive lexical role to the admitted
   // alternative requirements. Omitted alternatives stay resource-deferred.
   clauses.sort_by(|(a,aw),(b,bw)|a.len().cmp(&b.len()).then(bw.total_cmp(aw)));let mut admitted=Vec::new();let mut vars=BTreeSet::from([i]);
   for (clause,weight) in clauses{let mut next=vars.clone();next.extend(clause.keys().copied());let cells=next.iter().try_fold(1usize,|x,&v|x.checked_mul(p.sizes[v]));if cells.is_some_and(|n|n<=p.remaining_factor_cells){vars=next;admitted.push((clause,weight));}else{deferred=true;}}
   if deferred||admitted.is_empty(){p.deferred.push(json!({"kind":"conditional-contextual-role-cue-world-composition","actualOriginalSourceOccurrence":occ,"actualOriginalCandidateRoleId":id,"actualUnadmittedSourceRoleAlternativesRemainConditional":true}));}
   if admitted.is_empty(){
    // The existing unary evidence factor is already allocated. Do not
    // silently select a new role if its joint source conditions could not
    // be admitted; preserve it in the deferred evidence inventory.
    if let Some(f)=p.factors.iter_mut().find(|f|f.kind=="competing-source-role-evidence"&&f.vars==vec![i]){if let Some(score)=f.scores.get_mut(role_state){*score=None;}}continue;
   }
   let factor_kind=format!("source-acquired-contextual-role-conjunctive-world-qualification:{}",candidate.id);p.factor(vars.into_iter().collect(),&factor_kind,facts,dependencies.into_iter().collect(),|v|if v[&i]!=role_state{Some(0.)}else{admitted.iter().filter(|(clause,_)|clause.iter().all(|(idx,state)|v.get(idx)==Some(state))).map(|(_,weight)|*weight).max_by(f64::total_cmp)});
  }
 }
 Ok(p)
}
/// A contextual class-role proposal is usable as selected source meaning
/// only after its own conjunction factor actually contributes in this
/// source interpretation. A deferred or merely available candidate is
/// not equivalent to a qualified current role assignment.
pub(super) fn contextual_role_qualified(world:&Value,c:&ConceptCandidate)->bool{
 if c.authority!="conditional-native-compositional-learned-original-source-role"{return true;}
 let factor=format!("source-acquired-contextual-role-conjunctive-world-qualification:{}",c.id);
 world["actualRoleAssignments"].as_array().into_iter().flatten().any(|r|r["actualSourceOccurrenceId"]==c.occurrence&&r["conditionalChosenSourceRoleCandidateId"]==c.id)&&world["actualContributingFactors"].as_array().into_iter().flatten().any(|r|r["factorKind"]==factor&&r["heuristicEvidenceContribution"].as_f64().is_some_and(|v|v>0.0&&v<=0.50))
}
fn assignment(v:&Value)->Option<Vec<usize>>{if v["state"]!="maximum"||v["globalMaximumEstablishedForSuppliedFactors"]!=true{return None;}serde_json::from_value(v["assignment"].clone()).ok()}
fn describe(p:&Problem,scene:&Scene,states:&[usize],score:f64)->Value{
 let mut roles=Vec::new();let mut recurrence=Vec::new();let mut cross_modal=Vec::new();let mut meaning=Vec::new();
 for(i,v)in p.vars.iter().enumerate(){let state=states[i];match v{
  Domain::Roles{occ,choices}=>{let chosen=state.checked_sub(1).and_then(|i|choices.get(i));let row=chosen.and_then(|id|scene.concepts.iter().find(|c|c.id==*id));
   roles.push(json!({"actualSourceOccurrenceId":occ,"conditionalChosenSourceRoleCandidateId":chosen,"conditionalRolePhrase":row.map(|x|&x.phrase),"actualCompetingRoleCandidateIds":choices,"unresolvedRoleStateSelected":state==0}));},
  Domain::Recurrence{relation}=>recurrence.push(json!({"actualSourceRelationId":relation,"conditionalSharedSourceRecurrenceSelected":state==1,"physicalIdentityEstablished":false})),
  Domain::CrossModal{relation}=>cross_modal.push(json!({"actualSourceRelationId":relation,"conditionalSourceAssociationSelected":state==1,"physicalInteractionOrCausationEstablished":false})),
  Domain::Meaning{group,choices}=>meaning.push(json!({"actualCompetingSemanticHypothesisGroup":group,"conditionalChosenSemanticHypothesisId":state.checked_sub(1).and_then(|i|choices.get(i)),"actualCompetingSemanticHypothesisIds":choices,"unresolvedSemanticRelationStateSelected":state==0}))
 }}
 let mut proof=Vec::new();for(i,f)in p.factors.iter().enumerate(){let k=f.vars.iter().fold(0usize,|n,v|n*p.sizes[*v]+states[*v]);let contribution=f.scores[k];if contribution!=Some(0.){proof.push(json!({"actualFactorOrdinal":i,"factorKind":f.kind,"heuristicEvidenceContribution":contribution,"actualSourceFactReferences":f.facts,"actualSourceRelationOrProofIds":f.relations}));}}
 json!({"conditionalSceneInterpretationId":fingerprint(&states),"heuristicJointEvidenceScoreNotProbability":score,"actualRoleAssignments":roles,"actualConditionalSourceRecurrenceAssignments":recurrence,"actualConditionalCrossModalAssignments":cross_modal,"actualConditionalMeaningAssignments":meaning,"actualContributingFactors":proof,"noPhysicalIdentityOrCausalTruthEstablished":true})
}
pub(super) fn analyze(scene:&Scene,s:&Interaction,goal:&Value,response:&Value,objective:&str,grant:&Value,c:&AtomicBool)->Result<Value,String>{
 let available_work=grant["work"].as_u64().unwrap_or(10000);if available_work<64{return Ok(Value::Null);}let p=build(scene,goal,response,objective,grant,c)?;if p.vars.is_empty(){return Ok(Value::Null);}source_scene_joint_execution::analyze(&p,scene,s,grant,c)
}
pub(super) fn analyze_candidate(scene:&Scene,response:&Value,objective:&str,grant:&Value,c:&AtomicBool)->Result<Value,String>{if grant["work"].as_u64().unwrap_or(10000)<64{return Ok(Value::Null);}let p=build(scene,&Value::Null,response,objective,grant,c)?;if p.vars.is_empty(){return Ok(Value::Null);}let mut v=source_scene_joint_execution::analyze_ephemeral(&p,scene,grant,c)?;v["actualSourceFactorExecutionContinuation"]=Value::Null;v["candidateProjectionOnly"]=json!(true);Ok(v)}
pub(super) fn remember(s:&mut Interaction,state:&Value){source_scene_joint_execution::remember(s,state)}

pub(super) fn statements(v:&Value)->Vec<String>{
 let rows=v["actualCompetingWholeSceneInterpretations"].as_array();let Some(rows)=rows else{return vec![];};let Some(a)=rows.first()else{return vec![];};let mut phrases=Vec::new();for r in a["actualRoleAssignments"].as_array().into_iter().flatten(){if let Some(name)=r["conditionalRolePhrase"].as_str(){phrases.push(format!("‘{name}’"));}}
 let rec=a["actualConditionalSourceRecurrenceAssignments"].as_array().into_iter().flatten().filter(|r|r["conditionalSharedSourceRecurrenceSelected"]==true).count();let cross=a["actualConditionalCrossModalAssignments"].as_array().into_iter().flatten().filter(|r|r["conditionalSourceAssociationSelected"]==true).count();let sem=a["actualConditionalMeaningAssignments"].as_array().into_iter().flatten().filter(|r|r["conditionalChosenSemanticHypothesisId"].is_string()).count();let mut out=Vec::new();
 if !phrases.is_empty(){out.push(format!("The joint source-conditioned interpretation associates {} as candidate region meanings, together with {rec} conditional recurrence link(s), {cross} cross-modal association(s), and {sem} source semantic relation proposal(s). This ranks one coherent assignment of the admitted evidence, not established physical identities.",phrases.into_iter().take(5).collect::<Vec<_>>().join(", ")));}
 if rows.len()>1{let disputed=v["actualCompetingInterpretationEvidenceNeeds"].as_array().map_or(0,Vec::len);out.push(format!("There are competing whole-scene interpretations affecting {disputed} source-role or relation decisions. Distinguishing source evidence is still needed; omitted alternatives are not ruled out."));}out
}
