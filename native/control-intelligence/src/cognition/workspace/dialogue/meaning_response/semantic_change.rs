//! Derive a lossless structural difference from actual owner/source
//! transitions. The delta is an explanation of what changed, not a new
//! proposition, an inferred correspondence, or a claim that the old fact
//! is now false. Exact prior and replacement surfaces are separately scoped.
use super::*;

fn field(path:&[Value],before:&Value,after:&Value)->Value{json!({"actualOriginalSemanticPath":path,"actualPriorValue":before,"actualReplacementValue":after,"actualPriorValuePresent":true,"actualReplacementValuePresent":true})}
pub(super) fn differences(before:&Atom,after:&Atom,memory:u64,work:&mut u64,c:&AtomicBool)->Result<Option<Value>,String>{
 let prior=json!(before);let replacement=json!(after);let mut pending=vec![(Vec::<Value>::new(),&prior,&replacement)];let mut changed=Vec::<Value>::new();let mut unchanged=Vec::<Value>::new();let mut extent=0u64;
 while let Some((path,a,b))=pending.pop(){if c.load(Ordering::Acquire){return Err("E_CANCELLED: native semantic difference".into());}if *work==0{return Ok(None);}*work-=1;
  let mut emitted=Vec::new();if a==b{emitted.push((true,json!({"actualOriginalSemanticPath":path,"actualUnchangedValue":a})));}else{match(a,b){
   (Value::Object(x),Value::Object(y))=>{let keys=x.keys().chain(y.keys()).collect::<BTreeSet<_>>();for key in keys.into_iter().rev(){let mut p=path.clone();p.push(json!(key));match(x.get(key),y.get(key)){(Some(a),Some(b))=>pending.push((p,a,b)),(a,b)=>emitted.push((false,json!({"actualOriginalSemanticPath":p,"actualPriorValue":a,"actualReplacementValue":b,"actualPriorValuePresent":a.is_some(),"actualReplacementValuePresent":b.is_some()})))};}},
   (Value::Array(x),Value::Array(y))if x.len()==y.len()=>{for i in(0..x.len()).rev(){let mut p=path.clone();p.push(json!(i));pending.push((p,&x[i],&y[i]));}},
   // A changing sequence is one exact sequence difference. Inventing
   // element alignment based on positional proximity would misreport it.
   _=>emitted.push((false,field(&path,a,b))),
  }}
  for(same,row)in emitted{extent=extent.saturating_add(crate::cognition::workspace::serialized_extent(&row)?.saturating_mul(8));if extent>memory/8{return Ok(None);}if same{unchanged.push(row);}else{changed.push(row);}}
 }
 Ok(Some(json!({"actualOriginalPriorProposition":before,"actualOriginalReplacementProposition":after,"actualExactStructuralDifferences":changed,"actualUnchangedSemanticSubstructures":unchanged,"actualPolarityChanged":before.negative!=after.negative,"actualPredicateIdentityChanged":before.predicate!=after.predicate,"actualArgumentArityChanged":before.arguments.len()!=after.arguments.len(),"actualCompleteStructuralDelta":true,"actualNoSemanticEquivalenceInferredFromShape":true,"priorPropositionNotAssertedAsCurrent":true})))
}
fn atoms_from(value:&Value)->Option<Vec<Atom>>{let rows=value.as_array()?;let mut result=Vec::new();for row in rows{let atom=decode::<Atom>(row,"actual original source change").ok()?;atom.validate(true).ok()?;if !result.contains(&atom){result.push(atom);}}Some(result)}
/// Only an independently established source transition may pair prior
/// and new atoms. Multi-clause corrections cannot be paired by order or
/// lexical similarity. Preserve any original source target that lacks a
/// complete mapping as an explicitly separate unresolved attribution.
pub(super) fn transitions(receipt:&Value,prior:&[Value],replacements:&[Atom])->Vec<Value>{
 let originals=prior.iter().filter_map(|r|decode::<Atom>(r,"actual previous source meaning").ok()).collect::<Vec<_>>();let mut rows=Vec::new();let mut assigned=BTreeSet::<String>::new();
 for (field,kind) in [("actualExactSourceLocalRevisions","exact-source-utterance-local"),("atomicCorrectionTargets","actual-atomic-source-target"),("changes","actual-retained-source-revision")]{for row in receipt[field].as_array().into_iter().flatten(){let Ok(old)=decode::<Atom>(&row["priorAtom"],"actual original corrected proposition")else{continue;};if !originals.contains(&old){continue;}let mut next=atoms_from(&row["replacementAtoms"]).unwrap_or_else(||decode::<Atom>(&row["replacementAtom"],"actual source replacement proposition").ok().into_iter().collect());next.retain(|a|replacements.contains(a));if next.is_empty(){continue;}let key=json!([old,next]).to_string();if assigned.insert(key){rows.push(json!({"actualPriorAtom":old,"actualReplacementAtoms":next,"actualOriginalTransitionReceipt":row,"actualTransitionScope":kind,"actualSourcePairingEstablished":true}));}}}
 // A complete single-target receipt explicitly owns the entire revised
 // replacement set, apart from independently declared additions.
 if rows.is_empty()&&originals.len()==1&&(receipt["priorAtom"]==json!(originals[0])||receipt["historicalOwnerCorrection"]==true&&receipt["priorAtoms"].as_array().is_some_and(|r|r.len()==1)){
  let next=replacements.iter().filter(|a|!receipt["actualIndependentNewAssertionAtoms"].as_array().is_some_and(|r|r.contains(&json!(a)))).collect::<Vec<_>>();if !next.is_empty(){rows.push(json!({"actualPriorAtom":originals[0],"actualReplacementAtoms":next,"actualOriginalTransitionReceiptDigest":digest("control.source-revision-transition",receipt).ok(),"actualTransitionScope":"explicit-single-original-target","actualSourcePairingEstablished":true}));}
 }
 rows
}
fn punctuation(s:&Interaction,text:&str)->String{let mut text=text.trim().to_owned();if !text.is_empty()&&!text.ends_with(['.','!','?','。','！','？']){text.push(if s.language=="ja"{'。'}else{'.'});}text}
pub(in crate::cognition::workspace::dialogue) fn source_surface(s:&Interaction,a:&Atom,cache:&mut surface_cache::Cache,grant:&Value,c:&AtomicBool)->Result<Value,String>{
 if let Some(native)=cache.native(s,a,c)?{if native["text"].as_str().is_some_and(|v|!v.trim().is_empty()){return Ok(native);}}
 // The ordinary proof-description path retains actual typed roles,
 // original source lexemes, nested constraints and modality. A structural
 // source rendering must remain explicitly attributed, not grammatically
 // certified or a newly asserted fact.
 let mut local=grant.clone();local["work"]=json!(0);local["memoryBytes"]=json!(0);
 let desc=super::super::proof_discourse_program::describe_semantic_scope(s,a,false,&local,c)?;if desc["text"].as_str().is_some_and(|v|!v.trim().is_empty()){return Ok(desc);}
 Ok(json!({"text":surface_cache::structural(s,a),"actualSourceAttributedSurfaceNotGeneratedGrammar":true,"actualOriginalAtom":a,"newWorldFactAsserted":false}))
}
fn previous_intro(lang:&str)->&'static str{match lang{"fr"=>"Précédemment, votre déclaration était :","de"=>"Zuvor lautete deine Aussage:","ja"=>"以前の発言の内容：",_=>"Previously, your statement was:"}}
fn replacement_intro(lang:&str)->&'static str{match lang{"fr"=>"Vous l’avez rectifiée ainsi :","de"=>"Du hast sie so berichtigt:","ja"=>"訂正後の内容：",_=>"You've corrected it to:"}}
fn unresolved_intro(lang:&str)->&'static str{match lang{"fr"=>"Le lien précis entre toutes les anciennes et nouvelles propositions n’est pas encore établi.","de"=>"Die genaue Zuordnung aller früheren und neuen Aussagen ist noch nicht geklärt.","ja"=>"以前の命題と新しい命題の対応は、まだすべて確定していません。",_=>"The exact correspondence between all previous and new propositions is not established yet."}}
fn distinct_change_intro(lang:&str,changes:&Value)->Option<&'static str>{
 let rows=changes["actualExactStructuralDifferences"].as_array()?;if rows.len()!=1{return None;}let path=rows[0]["actualOriginalSemanticPath"].as_array()?;let part=path.first()?.as_str()?;
 match (lang,part){
 ("fr","negative")=>Some("C’est la négation de la relation qui a changé."),("de","negative")=>Some("Geändert wurde die Verneinung der Beziehung."),("ja","negative")=>Some("変化したのは関係の肯定・否定です。"),(_,"negative")=>Some("The correction changes the polarity of the relationship."),
 ("fr","predicate")=>Some("C’est la relation elle-même qui a changé."),("de","predicate")=>Some("Geändert wurde die Beziehung selbst."),("ja","predicate")=>Some("変化したのは関係そのものです。"),(_,"predicate")=>Some("The correction changes the relationship itself."),
 _=>None}
}
/// Compose correction explanation from actual source-bound pairs. The
/// incumbent exact replacement descriptions are reused; a grammatical
/// gap in one surface cannot discard the remaining original correction.
pub(in crate::cognition::workspace::dialogue) fn render(s:&Interaction,receipt:&Value,prior:&[Value],replacements:&[Atom],surfaces:&[Value],cache:&mut surface_cache::Cache,grant:&Value,c:&AtomicBool)->Result<Value,String>{
 let mut work=grant["work"].as_u64().unwrap_or(0)/4;let initial=work;let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let pairs=transitions(receipt,prior,replacements);let mut blocks=Vec::new();let mut traces=Vec::new();let mut delivered=BTreeSet::<String>::new();let mut paired_old=BTreeSet::<String>::new();
 for pair in pairs{let old=decode::<Atom>(&pair["actualPriorAtom"],"source-bound original corrected meaning")?;let next=decode::<Vec<Atom>>(&pair["actualReplacementAtoms"],"source-bound replacement meanings")?;let before=source_surface(s,&old,cache,grant,c)?;let mut block=String::new();block.push_str(previous_intro(&s.language));block.push(' ');block.push_str(&punctuation(s,before["text"].as_str().unwrap_or("")));block.push(' ');block.push_str(replacement_intro(&s.language));
  let mut replays=Vec::new();let mut delta_rows=Vec::new();for a in &next{let Some(row)=surfaces.iter().find(|r|r["actualReplacement"]==json!(a))else{continue;};let replay=&row["actualNativeSurface"];block.push(' ');block.push_str(&punctuation(s,replay["text"].as_str().unwrap_or("")));delivered.insert(a.key());replays.push(row.clone());if let Some(delta)=differences(&old,a,memory,&mut work,c)?{delta_rows.push(delta);}}
  if next.len()==1&&delta_rows.len()==1{if let Some(note)=distinct_change_intro(&s.language,&delta_rows[0]){block.push(' ');block.push_str(note);}}
  if !replays.is_empty(){paired_old.insert(old.key());blocks.push(block);traces.push(json!({"actualOriginalSourcePair":pair,"actualAttributedPriorSurface":before,"actualCurrentReplacementReplays":replays,"actualExactSemanticDeltas":delta_rows,"actualEveryCurrentSurfaceRetainsItsIndividualScope":true,"priorPropositionNotAssertedAsCurrent":true}));}
 }
 let unpaired=prior.iter().filter_map(|r|decode::<Atom>(r,"original unpaired prior").ok()).filter(|a|!paired_old.contains(&a.key())).collect::<Vec<_>>();if !unpaired.is_empty(){blocks.push(unresolved_intro(&s.language).to_owned());}
 let remaining=surfaces.iter().filter(|r|decode::<Atom>(&r["actualReplacement"],"original independently admitted addition").ok().is_some_and(|a|!delivered.contains(&a.key()))).cloned().collect::<Vec<_>>();
 Ok(json!({"actualSourceQualifiedTransitionTextBlocks":blocks,"actualExactSourceRevisionTransitions":traces,"actualUnpairedOriginalPriorPropositions":unpaired,"actualUnpairedOrIndependentReplacementSurfaces":remaining,"actualSourcePairingComplete":unpaired.is_empty(),"actualSemanticDifferenceWork":initial.saturating_sub(work),"actualOriginalStatementsNeverMergedIntoCurrentFact":true}))
}

