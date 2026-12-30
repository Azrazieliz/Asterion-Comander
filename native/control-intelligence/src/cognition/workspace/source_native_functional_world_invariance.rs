//! An experience is learnable across competing source worlds only where
//! the same original role assignments, original condition and independently
//! observed signed outcome survive every complete interpretation. Administrative
//! rule/seed identifiers and proof routes may differ without changing meaning.
//! Preserve the original alternative proofs; never pool roles or turn a
//! missing condition in one interpretation into a witnessed negative.
use super::*;

const VERSION:&str="asterion.control.native-functional-world-invariant-experience/1";
#[derive(Clone,Debug,Serialize,Deserialize)]
pub(super) struct Receipt{
 schema:String,
 semantic_key:String,
 world_inventory:Value,
 worlds:BTreeMap<String,Vec<Case>>,
}
pub(super) fn inventory(joint:&Value)->Value{
 let worlds=scene_worlds(joint);let ids=worlds.iter().filter_map(|w|w["conditionalSceneInterpretationId"].as_str().map(|id|(id.to_owned(),fingerprint(w)))).collect::<BTreeMap<_,_>>();
 json!({"schema":VERSION,"actualExactBestForAdmittedOriginalSourceFactors":joint["exactBestForAdmittedSourceFactors"],"actualAllAlternativeDomainsIndependentlyExcludedAndSolved":joint["allAlternativeDomainsIndependentlyExcludedAndSolved"],"actualAlternativeInterpretationsDeferredFromPresentation":joint["actualAlternativeInterpretationsDeferredFromPresentation"],"actualOriginalCompleteWorldAssignmentDigests":ids,"actualExactNativeOriginalSceneWorldInventoryDigest":fingerprint(&worlds)})
}
fn conditions(e:&Case)->Vec<Atom>{let mut a=e.actual_declared_conditions.iter().filter(|a|a.predicate!="source_conditional_rule_exact_operand_binding").cloned().collect::<Vec<_>>();a.sort_by_key(Atom::key);a.dedup();a}
/// Identity here is exact original occurrence identity, not a role label
/// or a different entity with similar geometry. Only administrative proof
/// and exact-binding guard identities are omitted from this grouping key.
pub(super) fn key(e:&Case)->String{
 let needed=conditions(e);let all=std::iter::once(&e.target.atom).chain(needed.iter()).flat_map(|a|scope_roles(a,&e.roles)).collect::<BTreeSet<_>>();
 let roles=e.roles.iter().filter(|(id,_)|all.contains(*id)).collect::<BTreeMap<_,_>>();
 fingerprint(&(&e.original_rule,&e.original_rule_refs,&e.target.atom,e.target.measured,needed,&e.actual_rule_bindings,roles))
}
pub(super) fn original_refs(r:&Receipt)->Vec<SourceRef>{
 proof(r.worlds.values().flatten().flat_map(|e|e.original_rule_refs.iter().chain(&e.original_binding_refs).chain(&e.target.refs).chain(e.context.iter().flat_map(|o|o.refs.iter()))).cloned().collect())
}
fn feature(o:&Observation)->(String,bool){(o.atom.key(),o.measured)}
fn observation(rows:&BTreeMap<String,Vec<&Observation>>)->Option<Observation>{
 let first=*rows.values().next()?.first()?;
 if rows.values().any(|r|r.is_empty()||r.iter().any(|o|o.atom!=first.atom||o.measured!=first.measured)){return None;}
 let refs=proof(rows.values().flatten().flat_map(|o|o.refs.iter().cloned()).collect());if refs.is_empty(){return None;}
 let support=rows.iter().map(|(world,r)|{
  let mut witnesses=r.iter().map(|o|(o.id.clone(),fingerprint(&o.authority),fingerprint(&o.refs))).collect::<Vec<_>>();witnesses.sort();witnesses.dedup();(world.clone(),witnesses)
 }).collect::<BTreeMap<_,_>>();
 let mut authority=json!({"actualInvariantDirectObservationInEveryAdmittedOriginalSourceWorld":true,"actualOriginalWorldSpecificObservationWitnesses":support,"actualCanonicalSourceAtom":first.atom,"actualOriginalSourceFactReferences":refs,"actualCommonObservationDoesNotMergePhysicalIdentity":true});if let Some(sample)=numeric::invariant_sample(rows){authority["actualInvariantOriginalGuardedNumericSample"]=json!(sample);}
 Some(Observation{id:format!("source-world-invariant:{}",fingerprint(&(&first.atom,first.measured,&refs,&authority))),atom:first.atom.clone(),refs,measured:first.measured,authority})
}
fn qualifies_inventory(receipt:&Receipt)->bool{
 if receipt.schema!=VERSION||receipt.world_inventory["schema"]!=VERSION||receipt.world_inventory["actualExactBestForAdmittedOriginalSourceFactors"]!=true||receipt.world_inventory["actualAllAlternativeDomainsIndependentlyExcludedAndSolved"]!=true||receipt.world_inventory["actualAlternativeInterpretationsDeferredFromPresentation"].as_u64()!=Some(0)||receipt.worlds.len()<2{return false;}
 let Some(ids)=receipt.world_inventory["actualOriginalCompleteWorldAssignmentDigests"].as_object()else{return false;};
 ids.len()==receipt.worlds.len()&&ids.iter().all(|(id,d)|receipt.worlds.contains_key(id)&&d.as_str().is_some_and(valid_pin))&&receipt.world_inventory["actualExactNativeOriginalSceneWorldInventoryDigest"].as_str().is_some_and(valid_pin)
}
fn raw_world_consistent(e:&Case,w:&str)->bool{
 let authority=&e.original_rule_authority;if authority.get("actualExactWorldConditionalRuleBindingDigest").is_some(){let p=&authority["actualExactWorldConditionalRuleBinding"];if p["actualConditionalSceneInterpretationId"]!=w||p["actualOriginalBindingNotProofOfAnyOriginalConditionalAntecedent"]!=true||p["actualConditionalGroundedNativeRule"]!=json!(e.donor)||p["actualOriginalSourceFactReferences"]!=json!(e.original_binding_refs)||authority["actualExactWorldConditionalRuleBindingDigest"]!=fingerprint(p){return false;}}
 for o in std::iter::once(&e.target).chain(e.context.iter()){if o.authority["actualConditionalSourceRoleTransportReferenceNotIndependentOutcome"]==true{let p=&o.authority["actualOriginalSourceAuthority"];let witness=p.get("actualOriginalGuardedSourceSpatiotemporalAssociationWitness").unwrap_or(p);let path=&witness["actualNativeOriginalRoleReferenceTransport"];let b=&path["body"];if path["digest"]!=fingerprint(b)||b["actualConditionalSceneInterpretationId"]!=w||b["actualConditionalReferencePathNotPhysicalIdentityStateOrCausation"]!=true||o.atom.predicate!="source_scene_role_correspondence"||o.atom.negative||o.atom.arguments!=vec![b["actualOriginalStartRoleOccurrence"].clone(),b["actualOriginalTargetRoleOccurrence"].clone()]{return false;}}}
 true
}
/// Project invariant observations, not the union of incompatible worlds.
/// Unioning original proof *references* is necessary to retain provenance,
/// deletion and fit/held separation, but only shared signed atoms are used
/// as the actual learned context.
fn project(receipt:&Receipt)->Option<Case>{
 if !qualifies_inventory(receipt){return None;}let first=receipt.worlds.values().next()?.first()?;let mut result=first.clone();let mut roles=BTreeMap::<String,RoleInfo>::new();let mut target_rows=BTreeMap::<String,Vec<&Observation>>::new();
 let mut context=BTreeMap::<(String,bool),BTreeMap<String,Vec<&Observation>>>::new();let mut world_independent=BTreeMap::<String,Vec<SourceRef>>::new();let mut condition_refs=Vec::new();let mut binding_refs=Vec::new();let mut exact_context_sets=Vec::new();let mut examined:Option<BTreeSet<String>>=None;let mut complete=true;
 for(w,variants)in &receipt.worlds{if variants.is_empty(){return None;}let mut target=Vec::new();let mut independent=Vec::new();let mut per_world_inventory=BTreeSet::new();
  for e in variants{
   if e.world_invariance.is_some()||!raw_world_consistent(e,w)||key(e)!=receipt.semantic_key||e.target.atom!=first.target.atom||e.target.measured!=first.target.measured||conditions(e)!=conditions(first){return None;}
   // Raw case proofs certify every actual contribution, with no cross-world
   // generated role mapping or source condition substituted in their place.
   for(id,info)in &e.roles{if let Some(old)=roles.get(id){if json!(old)!=json!(info){return None;}}else{roles.insert(id.clone(),info.clone());}}
   target.push(&e.target);independent.extend(e.target_independent_refs.clone());binding_refs.extend(e.original_binding_refs.clone());condition_refs.extend(e.original_rule_refs.clone());condition_refs.extend(e.original_binding_refs.clone());
   let mut per_variant=BTreeSet::new();for o in &e.context{let k=feature(o);per_variant.insert(k.clone());per_world_inventory.insert(k.clone());context.entry(k).or_default().entry(w.clone()).or_default().push(o);condition_refs.extend(o.refs.clone());}
   exact_context_sets.push(per_variant);complete&=e.complete;
   examined=Some(examined.map_or_else(||e.examined_signatures.clone(),|x|x.intersection(&e.examined_signatures).cloned().collect()));
  }
  target_rows.insert(w.clone(),target);world_independent.insert(w.clone(),proof(independent));
  if per_world_inventory.is_empty(){return None;}
 }
 let observed_signs=context.values().flat_map(|v|v.values().flatten()).map(|o|o.atom.key()).collect::<BTreeSet<_>>();let mut common_keys=BTreeSet::new();let mut common=Vec::new();for(k,rows)in context{if rows.len()!=receipt.worlds.len()||!receipt.worlds.keys().all(|w|rows.contains_key(w)){continue;}let o=observation(&rows)?;if observed_signs.contains(&o.atom.opposite().key()){complete=false;continue;}common_keys.insert(k);common.push(o);}
 common.sort_by(|a,b|a.id.cmp(&b.id));if !common.iter().any(|o|o.measured)||conditions(first).iter().any(|a|!common.iter().any(|o|o.atom==*a)){return None;}
 // A projected common context does not certify absence if even one world
 // had additional observations, conflicting observations, or incomplete
 // inventory. Only exact invariant complete context may be a negative
 // held case for a learned condition.
 complete&=exact_context_sets.iter().all(|keys|keys==&common_keys)&&!common.iter().any(|o|common.iter().any(|p|p.atom==o.atom.opposite()));
 let target=observation(&target_rows)?;let mut independent=Vec::new();let condition_refs=proof(condition_refs);
 for refs in world_independent.values(){let retained=refs.iter().filter(|r|target.refs.contains(r)&&!condition_refs.iter().any(|c|evidence_overlap(c,r))).cloned().collect::<Vec<_>>();if retained.is_empty(){return None;}independent.extend(retained);}
 result.world_invariance=Some(Box::new(receipt.clone()));result.target=target;result.target_independent_refs=proof(independent);result.original_binding_refs=proof(binding_refs);result.context=common;result.roles=roles;result.complete=complete;result.examined_signatures=examined.unwrap_or_default();
 let all=all_refs(&result);result.roots=all.iter().map(root).map(str::to_owned).collect();result.pins=result.roles.values().map(|r|scope_pin(&r.scope)).chain(all.iter().filter_map(|r|if let SourceRef::SelectedArtifactSpan{source_artifact_sha256,..}=r{Some(source_artifact_sha256.clone())}else{None})).collect();
 result.id=case_id(&result);Some(result)
}
pub(super) fn valid_case(e:&Case,live:&Live)->bool{
 let Some(receipt)=e.world_invariance.as_deref()else{return true;};
 if !qualifies_inventory(receipt)||receipt.worlds.values().flatten().any(|r|r.world_invariance.is_some()||!case_valid(r,live)){return false;}
 project(receipt).is_some_and(|p|p.id==e.id&&json!(p)==json!(e))
}
/// Conservative materialization of genuinely shared experiences. Each
/// world contributes its own already observed, exact raw case. A missing
/// or resource-deferred world is never replaced with an inferred one.
pub(super) fn consolidate(observed:BTreeMap<String,(Case,BTreeSet<String>)>,all_worlds:&BTreeSet<String>,world_inventory:&Value,complete_worlds:bool,work:&mut u64,memory:u64,c:&AtomicBool)->Result<(Vec<Case>,usize),String>{
 if !complete_worlds{return Ok((vec![],observed.len()));}
 let mut output=Vec::new();let mut deferred=0usize;let mut groups=BTreeMap::<String,BTreeMap<String,Vec<Case>>>::new();let mut residents=0u64;let mut incomplete=BTreeSet::new();
 for(_, (e,worlds))in observed{stop(c)?;if worlds.is_empty()||!worlds.is_subset(all_worlds){deferred+=1;continue;}
  if all_worlds.len()==1{if worlds==*all_worlds{output.push(e);}else{deferred+=1;}continue;}if !charge(work){deferred+=1;incomplete.insert(key(&e));continue;}
  let k=key(&e);let size=crate::cognition::engineering::resident_bytes(&json!(e))?.saturating_mul(2).saturating_mul(worlds.len()as u64);
  if residents.saturating_add(size)>memory/2{incomplete.insert(k);deferred+=1;continue;}residents+=size;
  for w in worlds{groups.entry(k.clone()).or_default().entry(w).or_default().push(e.clone());}
 }
 for(k,mut worlds)in groups{stop(c)?;if !charge(work)||incomplete.contains(&k)||worlds.keys().cloned().collect::<BTreeSet<_>>()!=*all_worlds{deferred+=1;continue;}
  for variants in worlds.values_mut(){variants.sort_by(|a,b|a.id.cmp(&b.id));variants.dedup_by(|a,b|a.id==b.id);}
  let receipt=Receipt{schema:VERSION.into(),semantic_key:k,world_inventory:world_inventory.clone(),worlds};let raw_count=receipt.worlds.values().flatten().map(|e|1u64.saturating_add(e.context.len() as u64).saturating_add(e.roles.len() as u64).saturating_add(e.original_rule_refs.len() as u64).saturating_add(e.original_binding_refs.len() as u64).saturating_add(e.context.iter().map(|o|o.refs.len() as u64).fold(0,u64::saturating_add))).fold(0,u64::saturating_add);
  if *work<raw_count{deferred+=1;continue;}*work-=raw_count;
  let Some(case)=project(&receipt)else{deferred+=1;continue;};let size=crate::cognition::engineering::resident_bytes(&json!(case))?.saturating_mul(2);if size>memory/2||residents.saturating_add(size)>memory{deferred+=1;continue;}residents+=size;output.push(case);
 }
 Ok((output,deferred))
}
