//! An explicit owner repair of one desired condition is not permission
//! to replace every independent objective component. Actual source-owned
//! native goal atoms, role correspondence, polarity and revision lineage
//! determine the changed slots; none become factual observations.
use super::*;
#[derive(Clone)]
struct Candidate{old_component:usize,old_atom:usize,replacement:Atom,proof:Value}
fn exact_anchor(v:&Value)->bool{v.as_str().is_some_and(|s|!s.is_empty())||v.is_number()||v.is_boolean()}
fn direct_delta(old:&Atom,new:&Atom)->Option<Value>{
 if old==new||old.validate(true).is_err()||new.validate(true).is_err(){return None;}
 if old.predicate=="source_scoped_predication"&&new.predicate=="source_scoped_predication"{return super::super::super::scoped_predication::actual_scoped_goal_role_revision(old,new);}
 if old.arguments.len()!=new.arguments.len()||old.arguments.is_empty(){return None;}
 let shared=old.arguments.iter().zip(&new.arguments).enumerate().filter(|(_, (a,b))|a==b&&exact_anchor(a)).map(|(i,(a,_))|json!({"actualUnchangedRoleOrdinal":i,"actualExactSharedSourceTerm":a})).collect::<Vec<_>>();
 if shared.is_empty(){return None;}
 let mut changes=old.arguments.iter().zip(&new.arguments).enumerate().filter(|(_, (a,b))|a!=b).map(|(i,(a,b))|json!({"kind":"argument-role","ordinal":i,"actualPriorTerm":a,"actualReplacementTerm":b})).collect::<Vec<_>>();
 if old.negative!=new.negative{changes.push(json!({"kind":"polarity","actualPriorPolarity":old.negative,"actualReplacementPolarity":new.negative}));}
 if old.predicate!=new.predicate{changes.push(json!({"kind":"predicate","actualPriorPredicate":old.predicate,"actualReplacementPredicate":new.predicate}));}
 let [delta]=changes.as_slice()else{return None;};
 Some(json!({"actualExactUnchangedSourceRoleAnchors":shared,"actualSingleChangedGoalSemanticSlot":delta,"actualUnrelatedGoalMeaningUnchanged":true}))
}
fn language(predicate:&str)->&str{for prefix in ["fr:","de:","ja:"]{if predicate.starts_with(prefix){return &prefix[..2];}}"en"}
fn projections(s:&Interaction,new:&Atom,c:&AtomicBool)->Vec<(Atom,Value)>{
 let mut out=BTreeMap::new();for row in super::super::super::role_equivalence_learning::correction_candidates(s,new,c){let Ok(target)=decode::<Atom>(&row["atom"],"actual independently qualified goal-role correction projection")else{continue;};if target.negative==new.negative{out.insert(target.key(),(target,row));}}out.into_values().collect()
}
fn projected(old:&Atom,new:&Atom,mappings:&[(Atom,Value)])->Option<(Atom,Value)>{
 if old.predicate==new.predicate{if let Some(proof)=direct_delta(old,new){return Some((new.clone(),proof));}}
 let mut candidates=BTreeMap::new();for (target,row) in mappings{
  if target.predicate!=old.predicate{continue;}if let Some(proof)=direct_delta(old,target){candidates.insert(target.key(),(target.clone(),json!({"actualSourceGoalRoleDelta":proof,"actualOriginalOwnerCorrectionAtom":new,"actualIndependentlyQualifiedSourceGoalRoleProjection":row,"actualTargetRoleScopePreserved":true})));}
 }
 if candidates.len()==1{return candidates.into_values().next();}
 if candidates.is_empty()&&language(&old.predicate)==language(&new.predicate){return direct_delta(old,new).map(|p|(new.clone(),p));}None
}
fn matching(rows:&[Vec<Candidate>],banned:Option<(usize,(usize,usize))>,c:&AtomicBool)->Option<Vec<Candidate>>{
 fn augment(i:usize,rows:&[Vec<Candidate>],banned:Option<(usize,(usize,usize))>,seen:&mut BTreeSet<(usize,usize)>,owners:&mut BTreeMap<(usize,usize),usize>,c:&AtomicBool)->bool{
  if c.load(Ordering::Acquire){return false;}for candidate in &rows[i]{let key=(candidate.old_component,candidate.old_atom);if banned==Some((i,key))||!seen.insert(key){continue;}let prior=owners.get(&key).copied();if prior.is_none()||augment(prior.unwrap(),rows,banned,seen,owners,c){owners.insert(key,i);return true;}}
  false
 }
 let mut owners=BTreeMap::new();for i in 0..rows.len(){if !augment(i,rows,banned,&mut BTreeSet::new(),&mut owners,c){return None;}}let mut result=owners.into_iter().map(|(key,i)|(i,rows[i].iter().find(|r|(r.old_component,r.old_atom)==key).unwrap().clone())).collect::<Vec<_>>();result.sort_by_key(|(i,_)|*i);Some(result.into_iter().map(|(_,r)|r).collect())
}
pub(super) fn replace(s:&Interaction,r:&Value,mut new:Value,c:&AtomicBool)->Option<(Vec<Value>,Value)>{
 let parts=r["goalComponents"].as_array()?;let corrections=goal_atoms(&new["atoms"])?;
 let prior=parts.iter().enumerate().flat_map(|(i,p)|goal_atoms(&p["atoms"]).unwrap_or_default().into_iter().enumerate().map(move|(j,a)|(i,j,a))).collect::<Vec<_>>();
 if prior.is_empty(){return None;}
 let mut rows=vec![];let mut unchanged=vec![];let mut unchanged_receipts=vec![];
 for atom in &corrections{let mapped=projections(s,atom,c);if prior.iter().any(|(_,_,a)|a==atom){unchanged.push(atom.clone());continue;}
  let exact=mapped.iter().filter(|(candidate,_)|prior.iter().any(|(_,_,a)|a==candidate)).collect::<Vec<_>>();if let [(candidate,witness)]=exact.as_slice(){unchanged.push(candidate.clone());unchanged_receipts.push(json!({"actualOriginalOwnerGoalCorrectionAtom":atom,"actualReaffirmedPriorGoalAtom":candidate,"actualIndependentlyQualifiedSourceRoleProjection":witness}));continue;}
  let mut candidates=vec![];for (i,j,old) in &prior{if let Some((replacement,proof))=projected(old,atom,&mapped){candidates.push(Candidate{old_component:*i,old_atom:*j,replacement,proof});}}
  if candidates.is_empty(){
   // Explicitly replacing the only original condition cannot discard
   // any sibling. For multiple existing conditions an unmatched new
   // action does not identify which one to retire.
   if prior.len()==1&&rows.is_empty()&&unchanged.is_empty(){new["originalStructuralEvidence"]["actualSinglePriorObjectiveConditionReplacement"]=json!(true);return Some((vec![new],json!({"actualEntirePriorObjectiveWasOneCondition":true,"actualPriorGoalAtom":prior[0].2,"actualCurrentReplacementGoalAtoms":corrections,"actualNoSiblingGoalConditionCouldBeLost":true,"actualOwnerSourceRepairScopePreserved":true})));}return None;
  }
  rows.push(candidates);
 }
 if rows.is_empty(){return Some((parts.clone(),json!({"actualNoSemanticGoalChange":true,"actualPriorDesiredConditionsReaffirmed":unchanged,"actualCrossLanguageReaffirmationWitnesses":unchanged_receipts,"actualOwnerRepairScopePreserved":true})));}
 let selected=matching(&rows,None,c)?;
 for (i,candidate) in selected.iter().enumerate(){if matching(&rows,Some((i,(candidate.old_component,candidate.old_atom))),c).is_some(){return None;}}
 if c.load(Ordering::Acquire){return None;}
 let replaced=selected.iter().map(|r|(r.old_component,r.old_atom)).collect::<BTreeSet<_>>();
 let mut retained=vec![];let mut proof=vec![];for(i,component)in parts.iter().enumerate(){let atoms=goal_atoms(&component["atoms"])?;let mut keep=vec![];let mut retired=vec![];
  for(j,a)in atoms.iter().enumerate(){if replaced.contains(&(i,j)){retired.push(a.clone());let change=selected.iter().find(|r|r.old_component==i&&r.old_atom==j)?;proof.push(json!({"actualOriginalPriorGoalComponentSource":component["source"],"actualExactPriorSourceSpan":component["originalSourceByteSpan"],"actualOriginalPriorGoalAtom":a,"actualReplacementGoalAtom":change.replacement,"actualSourceSemanticRoleRevision":change.proof,"actualPreviousDesiredConditionRetiredNotWorldFact":true}));}else{keep.push(a.clone());}}
  if keep.is_empty(){continue;}let mut current=component.clone();if !retired.is_empty(){current["atoms"]=json!(keep);current["originalStructuralEvidence"]["actualOriginalGoalComponentAtomsBeforeRevision"]=json!(atoms);current["originalStructuralEvidence"]["actualRetainedGoalAtomSubset"]=json!(keep);current["originalStructuralEvidence"]["actualRetiredGoalRoleAtoms"]=json!(retired);current["originalStructuralEvidence"]["actualOriginalTextIsHistoricalSourceNotAllCurrentDesiredConditions"]=json!(true);}
  retained.push(current);
 }
 let mut effective=selected.iter().map(|m|m.replacement.clone()).collect::<Vec<_>>();effective.extend(unchanged);
 new["atoms"]=json!(effective);new["originalStructuralEvidence"]["actualOriginalIndependentlyReadOwnerGoalCorrectionAtoms"]=json!(corrections);new["originalStructuralEvidence"]["actualNativeGoalSemanticRevisionTargets"]=json!(proof);
 new["originalStructuralEvidence"]["sourceRoots"]=json!(parts.iter().filter_map(|p|p["source"].as_str()).collect::<BTreeSet<_>>());new["originalStructuralEvidence"]["actualCrossLanguageReaffirmationWitnesses"]=json!(unchanged_receipts);
 retained.push(new);collect_atoms(s,&retained)?;
 Some((retained,json!({"actualOriginalGoalRoleRevisionTargets":proof,"actualExactOriginalGoalComponentCount":parts.len(),"actualPreservedSiblingGoalConditionCount":prior.len().saturating_sub(replaced.len()),"actualOwnerRepairScopeTargetsOnlyIdentifiedRoles":true,"actualOriginalSourceGoalLineagePreserved":true,"actualNoWorldFactsAsserted":true})))
}