/// Compose an independently established set of direct proof propositions
/// without borrowing another group's participants or suppressing a member.
/// The acquired discourse grammar is allowed to coordinate only the exact
/// qualifying target atoms; the source-attributed fallback remains intact.
pub(in crate::cognition::workspace::dialogue) fn proof_cohort(s:&Interaction,rows:&[Value],scope:&Value,grant:&Value,c:&AtomicBool)->Result<Value,String>{
 let mut atoms=Vec::<Atom>::new();let mut unique=BTreeSet::<String>::new();let mut surfaces=Vec::<&Value>::new();let mut text=Vec::<String>::new();let mut exact=true;
 for row in rows{let atom=decode::<Atom>(&row["actualClaimAtom"],"actual comparison cohort claim")?;let native=&row["actualNativeSurface"];let proof=&row["actualProofWitness"];if !unique.insert(atom.key()){return Err("E_INTEGRITY: duplicate source claim in exact comparison cohort".into());}let valid=s.knowledge.live_relation_beliefs(&atom.predicate,atom.arguments.len(),s.time).any(|b|b.atom==atom&&!b.epistemic.conditional()&&Some(b.id.as_str())==proof["belief"].as_str()&&json!(b.sources)==proof["sources"]);if !valid{return Err("E_CONTINUATION: original comparison proof witness changed".into());}
  exact&=native["meaning"]["atoms"]==json!([atom])&&native["actualSourceAttributedSurfaceNotGeneratedGrammar"]!=true&&(native["exactSemanticReplay"]==true||native["exactRoleAndPolarityReplay"]==true&&native["speechForcePreserved"]==true)&&!s.knowledge.live_relation_beliefs(&atom.predicate,atom.arguments.len(),s.time).any(|b|b.atom==atom.opposite());atoms.push(atom);surfaces.push(native);text.push(punctuation(s,native["text"].as_str().unwrap_or("")));
 }
 let mut replay=None;let mut spent=0u64;if exact&&rows.len()>1{
  let result=super::super::multilingual_discourse::compose_group(s,&surfaces,super::super::multilingual_discourse::Relation::All,&json!({"actualOriginalCohortScope":scope,"actualOriginalProofClaims":rows,"actualSameScopedEvidencePolarity":true,"actualNoJointBindingOrNewCausalRelation":true}),grant,c)?;spent=result.work;
  if let Some(v)=result.surface{if v["actualOriginalCanonicalClaims"]==json!(atoms)&&v["allOriginalSemanticClausesPreserved"]==true{replay=Some(v);}}
 }
 let body=replay.as_ref().and_then(|v|v["text"].as_str()).map(str::to_owned).unwrap_or_else(||text.join(if s.language=="ja"{""}else{" "}));
 Ok(json!({"text":body,"actualNativeCohortComposition":replay,"actualOriginalCohortScope":scope,"actualOriginalProofClaimRows":rows,"actualAllOriginalClaimsIndividuallyDelivered":true,"actualNativeCohortCompositionWork":spent,"actualNoInventedJointBinding":true,"newWorldFactsAsserted":false}))
}
