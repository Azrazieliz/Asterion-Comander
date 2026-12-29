//! Learn source-scoped read-only relation hypotheses from actual corrected
//! meanings. Fit and reserved observations come from independent owner
//! experiences, not synthetic paraphrases of the current answer. Nothing
//! here participates in fact projection or correction authority.
use super::*;
#[derive(Clone)]
pub(super) struct Observation{
 pub source:Atom,pub target:Atom,pub permutation:Vec<usize>,
 pub roots:BTreeSet<String>,pub content:BTreeSet<String>,participants:BTreeSet<String>,
 pub evidence:Value,pub order:(i64,String)
}
fn independent(a:&Observation,b:&Observation)->bool{
 a.roots.is_disjoint(&b.roots)&&a.content.is_disjoint(&b.content)&&a.participants.is_disjoint(&b.participants)
}
pub(super) struct Qualified{
 pub map:Value,pub concept:String,pub fit:Vec<Observation>,pub heldout:Vec<Observation>
}
fn exact_replay(map:&Value,row:&Observation)->bool{
 // Role alignment preserves referents without claiming that a translated
 // participant label is globally interchangeable with its source label.
 // Reapply frozen indices to the actual original participant identities.
 transformed(&row.source,map).is_some_and(|projected|
 projected.predicate==row.target.predicate&&projected.negative==row.target.negative
 &&map["targetRoleFromSource"]==json!(row.permutation)
 &&projected.arguments.iter().enumerate().all(|(j,arg)|{
  let Some(i)=row.permutation.get(j).copied()else{return false;};
  let Some(target)=row.target.arguments.get(j)else{return false;};
  let Some(w)=row.evidence["actualIndependentParticipantRoleAlignment"]["actualParticipantRoleWitnesses"].as_array().into_iter().flatten().find(|w|w["sourceRole"]==json!(i)&&w["targetRole"]==json!(j))else{return false;};
  let lexical=&w["actualSourceParticipantLexicalEvidence"];
  row.source.arguments.get(i)==Some(arg)&&w["originalSourceParticipant"]==*arg&&w["originalTargetParticipant"]==*target
   &&(lexical["actualExactOriginalParticipantLabel"]==true&&arg==target
      ||lexical["fullLexicalComponentCoverage"]==true&&lexical["uniqueComponentRoleAlignment"]==true&&lexical["actualSourceHeadsAligned"]==true)
 } ))
}
pub(super) fn acquire(s:&Interaction,requested:&[Atom],memory:u64,c:&AtomicBool)->Result<Vec<Qualified>,String>{
 let wanted=requested.iter().map(key).collect::<BTreeSet<_>>();
 if wanted.is_empty(){return Ok(vec![]);}
 let observations=super::super::source_revision_discourse::retained_owner_role_concept_observations(s);
 let mut english=control_language_structure::lexical_knowledge::Bank::new(memory/4);
 let mut foreign=control_language_structure::interlingual_bank::Bank::new(memory/3);
 let mut inventories=BTreeMap::<String,Option<(BTreeSet<String>,Value)>>::new();
 let mut families=BTreeMap::<(String,String),Vec<Observation>>::new();
 let mut unresolved=BTreeSet::<String>::new();let mut unresolved_scoped=BTreeSet::<(String,String)>::new();let mut extent=0u64;
 for retained in observations{
  if c.load(Ordering::Acquire){return Err("E_CANCELLED: correction relation acquisition".into());}
  let Ok(source)=decode::<Atom>(&retained["foreignAtom"],"actual original corrected relationship")else{continue;};
  let signature=key(&source);if !wanted.contains(&signature){continue;}
  let Some(original)=retained["actualOriginalCorrectionStatementSource"].as_str().filter(|v|registered_utterance(v))else{unresolved.insert(signature);continue;};
  let Some(sha)=retained["actualOriginalCorrectionStatementSha256"].as_str().filter(|v|v.len()==64&&v.bytes().all(|b|b.is_ascii_hexdigit()))else{unresolved.insert(signature);continue;};
  let roots=retained["sourceRoots"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect::<BTreeSet<_>>();
  if !roots.contains(original)||roots.len()<2||roots.iter().any(|r|!registered_utterance(r)){unresolved.insert(signature);continue;}
  let Ok(target)=decode::<Atom>(&retained["targetAtom"],"actual owner confirmed canonical relationship")else{unresolved.insert(signature);continue;};
  let mut load=|a:&Atom|->Result<Option<(BTreeSet<String>,Value)>,String>{if let Some(inv)=inventories.get(&a.predicate){return Ok(inv.clone());}let inv=exact_predicate_inventory(s,a,&mut english,&mut foreign,c)?;inventories.insert(a.predicate.clone(),inv.clone());Ok(inv)};
  let Some((source_inventory,source_receipt))=load(&source)?else{unresolved.insert(signature);continue;};
  let Some((target_inventory,target_receipt))=load(&target)?else{unresolved.insert(signature);continue;};
  let Some(concept)=target_inventory.first().filter(|v|target_inventory.len()==1&&source_inventory.contains(*v)).cloned()else{unresolved.insert(signature);continue;};
  if source.arguments.len()<2||source.arguments.len()!=target.arguments.len()||source.negative!=target.negative||source.validate(true).is_err()||target.validate(true).is_err(){unresolved_scoped.insert((signature,concept));continue;}
  let lexical=&retained["originalRoleEvidence"]["sourceLexicalMapping"];
  let role_witnesses=lexical["predicateWitnesses"].as_array().into_iter().flatten().filter(|w|w["originalForeignSense"]["englishSourceSynset"]==concept&&w["canonicalRoleWitness"].is_object()).cloned().collect::<Vec<_>>();
  if role_witnesses.is_empty(){unresolved_scoped.insert((signature,concept));continue;}
  let Some((roles,role_proof))=role_alignment(&source,&target,source.predicate.split_once(':').map(|(l,_)|l).unwrap_or("en"),target.predicate.split_once(':').map(|(l,_)|l).unwrap_or("en"),memory,c)?else{unresolved_scoped.insert((signature,concept));continue;};
  let participants=source.arguments.iter().chain(&target.arguments).filter_map(Value::as_str).map(str::to_lowercase).collect::<BTreeSet<_>>();
  let mut content=BTreeSet::from([sha.to_owned()]);for pin in retained["actualOriginalPriorOwnerSourcePins"].as_array().into_iter().flatten(){if let Some(h)=pin["actualOriginalTextSha256"].as_str().filter(|v|v.len()==64){content.insert(h.to_owned());}}
  let order=(retained["actualOriginalCorrectionRevisionTime"].as_i64().unwrap_or(i64::MAX),json!([original,retained["actualRevisionRecordDigest"]]).to_string());
  let evidence=json!({"actualRetainedOriginalCorrectionDigest":retained["actualRevisionRecordDigest"],"actualOriginalCorrectionStatementSource":original,"actualOriginalCorrectionTextSha256":sha,"actualAllOriginalSourceRoots":roots,"actualIndependentSourceSenseInventory":source_receipt,"actualIndependentTargetSenseInventory":target_receipt,"actualOriginalPredicateRoleWitnesses":role_witnesses,"actualIndependentParticipantRoleAlignment":role_proof,"actualOriginalSourceAtom":source,"actualOwnerConfirmedTargetAtom":target,"actualOwnerConfirmedLocalReading":true});
  extent=extent.saturating_add(crate::cognition::workspace::serialized_extent(&evidence)?.saturating_mul(8));
  if extent>memory/2{return Err(format!("E_RESOURCE: correction relation acquisition needs {} bytes",extent.saturating_mul(2)));}
  families.entry((signature,concept.clone())).or_default().push(Observation{source,target,permutation:roles,roots,content,participants,evidence,order});
 }
 let mut qualified=vec![];
 for ((signature,concept),mut rows) in families{
  // Ambiguous or incompletely qualified evidence for this lexical
  // signature must not disappear merely because a span was unscorable.
  if unresolved.contains(&signature)||unresolved_scoped.contains(&(signature.clone(),concept.clone())){continue;}
  rows.sort_by(|a,b|a.order.cmp(&b.order));
  let Some(first)=rows.first()else{continue;};
  let frozen=mapping(&first.source,&first.target,&first.permutation);
  // Contradictory verified roles remain retained in the source ledger;
  // no majority vote or response-driven choice can qualify this route.
  if rows.iter().any(|r|!exact_replay(&frozen,r)){continue;}
  let mut admitted:Vec<Observation>=vec![];
  for row in rows{if admitted.iter().all(|prior|independent(prior,&row)){admitted.push(row);}}
  if admitted.len()<3{continue;}
  let heldout=admitted.split_off(2);
  if heldout.iter().any(|row|!exact_replay(&frozen,row)){continue;}
  qualified.push(Qualified{map:frozen,concept,fit:admitted,heldout});
 }
 Ok(qualified)
}
