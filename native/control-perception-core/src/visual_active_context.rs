//! Objective and uncertainty-driven active exploration of an already authorized
//! original visual source. Unlike enrolled-label search, priorities are induced
//! in open language from current image evidence. Reinspection is a source crop,
//! not a new camera capture or external action. A changed rank is never treated
//! as truth, and competing phrase/region explanations remain explicitly visible.
use super::{vision,visual_language_context::{self,View}};
use super::autonomous_scene_events::{pixels,sha,Box4};
use serde_json::{json,Value};
use std::{collections::{BTreeMap,BTreeSet},sync::atomic::{AtomicBool,Ordering}};
type R<T>=Result<T,String>;
fn check(c:&AtomicBool)->R<()>{if c.load(Ordering::Acquire){Err("E_CANCELLED: native active visual exploration".into())}else{Ok(())}}
fn iou(a:Box4,b:Box4)->f64{let n=(a[2].min(b[2])-a[0].max(b[0])).max(0.)*(a[3].min(b[3])-a[1].max(b[1])).max(0.);let area=|v:Box4|(v[2]-v[0])*(v[3]-v[1]);n/(area(a)+area(b)-n).max(1e-10)}
fn extent(b:Box4)->f64{(b[2]-b[0])*(b[3]-b[1])}
fn transforms(b:Box4)->Vec<(&'static str,Box4)>{let w=b[2]-b[0];let h=b[3]-b[1];let cx=(b[0]+b[2])/2.;let cy=(b[1]+b[3])/2.;let mut out=vec![];for (kind,scale,dx,dy)in [("closer-centered-view",0.66,0.,0.),("closer-left-top",0.62,-0.19,-0.19),("closer-right-top",0.62,0.19,-0.19),("closer-left-bottom",0.62,-0.19,0.19),("closer-right-bottom",0.62,0.19,0.19),("broader-surrounding-context",1.38,0.,0.),("adjacent-context-left",0.93,-0.40,0.),("adjacent-context-right",0.93,0.40,0.),("adjacent-context-above",0.93,0.,-0.40),("adjacent-context-below",0.93,0.,0.40)]{let x=cx+dx*w;let y=cy+dy*h;let r=[(x-w*scale/2.).max(0.),(y-h*scale/2.).max(0.),(x+w*scale/2.).min(1.),(y+h*scale/2.).min(1.)];if extent(r)>=0.006&&r[2]>r[0]&&r[3]>r[1]&&iou(r,b)<0.92{out.push((kind,r));}}out}
fn disjoint_context(b:Box4)->Vec<(&'static str,Box4)>{let w=b[2]-b[0];let h=b[3]-b[1];let mut candidates=Vec::new();for(kind,r)in [("actual-disjoint-context-left",[(b[0]-w).max(0.),b[1],b[0],b[3]]),("actual-disjoint-context-right",[b[2],b[1],(b[2]+w).min(1.),b[3]]),("actual-disjoint-context-above",[b[0],(b[1]-h).max(0.),b[2],b[1]]),("actual-disjoint-context-below",[b[0],b[3],b[2],(b[3]+h).min(1.)])]{if extent(r)>=0.006&&extent(r)>=0.35*extent(b){candidates.push((kind,r));}}candidates}
#[derive(Clone)]struct Need{view:usize,ranked:Vec<(String,f64,f64,usize)>,uncertainty:f64,objective:f64,contradiction:f64,priority:f64}
#[derive(Clone)]struct Plan{parent:usize,kind:&'static str,region:Box4,priority:f64,reference_targets:BTreeSet<String>,strategy:&'static str}
fn needs(result:&Value,views:&[View],objective:Option<&str>)->Vec<Need>{let phrases=result["inducedPhraseHypotheses"].as_array().cloned().unwrap_or_default();let mut out=Vec::new();for i in 0..views.len(){let mut ranked=Vec::new();let mut conflict=0.;for p in &phrases{let Some(s)=p["actualSourceViewSupport"].as_array().into_iter().flatten().find(|r|r["viewIndex"]==i as u64)else{continue;};let Some(t)=p["phraseHypothesis"].as_str()else{continue;};let visual=s["directPhraseImageAlignment"].as_f64().unwrap_or(0.);let objective=p["separateObjectivePhraseAlignment"].as_f64().unwrap_or(0.);let support=s["independentSourceAnalogueSupportCount"].as_u64().unwrap_or(0)as usize;if support==0{continue;}let local=p["wholeVersusLocalCurrentSourceContext"].as_array().into_iter().flatten().find(|r|r["ordinal"]==views[i].ordinal).and_then(|r|r["localMinusWholeAlignment"].as_f64()).unwrap_or(0.);if local< -0.035&&views[i].kind!="whole-source-frame"{conflict+=local.abs();}ranked.push((t.into(),visual,objective,support));}
 ranked.sort_by(|a,b|b.1.total_cmp(&a.1).then(b.3.cmp(&a.3)));let ambiguity=match ranked.as_slice(){[a,b,..]=>1./(1.+((a.1-b.1).abs()*16.)),[_]=>0.22,[]=>0.8};let relevant=if objective.is_some(){ranked.iter().map(|(_,image,text,support)|image.max(0.)*text.max(0.)*(1.+(*support as f64).ln()/4.)).fold(0.,f64::max)}else{0.25};let conflict=(conflict/3.).min(1.);let size=extent(views[i].region);let novelty=(1.-size).clamp(0.,1.);let priority=1.2*ambiguity+1.6*relevant+0.9*conflict+0.15*novelty;ranked.truncate(5);out.push(Need{view:i,ranked,uncertainty:ambiguity,objective:relevant,contradiction:conflict,priority});}out.sort_by(|a,b|b.priority.total_cmp(&a.priority));out}

/// Direct user reference hypotheses are a separate search channel from retrieved
/// source-language phrases. A novel object name need not first occur in an
/// analogue caption to induce original-source counterevidence acquisition.
fn reference_candidates(v:&Value)->Vec<(String,u64,usize,f64,Option<usize>,Option<f64>,Option<f64>)>{
 let mut rows=Vec::new();
 for r in v["objectiveSuppliedDirectVisualReferenceContext"]["originalObjectiveSuppliedPhraseCandidates"].as_array().into_iter().flatten(){
  let Some(term)=r["originalObjectiveTextSpanCandidate"].as_str()else{continue;};
  for f in r["actualOriginalSourceFrameCandidates"].as_array().into_iter().flatten(){
   let (Some(ord),Some(best),Some(score))=(f["sourceOrdinal"].as_u64(),f["actualLeadingSourceRegionCandidate"]["viewIndex"].as_u64(),f["actualLeadingDirectUserObjectivePhraseAlignment"].as_f64())else{continue;};
   let rival=f["actualStrongestDisjointSourceRegionAlternative"]["actualSourceView"]["viewIndex"].as_u64().map(|n|n as usize);
   let rival_score=f["actualStrongestDisjointSourceRegionAlternative"]["actualDirectUserPhraseAlignment"].as_f64();
   let whole=f["actualWholeSourceComparison"]["actualDirectUserPhraseAlignment"].as_f64();
   rows.push((term.to_owned(),ord,best as usize,score,rival,rival_score,whole));
  }
 }
 rows
}
fn reference_plans(initial:&Value,views:&[View])->Vec<Plan>{
 let rows=reference_candidates(initial);let mut out=Vec::new();
 for (term,ordinal,best,score,rival,rival_score,whole) in rows.iter(){
  let Some(v)=views.get(*best).filter(|v|v.ordinal==*ordinal)else{continue;};
  // Unknown/unlocalized references justify exploration; high local score alone
  // is not enough. Cover competing interpretations before refining one leader.
  let margin=rival_score.map(|x|score-x).unwrap_or(0.);
  let whole_margin=whole.map(|x|score-x).unwrap_or(0.);
  let unresolved=rival.is_none()||margin<0.08||whole_margin<0.035;
  if !unresolved{continue;}
  let overlapping_reference=rows.iter().any(|(t,o,j,_,_,_,_)|t!=term&&*o==*ordinal&&*j==*best&&!t.contains(term.as_str())&&!term.contains(t.as_str()));
  let priority=2.4+1./(1.+margin.abs()*12.)+if overlapping_reference{0.45}else{0.};
  let targets=BTreeSet::from([term.clone()]);
  let mut propose=|parent:usize,kind:&'static str,region:Box4,bonus:f64,strategy:&'static str|{
   let Some(p)=views.get(parent)else{return;};
   if extent(region)<0.006||views.iter().any(|x|x.ordinal==p.ordinal&&iou(x.region,region)>0.88){return;}
   out.push(Plan{parent,kind,region,priority:priority+bonus,reference_targets:targets.clone(),strategy});
  };
  if v.kind=="whole-source-frame"{
   // No trustworthy spatial localization yet. Allocate broad disjoint
   // quadrants, not synthetic segmentation or invented target coordinates.
   for r in [[0.,0.,0.5,0.5],[0.5,0.,1.,0.5],[0.,0.5,0.5,1.],[0.5,0.5,1.,1.]]{propose(*best,"objective-reference-search-quadrant",r,0.20,"unlocalized-original-reference-spatial-search");}
  }else{
   if rival.is_none(){for (kind,r) in disjoint_context(v.region){propose(*best,kind,r,0.48,"missing-comparable-disjoint-source-counterevidence");}}
   for (kind,r) in transforms(v.region){if kind=="broader-surrounding-context"||kind=="closer-centered-view"{propose(*best,kind,r,0.12,"leading-objective-reference-context-discrimination");}}
   if let Some(j)=rival.filter(|j|*j!=*best){if let Some(r)=views.get(j).filter(|r|r.ordinal==*ordinal){for (kind,b) in transforms(r.region){if kind=="closer-centered-view"||kind=="broader-surrounding-context"{propose(j,kind,b,0.35,"inspect-actual-competing-reference-region");}}}}
  }
 }
 // Merge near-identical observation proposals. One crop may distinguish
 // multiple task-specific reference candidates; it is still one source sample.
 let mut merged=Vec::<Plan>::new();
 for p in out{if let Some(old)=merged.iter_mut().find(|q|views[q.parent].ordinal==views[p.parent].ordinal&&iou(q.region,p.region)>0.90){old.reference_targets.extend(p.reference_targets);old.priority=old.priority.max(p.priority);}else{merged.push(p);}}
 merged
}
// Joint relation ambiguity warrants balanced source reinspection of both
// candidate roles and the strongest competing assignment, rather than only
// zooming one isolated noun. A union view is an actual original-source crop,
// not a synthesized relation or fabricated object mask.
fn joint_role_plans(initial:&Value,views:&[View])->Vec<Plan>{
 let mut out=Vec::new();for row in initial["actualJointSourceVisualRoleBinding"]["actualCompositionalRelationQueryReceipts"].as_array().into_iter().flatten().take(6){
  if row["conditionalRoleOrProjectionUnresolved"]!=true{continue;}let leader=&row["leadingIndependentRoleAssignment"];let rival=&row["strongestCompetingOriginalSourceRoleAssignment"];let relation=row["originalRelationPhrase"].as_str().unwrap_or("original relational objective");
  let mut propose=|parent:usize,kind:&'static str,region:Box4,priority:f64,targets:BTreeSet<String>,strategy:&'static str|{let Some(p)=views.get(parent)else{return;};if extent(region)<0.006||views.iter().any(|v|v.ordinal==p.ordinal&&v.source_pin==p.source_pin&&iou(v.region,region)>0.88){return;}out.push(Plan{parent,kind,region,priority,reference_targets:targets,strategy});};
  let mut lead_roles=vec![];for (assignment,bonus,strategy) in [(leader,0.12,"joint-role-source-ambiguity-balanced-reinspection"),(rival,0.35,"inspect-original-competing-joint-role-assignment")]{for (key,phrase_key)in [("actualLeftRoleCandidateSourceRegion","conditionalLeftRolePhrase"),("actualRightRoleCandidateSourceRegion","conditionalRightRolePhrase"),("actualThirdRoleCandidateSourceRegion","conditionalThirdRolePhrase")]{let role=&assignment[key];let Some(i)=role["viewIndex"].as_u64().map(|n|n as usize)else{continue;};let Some(v)=views.get(i).filter(|v|role["sourceOrdinal"].as_u64()==Some(v.ordinal)&&role["actualOriginalSourceRasterSha256"].as_str()==Some(v.source_pin.as_str()))else{continue;};let phrase=assignment[phrase_key].as_str().unwrap_or("conditional source role");let targets=BTreeSet::from([phrase.to_owned(),relation.to_owned()]);if std::ptr::eq(assignment,leader){lead_roles.push((i,phrase.to_owned()));}for (kind,b)in transforms(v.region){if matches!(kind,"closer-centered-view"|"broader-surrounding-context"){propose(i,kind,b,3.8+bonus,targets.clone(),strategy);}}}}
  if lead_roles.len()>=2{let (a,ap)=&lead_roles[0];let (b,bp)=&lead_roles[1];if views[*a].ordinal==views[*b].ordinal&&views[*a].source_pin==views[*b].source_pin{let x=views[*a].region;let y=views[*b].region;let u=[x[0].min(y[0]),x[1].min(y[1]),x[2].max(y[2]),x[3].max(y[3])];if extent(u)<0.9{propose(*a,"actual-union-context-for-joint-roles",u,4.2,BTreeSet::from([ap.clone(),bp.clone(),relation.to_owned()]),"inspect-actual-shared-source-relation-context");}}}
 }
 out
}
fn joint_role_revision(before:&Value,after:&Value)->Vec<Value>{
 let first=before["actualJointSourceVisualRoleBinding"]["actualCompositionalRelationQueryReceipts"].as_array().cloned().unwrap_or_default();let later=after["actualJointSourceVisualRoleBinding"]["actualCompositionalRelationQueryReceipts"].as_array().cloned().unwrap_or_default();first.iter().filter_map(|r|{let n=later.iter().find(|x|x["originalRelationWordSpan"]==r["originalRelationWordSpan"])?;let a=&r["leadingIndependentRoleAssignment"];let b=&n["leadingIndependentRoleAssignment"];Some(json!({"originalRelationWordSpan":r["originalRelationWordSpan"],"originalRelationPhrase":r["originalRelationPhrase"],"beforeLeadingActualRoleViews":[a["actualLeftRoleCandidateSourceRegion"]["viewIndex"].clone(),a["actualRightRoleCandidateSourceRegion"]["viewIndex"].clone()],"afterLeadingActualRoleViews":[b["actualLeftRoleCandidateSourceRegion"]["viewIndex"].clone(),b["actualRightRoleCandidateSourceRegion"]["viewIndex"].clone()],"beforeCompetingRoleMargin":r["conditionalIndependentRoleAssignmentMargin"],"afterCompetingRoleMargin":n["conditionalIndependentRoleAssignmentMargin"],"beforeProjectedRelation":a["actualProjectedRelationshipEvidence"]["conditionalProjectedGeometryState"],"afterProjectedRelation":b["actualProjectedRelationshipEvidence"]["conditionalProjectedGeometryState"],"actualRoleResolutionStillConditional":true}))}).collect()
}
fn reference_revision(before:&Value,after:&Value)->Vec<Value>{
 let first=reference_candidates(before);let later=reference_candidates(after);let mut rows=Vec::new();
 for (term,ordinal,leader,score,rival,rival_score,whole) in first{
  if let Some((_,_,new_leader,new_score,new_rival,new_rival_score,new_whole))=later.iter().find(|(t,o,_,_,_,_,_)|t==&term&&*o==ordinal){
   rows.push(json!({"originalUnverifiedUserObjectiveReference":term,"sourceOrdinal":ordinal,"before":{"leadingActualViewIndex":leader,"conditionalAlignment":score,"actualDisjointAlternativeViewIndex":rival,"conditionalDisjointAlternativeAlignment":rival_score,"conditionalWholeSourceAlignment":whole},"after":{"leadingActualViewIndex":new_leader,"conditionalAlignment":new_score,"actualDisjointAlternativeViewIndex":new_rival,"conditionalDisjointAlternativeAlignment":new_rival_score,"conditionalWholeSourceAlignment":new_whole},"actualCompetingRegionAvailableAfterReinspection":new_rival.is_some(),"leadingSourceViewChanged":leader!=*new_leader,"actualReferenceStillConditional":true}));
  }
 }
 rows
}

fn views_by_phrase(v:&Value)->BTreeMap<String,Value>{v["inducedPhraseHypotheses"].as_array().into_iter().flatten().filter_map(|r|Some((r["phraseHypothesis"].as_str()?.to_owned(),json!({"paretoLayer":r["sourceEvidenceParetoLayer"],"meanSupportingViewAlignment":r["meanActualSupportingViewPhraseAlignment"],"actualViewSupportCount":r["actualSourceViewSupport"].as_array().map_or(0,Vec::len),"distinctFitSourceCount":r["independentFitAnalogueCount"],"temporallyRecurrentAnalogueSupport":r["temporallyRecurrentAnalogueSupport"]})))).collect()}
pub(super) fn refine(input:&Value,frames:&[Value],views:&mut Vec<View>,initial:Value,w:usize,h:usize,memory:u64,c:&AtomicBool,session:&mut visual_language_context::VisualLanguageSession)->R<Value>{let available=visual_language_context::operation_view_capacity(input,memory).saturating_sub(views.len());let budget=input["grant"]["activeOpenVocabularyReinspectionLimit"].as_u64().and_then(|v|usize::try_from(v).ok()).unwrap_or(available).min(available);if budget==0{return Ok(initial);}let objective=input["objective"].as_str();let need=needs(&initial,views,objective);let initial_count=views.len();let mut plans=joint_role_plans(&initial,views);plans.extend(reference_plans(&initial,views));for n in &need{check(c)?;let region=views[n.view].region;let disjoint_needed=initial["sourceRelativeReferentialLocalityInterpretation"]["missingDisjointSourceComparisons"].as_array().into_iter().flatten().any(|r|r["candidateViewIndex"]==n.view as u64);let extra=if disjoint_needed{disjoint_context(region)}else{vec![]};for (kind,region) in transforms(region).into_iter().chain(extra){if views.iter().any(|v|v.ordinal==views[n.view].ordinal&&iou(v.region,region)>0.88){continue;}let strategic=if disjoint_needed&&kind.starts_with("actual-disjoint"){0.65}else if n.contradiction>0.15&&kind.contains("context"){0.35}else if n.uncertainty>0.65&&kind.starts_with("closer"){0.23}else{0.};plans.push(Plan{parent:n.view,kind,region,priority:n.priority+strategic,reference_targets:BTreeSet::new(),strategy:"source-induced-phrase-uncertainty"});}}
 let mut selected=Vec::<Plan>::new();let mut parent_count=BTreeMap::<usize,usize>::new();let mut covered=BTreeSet::<(u64,String)>::new();while selected.len()<budget{check(c)?;plans.retain(|p|*parent_count.get(&p.parent).unwrap_or(&0)<3&&!selected.iter().any(|v|views[v.parent].ordinal==views[p.parent].ordinal&&iou(v.region,p.region)>0.72));let weight=|p:&Plan|p.priority+0.38*p.reference_targets.iter().filter(|t|!covered.contains(&(views[p.parent].ordinal,(*t).clone()))).count().min(4)as f64;let Some((i,_))=plans.iter().enumerate().max_by(|(_,a),(_,b)|weight(a).total_cmp(&weight(b)))else{break;};let p=plans.swap_remove(i);*parent_count.entry(p.parent).or_default()+=1;for term in &p.reference_targets{covered.insert((views[p.parent].ordinal,term.clone()));}selected.push(p);}
 if selected.is_empty(){return Ok(initial);}let mut receipts=Vec::new();let mut original_frame_decode_cache=BTreeMap::<u64,(String,Vec<u8>)>::new();let mut cache_bytes=0usize;let frame_bytes=w*h*3;let cache_limit=(memory/8).min(64<<20).max(frame_bytes as u64)as usize;let(mut frame_decodes,mut frame_reuses)=(0usize,0usize);for p in selected{check(c)?;let parent=&views[p.parent];let source=frames.iter().find(|f|f["ordinal"]==parent.ordinal).ok_or("E_REVISION: reinspection source ordinal unavailable")?;
 if !original_frame_decode_cache.contains_key(&parent.ordinal){while cache_bytes.saturating_add(frame_bytes)>cache_limit&&!original_frame_decode_cache.is_empty(){if let Some(k)=original_frame_decode_cache.keys().next().copied(){if let Some((_,v))=original_frame_decode_cache.remove(&k){cache_bytes=cache_bytes.saturating_sub(v.len());}}}let rgb=pixels(source["rgb"].as_str().ok_or("E_INPUT: reinspection original RGB")?,frame_bytes)?;let pin=sha(&rgb);if source["rgbSha256"]!=pin||parent.source_pin!=pin{return Err("E_REVISION: reinspection source frame differs".into());}cache_bytes+=rgb.len();frame_decodes+=1;original_frame_decode_cache.insert(parent.ordinal,(pin,rgb));}else{frame_reuses+=1;}
 let (pin,rgb)=original_frame_decode_cache.get(&parent.ordinal).ok_or("E_INVARIANT: source reinspection frame cache")?;if source["rgbSha256"]!=*pin||parent.source_pin!=*pin{return Err("E_REVISION: original cached source frame differs".into());}let pin=pin.clone();let crop=vision::letterbox_scene_crop(rgb,w,h,p.region,c)?;let n=need.iter().find(|n|n.view==p.parent).unwrap();let ordinal=parent.ordinal;receipts.push(json!({"newViewIndex":views.len(),"parentViewIndex":p.parent,"sourceOrdinal":ordinal,"actualSourceRasterSha256":pin,"actualNewCropSha256":sha(&crop),"newNormalizedOriginalSourceBox":p.region,"selectionKind":p.kind,"priorOpenPhraseAlternatives":n.ranked,"sourceUncertaintyPriority":n.uncertainty,"sourceObjectiveEvidencePriority":n.objective,"contextDisagreementPriority":n.contradiction,"selectionPriorityNotProbability":p.priority,"actualReinspectionReferenceTargetsFromOriginalObjective":p.reference_targets,"reinspectionStrategy":p.strategy,"userReferenceNamesNotEstablishedBySelection":true}));views.push(View{ordinal,source_pin:pin,region:p.region,kind:format!("active-{}",p.kind),rgb96:crop});}
 // One limited learning/reinspection round, not an endless confirmation loop.
 // Do not prefer the new rank merely because the system selected the crop.
 let mut final_result=visual_language_context::induce_cached(views,objective,memory,c,session)?;let before=views_by_phrase(&initial);let after=views_by_phrase(&final_result);let terms=before.keys().chain(after.keys()).cloned().collect::<BTreeSet<_>>();let revision=terms.into_iter().map(|phrase|json!({"phrase":phrase,"before":before.get(&phrase),"after":after.get(&phrase),"changedHypothesisNotEstablishedTruth":true})).filter(|r|r["before"]!=r["after"]).collect::<Vec<_>>();final_result["actualActiveSourceReinspection"]=json!({"initialSourceViewCount":initial_count,"retainedFinalSourceViewCount":views.len(),"actualReinspectionReceipts":receipts,"actualEphemeralOriginalFrameDecodeReuse":{"actualOriginalSourceFrameDecodeCount":frame_decodes,"actualExactSourceFrameDecodeReuseCount":frame_reuses,"actualBoundedOriginalFrameCacheBytes":cache_bytes,"actualReinspectionCropProvenancePreserved":true,"persistentRetentionAuthorized":false},"sourcePhraseRankAndSupportRevisions":revision,"directOriginalObjectiveReferenceCounterevidenceRevisions":reference_revision(&initial,&final_result),"jointSourceRoleAssignmentCounterevidenceRevisions":joint_role_revision(&initial,&final_result),"reinspectionPrioritiesDerivedFromActualCandidateDisagreement":true,"newCameraCaptureOrExternalActionAuthorized":false,"sceneTruthOrIntentEstablished":false});Ok(final_result)
}
