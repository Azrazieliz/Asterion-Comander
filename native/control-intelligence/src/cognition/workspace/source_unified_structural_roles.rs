//! Source-grounded structural role labels in the existing unified scene.
//! Exact source text, structural links and projected geometry are independent
//! witnesses when they refer to distinct original observations. Source-disjoint
//! repeated motifs can support conditional label transfer; this is not an
//! object classifier, numerical fitting, or physical class truth.
use super::*;
#[derive(Clone)]struct Anchor{label:String,origin:String,target:String,refs:Vec<SourceRef>,links:Vec<String>,motif:String,scope:Scope}
fn label_cue(c:&Cue)->bool{matches!(c.authority.as_str(),"original-document-text-geometry"|"exact-selected-serialized-source-text"|"attributed-original-document-text")||c.authority.contains("ocr-hypothesis")||c.authority=="native-source-recording-visual-text-recognition-hypothesis"}
fn normalize(t:&str)->String{token(t).join(" ")}
fn roots(refs:&[SourceRef])->BTreeSet<String>{refs.iter().map(|r|match r{SourceRef::OriginalFact{source_root,..}|SourceRef::SelectedArtifactSpan{source_root,..}=>source_root.clone()}).collect()}
fn distinct(a:&Anchor,b:&Anchor)->bool{roots(&a.refs).is_disjoint(&roots(&b.refs))&&match(&a.scope,&b.scope){(Scope::Raster{pin:x,..},Scope::Raster{pin:y,..})|(Scope::Artifact{pin:x,..},Scope::Artifact{pin:y,..})=>x!=y,_=>false}}
fn area(b:[f64;4])->f64{(b[2]-b[0])*(b[3]-b[1])}
fn geom(a:&Occurrence,b:&Occurrence)->Option<&'static str>{if a.scope!=b.scope{return None;}let(x,y)=(a.normalized_bounds?,b.normalized_bounds?);if x[0]>=y[0]&&x[1]>=y[1]&&x[2]<=y[2]&&x[3]<=y[3]&&area(y)>area(x)*1.25{return Some("source-label-within-larger-region");}let overlap=(x[2].min(y[2])-x[0].max(y[0])).max(0.)*(x[3].min(y[3])-x[1].max(y[1])).max(0.);if overlap/area(x)>0.8&&area(y)>area(x)*1.25{return Some("source-label-mostly-covered-by-region");}None}
fn structural(r:&Relation)->bool{matches!(r.relation,RelationKind::SourcePart|RelationKind::SourceConnection|RelationKind::EventParticipation|RelationKind::Contains)}
fn shape(o:&Occurrence)->&'static str{let Some(b)=o.normalized_bounds else{return "no-region";};let ratio=(b[2]-b[0])/(b[3]-b[1]);if ratio>2.0{"wide"}else if ratio<0.5{"tall"}else{"balanced"}}
fn category(o:&Occurrence)->&'static str{if o.source_cues.iter().any(|c|label_cue(c)&&source_role_identity::cue_can_name(o,c)){"source-text"}else if o.normalized_bounds.is_some(){"region"}else if o.source_interval.is_some(){"time"}else{"other"}}
fn motif(scene:&Scene,id:&str,index:&BTreeMap<String,Vec<String>>)->Option<(String,Vec<SourceRef>,Vec<String>)>{
 let o=&scene.occurrences[id];let mut neighbors=BTreeMap::<(String,String,&'static str,&'static str),usize>::new();let mut refs=o.source_facts.clone();let mut links=Vec::new();
 for rid in index.get(id).into_iter().flatten(){let r=&scene.relations[rid];if !structural(r){continue;}let(forward,n)=if r.from==id{(true,&r.to)}else{(false,&r.from)};let b=&scene.occurrences[n];if b.scope!=o.scope||category(b)=="source-text"{continue;}let k=(format!("{:?}",r.relation),if forward{"out".into()}else{"in".into()},category(b),shape(b));*neighbors.entry(k).or_default()+=1;refs.extend(r.source_facts.clone());refs.extend(b.source_facts.clone());links.push(r.id.clone());}
 // Require actual structural evidence; a single rectangle/label cannot
 // become an acquired structural role. Preserve multiplicity and direction.
 if neighbors.is_empty(){return None;}refs.sort();refs.dedup();let signature=neighbors.into_iter().map(|((rel,direction,kind,aspect),count)|json!([rel,direction,kind,aspect,count])).collect::<Vec<_>>();Some((fingerprint(&(shape(o),category(o),signature)),refs,links))
}
fn admissible_scope(o:&Occurrence)->bool{matches!(&o.scope,Scope::Raster{..}|Scope::Artifact{..})&&o.normalized_bounds.is_some()}
pub(super) fn analyze(scene:&mut Scene,objective:&str,grant:&Value,c:&AtomicBool)->Result<Value,String>{
 let work=grant["work"].as_u64().unwrap_or(10000);let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let mut remaining=work/7;let q=terms0(objective);let mut labels=scene.occurrences.values().filter(|o|admissible_scope(o)&&o.source_cues.iter().any(|c|label_cue(c)&&source_role_identity::cue_can_name(o,c))).map(|o|o.id.clone()).collect::<Vec<_>>();if labels.is_empty(){return Ok(json!({"schema":"asterion.control.source-unified-structural-role-associations/1","actualSourceStageActivationState":"no-current-original-structured-label-operands","actualConditionalSourceLabelRoleBindings":[],"actualCompetingSourceLabelBindings":[],"actualSourceDisjointStructuralRoleAssessments":[],"actualResourceDeferredOriginalLabelOccurrences":[],"actualSourceStructuralWorkRemaining":remaining,"physicalClassOrIdentityEstablished":false,"newCaptureOrExecutionAuthorized":false}));}
 let mut index=BTreeMap::<String,Vec<String>>::new();for r in scene.relations.values(){if structural(r){index.entry(r.from.clone()).or_default().push(r.id.clone());index.entry(r.to.clone()).or_default().push(r.id.clone());}}
 let mut motifs=BTreeMap::new();let mut known_motifs=BTreeSet::<String>::new();let mut deferred_motif_scopes=BTreeSet::<Scope>::new();let mut by_signature=BTreeMap::<String,Vec<String>>::new();let mut motif_bytes=0u64;let mut motif_count=0usize;
 labels.sort_by_key(|id|std::cmp::Reverse(scene.occurrences[id].source_cues.iter().flat_map(|x|terms0(&x.text)).filter(|x|q.contains(x)).count()));let mut anchors=Vec::<Anchor>::new();let mut ambiguous=Vec::new();let mut deferred=Vec::new();
 for oid in labels{stop(c)?;if remaining==0{deferred.push(oid);continue;}let o=&scene.occurrences[&oid];let mut candidates=BTreeMap::<String,(BTreeSet<String>,Vec<SourceRef>,String)>::new();
  for rid in index.get(&oid).into_iter().flatten(){if remaining==0{break;}remaining-=1;let r=&scene.relations[rid];let id=if r.from==oid{&r.to}else{&r.from};let t=&scene.occurrences[id];if t.scope!=o.scope||category(t)=="source-text"{continue;}
   let Some(geometry)=geom(o,t)else{continue;};if !known_motifs.contains(id){let cost=1u64.saturating_add(index.get(id).map_or(0,Vec::len)as u64);if remaining<cost{deferred_motif_scopes.insert(t.scope.clone());remaining=0;break;}remaining-=cost;let m=motif(scene,id,&index);if let Some(row)=m{let size=crate::cognition::engineering::resident_bytes(&json!(row))?.saturating_mul(2);if motif_bytes.saturating_add(size)>memory/8{deferred_motif_scopes.insert(t.scope.clone());remaining=0;break;}motif_bytes+=size;by_signature.entry(row.0.clone()).or_default().push(id.clone());motifs.insert(id.clone(),row);}known_motifs.insert(id.clone());motif_count+=1;}if !motifs.contains_key(id){continue;}let entry=candidates.entry(id.clone()).or_insert_with(||(BTreeSet::new(),vec![],geometry.into()));entry.0.insert(rid.clone());entry.1.extend(r.source_facts.clone());
  }
  if remaining==0{deferred.push(oid.clone());continue;}
  // Retain narrowest containing support only when its explicit structural
  // evidence is available. Other structurally related competing containers
  // are not silently treated as labels for themselves.
  let narrow=candidates.keys().filter(|id|!candidates.keys().any(|other|*id!=other&&geom(&scene.occurrences[other],&scene.occurrences[*id]).is_some())).cloned().collect::<Vec<_>>();
  if narrow.len()!=1{if !narrow.is_empty(){ambiguous.push(json!({"actualOriginalSourceLabelOccurrence":oid,"actualCompetingLabelTargetOccurrences":narrow,"actualSourceStructuralCandidateRelationIds":candidates.values().flat_map(|x|x.0.iter().cloned()).collect::<BTreeSet<_>>(),"labelAssignmentUnresolved":true}));}continue;}
  let target=&narrow[0];let t=&scene.occurrences[target];let Some((shape,shape_refs,shape_links))=motifs.get(target)else{continue;};let row=&candidates[target];
  for cue in o.source_cues.iter().filter(|x|label_cue(x)&&source_role_identity::cue_can_name(o,x)){let label=normalize(&cue.text);if label.is_empty(){continue;}let mut refs=cue.source_facts.clone();refs.extend(row.1.clone());refs.extend(t.source_facts.clone());refs.extend(shape_refs.clone());refs.sort();refs.dedup();
   // The textual cue cannot be its own only evidence. Require one source
   // witness from the target/structural neighborhood outside the cue refs.
   if !refs.iter().any(|x|!cue.source_facts.contains(x)){continue;}let mut links=row.0.iter().cloned().collect::<Vec<_>>();links.extend(shape_links.clone());links.sort();links.dedup();anchors.push(Anchor{label,origin:oid.clone(),target:target.clone(),refs,links,motif:shape.clone(),scope:o.scope.clone()});
  }
 }
 let mut learned=Vec::new();let mut proposals=Vec::<(String,String,Vec<SourceRef>,Option<String>)>::new();let mut grouped=BTreeMap::<(String,String),Vec<usize>>::new();for (i,a)in anchors.iter().enumerate(){grouped.entry((a.label.clone(),a.motif.clone())).or_default().push(i);proposals.push((a.target.clone(),a.label.clone(),a.refs.clone(),None));}
 // Only actual source-disjoint anchors with the same motif and label
 // activate the broader candidate inventory. Scope uniqueness requires
 // full admitted motif coverage, never a partially inspected domain.
 let transfer_possible=grouped.values().any(|ids|ids.iter().any(|i|ids.iter().any(|j|j>i&&distinct(&anchors[*i],&anchors[*j]))));let mut transfer_scopes_complete=BTreeSet::<Scope>::new();if transfer_possible{let mut domains=BTreeMap::<Scope,Vec<String>>::new();for o in scene.occurrences.values().filter(|o|admissible_scope(o)&&category(o)!="source-text"){domains.entry(o.scope.clone()).or_default().push(o.id.clone());}let mut domains=domains.into_iter().collect::<Vec<_>>();domains.sort_by_key(|(scope,ids)|std::cmp::Reverse((anchors.iter().filter(|a|&a.scope==scope).count(),ids.iter().filter(|id|scene.occurrences[*id].source_cues.iter().any(|c|terms0(&c.text).intersection(&q).next().is_some())).count())));for(scope,ids)in domains{stop(c)?;let mut complete=true;for id in ids{if known_motifs.contains(&id){continue;}let cost=1u64.saturating_add(index.get(&id).map_or(0,Vec::len)as u64);if remaining<cost{complete=false;deferred_motif_scopes.insert(scope.clone());break;}remaining-=cost;if let Some(row)=motif(scene,&id,&index){let size=crate::cognition::engineering::resident_bytes(&json!(row))?.saturating_mul(2);if motif_bytes.saturating_add(size)>memory/8{complete=false;deferred_motif_scopes.insert(scope.clone());break;}motif_bytes+=size;by_signature.entry(row.0.clone()).or_default().push(id.clone());motifs.insert(id.clone(),row);}known_motifs.insert(id);motif_count+=1;}if complete{transfer_scopes_complete.insert(scope);}}}
 // The former one-motif-per-scope precondition conflated identifying
 // an original location with learning a reusable role. Preserve singleton
 // support, but learn a genuinely repeatable role when independently
 // attributed source cohorts establish it on multiple separated original
 // projections, with complete motif-domain coverage in each donor scope.
 #[derive(Clone)]struct Cohort{scope:Scope,members:Vec<String>,anchors:Vec<usize>,refs:Vec<SourceRef>,separated:Option<[String;2]>}
 fn artifact_pin(scope:&Scope)->Option<&str>{match scope{Scope::Raster{pin,..}|Scope::Artifact{pin,..}=>Some(pin),_=>None}}
 fn independent(a:&Cohort,b:&Cohort)->bool{a.scope!=b.scope&&artifact_pin(&a.scope).zip(artifact_pin(&b.scope)).is_some_and(|(x,y)|x!=y)&&roots(&a.refs).is_disjoint(&roots(&b.refs))}
 fn separate(a:&Occurrence,b:&Occurrence)->bool{if let(Some(a),Some(b))=(a.normalized_bounds,b.normalized_bounds){a[2]<=b[0]||b[2]<=a[0]||a[3]<=b[1]||b[3]<=a[1]}else{false}}
 let mut deferred_label_scopes=deferred.iter().filter_map(|id|scene.occurrences.get(id)).map(|o|o.scope.clone()).collect::<BTreeSet<_>>();
 for row in &ambiguous{if let Some(o)=row["actualOriginalSourceLabelOccurrence"].as_str().and_then(|id|scene.occurrences.get(id)){deferred_label_scopes.insert(o.scope.clone());}}
 let mut groups=grouped.into_iter().collect::<Vec<_>>();groups.sort_by_key(|((label,_),_)|std::cmp::Reverse(terms0(label).intersection(&q).count()));
 let mut structural_transfer_bytes=0u64;let mut deferred_cohorts=0usize;
 for ((label,signature),ids) in groups{
  stop(c)?;
  let all=by_signature.get(&signature).map(Vec::as_slice).unwrap_or(&[]);
  if all.is_empty(){continue;}
  // Distinct exact labels over the same structural motif are original
  // counterevidence. Do not ignore the offending source to obtain a
  // preferred role or convert its absence into negative class truth.
  let conflicting=anchors.iter().filter(|a|a.motif==signature&&a.label!=label).map(|a|a.target.clone()).collect::<BTreeSet<_>>();
  if !conflicting.is_empty(){let row=json!({"conditionalStructuralLabel":label,"actualStructuralMotifDigest":signature,"actualCompetingDistinctSourceLabelOccurrences":conflicting,"conditionalStructuralLabelTransferQualified":false});let size=crate::cognition::engineering::resident_bytes(&row)?.saturating_mul(2);if structural_transfer_bytes.saturating_add(size)<=memory/12{structural_transfer_bytes+=size;learned.push(row);}else{deferred_cohorts+=1;}continue;}
  let mut by_scope=BTreeMap::<Scope,Vec<String>>::new();for id in all{by_scope.entry(scene.occurrences[id].scope.clone()).or_default().push(id.clone());}
  let mut attributed=BTreeMap::<String,Vec<usize>>::new();for &i in &ids{attributed.entry(anchors[i].target.clone()).or_default().push(i);}
  let mut cohorts=Vec::<Cohort>::new();
  for (scope,members) in &by_scope{
   stop(c)?;
   if !transfer_scopes_complete.contains(scope)||deferred_label_scopes.contains(scope){continue;}
   if remaining<(members.len() as u64){deferred_cohorts+=1;continue;}remaining-=members.len() as u64;
   // Every matching original projected occurrence in this donor domain
   // has its own exact same-label original attribution. An unlabeled
   // repeated motif, even if geometrically identical, is not a class
   // negative and cannot be omitted from the qualification denominator.
   if members.iter().any(|id|!attributed.contains_key(id)){continue;}
   let mut source_refs=Vec::new();let mut support=BTreeSet::<usize>::new();for id in members{support.extend(attributed[id].iter().copied());source_refs.extend(motifs[id].1.clone());}
   for &i in &support{source_refs.extend(anchors[i].refs.clone());}source_refs.sort();source_refs.dedup();
   if source_refs.is_empty(){continue;}
   let mut separated=None;let mut complete=true;
   'pairs:for (i,a) in members.iter().enumerate(){for b in members.iter().skip(i+1){stop(c)?;if remaining==0{complete=false;break 'pairs;}remaining-=1;if separate(&scene.occurrences[a],&scene.occurrences[b]){separated=Some([a.clone(),b.clone()]);break 'pairs;}}}
   if !complete{deferred_cohorts+=1;continue;}
   // Repeated coordinates alone never prove independent projected
   // occurrences. Keep a multi-member donor only with an actual
   // nonintersecting source projection pair (not physical identity).
   if members.len()>1&&separated.is_none(){continue;}
   cohorts.push(Cohort{scope:scope.clone(),members:members.clone(),anchors:support.into_iter().collect(),refs:source_refs,separated});
  }
  let mut qualifying=Vec::new();let mut repeated=Vec::new();let mut pair_complete=true;
  'pair_search:for (i,a) in cohorts.iter().enumerate(){for (j,b) in cohorts.iter().enumerate().skip(i+1){stop(c)?;if remaining==0{pair_complete=false;break 'pair_search;}remaining-=1;
      if !independent(a,b){continue;}
      qualifying.push((i,j));
      if a.separated.is_some()&&b.separated.is_some(){repeated.push((i,j));}
  }}
  if !pair_complete{deferred_cohorts+=1;continue;}
  if qualifying.is_empty(){continue;}
  let mut transferred=Vec::new();let mut donor_receipts=Vec::new();let mut group_proposals=Vec::new();let mut group_transfer_bytes=0u64;
  for (scope,targets) in &by_scope{
   stop(c)?;
   if !transfer_scopes_complete.contains(scope)||deferred_label_scopes.contains(scope){continue;}
   let possible=if targets.len()>1{&repeated}else{&qualifying};
   // Re-open live independent source donors for this particular target
   // scope. A previously learned role may be present in several original
   // inputs; matching a donor cannot itself qualify a fresh transfer.
   let current_roots=targets.iter().flat_map(|id|roots(&motifs[id].1)).collect::<BTreeSet<_>>();
   let mut selected_pairs=Vec::new();
   for &(i,j) in possible{
    if remaining==0{deferred_cohorts+=1;break;}remaining-=1;
    let a=&cohorts[i];let b=&cohorts[j];
    if scope==&a.scope||scope==&b.scope||artifact_pin(scope).is_none_or(|pin|artifact_pin(&a.scope)==Some(pin)||artifact_pin(&b.scope)==Some(pin)){continue;}
    if current_roots.is_disjoint(&roots(&a.refs))&&current_roots.is_disjoint(&roots(&b.refs)){selected_pairs.push((i,j));}
   }
   if selected_pairs.is_empty()||remaining==0{continue;}
   let donors=selected_pairs.iter().flat_map(|(i,j)|[*i,*j]).collect::<BTreeSet<_>>();
   let mut evidence=donors.iter().flat_map(|&i|cohorts[i].refs.clone()).collect::<Vec<_>>();evidence.sort();evidence.dedup();
   let donor_digest=fingerprint(&(label.as_str(),signature.as_str(),donors.iter().map(|&i|(&cohorts[i].scope,&cohorts[i].members,&cohorts[i].refs,&cohorts[i].separated)).collect::<Vec<_>>()));
   let mut accepted=Vec::new();
   for id in targets{
    if remaining==0{deferred_cohorts+=1;break;}remaining-=1;
    if anchors.iter().any(|a|a.target==*id){continue;}
    let (_,refs,_)=&motifs[id];let mut refs=refs.clone();refs.extend(evidence.clone());refs.sort();refs.dedup();
    let row=json!({"actualCurrentOriginalSourceOccurrence":id,"actualOriginalSourceFactReferences":refs});
    let size=crate::cognition::engineering::resident_bytes(&row)?.saturating_mul(2);
    if structural_transfer_bytes.saturating_add(group_transfer_bytes).saturating_add(size)>memory/12{deferred_cohorts+=1;continue;}group_transfer_bytes+=size;
    group_proposals.push((id.clone(),label.clone(),refs,Some(donor_digest.clone())));accepted.push(id.clone());transferred.push(id.clone());
   }
   if !accepted.is_empty(){donor_receipts.push(json!({"actualCurrentOriginalSourceScope":scope,"actualOriginalTargetMotifOccurrences":targets,"actualConditionallyAdmittedCurrentOriginalOccurrences":accepted,
      "actualTransferSourceCohortDigest":donor_digest,"actualIndependentSourceCohorts":donors.iter().map(|&i|{let a=&cohorts[i];json!({"actualOriginalSourceScope":a.scope,"actualCompletelyAttributedSameMotifOriginalOccurrences":a.members,"actualOriginalSeparatedProjectionWitness":a.separated,"actualOriginalSourceLabelOccurrences":a.anchors.iter().map(|&j|&anchors[j].origin).collect::<Vec<_>>(),"actualOriginalSourceFactReferences":a.refs})}).collect::<Vec<_>>(),
      "actualRepeatedMotifTransferRequiresIndependentRepeatedSourceCohorts":targets.len()>1,"actualProjectedOccurrencesNotPhysicalObjectCount":true}));}
  }
  let proof=fingerprint(&(label.as_str(),signature.as_str(),qualifying.iter().map(|(i,j)|(&cohorts[*i].scope,&cohorts[*j].scope,&cohorts[*i].members,&cohorts[*j].members,&cohorts[*i].refs,&cohorts[*j].refs)).collect::<Vec<_>>()));
  let row=json!({"conditionalStructuralLabel":label,"actualStructuralMotifDigest":signature,"actualSourceDisjointStructuralLabelProofId":proof,
     // Keep the original label-pair receipt contract for older readers and
     // give the full cohort proof a separate exact source identity.
     "actualIndependentSourceLabelPairs":qualifying.iter().map(|(i,j)|{let a=&anchors[cohorts[*i].anchors[0]];let b=&anchors[cohorts[*j].anchors[0]];json!({"actualSourceLabelOccurrences":[a.origin,b.origin],"actualStructuralTargetOccurrences":[a.target,b.target],"actualSourceStructuralRelationIds":[a.links,b.links],"actualSourceFactReferences":[a.refs,b.refs]})}).collect::<Vec<_>>(),
     "actualIndependentRoleCohortOrdinals":qualifying,"actualIndependentRoleCohortInventory":cohorts.iter().map(|a|json!({"actualOriginalSourceScope":a.scope,"actualCompletelyAttributedSameMotifOriginalOccurrences":a.members,"actualOriginalSeparatedProjectionWitness":a.separated,"actualOriginalSourceLabelOccurrences":a.anchors.iter().map(|&j|&anchors[j].origin).collect::<Vec<_>>(),"actualOriginalSourceFactReferences":a.refs})).collect::<Vec<_>>(),
     "actualIndependentRepeatedMotifSourcePairCount":repeated.len(),"actualCurrentSourceLabelCohortTransferReceipts":donor_receipts,"actualConditionalNewSourceRoleOccurrences":transferred,"conditionalStructuralLabelTransferQualified":true,"physicalClassIdentityNotEstablished":true});
  let size=crate::cognition::engineering::resident_bytes(&row)?.saturating_mul(2);if structural_transfer_bytes.saturating_add(group_transfer_bytes).saturating_add(size)>memory/12{deferred_cohorts+=1;continue;}
  structural_transfer_bytes+=group_transfer_bytes+size;learned.push(row);proposals.extend(group_proposals);
 }
 let direct=anchors.iter().map(|a|json!({"conditionalSourceLabel":a.label,"actualOriginalTextOccurrence":a.origin,"actualConditionalStructuralTargetOccurrence":a.target,"actualSourceStructuralRelationIds":a.links,"actualOriginalSourceFactReferences":a.refs,"actualStructuralMotifDigest":a.motif})).collect::<Vec<_>>();let state=json!({"schema":"asterion.control.source-unified-structural-role-associations/1","actualConditionalSourceLabelRoleBindings":direct,"actualCompetingSourceLabelBindings":ambiguous,"actualSourceDisjointStructuralRoleAssessments":learned,"actualResourceDeferredOriginalLabelOccurrences":deferred,"actualSourceStructuralWorkRemaining":remaining,"actualSourceStageActivationState":"actual-current-structured-label-operands","actualResourceDeferredOriginalRoleCohorts":deferred_cohorts,"actualSelectiveOriginalStructuralMotifCount":motif_count,"actualSourceDisjointTransferInventoryActivated":transfer_possible,"actualFullyComparedSourceTransferScopes":transfer_scopes_complete,"actualResourceDeferredSourceMotifScopes":deferred_motif_scopes,"physicalClassOrIdentityEstablished":false,"newCaptureOrExecutionAuthorized":false});
 let mut state=state;
 if crate::cognition::engineering::resident_bytes(&state)?.saturating_mul(2)>memory/8{
  // Optional transfer evidence must not erase the already complete exact
  // original label inventory or leave a proposal without its receipt.
  let extra=state["actualSourceDisjointStructuralRoleAssessments"].as_array().map_or(0,Vec::len);state["actualSourceDisjointStructuralRoleAssessments"]=json!([]);state["actualResourceDeferredOriginalRoleCohorts"]=json!(deferred_cohorts.saturating_add(extra));proposals.retain(|(_,_,_,prior)|prior.is_none());
  if crate::cognition::engineering::resident_bytes(&state)?.saturating_mul(2)>memory/8{return Ok(json!({"schema":"asterion.control.source-unified-structural-role-associations/1","state":"resource-deferred","newCaptureOrExecutionAuthorized":false}));}
 }
 for(id,label,refs,prior)in proposals{scene.concept(&id,&label,if prior.is_some(){"conditionally-source-disjoint-validated-structural-role"}else{"conditional-original-text-and-structural-region-association"},refs,prior);}
 Ok(state)
}
