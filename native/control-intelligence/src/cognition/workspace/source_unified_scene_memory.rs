//! Scope-bound incremental perceptual working memory for the canonical
//! scene. Only derivation references and measured relation names are retained;
//! full observed source content is re-admitted on every invocation. A changed
//! source occurrence, removed source, or changed scope invalidates reuse.
use super::*;
const KEY:&str="nativeUnifiedPerceptualWorkingMemory";
const VERSION:&str="asterion.control.native-perceptual-reference-cursor/1";

#[derive(Default)]
pub(super) struct WorkingRevision{
 prior_occurrences:BTreeSet<String>,
 prior_pairs:BTreeMap<(String,String),Vec<Value>>,
 pub(super) reused_pairs:usize,
 pub(super) computed_pairs:usize,
 pub(super) fresh_pairs:Vec<Value>,cache_bytes:u64,cache_limit:u64
}
fn set(v:&Value)->BTreeSet<String>{v.as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect()}
fn pair_key(a:&str,b:&str)->(String,String){if a<=b{(a.into(),b.into())}else{(b.into(),a.into())}}
impl WorkingRevision{
 pub(super) fn from_interaction(s:&Interaction,grant:&Value)->Self{
  let cache_limit=grant["memoryBytes"].as_u64().unwrap_or(64<<20)/12;let prior=&s.discourse[KEY];if prior["schema"]!=VERSION{return Self{cache_limit,..Self::default()};}
  let mut out=Self{prior_occurrences:set(&prior["occurrenceReferences"]),cache_limit,..Self::default()};
  let mut prior_bytes=0u64;for p in prior["measuredPairReferences"].as_array().into_iter().flatten(){let bytes=crate::cognition::engineering::resident_bytes(p).unwrap_or(u64::MAX).saturating_mul(2);if prior_bytes.saturating_add(bytes)>cache_limit{break;}prior_bytes=prior_bytes.saturating_add(bytes);let(Some(a),Some(b),Some(rows))=(p["firstOccurrence"].as_str(),p["secondOccurrence"].as_str(),p["relationReferences"].as_array())else{continue;};if a==b||rows.len()>5||!out.prior_occurrences.contains(a)||!out.prior_occurrences.contains(b){continue;}out.prior_pairs.insert(pair_key(a,b),rows.clone());}
  out
 }
 fn admissible_kind(v:&str)->Option<RelationKind>{match v{"leftOf"=>Some(RelationKind::LeftOf),"above"=>Some(RelationKind::Above),"contains"=>Some(RelationKind::Contains),"overlaps"=>Some(RelationKind::Overlaps),"disjoint"=>Some(RelationKind::Disjoint),"earlierThan"=>Some(RelationKind::EarlierThan),_=>None}}
 /// Current occurrence IDs include original fact digests, exact measurement,
 /// and coordinate scope. Reuse only relations originally emitted for both
 /// unchanged exact occurrences; rebind current live provenance.
 pub(super) fn reuse_pair(&mut self,scene:&mut Scene,a:&str,b:&str)->bool{
  let key=pair_key(a,b);let Some(rows)=self.prior_pairs.get(&key)else{return false;};
  let x=&scene.occurrences[a];let y=&scene.occurrences[b];if x.scope!=y.scope||x.source_node==y.source_node{return false;}
  let mut refs=x.source_facts.clone();refs.extend(y.source_facts.clone());refs.sort();refs.dedup();
  let mut candidates=Vec::new();for row in rows{
   let(Some(u),Some(v),Some(k),Some(name),Some(id))=(row["from"].as_str(),row["to"].as_str(),row["relation"].as_str().and_then(Self::admissible_kind),row["sourceRelation"].as_str(),row["id"].as_str())else{return false;};
   if pair_key(u,v)!=key||u==v{return false;}
   let label=if matches!(&x.scope,Scope::Artifact{..}){format!("serialized-source {}",named(k))}else{named(k).to_string()};
   if name!=label||fingerprint(&(u,v,k,name,Status::Measured,&refs,Vec::<String>::new()))!=id{return false;}
   candidates.push((u.to_owned(),v.to_owned(),k,name.to_owned(),id.to_owned()));
  }
  // An empty cached result is valid only for a pair of source-clock
  // intervals. Spatial boxes always have a disjoint/overlap result.
  if rows.is_empty()&&(x.normalized_bounds.is_some()||y.normalized_bounds.is_some()){return false;}
  let mut receipt=Vec::new();for(u,v,k,name,_)in candidates{if let Some(id)=scene.relation(&u,&v,k,&name,Status::Measured,refs.clone(),vec![]){receipt.push(reference(&scene.relations[&id]));}}
  self.reused_pairs+=1;if receipt.len()==rows.len(){self.retain_pair(a,b,receipt);}true
 }
 pub(super) fn retain_pair(&mut self,a:&str,b:&str,rows:Vec<Value>){
  let row=json!({"firstOccurrence":a,"secondOccurrence":b,"relationReferences":rows});let bytes=crate::cognition::engineering::resident_bytes(&row).unwrap_or(u64::MAX).saturating_mul(2);if self.cache_bytes.saturating_add(bytes)<=self.cache_limit{self.cache_bytes=self.cache_bytes.saturating_add(bytes);self.fresh_pairs.push(row);}
 }
 pub(super) fn receipt(&self,scene:&Scene)->Value{
  let current=scene.occurrences.keys().cloned().collect::<BTreeSet<_>>();
  let unchanged=current.intersection(&self.prior_occurrences).count();
  let missing=self.prior_occurrences.difference(&current).cloned().collect::<Vec<_>>();
  json!({"schema":"asterion.control.native-perceptual-working-memory-revision/1","actualCurrentOccurrenceCount":current.len(),"actualExactlyRetainedOccurrenceCount":unchanged,"actualNewlyAdmittedOccurrenceCount":current.len().saturating_sub(unchanged),"actualNoLongerSelectedOrRetainedOccurrenceReferences":missing,
   "actualReusedExactMeasuredPairCount":self.reused_pairs,"actualNewlyComparedMeasuredPairCount":self.computed_pairs,"referenceCursor":json!({"schema":VERSION,"occurrenceReferences":current,"measuredPairReferences":self.fresh_pairs}),
   "unselectedOrRetiredEvidenceNotReconstructed":true,"rawSourceMediaOrTextRetained":false})
 }
}
pub(super) fn reference(r:&Relation)->Value{json!({"id":r.id,"from":r.from,"to":r.to,"relation":r.relation,"sourceRelation":r.source_relation})}
pub(super) fn remember(s:&mut Interaction,state:&Value){
 let r=&state["actualPerceptualWorkingMemoryRevision"]["referenceCursor"];if state["schema"]!="asterion.control.native-unified-perceptual-scene/1"||r["schema"]!=VERSION{return;}
 if s.discourse.is_null(){s.discourse=json!({});}
 s.discourse[KEY]=r.clone();
}
/// Exact same-lease region continuity and changed pixels update the same
/// occurrence graph. Prior class candidates require actual retained rank
/// evidence through the independently validated source chain.
pub(super) fn preview_revision(scene:&mut Scene,s:&Interaction,grant:&Value,c:&AtomicBool)->Result<Value,String>{
 let facts=Facts::new(s);let mut contexts=BTreeMap::<&str,(&Value,&str,&Value)>::new();let mut clocks=BTreeMap::<&str,&str>::new();
 for(root,fs)in s.evidence.original_visual_facts(){stop(c)?;if !root.starts_with("reviewed-preview:"){continue;}
  let valid=|f:&Fact|!f.atom.negative&&f.valid.contains(s.time)&&f.sources.len()==1&&f.sources[0]==root&&f.atom.arguments.first().and_then(Value::as_str)==Some(root);
  let Some(clock)=fs.iter().find(|f|valid(f)&&f.epistemic==Epistemic::Observed&&f.atom.predicate=="preview_original_same_lease_clock_receipt"&&f.atom.arguments.len()==2)else{continue;};
  let Some(delta)=fs.iter().find(|f|valid(f)&&f.epistemic==Epistemic::Hypothesis&&f.atom.predicate=="preview_original_selective_region_delta_hypothesis"&&f.atom.arguments.len()==2)else{continue;};
  contexts.insert(root,(&delta.atom.arguments[1],delta.id.as_str(),&clock.atom.arguments[1]));clocks.insert(root,clock.id.as_str());
 }
 let index=super::super::super::source_preview_region_delta::RegionContinuity::new(contexts,c)?;let mut epochs=Vec::new();let mut retained=Vec::new();let mut changed=Vec::new();let mut deferred=0usize;let mut work=grant["work"].as_u64().unwrap_or(10000)/6;let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20)/12;let ordered=index.ordered_latest();let slice=memory/(ordered.len()as u64).max(1);
 for(root,body,fid,clock)in ordered{stop(c)?;let Some(end)=clock["actualLaterPreviewElapsedMs"].as_u64()else{continue;};let current_ids=body["actualCurrentRegionReceipts"].as_array().into_iter().flatten().filter_map(|r|r["actualCurrentRegionReceiptId"].as_str()).collect::<BTreeSet<_>>();
  let refs=facts.refs([fid.to_owned(),clocks[root].to_owned()],&BTreeSet::from([root.to_owned()]));
  let mut traversal=work.saturating_mul(3)/4;let initial=traversal;let(resolved,pending)=index.resolve(root,&mut traversal,slice,c)?;work=work.saturating_sub(initial.saturating_sub(traversal));deferred+=pending;
  for rr in resolved{let current=&rr["actualCurrentRegionReceipt"];let Some(id)=current["actualCurrentRegionReceiptId"].as_str().filter(|v|current_ids.contains(v))else{continue;};let key=format!("{root}:selective-source-region:{id}");let Some(occ)=scene.by_node.get(&key).cloned()else{continue;};
   let chain=rr["actualExactSameLeaseRegionSourceReceiptChain"].as_array().map(Vec::as_slice).unwrap_or(&[]);let mut chain_refs=refs.clone();for hop in chain{let(Some(r),Some(f))=(hop["actualReviewedPairRoot"].as_str(),hop["actualSourceWitnessFactId"].as_str())else{continue;};let mut ids=vec![f.into()];if let Some(c)=clocks.get(r){ids.push((*c).to_owned());}chain_refs.extend(facts.refs(ids,&BTreeSet::from([r.into()])));}chain_refs.sort();chain_refs.dedup();
   for o in occ{if current["exactPreviousRegionUnchangedReference"]==true&&chain.len()>1{
    if let Some(hop)=chain.get(1){if let(Some(r),Some(i))=(hop["actualReviewedPairRoot"].as_str(),hop["actualRegionReceipt"]["actualCurrentRegionReceiptId"].as_str()){if let Some((before,_,pc))=index.exact_region(r,i){if let Some(proof)=super::super::super::source_preview_region_delta::transition(r,root,before,current,pc,clock){let prior=format!("{r}:selective-source-region:{i}");for p in scene.by_node.get(&prior).cloned().unwrap_or_default(){if let Some(id)=scene.relation(&p,&o,RelationKind::RoleRecurrence,"source-conditional-native-preview-exact-source-role-unchanged",Status::Conditional,chain_refs.clone(),vec![]){if let Some(r)=scene.relations.get_mut(&id){if !r.source_attributes.contains(&proof){r.source_attributes.push(proof.clone());}}}}}}}}

    // No new native rank: source cue remains attached to its actual prior
    // observed provenance and transferred through exact same-pixel chain.
    if let Some(alts)=rr["actualStillRetainedConditionalClassObservation"]["actualOriginalConditionalRegionClassAlternatives"].as_array(){for a in alts{if work==0{deferred+=1;continue;}work-=1;if let Some(name)=a["conditionalSourceClassLabel"].as_str(){scene.concept(&o,name,"exact-same-lease-retained-native-class-hypothesis",chain_refs.clone(),None);}}}
    retained.push(json!({"actualCurrentOccurrence":o,"actualCurrentSourceRoot":root,"actualLaterSourceElapsedMs":end,"actualSamePixelPriorSourceReferences":chain_refs,"actualPriorRankStillRetained":rr["actualStillRetainedConditionalClassObservation"].is_object(),"noFreshClassClaim":true}));
   }else if current["freshCurrentRegionNativeRanking"]==true{let mut transitions=vec![];
    for earlier in current["actualEarlierSameScopeChangedRegionSources"].as_array().into_iter().flatten(){stop(c)?;if work==0{deferred+=1;break;}work-=1;let(Some(pr),Some(pi))=(earlier["actualPreviousReviewedPairRoot"].as_str(),earlier["actualPreviousRegionReceiptId"].as_str())else{continue;};let Some((prior,pf,pc))=index.exact_region(pr,pi)else{continue;};let Some(proof)=super::super::super::source_preview_region_delta::transition(pr,root,prior,current,pc,clock)else{continue;};if proof["actualOriginalRegionSameScopeChangedPixelEvidence"]!=true{continue;}let mut both=refs.clone();let mut ids=vec![pf.to_owned()];if let Some(clock_id)=clocks.get(pr){ids.push((*clock_id).to_owned());}both.extend(facts.refs(ids,&BTreeSet::from([pr.into()])));both.sort();both.dedup();let previous_key=format!("{pr}:selective-source-region:{pi}");
     for p in scene.by_node.get(&previous_key).cloned().unwrap_or_default(){if let Some(id)=scene.relation(&p,&o,RelationKind::Other,"source-conditional-native-preview-same-scope-content-change",Status::Conditional,both.clone(),vec![]){if let Some(r)=scene.relations.get_mut(&id){if !r.source_attributes.contains(&proof){r.source_attributes.push(proof.clone());}transitions.push(json!({"actualEarlierOriginalSourceOccurrence":p,"actualSourceRegionTransitionRelationId":id,"actualExactSameScopeSourceRegionTransition":proof,"actualOriginalSourceFactReferences":both}));}}}
    }
    changed.push(json!({"actualCurrentOccurrence":o,"actualCurrentSourceRoot":root,"actualLaterSourceElapsedMs":end,"actualCurrentRegionSourcePixelSha256":current["actualCurrentRegionSourcePixelSha256"],"actualDirectCurrentOriginalRegionStructureObserved":current["actualDirectOriginalRegionStructureObserved"],"actualSameScopeSourceRegionContentTransitions":transitions,"actualSourceFactReferences":refs,"freshSourceRankingNotVerifiedObjectIdentity":true}));}

  }}
  epochs.push(json!({"actualSourceRoot":root,"actualSourceFactReferences":refs,"actualOriginalFrozenRoot":clock["reviewedFrozenOriginalRasterRoot"],"actualCaptureGeneration":clock["actualCaptureGeneration"],"actualEarlierElapsedMs":clock["actualEarlierPreviewElapsedMs"],"actualLaterElapsedMs":end,"actualEarlierSourceRasterSha256":body["actualEarlierSampledRgbSha256"],"actualLaterSourceRasterSha256":body["actualLaterSampledRgbSha256"],"actualChangedSourcePixelFraction":body["actualExactChangedSourcePixelFraction"],"actualChangedSourceTileGroups":body["actualChangedSourceTileGroups"]}));
 }
 epochs.sort_by_key(|r|r["actualLaterElapsedMs"].as_u64().unwrap_or(0));if epochs.is_empty(){return Ok(Value::Null);}
 Ok(json!({"schema":"asterion.control.native-source-scoped-temporal-revision/1","actualAdmittedSourceEpochs":epochs,"actualExactlyRetainedRegionOccurrences":retained,"actualFreshlyRankedRegionOccurrences":changed,"actualDeferredSourceRegionContinuityCount":deferred,"changedPixelsNotSemanticStateChangeProof":true,"newCaptureOrExecutionAuthorized":false}))
}
/// Schedule only *evidence needs* over already reviewed source regions. A
/// proposal is not an acquisition grant. Missing source or independent views
/// become explicit owner-facing gaps, not automatic sensor use.
pub(super) fn attention(scene:&Scene,response:&Value,timeline:&Value,objective:&str,grant:&Value,c:&AtomicBool)->Result<Value,String>{
 let selected=set(&response["selectedOccurrenceIds"]);let q=terms0(objective);
 let work=grant["work"].as_u64().unwrap_or(4096)/4;let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20)/12;
 let mut proposals=Vec::<(usize,&str,Value)>::new();
 let fresh=timeline["actualFreshlyRankedRegionOccurrences"].as_array().into_iter().flatten().filter_map(|r|r["actualCurrentOccurrence"].as_str()).collect::<BTreeSet<_>>();
 let mut relevant=BTreeSet::<&str>::new();relevant.extend(selected.iter().map(String::as_str));relevant.extend(fresh.iter().copied());
 let mut proof=BTreeMap::<&str,Vec<&Value>>::new();let mut joint=BTreeMap::<&str,Vec<&Value>>::new();let mut prefix=BTreeSet::<&str>::new();let mut counter=BTreeMap::<&str,Vec<&str>>::new();
 // Index only operands that actually require attention. Repeated global
 // scans for every region dominated continuous dense source updates.
 for r in response["actualSourceConditionedProofConflicts"].as_array().into_iter().flatten(){for id in r["actualBoundSourceOccurrenceIds"].as_array().into_iter().flatten().filter_map(Value::as_str){proof.entry(id).or_default().push(r);relevant.insert(id);}}
 for r in response["actualJointInterpretationEvidenceNeeds"].as_array().into_iter().flatten(){let Some(id)=r["actualOriginalSourceOccurrenceOrRelation"].as_str()else{continue;};if scene.occurrences.contains_key(id){joint.entry(id).or_default().push(r);relevant.insert(id);}else if let Some(rel)=scene.relations.get(id){for i in [rel.from.as_str(),rel.to.as_str()]{joint.entry(i).or_default().push(r);relevant.insert(i);}}}
 for r in scene.relations.values(){if c.load(Ordering::Acquire){return Err("E_CANCELLED: native source attention".into());}if r.source_relation.starts_with("surviving native acoustic-prefix"){prefix.insert(r.to.as_str());relevant.insert(r.to.as_str());}}
 for h in &scene.hypotheses{if h.counter_relations.is_empty(){continue;}for id in &h.subjects{counter.entry(id.as_str()).or_default().push(h.id.as_str());relevant.insert(id.as_str());}}
 let mut alternatives=BTreeMap::<&str,BTreeSet<String>>::new();for a in &scene.concepts{if relevant.contains(a.occurrence.as_str()){alternatives.entry(a.occurrence.as_str()).or_default().insert(token(&a.phrase).join(" "));}}
 // Native proof conflicts and actual unresolved joint associations come
 // first; the legacy lexical overlap is only a provisional tiebreaker.
 let mut candidates=relevant.into_iter().filter(|id|scene.occurrences.contains_key(*id)).collect::<Vec<_>>();
 candidates.sort_by_key(|id|(std::cmp::Reverse(usize::from(proof.contains_key(id))*7+usize::from(joint.contains_key(id))*6+usize::from(selected.contains(*id))*5+usize::from(prefix.contains(id))*3+usize::from(fresh.contains(id))*4+counter.get(id).map_or(0,Vec::len)*5),*id));
 let mut spent=0u64;let mut resident=0u64;let mut deferred=Vec::<&str>::new();
 for id in candidates{if c.load(Ordering::Acquire){return Err("E_CANCELLED: native source attention".into());}let o=&scene.occurrences[id];let proof_conflicts=proof.get(id).map(Vec::as_slice).unwrap_or(&[]);let joint_needs=joint.get(id).map(Vec::as_slice).unwrap_or(&[]);let retained_prefix=prefix.contains(id);let related=selected.contains(id)||retained_prefix;let fresh_region=fresh.contains(id);let conflicts=counter.get(id).map(Vec::as_slice).unwrap_or(&[]);let n=alternatives.get(id).map_or(0,BTreeSet::len);
  let need=if !proof_conflicts.is_empty(){"distinguish opposing source-conditioned functional or relational proofs using independently supported original evidence"}else if !joint_needs.is_empty(){"distinguish competing source-conditioned whole-scene meanings using exact independently supported relation or role evidence"}else if !conflicts.is_empty(){"resolve semantic conflict with a separately supported original region or source statement"}else if n>1{"distinguish competing meanings using existing source evidence or an independently reviewed close view"}else if n==0{"inspect available original local evidence for the unresolved semantic role"}else if fresh_region{"interpret the newly sampled region in its current source context"}else{continue;};
  let cost=1u64.saturating_add(o.source_cues.len() as u64).saturating_add((proof_conflicts.len()+joint_needs.len()+conflicts.len()) as u64);
  if spent.saturating_add(cost)>work{deferred.push(id);continue;}spent+=cost;
  let terms=o.source_cues.iter().flat_map(|x|terms0(&x.text)).filter(|x|q.contains(x)).collect::<BTreeSet<_>>();
  let rank=usize::from(related)*5+usize::from(!proof_conflicts.is_empty())*7+usize::from(!joint_needs.is_empty())*6+usize::from(retained_prefix)*3+usize::from(fresh_region)*4+conflicts.len()*5+n+terms.len();
  let proposal=json!({"actualSourceOccurrence":o.id,"actualSourceRoot":o.source_root,"actualSourceScope":o.scope,"actualSourceRegionBounds":o.normalized_bounds,"actualSourceFactReferences":o.source_facts,"actualRelevantObjectiveTerms":terms,"actualSurvivingIncrementalVoiceSourceCue":retained_prefix,"actualJointInterpretationEvidenceNeeds":joint_needs,"actualSourceConditionedHigherOrderProofConflicts":proof_conflicts,"actualCompetingRoleMeaningCount":n,"actualCounterevidenceHypothesisIds":conflicts,"conditionalNextEvidenceNeed":need,"priorityIsHeuristicNotConfidence":rank,"canUseAlreadyReviewedSourceOnly":true,"newObservationRequiresExistingExplicitAuthorization":true});
  let bytes=crate::cognition::engineering::resident_bytes(&proposal)?.saturating_mul(2);if resident.saturating_add(bytes)>memory{deferred.push(id);continue;}resident+=bytes;proposals.push((rank,id,proposal));
 }
 proposals.sort_by_key(|r|(std::cmp::Reverse(r.0),r.1));
 Ok(json!({"actualPrioritizedSourceEvidenceNeeds":proposals.into_iter().map(|x|x.2).collect::<Vec<_>>(),"actualDeferredAttentionSourceOccurrenceIds":deferred,"actualSourceAttentionWorkConsumed":spent,"actualSourceAttentionResidentEstimate":resident,"actualAttentionSearchCompleteForAdmittedOperands":deferred.is_empty(),"attentionSelectsEvidenceNotActions":true,"newCaptureOrExecutionAuthorized":false}))
}
