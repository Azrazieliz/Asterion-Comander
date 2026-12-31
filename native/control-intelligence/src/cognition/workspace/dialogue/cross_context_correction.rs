//! Multilingual explicit repair authority on actual native semantic atoms.
//! Source-trained foreign grammatical roles and independently learned role
//! mappings can change an earlier owner-attributed statement without
//! requiring it to be the immediate conversation topic. Lexical-only
//! correspondences are proposals, never silent fact replacements.
use super::*;
#[path="cross_context_correction/historical.rs"] mod historical;
#[path="cross_context_correction/nominal_alignment.rs"] mod nominal_alignment;
#[path="cross_context_correction/assignment.rs"] mod assignment;
#[path="cross_context_correction/source_occurrences.rs"] mod source_occurrences;
#[path="cross_context_correction/compound_language.rs"] mod compound_language;
#[path="cross_context_correction/pragmatic_revision.rs"] mod pragmatic_revision;
#[path="cross_context_correction/reciprocal_roles.rs"] mod reciprocal_roles;
const FIELD:&str="pendingCrossContextCorrection";
const ACQUIRE_FIELD:&str="sourceCrossContextCorrectionAcquisition";
const PLAN_SCHEMA:&str="asterion.control.source-factorized-correction-plan/1";
const SCHEMA:&str="asterion.control.cross-context-source-correction/1";
fn scope(s:&Interaction)->Value{json!(super::super::meaning_context::project_identity(s))}
fn seal(domain:&str,mut row:Value)->Result<Value,String>{row.as_object_mut().map(|m|m.remove("digest"));row["digest"]=json!(digest(domain,&row)?);Ok(row)}
fn valid(domain:&str,row:&Value)->bool{row["digest"].as_str()==seal(domain,row.clone()).ok().and_then(|v|v["digest"].as_str().map(str::to_owned)).as_deref()}
fn pending_valid(s:&Interaction,r:&Value)->bool{r["schema"]==SCHEMA&&r["projectIdentity"]==scope(s)&&r["originalSource"].as_str().is_some_and(registered_utterance)&&r["originalText"].as_str().is_some_and(|t|r["originalTextSha256"]==asterion_store::persistence::hash(t.as_bytes()))&&valid("control.pending-cross-context-owner-correction",r)}
fn marker_members(sense:&Value)->Vec<String>{sense["englishOriginalConcept"]["originalSynset"]["members"].as_array().into_iter().flatten().filter_map(Value::as_str).map(|w|w.to_lowercase().replace('_'," ")).collect()}
pub(super) fn marker(sense:&Value)->bool{marker_members(sense).iter().any(|w|matches!(w.as_str(),"correction"|"rectification"|"revision"|"actually"|"rather"|"no"|"in fact"))}
fn owner_target(f:&Fact,s:&Interaction)->bool{
 !f.epistemic.conditional()&&f.valid.contains(s.time)&&f.sources.first().is_some_and(|id|registered_utterance(id)&&owner_statement_id(id,&f.atom).is_ok_and(|hash|hash==f.id))
}
/// Disambiguate by actual atom identity, not recent conversational salience.
/// A negative correction must match the original arguments exactly; a
/// positive object correction may replace an old object only if unique.
fn targets(s:&Interaction,atom:&Atom)->Vec<Value>{
 let mut exact=vec![];let mut alternatives=vec![];
 for f in s.knowledge.bases.iter().filter(|f|owner_target(f,s)&&f.atom.predicate==atom.predicate&&f.atom.arguments.len()==atom.arguments.len()){
  if f.atom.arguments==atom.arguments{if f.atom.negative!=atom.negative{exact.push(json!({"priorFactId":f.id,"priorAtom":f.atom,"priorSources":f.sources,"replacementAtom":atom,"actualDirectOppositeSourceProposition":true}));}continue;}
  if atom.negative||f.atom.negative||atom.arguments.len()<2{continue;}
  let changed=f.atom.arguments.iter().zip(&atom.arguments).enumerate().filter(|(_, (a,b))|a!=b).map(|(i,_)|i).collect::<Vec<_>>();
  if changed.len()!=1{continue;}
  // A predicate may relate many objects or participants. A delimited
  // repair alone is not evidence that a different argument excludes all
  // earlier statements. The owner can select this exact prior source, or
  // an independently explicit contrast clause can license its replacement.
  alternatives.push(json!({"priorFactId":f.id,"priorAtom":f.atom,"priorSources":f.sources,"replacementAtom":atom,"actualChangedArgumentRole":changed[0],"actualDifferentRoleReplacementRequiresOwnerSelection":true,"sourceLexicalMapping":{"actualDistinctRelationRoleValuesNotNecessarilyExclusive":true,"requiresOwnerConfirmation":true,"originalForeignAtom":atom}}));
 }
 if exact.is_empty(){alternatives}else{exact}
}
fn mapping_roots(v:&Value)->BTreeSet<String>{
 let mut out=BTreeSet::new();for row in v.as_array().into_iter().flatten(){for key in ["fitSources","heldoutSources","actualOriginalLexicalOriginSources"]{out.extend(row[key].as_array().into_iter().flatten().filter_map(Value::as_str).filter(|id|registered_utterance(id)).map(str::to_owned));}}
 out
}
fn label(v:&Value)->String{if let Some(text)=v["actualNativeCorrectionChoiceLabel"].as_str(){return text.to_owned();}if let Some(batch)=v["batchTargets"].as_array(){return batch.iter().map(label).collect::<Vec<_>>().join("; ");}let render=|a:&Value|format!("{}{}({})",if a["negative"]==true{"not "}else{""},a["predicate"].as_str().unwrap_or("?"),a["arguments"].as_array().into_iter().flatten().map(|v|v.as_str().unwrap_or("?")).collect::<Vec<_>>().join(", "));format!("{} → {}",render(&v["priorAtom"]),render(&v["replacementAtom"]))}
/// A correction may traverse only independently owner-qualified exact
/// role equivalence, not a read-only correction-derived or ambiguous
/// lexical proposal. The original source's temporal/conditional scope
/// and exact role identities are part of the proof.
fn exact_correction_role_path(s:&Interaction,original:&Atom,target:&Atom,path:&Value)->bool{
 let Some(edges)=path.as_array().filter(|v|!v.is_empty())else{return false;};
 if edges.iter().any(|edge|{let map=&edge["mapping"];let from=map["sourcePredicate"].as_str().is_some_and(|p|p.starts_with("ja:unmarked:"));let to=map["targetPredicate"].as_str().is_some_and(|p|p.starts_with("ja:unmarked:"));edge["actualOwnerConfirmedCorrectionTransferEvidence"].is_object()||from!=to||(from||to)&&map["polarityFlip"]==true}){return false;}
 if !role_equivalence_learning::qualified_mapping_path_live(s,original,target,path){return false;}
 if edges.iter().any(|edge|edge["actualRequiredSourceConcept"].is_string()||edge["actualRequiredTargetConcept"].is_string()){
  let Some(sense)=edges[0]["actualSourceSenseConstraint"].as_str()else{return false;};
  return role_equivalence_learning::frontier_mapping_live(s,original,target,sense,path).unwrap_or(false);
 }
 true
}
/// Pin the complete reachable explicit role catalog, including unresolved
/// variants and contrary evidence. A subsequent unrelated role family
/// does not invalidate this correction, but a newly relevant competing
/// source meaning does. Store only digests, not duplicated inventories.
pub(super) fn reachable_owner_role_catalog_pin(s:&Interaction,original:&Atom)->Result<String,String>{
 let mut frontier=std::collections::VecDeque::from([json!([original.predicate,original.arguments.len()]).to_string()]);
 let mut visited=BTreeMap::<String,String>::new();
 while let Some(key)=frontier.pop_front(){
  if visited.contains_key(&key){continue;}let family=&s.discourse["roleEquivalenceLearning"]["entries"][&key];
  visited.insert(key,digest("control.exact-correction-role-family",family)?);
  for entry in family["variants"].as_object().into_iter().flat_map(|m|m.values()){
   if let(Some(target),Some(arity))=(entry["mapping"]["targetPredicate"].as_str(),entry["mapping"]["arity"].as_u64()){let next=json!([target,arity]).to_string();if !visited.contains_key(&next){frontier.push_back(next);}}
  }
 }
 digest("control.exact-correction-reachable-role-catalog",&json!(visited))
}
fn prior_fact_scope(s:&Interaction,row:&Value)->Option<Value>{
 let id=row["priorFactId"].as_str()?;let atom=decode::<Atom>(&row["priorAtom"],"actual original correction target scope").ok()?;
 let fact=s.knowledge.bases.iter().find(|f|f.id==id&&f.atom==atom&&owner_target(f,s)&&json!(f.sources)==row["priorSources"])?;
 Some(json!(fact.valid))
}
fn equivalent_target(s:&Interaction,original:&Atom,row:&Value)->bool{
 let(Ok(prior),Ok(replacement))=(decode::<Atom>(&row["priorAtom"],"correction equivalent prior"),decode::<Atom>(&row["replacementAtom"],"correction equivalent replacement"))else{return false;};
 if prior.opposite()!=replacement||prior_fact_scope(s,row).is_none()||row["actualUnresolvedSourceRoleClosureAmbiguity"]==true{return false;}
 if &replacement==original{return row["actualDirectOppositeSourceProposition"]==true&&row["sourceLexicalMapping"].is_null()&&row["mappingPath"].is_null();}
 row["actualCorrectionMappedOriginalAtom"]==json!(original)&&row["sourceDisjointValidated"]==true&&row["actualExplicitCorrectionRoleClosureComplete"]==true&&exact_correction_role_path(s,original,&replacement,&row["mappingPath"])
}
fn still_valid(s:&Interaction,row:&Value)->bool{
 if let Some(group)=row["actualEquivalentOwnerPropositionTargets"].as_array(){
  if group.is_empty()||!group.iter().all(|r|still_valid(s,r)){return false;}
  let Some(validity)=prior_fact_scope(s,&group[0])else{return false;};
  if group.iter().any(|r|prior_fact_scope(s,r).as_ref()!=Some(&validity)){return false;}
  if let Some(proof)=row["actualIndependentlyQualifiedCorrectionEquivalenceGroup"].as_object(){
   let Ok(original)=decode::<Atom>(&proof["actualOriginalCorrectionSemanticAtom"],"source correction equivalence original")else{return false;};
   return proof["actualCommonOriginalValidityScope"]==validity&&group.iter().all(|r|equivalent_target(s,&original,r))&&proof["actualOriginalTargetFactIds"]==json!(group.iter().filter_map(|r|r["priorFactId"].as_str()).collect::<BTreeSet<_>>());
  }
  return group.iter().all(|r|r["priorAtom"]==group[0]["priorAtom"]&&r["replacementAtom"]==group[0]["replacementAtom"]);
 }
 if let Some(batch)=row["batchTargets"].as_array(){let ids=batch.iter().filter_map(|r|r["priorFactId"].as_str()).collect::<BTreeSet<_>>();return !batch.is_empty()&&ids.len()==batch.len()&&batch.iter().all(|r|still_valid(s,r));}
 let Ok(atom)=decode::<Atom>(&row["replacementAtom"],"cross-context repair replacement")else{return false;};
 if row["actualSourceClassConceptMapping"]==true{let revision=&row["sourceLexicalMapping"]["actualOriginalConceptIdentityEvidence"]["interlingualSourcePackRevision"];if control_language_structure::interlingual_bank::status().ok().is_none_or(|v|v["revision"]!=*revision){return false;}}
 let Ok(prior)=decode::<Atom>(&row["priorAtom"],"actual original correction target")else{return false;};
 if prior_fact_scope(s,row).is_none(){return false;}
 if row["actualPriorFactValidity"].is_object()&&prior_fact_scope(s,row).as_ref()!=Some(&row["actualPriorFactValidity"]){return false;}
 if let Some(pin)=row["actualCorrectionRoleClosureCatalogPin"].as_str(){
  let Ok(original)=decode::<Atom>(&row["actualCorrectionClosureOriginalAtom"],"actual original complete correction role closure")else{return false;};
  if reachable_owner_role_catalog_pin(s,&original).ok().as_deref()!=Some(pin){return false;}
 }
 if row["mappingPath"].as_array().is_some_and(|v|!v.is_empty()){
  let Some(start)=row.get("actualCorrectionMappedOriginalAtom").or_else(||row["mappingPath"].get(0).and_then(|v|v.get("inputAtom")))else{return false;};
  let Ok(original)=decode::<Atom>(start,"original source correction mapped role")else{return false;};
  if !exact_correction_role_path(s,&original,&atom,&row["mappingPath"]){return false;}
 }
 if row["actualScopedDiscourseReplacement"].is_object(){let scope=&row["actualScopedDiscourseReplacement"];let Some(groups)=scope["actualPersistentEarlierOwnerPropositionGroups"].as_array().filter(|v|!v.is_empty()).or_else(||scope["actualImmediatelyPrecedingOwnerPropositionGroups"].as_array().filter(|v|!v.is_empty()))else{return false;};let roots=scope["actualIndependentlySelectedOriginalSourceRoots"].as_array().map(Vec::as_slice).unwrap_or(&[]);
  if roots.is_empty()||scope["actualOriginalPriorOwnerFactId"]!=row["priorFactId"]||scope["actualSourceScopedStatementReplacement"]!=true||!groups.iter().all(|g|super::super::meaning_context::proposition_group_available(s,g)&&g["actualOriginalSource"].as_str().is_some_and(|root|roots.iter().any(|r|r==root))&&g["actualGroundedPropositions"].as_array().is_some_and(|v|v.iter().any(|p|p["atom"]==row["priorAtom"]))){return false;}
  if scope["actualOlderSourceStatementNotResumedByRecencyAlone"]==true{
   let refs=&scope["actualExactCurrentSourceReferenceWitnesses"];if refs.as_array().is_none_or(Vec::is_empty)||!referent_context::correction_references_live(s,&json!({"multilingualDiscourseReferences":refs})){return false;}
  }
 }
 prior.opposite()==atom||prior.predicate==atom.predicate&&!prior.negative&&!atom.negative&&prior.arguments.len()==atom.arguments.len()&&prior.arguments.len()>1&&prior.arguments.iter().zip(&atom.arguments).filter(|(x,y)|x!=y).count()==1
}
pub(super) fn revalidate_committing_target(s:&Interaction,row:&Value)->bool{still_valid(s,row)}
pub(super) fn revalidate_committing_program(s:&Interaction,program:&Value,rows:&[Value])->bool{assignment::commit_program_live(s,program,rows)}
fn choose(s:&mut Interaction,record:&Value,row:&Value,confirmed:bool)->Result<bool,String>{
 if !referent_context::correction_references_live(s,&record["foreignMeaning"])||!still_valid(s,row){reject(s,"correction-target-changed",json!({"earlierFactPreserved":true}));return Ok(true);}
 let original=record["originalSource"].as_str().ok_or("E_CORRECTION: missing source")?;
 if !registered_utterance(original){return Err("E_CORRECTION: not an attributed repair".into());}
 let mut roots=mapping_roots(&row["mappingPath"]);roots.insert(original.to_owned());roots.extend(role_discourse::roots(&record["foreignMeaning"]));roots.extend(multilingual_references::roots(&record["foreignMeaning"]));roots.extend(row["contextualExactRepair"]["referenceSources"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));if row["actualScopedDiscourseReplacement"].is_object(){roots.extend(row["priorSources"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));}
 let mut meaning=record["foreignMeaning"].clone();
 if let Some(batch)=row["batchTargets"].as_array(){
  let independent=row["actualIndependentAssertionAtoms"].as_array().cloned().unwrap_or_default();
  let mut seen=BTreeSet::new();meaning["atoms"]=json!(batch.iter().map(|r|r["replacementAtom"].clone()).chain(independent.iter().cloned()).filter(|v|seen.insert(v.to_string())).collect::<Vec<_>>());meaning["supersedesFacts"]=json!(batch);
  let program=&row["actualAtomicSourceProgram"];
  if program.is_object(){
   if program["actualOriginalSource"]!=original||program["actualOriginalSourceAtoms"]!=record["foreignMeaning"]["atoms"]||program["actualOriginalCorrectionClauseOccurrences"]!=record["foreignMeaning"]["actualOriginalCorrectionClauseOccurrences"]||program["actualOriginalCorrectionTargets"]!=json!(batch)||program["actualOriginalIndependentAssertionAtoms"]!=json!(independent)||!revalidate_committing_program(s,program,batch){return Err("E_INTEGRITY: exact original atomic correction source program".into());}
   meaning["actualCorrectionSourceProgramDigest"]=json!(digest("control.source-correction-atomic-program",program)?);
  }else if !independent.is_empty(){return Err("E_INTEGRITY: independent correction assertion scope".into());}
  if !independent.is_empty(){meaning["actualJointCorrectionAndAssertion"]=json!({"actualAllOriginalSourceClausesCovered":true,"actualAtomicRevisionScope":true,"actualOriginalCorrectionTargets":batch,"actualOriginalIndependentAssertionAtoms":independent});}
  for r in batch{roots.extend(mapping_roots(&r["mappingPath"]));roots.extend(r["contextualExactRepair"]["referenceSources"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));if r["actualScopedDiscourseReplacement"].is_object(){roots.extend(r["priorSources"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));}}
 }
 else{meaning["atoms"]=json!([row["replacementAtom"]]);meaning["supersedesFact"]=row["priorFactId"].clone();}
 meaning["crossContextCorrection"]=json!({"schema":SCHEMA,"originalText":record["originalText"],"originalSource":original,"language":record["language"],"originalMeaning":record["foreignMeaning"],"originalMarkerEvidence":record["markerEvidence"],"originalClauseSpan":record["clauseSpan"],"target":row,"actualAtomicSourceProgram":row["actualAtomicSourceProgram"],"ownerConfirmedReading":confirmed,"targetRevalidated":true,"referenceSources":roots,"priorWorldFactReplacedOnly":true,"externalEffectsAuthorized":false});
 meaning["clarifiedBy"]=json!({"kind":"cross-context-owner-repair","source":original,"referenceSources":roots});
 s.discourse.as_object_mut().map(|d|{d.remove(FIELD);d.remove(ACQUIRE_FIELD);});s.language=record["language"].as_str().unwrap_or("en").to_owned();
 s.meaning=meaning;s.interpretations=json!([{"meaning":s.meaning,"originalUtteranceSource":original,"acceptedRepairSource":s.source}]);s.pending=None;s.phase="interpret".into();s.blocker=Value::Null;
 experience(s,"language.cross-context-owner-correction",1,Some(true),Value::Null);Ok(true)
}
fn offer(s:&mut Interaction,mut record:Value,mut rows:Vec<Value>,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{
 if !s.discourse.is_object(){s.discourse=json!({});}let language=record["language"].as_str().unwrap_or("en").to_owned();let old=std::mem::replace(&mut s.language,language.clone());let prepared=(||{let mut budget=usize::try_from(grant["work"].as_u64().unwrap_or(0)/64).unwrap_or(usize::MAX);for row in &mut rows{let targets=row["batchTargets"].as_array().cloned().unwrap_or_else(||vec![row.clone()]);if targets.len().saturating_mul(2)>budget{continue;}let mut parts=vec![];for target in targets{let (Ok(a),Ok(b))=(decode::<Atom>(&target["priorAtom"],"original correction choice"),decode::<Atom>(&target["replacementAtom"],"replacement correction choice"))else{continue;};budget=budget.saturating_sub(2);let realize=|atom:&Atom|if language=="en"{realize_scoped_leaf(s,&json!(atom),grant,cancel)}else{surface_graph::realize_multilingual(s,atom,grant,cancel).map(|v|v.and_then(|r|r["text"].as_str().map(str::to_owned)))};if let (Some(a),Some(b))=(realize(&a)?,realize(&b)?){parts.push(match language.as_str(){"fr"=>format!("Remplacer : {a} Par : {b}"),"de"=>format!("Ersetzen: {a} Durch: {b}"),"ja"=>format!("訂正前：{a} 訂正後：{b}"),_=>format!("Replace: {a} With: {b}")});}}let count=row["batchTargets"].as_array().map(Vec::len).unwrap_or(1);if parts.len()==count{row["actualNativeCorrectionChoiceLabel"]=json!(parts.join(" "));}}Ok::<_,String>(())})();s.language=old;prepared?;
 let labels=rows.iter().map(label).collect::<Vec<_>>();record["choices"]=json!(rows);record["projectIdentity"]=scope(s);record["originalTextSha256"]=json!(asterion_store::persistence::hash(record["originalText"].as_str().unwrap_or("").as_bytes()));s.discourse[FIELD]=seal("control.pending-cross-context-owner-correction",record)?;let intro=match language.as_str(){"fr"=>"Quelle déclaration précédente corrigez-vous ?","de"=>"Welche frühere Aussage korrigierst du?","ja"=>"どの以前の記述を訂正しますか？",_=>"Which earlier statement are you correcting?"};
 s.responses.push(json!({"text":format!("{intro}\n{}",labels.iter().enumerate().map(|(i,l)|format!("{}. {l}",i+1)).collect::<Vec<_>>().join("\n")),"state":"clarification"}));s.language=language;
 reject(s,"cross-context-correction-selection",json!({"options":labels,"earlierFactsPreserved":true}));Ok(true)
}
fn read_marker(s:&Interaction,grant:&Value,cancel:&AtomicBool)->Result<Option<Value>,String>{
 let selection=automatic_language::candidates(s,grant)?;let mut languages=selection.languages.clone();
 if matches!(s.language.as_str(),"en"|"auto")&&!languages.iter().any(|v|v=="en"){languages.push("en".into());}languages.sort();languages.dedup();
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);if memory/4<control_language_structure::lexical_knowledge::minimum_verification_memory()?{return Ok(None);}
 let mut markers=vec![];
 for language in languages.iter().filter(|v|matches!(v.as_str(),"en"|"fr"|"de"|"ja")){if let Some(row)=factorized_marker(s,language,grant,cancel)?{markers.push((language.clone(),row));}}
 // The whole utterance's language can belong mainly to its content.
 // If no original marker was acquired, independently consider its
 // explicit prefix instead of treating the complete source as monolingual.
 if markers.is_empty(){let raw=s.text.trim_start();if let Some(delimiter)=raw.find([',',':','、','：']){let prefix=raw[..delimiter].trim();if !prefix.is_empty(){
  let (local,_)=compound_language::candidates(prefix,memory,&[])?;for language in local.into_iter().filter(|v|!languages.contains(v)){if let Some(row)=factorized_marker(s,&language,grant,cancel)?{markers.push((language,row));}}
 }}}
 if markers.is_empty(){return Ok(None);}
 let marker_languages=markers.iter().map(|(l,_)|l.clone()).collect::<Vec<_>>();let original_markers=markers.iter().map(|(language,row)|json!({"actualOriginalMarkerLanguage":language,"actualOriginalMarkerEvidence":row})).collect::<Vec<_>>();
 let mut marker=markers[0].1.clone();if markers.iter().any(|(_,row)|row["originalMarkerSpan"]!=marker["originalMarkerSpan"]||row["originalDelimitedScopeStart"]!=marker["originalDelimitedScopeStart"]){return Ok(None);}
 let Some(start)=marker["originalDelimitedScopeStart"].as_u64().and_then(|v|usize::try_from(v).ok())else{return Ok(None);};let Some(remainder)=s.text.get(start..)else{return Ok(None);};let clause=remainder.trim();if clause.is_empty()||clause.ends_with(['?','？']){return Ok(None);}let at=start+remainder.find(clause).unwrap_or_default();
 let acquisition=compound_language::acquire(s,clause,&marker_languages,grant,cancel)?;
 let language=marker_languages.iter().find(|v|v.as_str()==s.language.as_str()).cloned().or_else(||selection.evidence["bestCandidate"].as_str().filter(|l|marker_languages.iter().any(|v|v.as_str()==*l)).map(str::to_owned)).unwrap_or_else(||marker_languages[0].clone());
 marker["actualIndependentOriginalRepairMarkerLanguageEvidence"]=json!(original_markers);marker["actualOriginalMarkerLanguageNotAllSubordinateLanguages"]=json!(true);marker["sourceSenseIsNotRoleEquivalence"]=json!(true);
 let row=&acquisition["actualCompleteOriginalCorrectionReading"];if row.is_object(){marker["sourceClauseRoleReceipt"]=row["sourceEvidence"].clone();let witnesses=row["sourceEvidence"]["originalIndependentCorrectionClauses"].as_array().into_iter().flatten().map(|r|r["sourceReading"]["sourceEvidence"]["actualIndependentOriginalClauseLanguageEvidence"].clone()).collect::<Vec<_>>();marker["actualOriginalCorrectionClauseLanguageWitnesses"]=json!(witnesses);if let Some(first)=witnesses.first(){marker["languageEvidence"]=first.clone();}}
 Ok(Some(json!({"schema":SCHEMA,"originalSource":s.source,"originalText":s.text,"language":language,"foreignMeaning":row["meaning"],"markerEvidence":marker,"clauseSpan":[at,at+clause.len()],"actualOriginalCorrectionClauseLanguagePortfolio":acquisition})))
}
// Cross-lingual nominal identity is a source-backed *proposal*: lexical
// class overlap is not equality between real individuals. Restrict candidates
// to the actual roles of a prior owner statement, including exact polarity.
pub(super) fn nominal_equivalence(language:&str,foreign:&str,canonical:&str,inter:&mut control_language_structure::interlingual_bank::Bank,english:&mut control_language_structure::lexical_knowledge::Bank,cancel:&AtomicBool)->Result<Option<Value>,String>{nominal_alignment::project(language,foreign,canonical,inter,english,cancel)}
pub(super) fn nominal_equivalence_between(source_language:&str,target_language:&str,source:&str,target:&str,inter:&mut control_language_structure::interlingual_bank::Bank,english:&mut control_language_structure::lexical_knowledge::Bank,cancel:&AtomicBool)->Result<Option<Value>,String>{nominal_alignment::project_between(source_language,target_language,source,target,inter,english,cancel)}
pub(super) fn nominal_equivalence_between_measured(source_language:&str,target_language:&str,source:&str,target:&str,inter:&mut control_language_structure::interlingual_bank::Bank,english:&mut control_language_structure::lexical_knowledge::Bank,work:&mut u64,cancel:&AtomicBool)->Result<Option<Value>,String>{nominal_alignment::project_between_measured(source_language,target_language,source,target,inter,english,work,cancel)}
pub(super) fn exact_nominal_alignment_receipt_live(receipt:&Value,source:&str,target:&str,source_language:&str,target_language:&str)->bool{nominal_alignment::replay_exact_nominal(receipt,source,target,source_language,target_language)}
pub(super) fn qualify_original_role_occurrence_bijection(edges:&[Vec<usize>],memory:u64,c:&AtomicBool)->Result<Option<Vec<usize>>,String>{nominal_alignment::qualify_original_role_bijection(edges,memory,c)}
fn independent_parallel_roles(language:&str,lemma:&str,target:&str,memory:u64)->Result<Option<Value>,String>{
 let source=match control_language_structure::parallel_argument_runtime::lookup(language,lemma,target,memory){Ok(Some(v))=>v,Ok(None)=>return Ok(None),Err(e)if e.starts_with("E_RESOURCE")=>return Ok(None),Err(e)=>return Err(e)};
 let mut documents=BTreeSet::new();let mut examples=vec![];
 for row in source["actualSourceExamples"]["shownEvents"].as_array().into_iter().flatten(){
  let Some(doc)=row["document"].as_str()else{continue;};let has=|role:&str|row["roles"].as_array().into_iter().flatten().any(|r|r["sourceRole"]==role&&r["targetRole"]==role&&(r["independentAnchor"].is_object()||r["independentIdentityWitness"].is_object()));
  if has("nsubj")&&has("obj")&&documents.insert(doc.to_owned()){examples.push(row.clone());}
 }
 if documents.len()<2{return Ok(None);}Ok(Some(json!({"independentActualParallelExamples":examples,"distinctOriginalDocuments":documents,"sameRoleAlignmentObservedAcrossIndependentSourceDocuments":true,"universalMeaningEquivalenceNotEstablished":true})))
}
fn nominal_head_agreement(v:&Value)->bool{
 if v["exactSourceLabel"]==true||v["uniqueComponentRoleAlignment"]==true{return true;}if v["actualSourceHeadsAligned"].is_boolean(){return v["actualSourceHeadsAligned"]==true;}let last=|key:&str|v[key].as_str().unwrap_or("").split_whitespace().last().unwrap_or("").to_lowercase();
 let a=last("foreign");let b=last("canonical");let matches=|word:&str,form:&str|word==form||word.strip_suffix('s')==Some(form);
 let mut ids=BTreeSet::new();for row in v["actualOriginalLexicalOverlap"].as_array().into_iter().flatten(){let x=row["foreignSourceWord"].as_str().unwrap_or("");let y=row["canonicalSourceWord"].as_str().unwrap_or("");if matches(&a,x)&&matches(&b,y){if let Some(id)=row["originalSharedIli"]["englishSourceSynset"].as_str(){ids.insert(id);}}}
 ids.len()==1
}
fn cross_nominal_proposals(s:&Interaction,original:&Atom,grant:&Value,cancel:&AtomicBool)->Result<Vec<Value>,String>{
 let Some((language,lemma))=original.predicate.split_once(':').filter(|(l,w)|matches!(*l,"fr"|"de")&&!w.contains(':'))else{return Ok(vec![]);};let [a,b]=original.arguments.as_slice()else{return Ok(vec![]);};let(Some(a),Some(b))=(a.as_str(),b.as_str())else{return Ok(vec![]);};
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);if memory/4<control_language_structure::lexical_knowledge::minimum_verification_memory()?{return Err("E_RESOURCE: native correction source role lexical bank".into());}
 let mut inter=control_language_structure::interlingual_bank::Bank::new(memory/2);let mut english=control_language_structure::lexical_knowledge::Bank::new(memory/4);let senses=inter.english_senses(language,lemma,Some("VERB"),cancel)?;
 let mut out=vec![];
 let mut work=grant["work"].as_u64().unwrap_or(0);let mut nominal_cache=BTreeMap::<(String,String),Option<Value>>::new();let mut predicate_cache=BTreeMap::<String,Vec<Value>>::new();
 for fact in s.knowledge.bases.iter().filter(|f|owner_target(f,s)&&f.atom.negative!=original.negative&&f.atom.arguments.len()==2){
  if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: correction target role scan".into());}if work==0{return Err("E_RESOURCE: correction target role candidates remain".into());}work-=1;
  let [x,y]=fact.atom.arguments.as_slice()else{continue;};let(Some(x),Some(y))=(x.as_str(),y.as_str())else{continue;};
  let predicates=if let Some(v)=predicate_cache.get(&fact.atom.predicate){v.clone()}else{let mut v=vec![];for sense in &senses{if let Some(role)=super::interlingual_dialogue::english_role_witness(&mut english,&fact.atom.predicate,sense["englishSourceSynset"].as_str().unwrap_or(""),cancel)?{v.push(json!({"originalForeignSense":sense,"canonicalRoleWitness":role}));}}predicate_cache.insert(fact.atom.predicate.clone(),v.clone());v};
  if predicates.is_empty(){continue;}
  let mut nominal=|u:&str,v:&str|->Result<Option<Value>,String>{let key=(u.to_owned(),v.to_owned());if let Some(w)=nominal_cache.get(&key){return Ok(w.clone());}let w=nominal_equivalence(language,u,v,&mut inter,&mut english,cancel)?;nominal_cache.insert(key,w.clone());Ok(w)};
  let Some(subject)=nominal(a,x)?else{continue;};let Some(object)=nominal(b,y)?else{continue;};
  let independent=if nominal_head_agreement(&subject)&&nominal_head_agreement(&object){independent_parallel_roles(language,lemma,&fact.atom.predicate,memory/4)?}else{None};
  let qualified=independent.is_some();
  let replacement=fact.atom.opposite();out.push(json!({"priorFactId":fact.id,"priorAtom":fact.atom,"priorSources":fact.sources,"replacementAtom":replacement,"sourceLexicalMapping":{"originalForeignAtom":original,"predicateWitnesses":predicates,"nominalRoleWitnesses":[subject,object],"actualIndependentParallelRoleEvidence":independent,"independentRoleMappingEstablishedForCorrectionProposal":qualified,"universalIdentityNotAsserted":true,"requiresOwnerConfirmation":!qualified},"sourceDisjointValidated":qualified}));
 }
 Ok(out)
}
fn lexical_proposals(s:&Interaction,original:&Atom,grant:&Value,cancel:&AtomicBool)->Result<Vec<Value>,String>{
 let Some((language,lemma))=original.predicate.split_once(':').filter(|(l,w)|matches!(*l,"fr"|"de")&&!w.contains(':'))else{return Ok(vec![]);};
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let min=control_language_structure::lexical_knowledge::minimum_verification_memory()?;if memory/4<min{return Err("E_RESOURCE: native correction source lexical alternatives".into());}
 let mut bank=control_language_structure::interlingual_bank::Bank::new(memory/2);let mut english=control_language_structure::lexical_knowledge::Bank::new(memory/4);
 let senses=bank.english_senses(language,lemma,Some("VERB"),cancel)?;let mut candidates=BTreeMap::new();
 let mut work=grant["work"].as_u64().unwrap_or(0);for sense in &senses{
  let synset=sense["englishSourceSynset"].as_str().unwrap_or_default();
  for member in marker_members(sense){
   if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: correction lexical alternatives".into());}if work==0{return Err("E_RESOURCE: correction lexical alternatives remain".into());}work-=1;
   let atom=Atom{predicate:member,arguments:original.arguments.clone(),negative:original.negative};
   let rows=targets(s,&atom);if rows.is_empty(){continue;}
   let Some(role)=super::interlingual_dialogue::english_role_witness(&mut english,&atom.predicate,synset,cancel)?else{continue;};
   for mut row in rows{
    row["sourceLexicalMapping"]=json!({"originalForeignAtom":original,"originalSense":sense,"targetNativeRoleWitness":role,"independentRoleMappingEstablished":false,"requiresOwnerConfirmation":true});
    row["sourceDisjointValidated"]=json!(false);candidates.entry(json!([row["priorFactId"],row["replacementAtom"]]).to_string()).or_insert(row);
   }
  }
 }
 Ok(candidates.into_values().collect())
}
/// Class/property correction is a concept-identity question, not ordinary
/// object replacement. Shared original ILI identity must be complete before
/// an automatic cross-language opposing statement can revise a prior fact.
pub(super) fn class_concept_mapping(original:&Atom,prior:&Atom,grant:&Value,c:&AtomicBool)->Result<Option<Value>,String>{
 if original.predicate!="be"||prior.predicate!="be"||original.arguments.len()!=2||prior.arguments.len()!=2||original.arguments[0]!=prior.arguments[0]||original.negative==prior.negative{return Ok(None);}
 let (Some(a),Some(b))=(original.arguments[1].as_str(),prior.arguments[1].as_str())else{return Ok(None);};
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);if memory/4<control_language_structure::lexical_knowledge::minimum_verification_memory()?{return Err("E_RESOURCE: original correction class/property concept evidence".into());}
 let mut english=control_language_structure::lexical_knowledge::Bank::new(memory/4);
 let mut label=|v:&str|->Result<Option<(String,String,bool)>,String>{if let Some((l,w))=interlingual_class::source_concept(v){return Ok(Some((l,w,v.contains(":property:"))));}
  if !v.contains(':')&&v.split_whitespace().count()==1&&!english.original_candidates(v,"a",c)?.is_empty(){return Ok(Some(("en".into(),v.into(),true)));}Ok(None)};
 let(Some((al,av,ap)),Some((bl,bv,bp)))=(label(a)?,label(b)?)else{return Ok(None);};if ap!=bp||al==bl&&av==bv{return Ok(None);}let property=ap;
 let mut bank=control_language_structure::interlingual_bank::Bank::new(memory/2);
 let proof=if property{bank.exact_property_identity(&al,&av,&bl,&bv,c)?}else{bank.noun_entailment(&al,&av,&bl,&bv,1,1,c)?};
 let(source,target)=if property{(&proof["sourceOriginalPropertySenses"],&proof["targetOriginalPropertySenses"])}else{(&proof["sourceMappedNounSenses"],&proof["targetMappedNounSenses"])};
 let ids=|v:&Value|v.as_array().into_iter().flatten().filter_map(|r|r["englishSourceSynset"].as_str().map(str::to_owned)).collect::<BTreeSet<_>>();
 let a_ids=ids(source);let b_ids=ids(target);let common=a_ids.intersection(&b_ids).cloned().collect::<BTreeSet<_>>();if common.is_empty(){return Ok(None);}
 let exact=if property{proof["exactSameOriginalPropertyIdentity"]==true}else{proof["exactSharedConceptIdentityFastPath"]==true&&proof["allOriginalSourceSensesCovered"]==true&&proof["targetOriginalSenseMappingComplete"]==true};
 Ok(Some(json!({"actualOriginalForeignAtom":original,"actualOriginalPriorAtom":prior,"actualOriginalCommonConceptIdentities":common,"actualCompleteExactSourceConceptIdentity":exact,"actualOriginalConceptIdentityEvidence":proof,"actualNoClassAncestryAsIdentity":true,"requiresOwnerConfirmation":!exact,"worldFactsAsserted":false})))
}
fn class_targets(s:&Interaction,original:&Atom,grant:&Value,c:&AtomicBool)->Result<Vec<Value>,String>{
 let direct=targets(s,original);let mut exact=direct.iter().filter(|r|decode::<Atom>(&r["priorAtom"],"source class correction prior").ok().is_some_and(|p|p.opposite()==*original)).cloned().collect::<Vec<_>>();let mut conditional=vec![];let mut mappings=BTreeMap::<String,Option<Value>>::new();let mut work=grant["work"].as_u64().unwrap_or(0);
 for fact in s.knowledge.bases.iter().filter(|f|owner_target(f,s)&&f.atom.predicate=="be"&&f.atom.arguments.first()==original.arguments.first()&&f.atom.negative!=original.negative&&f.atom.arguments!=original.arguments){
  if c.load(Ordering::Acquire){return Err("E_CANCELLED: source class correction concepts".into());}let key=fact.atom.arguments[1].to_string();
  if !mappings.contains_key(&key){if work==0{return Err("E_RESOURCE: current correction class alternatives remain".into());}work-=1;mappings.insert(key.clone(),class_concept_mapping(original,&fact.atom,grant,c)?);}
  let Some(mapping)=mappings[&key].clone()else{continue;};let qualified=mapping["actualCompleteExactSourceConceptIdentity"]==true;
  let row=json!({"priorFactId":fact.id,"priorAtom":fact.atom,"priorSources":fact.sources,"replacementAtom":fact.atom.opposite(),"sourceLexicalMapping":mapping,"actualSourceClassConceptMapping":true,"sourceDisjointValidated":qualified});
  if qualified{exact.push(row);}else{conditional.push(row);}
 }
 if !exact.is_empty(){return Ok(exact);}if !conditional.is_empty(){return Ok(conditional);}Ok(direct)
}
fn candidate_targets_from_projection(s:&Interaction,original:&Atom,projection:&Value,grant:&Value,cancel:&AtomicBool)->Result<Vec<Value>,String>{
 if original.predicate=="be"{return class_targets(s,original,grant,cancel);}
 if projection["state"]!="complete"||projection["actualCompleteSourceRoleStates"]!=true{return Err("E_RESOURCE: original correction role closure not complete".into());}
 let mut variants=BTreeMap::<String,BTreeSet<String>>::from([(original.predicate.clone(),BTreeSet::from([original.key()]))]);
 let mut qualified=vec![];
 for candidate in projection["candidates"].as_array().into_iter().flatten(){
  if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: correction role closure candidates".into());}
  let Ok(atom)=decode::<Atom>(&candidate["atom"],"validated correction mapping")else{continue;};
  if candidate["sourceDisjointValidated"]!=true||!exact_correction_role_path(s,original,&atom,&candidate["mappingPath"]){continue;}
  variants.entry(atom.predicate.clone()).or_default().insert(atom.key());qualified.push((atom,candidate));
 }
 // Competing role permutations/polarities for the same native relation
 // are unresolved source readings, not interchangeable translations.
 // Never select a mapping because only one of its meanings has old facts.
 let ambiguity=variants.values().any(|values|values.len()>1);
 let catalog_pin=reachable_owner_role_catalog_pin(s,original)?;
 let mut rows=targets(s,original);
 for (atom,candidate) in qualified{
  for mut row in targets(s,&atom){
   row["mappingPath"]=candidate["mappingPath"].clone();row["sourceDisjointValidated"]=json!(true);row["actualCorrectionMappedOriginalAtom"]=json!(original);row["actualExplicitCorrectionRoleClosureComplete"]=json!(true);
   if ambiguity{row["actualUnresolvedSourceRoleClosureAmbiguity"]=json!(true);}
   rows.push(row);
  }
 }
 if rows.iter().any(|row|opposing(row)&&automatic(row)){rows.retain(opposing);}
 for row in &mut rows{if let Some(scope)=prior_fact_scope(s,row){row["actualPriorFactValidity"]=scope;}row["actualCorrectionRoleClosureCatalogPin"]=json!(catalog_pin);row["actualCorrectionClosureOriginalAtom"]=json!(original);}
 let mut seen=BTreeSet::new();rows.retain(|v|seen.insert(json!([v["priorFactId"],v["replacementAtom"]]).to_string()));
 if rows.iter().any(automatic){return Ok(rows);}
 let mut proposals=rows;proposals.extend(lexical_proposals(s,original,grant,cancel)?);proposals.extend(cross_nominal_proposals(s,original,grant,cancel)?);proposals.extend(reciprocal_roles::local(s,original,grant,cancel)?);
 for row in &mut proposals{if let Some(scope)=prior_fact_scope(s,row){row["actualPriorFactValidity"]=scope;}row["actualCorrectionRoleClosureCatalogPin"]=json!(catalog_pin);row["actualCorrectionClosureOriginalAtom"]=json!(original);}
 let mut seen=BTreeSet::new();proposals.retain(|v|seen.insert(json!([v["priorFactId"],v["replacementAtom"]]).to_string()));Ok(proposals)
}
fn candidate_targets(s:&Interaction,original:&Atom,grant:&Value,cancel:&AtomicBool)->Result<Vec<Value>,String>{
 if original.predicate=="be"{return class_targets(s,original,grant,cancel);}
 let mut cursor=Value::Null;let projection=role_equivalence_learning::contextual_projection(s,original,&s.language,&mut cursor,grant,cancel)?;
 if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: source correction role projection".into());}
 candidate_targets_from_projection(s,original,&projection,grant,cancel)
}
// Lexical sense ambiguity need not imply referent ambiguity. A delimited
// owner repair can resolve one exact earlier conversational proposition by
// triangulating independent original role evidence, the actual currently
// retained answer binding, and (where asserted) additive alternatives.
// This admits only a local correction, not a learned universal translation.
fn head_overlap(v:&Value)->bool{
 if v["exactSourceLabel"]==true||v["fullLexicalComponentCoverage"]==true{return true;}if v["actualSourceHeadsAligned"].is_boolean(){return v["actualSourceHeadsAligned"]==true;}let last=|key:&str|v[key].as_str().unwrap_or("").split_whitespace().last().unwrap_or("").to_lowercase();
 let a=last("foreign");let b=last("canonical");let matches=|word:&str,form:&str|word==form||word.strip_suffix('s')==Some(form);
 !a.is_empty()&&!b.is_empty()&&v["actualOriginalLexicalOverlap"].as_array().into_iter().flatten().any(|r|matches(&a,r["foreignSourceWord"].as_str().unwrap_or(""))&&matches(&b,r["canonicalSourceWord"].as_str().unwrap_or(""))&&r["originalSharedIli"]["exactSharedOriginalIli"]==true)
}
fn contextual_exact_repair(s:&Interaction,record:&Value,row:&Value,grant:&Value,cancel:&AtomicBool)->Result<Option<Value>,String>{
 let mapping=&row["sourceLexicalMapping"];if !mapping.is_object()||record["markerEvidence"]["delimitedRepairMarker"]!=true&&record["markerEvidence"]["actualSourceMarkerGrammaticalBoundary"]!=true||record["foreignMeaning"]["foreignRoleShape"]["completeSourceCoverage"]!=true{return Ok(None);}
 let prior=decode::<Atom>(&row["priorAtom"],"actual local repair target")?;let replacement=decode::<Atom>(&row["replacementAtom"],"actual local repair replacement")?;
 if replacement!=prior.opposite()||prior.arguments.len()!=2||!still_valid(s,row)||s.knowledge.query(&prior,s.time)?["status"]!="supported"{return Ok(None);}
 let foreign=decode::<Atom>(&mapping["originalForeignAtom"],"original independently understood repair")?;
 if foreign.arguments.len()!=2||foreign.negative!=replacement.negative{return Ok(None);}
 let role_rows=mapping["nominalRoleWitnesses"].as_array().cloned().unwrap_or_default();
 if role_rows.len()!=2||!role_rows.iter().all(|r|r["exactSourceLabel"]==true||r["fullLexicalComponentCoverage"]==true&&r["uniqueComponentRoleAlignment"]==true)||mapping["predicateWitnesses"].as_array().is_none_or(Vec::is_empty){return Ok(None);}
 // Both exact prior role positions must have independently admitted source
 // witnesses; a prior atom alone and a dictionary overlap do not suffice.
 let mut roles=vec![];
 for (index,role) in ["subject","object"].iter().enumerate(){
  let match_row=s.discourse["sourceRoleDiscourse"].as_array().into_iter().flatten().find(|r|r["participant"]["role"].as_str()==Some(*role)&&r["participant"]["entity"]==prior.arguments[index]&&r["actualSourceRoleWitnesses"].as_array().into_iter().flatten().any(|w|w["factId"]==row["priorFactId"]&&w["atom"]==row["priorAtom"]&&w["sources"]==row["priorSources"]));
  let Some(w)=match_row else{return Ok(None);};roles.push(w.clone());
 }
 let prior_roots=row["priorSources"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect::<BTreeSet<_>>();
 // The live exact owner fact was revalidated above. Restore historical
 // binding evidence only from the authenticated graph at the original
 // question span, even after unrelated changes to the knowledge revision.
 let purposes=discourse_purpose::retained_exact_correction_purposes(s,&prior,&prior_roots);
 let additive=record["foreignMeaning"]["sourceAdditiveScope"]["actualSourceMarkers"].as_array().is_some_and(|r|!r.is_empty());
 let alternatives=s.knowledge.bases.iter().filter(|f|owner_target(f,s)&&f.atom.predicate==prior.predicate&&f.atom.negative==replacement.negative&&f.atom.arguments.len()==2&&f.atom.arguments[0]==prior.arguments[0]&&f.atom.arguments[1]!=prior.arguments[1]).filter(|f|s.knowledge.query(&f.atom,s.time).ok().is_some_and(|q|q["status"]=="supported")).map(|f|json!({"fact":f.id,"atom":f.atom,"sources":f.sources})).collect::<Vec<_>>();
 if additive&&alternatives.is_empty(){return Ok(None);}
 // Explicit additive repair can also be anchored by an independently
 // established positive sibling in the same original source statement,
 // even when a later unrelated topic has displaced the prior question.
 let same_original_contrast=additive&&alternatives.iter().any(|a|a["sources"].as_array().into_iter().flatten().filter_map(Value::as_str).any(|r|prior_roots.contains(r)));
 let full_component_alignment=role_rows.iter().all(|r|r["exactSourceLabel"]==true||r["uniqueComponentRoleAlignment"]==true);if purposes.is_empty()&&!same_original_contrast&&!full_component_alignment{return Ok(None);}
 // Search actual current role candidates, including already positive facts.
 // Multiple different referents matching the same foreign nominal remain
 // ambiguous even if only one of them supplies an opposing proposition.
 let Some((language,_))=foreign.predicate.split_once(':')else{return Ok(None);};
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let mut inter=control_language_structure::interlingual_bank::Bank::new(memory/2);let mut english=control_language_structure::lexical_knowledge::Bank::new(memory/4);
 let relevant=s.knowledge.bases.iter().filter(|f|owner_target(f,s)&&f.atom.predicate==prior.predicate&&f.atom.arguments.len()==2).collect::<Vec<_>>();
 let mut work=grant["work"].as_u64().unwrap_or(0);
 let mut alignments=BTreeSet::new();let mut role_memo=BTreeMap::<(String,String),Option<Value>>::new();
 for f in relevant{if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: contextual correction role scan".into());}if work==0{return Err("E_RESOURCE: contextual correction role competitors remain".into());}work-=1;
  let mut matches=true;for i in 0..2{let(Some(a),Some(b))=(foreign.arguments[i].as_str(),f.atom.arguments[i].as_str())else{matches=false;break;};let key=(a.to_owned(),b.to_owned());if !role_memo.contains_key(&key){role_memo.insert(key.clone(),nominal_equivalence(language,a,b,&mut inter,&mut english,cancel)?);}if !role_memo[&key].as_ref().is_some_and(head_overlap){matches=false;break;}}
  if matches{alignments.insert(json!(f.atom.arguments).to_string());}
 }
 if alignments.len()!=1||!alignments.contains(&json!(prior.arguments).to_string()){return Ok(None);}
 let mut roots=BTreeSet::new();roots.extend(row["priorSources"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));
 for p in &purposes{roots.extend(p["meaningRoots"].as_array().into_iter().flatten().filter_map(Value::as_str).filter(|r|registered_utterance(r)).map(str::to_owned));}
 for a in &alternatives{roots.extend(a["sources"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));}
 Ok(Some(json!({"localExactPriorProposition":prior,"localReplacement":replacement,"actualOriginalRoleWitnesses":roles,"actualPreviouslyVerifiedPurposeBindings":purposes,"sameOriginalSourceContrast":same_original_contrast,"allOriginalNominalComponentsUniquelyAligned":full_component_alignment,"actualAdditiveAlternativeFacts":alternatives,"originalAdditiveMarkerPresent":additive,"onlyOneRetainedReferentTuple":true,"lexicalSenseAlternativesDoNotChangeLocalTarget":true,"referenceSources":roots,"universalRoleEquivalenceNotLearned":true,"ownerRepairAuthorityFromOriginalUtterance":true})))
}
fn scoped_role_replacement(s:&Interaction,record:&Value,row:&Value)->Result<Option<Value>,String>{
 if row["actualDifferentRoleReplacementRequiresOwnerSelection"]!=true||record["markerEvidence"]["actualExplicitCorrectionConcept"]!=true||!discourse_purpose::repair_purposes(s).is_empty(){return Ok(None);}
 let prior=decode::<Atom>(&row["priorAtom"],"source scoped earlier role proposition")?;let replacement=decode::<Atom>(&row["replacementAtom"],"source scoped replacement role proposition")?;
 let original=decode::<Atom>(&row["sourceLexicalMapping"]["originalForeignAtom"],"actual original current replacement role")?;
 if original!=replacement&&row["sourceDisjointValidated"]!=true{return Ok(None);}if prior.predicate!=replacement.predicate||prior.negative||replacement.negative||prior.arguments.len()!=replacement.arguments.len(){return Ok(None);}
 let changed=prior.arguments.iter().zip(&replacement.arguments).enumerate().filter(|(_, (a,b))|a!=b).map(|(i,_)|i).collect::<Vec<_>>();if changed.len()!=1{return Ok(None);}
 let order=super::super::meaning_context::source_order(s);let latest=order.iter().find(|source|*source!=&s.source).map(String::as_str).or_else(||s.discourse["source"].as_str());
 let prior_roots=row["priorSources"].as_array().into_iter().flatten().filter_map(Value::as_str).filter(|r|registered_utterance(r)).collect::<BTreeSet<_>>();
 let immediate=latest.is_some_and(|r|prior_roots.contains(r));
 // An older exact owner assertion can be the target only when the current
 // original correction independently resolves a role to that actual
 // proposition occurrence. A shared noun or an older matching answer is
 // insufficient; the current reference receipt must still replay.
 let mut references=vec![];let mut selected_roots=BTreeSet::<String>::new();
 if immediate{if let Some(source)=latest{selected_roots.insert(source.into());}}else{
  if !referent_context::correction_references_live(s,&record["foreignMeaning"]){return Ok(None);}
  for r in record["foreignMeaning"]["multilingualDiscourseReferences"].as_array().into_iter().flatten(){let evidence=&r["evidence"];let Some(source)=evidence["utteranceSource"].as_str().filter(|v|prior_roots.contains(v))else{continue;};
   if r["participantDeixis"]==true||r["actualSourceOccurrenceIdentity"].as_str().is_none()||evidence["actualOwnerConfirmedDescriptionReference"]!=true&&r["actualAutomaticReferenceQualified"]!=true&&evidence["actualAutomaticReferenceQualified"]!=true{continue;}
   if !prior.arguments.iter().enumerate().any(|(i,a)|i!=changed[0]&&a==&r["entity"]&&a==&replacement.arguments[i]){continue;}
   if !evidence["mentionWitnesses"].as_array().into_iter().flatten().any(|w|w["atom"]==row["priorAtom"]&&w["sources"]==row["priorSources"]){continue;}
   selected_roots.insert(source.into());references.push(r.clone());
  }
  if selected_roots.len()!=1||references.is_empty(){return Ok(None);}
 }
 let groups=super::super::meaning_context::proposition_groups(s).into_iter().filter(|g|g["actualOriginalAct"]=="assert"&&g["actualOriginalSource"].as_str().is_some_and(|source|selected_roots.contains(source))&&g["actualGroundedPropositions"].as_array().is_some_and(|rows|rows.iter().any(|r|r["atom"]==json!(prior)&&r["sourceRoots"].as_array().is_some_and(|sources|sources.iter().any(|source|source.as_str().is_some_and(|v|selected_roots.contains(v))))))).collect::<Vec<_>>();
 // The original owner assertion and repair operator establish which
 // actual statement is meant, not exclusion of all other role values.
 if groups.is_empty()||!still_valid(s,row){return Ok(None);}
 Ok(Some(json!({"actualExplicitCurrentSourceRepairOperator":record["markerEvidence"],"actualImmediatelyPrecedingOwnerPropositionGroups":if immediate{groups.clone()}else{vec![]},"actualPersistentEarlierOwnerPropositionGroups":groups,"actualExactCurrentSourceReferenceWitnesses":references,"actualIndependentlySelectedOriginalSourceRoots":selected_roots,"actualOlderSourceStatementNotResumedByRecencyAlone":!immediate,"actualExactChangedRoleOccurrence":changed[0],"actualUnchangedArgumentOccurrences":(0..prior.arguments.len()).filter(|i|*i!=changed[0]).collect::<Vec<_>>(),"actualOriginalPriorOwnerFactId":row["priorFactId"],"actualSourceScopedStatementReplacement":true,"worldRelationFunctionalNotAssumed":true,"unrelatedFactsPreserved":true})))
}
fn automatic(r:&Value)->bool{
 if r["actualUnresolvedSourceRoleClosureAmbiguity"]==true||r["actualUnresolvedSameLabelRoleMappingRequiresOwnerChoice"]==true{return false;}
 if r["actualScopedDiscourseReplacement"]["actualSourceScopedStatementReplacement"]==true{return true;}if r["actualDifferentRoleReplacementRequiresOwnerSelection"]==true{return false;}
 let opposing=decode::<Atom>(&r["priorAtom"],"actual repair prior").ok().zip(decode::<Atom>(&r["replacementAtom"],"actual repair replacement").ok()).is_some_and(|(a,b)|a.opposite()==b);
 let local_explicit=r["actualSourceLocalCorrection"]==true&&r["sourceDisjointValidated"]==true&&r["sourceLexicalMapping"].is_null()&&decode::<Atom>(&r["priorAtom"],"local source prior").ok().zip(decode::<Atom>(&r["replacementAtom"],"local source replacement").ok()).is_some_and(|(a,b)|a.predicate==b.predicate&&!a.negative&&!b.negative&&a.arguments.len()==b.arguments.len()&&a.arguments.iter().zip(&b.arguments).filter(|(x,y)|x!=y).count()==1);
 local_explicit||opposing&&(r["sourceLexicalMapping"].is_null()||r["sourceDisjointValidated"]==true||r["contextualExactRepair"].is_object()||r["actualDirectOppositeSourceProposition"]==true&&r["sourceLexicalMapping"].is_null())
}
fn plan_record(s:&Interaction,record:&Value,atoms:&[Atom])->Result<Value,String>{
 let mut body=json!({"schema":PLAN_SCHEMA,"originalSource":s.source,"originalSourceTextOffset":s.source_text_origin_offset,"originalTextSha256":asterion_store::persistence::hash(s.text.as_bytes()),"projectIdentity":scope(s),"knowledgeRevision":s.knowledge.revision,"record":record,"originalAtoms":atoms,"domains":[],"nextClause":0,"selections":{},"ownerConfirmedClauses":[],"historyConsidered":false,"worldFactsChanged":false,"externalEffectsAuthorized":false});
 body["digest"]=json!(digest("control.source-correction-acquisition",&body)?);Ok(body)
}
fn save_plan(s:&mut Interaction,body:&Value)->Result<(),String>{s.discourse[ACQUIRE_FIELD]=seal("control.source-correction-acquisition",body.clone())?;Ok(())}
fn opposing(row:&Value)->bool{decode::<Atom>(&row["priorAtom"],"source repair prior").ok().zip(decode::<Atom>(&row["replacementAtom"],"source repair replacement").ok()).is_some_and(|(a,b)|a.opposite()==b)}
/// A fully read correction may retain a proposition that the owner
/// already established. Do not force this sibling to invent a distinct
/// prior correction target. The witness is exact, live, nonconditional
/// and owner-attributed; a conflicting or merely similar atom is not a
/// reaffirmation and cannot authorize a different source's revision.
fn unchanged_assertion(s:&Interaction,atom:&Atom)->Option<Value>{
 let opposite=atom.opposite();let mut matches=Vec::new();
 for f in s.knowledge.bases.iter().filter(|f|owner_target(f,s)&&f.sources.iter().all(|root|root!=&s.source)){
  if f.atom==opposite{return None;}if f.atom==*atom{matches.push(json!({"actualPriorFactId":f.id,"actualPriorFactSources":f.sources,"actualPriorAtom":f.atom,"actualPriorValidity":f.valid}));}
 }
 matches.sort_by_key(|r|r["actualPriorFactId"].as_str().unwrap_or("").to_owned());
 if matches.is_empty(){return None;}
 Some(json!({"actualExactCurrentOwnerRestatement":true,"actualOriginalRestatedAtom":atom,"actualAllExactLivePriorStatements":matches,"actualPriorFactNotRetracted":true,"actualNoDifferentPropositionInferred":true}))
}
fn unchanged_assertion_live(s:&Interaction,domain:&Value)->bool{
 let Ok(atom)=decode::<Atom>(&domain["originalAtom"],"unchanged original assertion")else{return false;};
 unchanged_assertion(s,&atom).as_ref()==Some(&domain["actualOriginalUnchangedAssertion"])
}
fn independent_only(s:&mut Interaction,record:&Value,plan:&Value)->Result<bool,String>{
 let Some(rows)=plan["domains"].as_array()else{return Err("E_STATE: source independent correction clauses".into());};
 if rows.is_empty()||rows.iter().any(|d|d["independentAssertion"]!=true||d["actualOwnerConfirmedIndependentAssertion"]!=true&&!unchanged_assertion_live(s,d)){return Ok(false);}
 let source=record["originalSource"].as_str().filter(|v|registered_utterance(v)).ok_or("E_SCOPE: original owner correction source")?;
 let roots=BTreeSet::from([source.to_owned(),s.source.clone()]);let mut meaning=record["foreignMeaning"].clone();
 let owner_selected=rows.iter().any(|d|d["actualOwnerConfirmedIndependentAssertion"]==true);
 meaning["actualPragmaticRepairNoRetraction"]=json!({"actualOriginalOwnerRepairSource":source,"actualOriginalOwnerRepairText":record["originalText"],"actualExplicitOwnerSelectedIndependentAssertions":owner_selected,"actualQualifiedUnchangedAssertions":rows.iter().filter(|d|d["actualOriginalUnchangedAssertion"].is_object()).map(|d|&d["actualOriginalUnchangedAssertion"]).collect::<Vec<_>>(),"actualOriginalAllSourceClauses":rows,"actualPriorFactsPreserved":true,"externalEffectsAuthorized":false});
 if owner_selected{meaning["clarifiedBy"]=json!({"kind":"owner-selected-independent-repair-statement","source":source,"referenceSources":roots,"ownerSelectionSource":s.source});}
 s.meaning=meaning;s.interpretations=json!([{"meaning":s.meaning,"actualOwnerConfirmedOriginalSourceAssertionScope":owner_selected,"actualExactReaffirmedOriginalSourceScope":!owner_selected,"externalEffectsAuthorized":false}]);s.discourse.as_object_mut().map(|d|{d.remove(ACQUIRE_FIELD);d.remove(FIELD);});s.phase="interpret".into();s.pending=None;s.blocker=Value::Null;s.language=record["language"].as_str().unwrap_or("en").into();Ok(true)
}
/// Renewable computational work is not a request for the owner to choose
/// between candidates whose global feasibility has not yet been searched.
/// Retain the complete original clause factors and exact owner selections.
fn suspend_joint_assignment(s:&mut Interaction,mut plan:Value,work:u64,memory:u64)->Result<bool,String>{
 plan["actualJointAssignmentMinimumWork"]=json!(work);plan["actualJointAssignmentMinimumMemory"]=json!(memory);
 if plan["originalSource"]!=s.source{
  let owner_selected=plan["ownerConfirmedClauses"].as_array().is_some_and(|v|!v.is_empty())||plan["domains"].as_array().into_iter().flatten().any(|d|d["actualOwnerConfirmedIndependentAssertion"]==true);
  if !owner_selected||!registered_utterance(&s.source){return Err("E_AUTHORITY: renewed source correction has no exact owner selection".into());}
  plan["actualResolutionInvocation"]=json!({"source":s.source,"textSha256":asterion_store::persistence::hash(s.text.as_bytes()),"sourceOffset":s.source_text_origin_offset,"projectIdentity":scope(s),"knowledgeRevision":s.knowledge.revision,"originalRepairSource":plan["originalSource"],"originalRepairTextSha256":plan["originalTextSha256"],"ownerSelectionPreserved":true});
 }
 save_plan(s,&plan)?;s.discourse.as_object_mut().map(|d|d.remove(FIELD));s.phase="cross-context-correction-resolve".into();s.pending=None;s.blocker=json!({"kind":if memory>0{"memory"}else{"renewable-work-grant"},"minimumWork":work,"minimumMemoryBytes":memory,"actualOriginalJointClauseFactorsRetained":true,"actualConstraintSearchNotOwnerAmbiguity":true,"earlierFactsPreserved":true});Ok(true)
}
fn resolution_invocation_live(s:&Interaction,plan:&Value)->bool{
 if plan["originalSource"]==s.source&&plan["originalSourceTextOffset"].as_u64()==Some(s.source_text_origin_offset)&&plan["originalTextSha256"]==asterion_store::persistence::hash(s.text.as_bytes()){return true;}
 let invocation=&plan["actualResolutionInvocation"];let record=&plan["record"];let owner_selected=plan["ownerConfirmedClauses"].as_array().is_some_and(|v|!v.is_empty())||plan["domains"].as_array().into_iter().flatten().any(|d|d["actualOwnerConfirmedIndependentAssertion"]==true);
 owner_selected&&registered_utterance(&s.source)&&invocation["ownerSelectionPreserved"]==true&&invocation["source"]==s.source&&invocation["textSha256"]==asterion_store::persistence::hash(s.text.as_bytes())&&invocation["sourceOffset"].as_u64()==Some(s.source_text_origin_offset)&&invocation["projectIdentity"]==scope(s)&&invocation["knowledgeRevision"]==s.knowledge.revision&&invocation["originalRepairSource"]==plan["originalSource"]&&invocation["originalRepairTextSha256"]==plan["originalTextSha256"]&&record["originalSource"]==plan["originalSource"]&&record["originalText"].as_str().is_some_and(|text|plan["originalTextSha256"]==asterion_store::persistence::hash(text.as_bytes()))
}
fn finish_plan(s:&mut Interaction,mut plan:Value,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{
 let floor=plan["actualJointAssignmentMinimumWork"].as_u64().unwrap_or(0);let memory_floor=plan["actualJointAssignmentMinimumMemory"].as_u64().unwrap_or(0);let supplied=grant["work"].as_u64().unwrap_or(0);let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);
 if supplied<floor||memory<memory_floor{return suspend_joint_assignment(s,plan,floor,memory_floor);}plan.as_object_mut().map(|m|{m.remove("actualJointAssignmentMinimumWork");m.remove("actualJointAssignmentMinimumMemory");});
 let record=plan["record"].clone();let atoms=decode::<Vec<Atom>>(&plan["originalAtoms"],"original independently understood correction clauses")?;
 if plan["domains"].as_array().into_iter().flatten().any(|d|d["actualOriginalUnchangedAssertion"].is_object()&&!unchanged_assertion_live(s,d)){return Err("E_REVISION: original reaffirmed owner statement changed before correction".into());}
 let has_exact=plan["domains"].as_array().is_some_and(|d|d.iter().any(|d|d["candidates"].as_array().is_some_and(|v|v.iter().any(opposing))));
 let all_exact=plan["domains"].as_array().is_some_and(|d|!d.is_empty()&&d.iter().all(|d|d["actualOriginalUnchangedAssertion"].is_object()||d["candidates"].as_array().is_some_and(|v|v.iter().any(opposing))));
 if !all_exact&&plan["historyConsidered"]!=true{
  if historical::begin(s,&record,&atoms,grant,cancel)?{s.discourse.as_object_mut().map(|d|d.remove(ACQUIRE_FIELD));return Ok(true);}plan["historyConsidered"]=json!(true);
 }
 // Complete original assertion siblings survive a correction. If one
 // source clause explicitly contradicts an earlier proposition, another
 // independent clause that asserts a new relationship need not pretend
 // to replace an unrelated prior fact. A candidate for the same prior
 // relation is not retracted twice.
 if has_exact&&atoms.len()>1{
  let opposing_keys=plan["domains"].as_array().into_iter().flatten().flat_map(|d|d["candidates"].as_array().into_iter().flatten()).filter(|v|opposing(v)).flat_map(assignment::expand).map(|v|v["priorAtom"].to_string()).collect::<BTreeSet<_>>();
  if let Some(domains)=plan["domains"].as_array_mut(){for d in domains{
   let rows=d["candidates"].as_array().map(Vec::as_slice).unwrap_or(&[]);let conflict_only=!rows.is_empty()&&rows.iter().all(|r|!opposing(r)&&opposing_keys.contains(&r["priorAtom"].to_string()));
   if rows.is_empty()||conflict_only{d["independentAssertion"]=json!(true);d["actualOriginalClausePreservedAsIndependentAssertion"]=json!(true);}
  }}
 }
 let has_targets=plan["domains"].as_array().is_some_and(|v|v.iter().any(|d|d["independentAssertion"]!=true&&d["candidates"].as_array().is_some_and(|v|!v.is_empty())));
 if !has_targets{
  if independent_only(s,&record,&plan)?{return Ok(true);}
  s.discourse.as_object_mut().map(|d|d.remove(ACQUIRE_FIELD));
  if pragmatic_revision::full_answer_repair(s,&record,&atoms,cancel)?||pragmatic_revision::begin(s,grant,cancel)?{return Ok(true);}
  if record["markerEvidence"]["actualExplicitCorrectionConcept"]==false{
   // A source discourse emphasis may introduce new explicit information.
   // Preserve the actual owner assertion, but do not claim that a prior
   // proposition has been corrected when no source target was found.
   let mut meaning=record["foreignMeaning"].clone();meaning["actualContextualRepairIntentUnestablished"]=json!({"actualOriginalSourceOperator":record["markerEvidence"],"actualExplicitCurrentOwnerAssertion":true,"actualNoPriorPropositionRetracted":true,"externalEffectsAuthorized":false});
   s.meaning=meaning;s.interpretations=json!([{"meaning":s.meaning,"actualCurrentSourceAssertionOnly":true,"externalEffectsAuthorized":false}]);s.phase="interpret".into();s.pending=None;s.blocker=Value::Null;s.language=record["language"].as_str().unwrap_or("en").into();return Ok(true);
  }
  s.responses.push(json!({"text":"I understood that you intended a correction, but could not uniquely connect it to an earlier attributed statement. I have kept the earlier information unchanged."}));
  reject(s,"cross-context-correction-target",json!({"originalSourceReading":record,"earlierFactsPreserved":true}));return Ok(true);
 }
 let Some(next)=assignment::next(s,&mut plan,grant,cancel)?else{
  s.discourse.as_object_mut().map(|d|d.remove(ACQUIRE_FIELD));reject(s,"source-correction-assignment-unresolved",json!({"actualOriginalSourceReading":record,"actualAllOriginalClauseFactors":plan["domains"],"earlierFactsPreserved":true}));return Ok(true);
 };
 s.total_work=s.total_work.saturating_add(next.work_used);
 if next.resource_incomplete&&!next.domains.is_empty(){return if next.work_used>=supplied.saturating_sub(1){suspend_joint_assignment(s,plan,supplied.saturating_mul(2).max(1),0)}else{suspend_joint_assignment(s,plan,0,memory.saturating_mul(2).max(1))};}
 if next.domains.is_empty(){
  let targets=assignment::selected_targets(&plan,&next);if targets.is_empty(){return Err("E_STATE: source correction plan has no target".into());}
  let independent=plan["domains"].as_array().into_iter().flatten().filter(|d|d["independentAssertion"]==true).map(|d|d["originalAtom"].clone()).collect::<Vec<_>>();
  let confirmed=plan["ownerConfirmedClauses"].as_array().is_some_and(|v|!v.is_empty());
  let program=json!({"actualOriginalSource":record["originalSource"],"actualOriginalTextSha256":plan["originalTextSha256"],"actualOriginalSourceAtoms":record["foreignMeaning"]["atoms"],"actualOriginalCorrectionClauseOccurrences":record["foreignMeaning"]["actualOriginalCorrectionClauseOccurrences"],"actualOriginalCorrectionSourceText":record["originalText"],"actualOriginalSourceTextOffset":plan["originalSourceTextOffset"],"actualOriginalClauseFactors":plan["domains"],"actualOriginalCorrectionTargets":targets,"actualOriginalIndependentAssertionAtoms":independent,"actualDistinctPriorTargetAssignment":plan["selections"],"allOriginalSourceClausesCovered":true,"externalEffectsAuthorized":false});
  let co_referred=plan["domains"].as_array().into_iter().flatten().any(|d|d["actualEquivalentSourceCorrectionClause"].is_object());
  let target=if targets.len()==1&&independent.is_empty()&&!co_referred{targets[0].clone()}else{json!({"batchTargets":targets,"allOriginalCorrectionClausesCovered":true,"atomicRevisionRequired":true,"actualIndependentAssertionAtoms":independent,"actualAtomicSourceProgram":program})};
  return choose(s,&record,&target,confirmed);
 }
 // Only one independent unresolved source factor is exposed at a time.
 // Qualified fixed choices are retained, and all later choices are
 // revalidated against the exact other source roles and distinct targets.
 let (&clause,choices)=next.domains.iter().min_by_key(|(i,rows)|(rows.len(),**i)).ok_or("E_STATE: correction source choice factor")?;
 let mut choices=choices.clone();if !choices.is_empty()&&choices.iter().all(|r|r["actualDifferentRoleReplacementRequiresOwnerSelection"]==true){
  let original=&plan["domains"][clause]["originalAtom"];let label=match record["language"].as_str(){Some("fr")=>"Conserver les déclarations précédentes et ajouter cette nouvelle déclaration.",Some("de")=>"Die bisherigen Aussagen behalten und diese neue Aussage hinzufügen.",Some("ja")=>"以前の記述を残し、この新しい記述を追加する。",_=>"Keep the earlier statements and record this additional statement."};
  choices.push(json!({"actualIndependentAssertionChoice":true,"originalAtom":original,"actualNativeCorrectionChoiceLabel":label}));
 }
 let mut pending=record.clone();pending["actualFactorizedCorrectionChoicePlan"]=plan;pending["actualPendingCorrectionClause"]=json!(clause);pending["actualAssignmentResourceIncomplete"]=json!(next.resource_incomplete);
 s.discourse.as_object_mut().map(|d|d.remove(ACQUIRE_FIELD));
 offer(s,pending,choices,grant,cancel)
}
pub(super) fn begin_continuation(s:&mut Interaction,grant:&Value,c:&AtomicBool)->Result<bool,String>{if super::super::meaning_context::ephemeral_elysium_context(s).is_none()&&super::scoped_predication::scoped_correction_choice_first(s,grant,c)?{return Ok(true);}pragmatic_revision::begin_continuation(s,grant,c)}
pub(super) fn admitted_continuation_pending(s:&Interaction)->bool{super::scoped_predication::scoped_choice_active(s)||super::scoped_predication::revision_active(s)||pragmatic_revision::admitted_continuation_pending(s)}
pub(super) fn advance(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<(),String>{
 if super::scoped_predication::scoped_choice_active(s){return super::scoped_predication::advance_scoped_choice(s,grant,cancel);}
 if super::scoped_predication::revision_active(s){return super::scoped_predication::advance_revision(s,grant,cancel);}
 if pragmatic_revision::advance_continuation(s,grant,cancel)?{return Ok(());}
 let mut plan=s.discourse[ACQUIRE_FIELD].clone();if plan["schema"]!=PLAN_SCHEMA||!valid("control.source-correction-acquisition",&plan)||!resolution_invocation_live(s,&plan)||plan["projectIdentity"]!=scope(s)||plan["knowledgeRevision"]!=s.knowledge.revision{return Err("E_INTEGRITY: exact ongoing correction source plan changed".into());}
 let atoms=decode::<Vec<Atom>>(&plan["originalAtoms"],"original correction source factors")?;let next=plan["nextClause"].as_u64().unwrap_or(0)as usize;
 if next>=atoms.len(){finish_plan(s,plan,grant,cancel)?;return Ok(());}
 if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: source correction plan".into());}
 let original=&atoms[next];let supplied=grant["work"].as_u64().unwrap_or(0);let mut used=0u64;
 if original.predicate!="be"&&plan["actualCurrentCorrectionRoleProjection"]["actualCompleteSourceRoleStates"]!=true{
  let mut cursor=plan["actualCurrentCorrectionRoleProjectionCursor"].clone();let language=plan["record"]["language"].as_str().unwrap_or(&s.language);
  let projection=role_equivalence_learning::contextual_projection(s,original,language,&mut cursor,grant,cancel)?;
  used=projection["workThisGrant"].as_u64().unwrap_or(0);s.total_work=s.total_work.saturating_add(used);
  if projection["state"]!="complete"{
   plan["actualCurrentCorrectionRoleProjectionCursor"]=cursor;save_plan(s,&plan)?;s.blocker=projection["blocker"].clone();return Ok(());
  }
  plan["actualCurrentCorrectionRoleProjection"]=projection;plan.as_object_mut().map(|m|m.remove("actualCurrentCorrectionRoleProjectionCursor"));
  save_plan(s,&plan)?;
  if supplied.saturating_sub(used)==0{return Ok(());}
 }
 let local_record=source_occurrences::clause_record(s,&plan,next,original)?;let record=&local_record;let mut remaining=grant.clone();remaining["work"]=json!(supplied.saturating_sub(used));
 let mut candidates=match candidate_targets_from_projection(s,original,&plan["actualCurrentCorrectionRoleProjection"],&remaining,cancel){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")=>{s.blocker=json!({"kind":"resource","detail":e,"actualPriorCorrectionClauseFactorsRetained":true,"actualNextOriginalClauseIndex":next});return Ok(());},Err(e)=>return Err(e)};
 if record["foreignMeaning"]["sourceAdditiveScope"]["actualSourceMarkers"].as_array().is_some_and(|v|!v.is_empty()){candidates.retain(opposing);}
 if candidates.len()==1&&!automatic(&candidates[0]){
  if let Some(scoped)=scoped_role_replacement(s,record,&candidates[0])?{candidates[0]["actualScopedDiscourseReplacement"]=scoped;candidates[0]["sourceLexicalMapping"]["requiresOwnerConfirmation"]=json!(false);}
  match contextual_exact_repair(s,record,&candidates[0],&remaining,cancel){Ok(Some(local))=>{candidates[0]["contextualExactRepair"]=local;candidates[0]["sourceLexicalMapping"]["requiresOwnerConfirmation"]=json!(false);candidates[0]["sourceLexicalMapping"]["contextualOnly"]=json!(true);},Ok(None)=>{},Err(e)if e.starts_with("E_RESOURCE")=>{},Err(e)=>return Err(e)}
 }
 for row in &mut candidates{if source_occurrences::unresolved_repeated_role(&plan,next,original,row){row["actualUnresolvedSameLabelRoleMappingRequiresOwnerChoice"]=json!(true);}}
 let candidates=assignment::group_exact(s,original,candidates);let work=(candidates.len()as u64).saturating_add(1).min(supplied.saturating_sub(used).max(1));
 let equivalent=assignment::equivalent_source_clause(s,plan["domains"].as_array().map(Vec::as_slice).unwrap_or(&[]),original,&candidates,&plan["actualCurrentCorrectionRoleProjection"],source_occurrences::occurrence(&plan["record"],next).unwrap_or(&Value::Null));
 let unchanged=if candidates.is_empty(){unchanged_assertion(s,original)}else{None};
 let mut domain=json!({"originalAtom":original,"actualOriginalClauseIndex":next,"candidates":candidates,"completeOriginalTargetCandidateAcquisition":true,"independentAssertion":unchanged.is_some()});
 if let Some(proof)=unchanged{domain["actualOriginalUnchangedAssertion"]=proof;}
 if let Some(occurrence)=source_occurrences::occurrence(&plan["record"],next){domain["actualOriginalCorrectionAtomOccurrence"]=occurrence.clone();}if let Some(proof)=equivalent{domain["actualEquivalentSourceCorrectionClause"]=proof;}
 plan["domains"].as_array_mut().ok_or("E_STATE: source correction clause factor array")?.push(domain);plan["nextClause"]=json!(next+1);plan.as_object_mut().map(|m|{m.remove("actualCurrentCorrectionRoleProjection");m.remove("actualCurrentCorrectionRoleProjectionCursor");});
 let extent=crate::cognition::workspace::serialized_extent(s)?.saturating_mul(8).saturating_add(serde_json::to_vec(&plan).map_err(|e|e.to_string())?.len()as u64*8);
 if extent>grant["memoryBytes"].as_u64().unwrap_or(0){s.blocker=json!({"kind":"memory","minimumMemoryBytes":extent,"actualPriorCorrectionClauseFactorsRetained":true});return Ok(());}
 save_plan(s,&plan)?;s.total_work=s.total_work.saturating_add(work);s.blocker=Value::Null;
 Ok(())
}
pub(super) fn begin(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{
 if !s.meaning.is_null(){return Ok(false);}
 if super::super::meaning_context::ephemeral_elysium_context(s).is_some(){
  if pragmatic_revision::choose_pending(s)?{return Ok(true);}
  return pragmatic_revision::begin(s,grant,cancel);
 }
 if !registered_utterance(&s.source){return Ok(false);}
 if pragmatic_revision::choose_pending(s)?{return Ok(true);}
 if let Some(record)=s.discourse.get(FIELD).cloned(){
  if pending_valid(s,&record){
   let rows=record["choices"].as_array().cloned().unwrap_or_default();let labels=rows.iter().map(|r|json!(label(r))).collect::<Vec<_>>();
   let yes=rows.len()==1&&matches!(s.text.trim().trim_end_matches(['.','!']).to_lowercase().as_str(),"yes"|"oui"|"ja"|"はい");
   if let Some(i)=if yes{Some(0)}else{select_option(&s.text,&labels)}{if let Some(row)=rows.get(i){
    if record["actualFactorizedCorrectionChoicePlan"].is_object(){
     let mut plan=record["actualFactorizedCorrectionChoicePlan"].clone();let clause=record["actualPendingCorrectionClause"].as_u64().ok_or("E_STATE: source correction pending factor")? as usize;
     if plan["knowledgeRevision"]!=s.knowledge.revision{reject(s,"correction-target-context-changed",json!({"earlierFactPreserved":true,"actualOriginalSourceCandidateUniverseRequiresRevalidation":true}));s.discourse.as_object_mut().map(|d|d.remove(FIELD));return Ok(true);}
     if row["actualIndependentAssertionChoice"]==true{if plan["domains"][clause]["originalAtom"]!=row["originalAtom"]{return Err("E_INTEGRITY: independent correction assertion choice".into());}plan["domains"][clause]["independentAssertion"]=json!(true);plan["domains"][clause]["actualOwnerConfirmedIndependentAssertion"]=json!(true);return finish_plan(s,plan,grant,cancel);}
     if !still_valid(s,row){reject(s,"correction-target-changed",json!({"earlierFactPreserved":true}));return Ok(true);}
     assignment::select(&mut plan,clause,row)?;plan["knowledgeRevision"]=json!(s.knowledge.revision);
     return finish_plan(s,plan,grant,cancel);
    }return choose(s,&record,row,true);
   }}
  }
  // An unrelated subsequent topic cannot silently approve a stale repair.
  s.discourse.as_object_mut().map(|d|d.remove(FIELD));
 }
 let Some(record)=read_marker(s,grant,cancel)?else{return pragmatic_revision::begin(s,grant,cancel);};
 if record["foreignMeaning"].is_null(){
  // Relative repairs already supported by the common discourse
  // revision route retain their behavior. A partial independent
  // clause portfolio cannot assert any of the original propositions.
  let portfolio=&record["actualOriginalCorrectionClauseLanguagePortfolio"];let clauses=portfolio["actualOriginalCorrectionClausePortfolios"].as_array().map(Vec::as_slice).unwrap_or(&[]);
  // A flat role reading is not the entirety of the shared intelligence.
  // For a single complete original clause, examine the existing richer
  // scoped semantic carrier (focus, embedded obligations, negation, time)
  // before producing a terminal clarification. Never apply only one of
  // several unresolved correction clauses or assert a repair as new fact.
  if clauses.len()==1&&s.meaning.is_null(){
   let selection=automatic_language::candidates(s,grant)?;
   if super::scoped_predication::foreign_fallback(s,&selection,grant,cancel)?{return Ok(true);}
   if selection.languages.iter().any(|l|l=="en"){
    let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);
    match control_language_structure::embedded::model(memory){
     Ok(model)=>{let graph=control_language_structure::analyze(model,&s.text,memory,cancel)?;let lattice=control_language_structure::joint_structure::analyze_hypotheses(model,&s.text,6,8,memory/4,cancel)?;
      if super::scoped_predication::admit_existing(s,model,&graph,&lattice,grant,cancel)?{return Ok(true);}
     },
     Err(err)if err.starts_with("E_RESOURCE")=>{},Err(err)=>return Err(err),
    }
   }
  }
  if clauses.is_empty(){return pragmatic_revision::begin(s,grant,cancel);}
  if clauses.len()==1&&clauses[0]["actualCompleteCompetingClauseMeanings"].as_array().is_none_or(Vec::is_empty)&&pragmatic_revision::begin(s,grant,cancel)?{return Ok(true);}
  let mut unresolved=clauses.iter().filter(|r|r["actualClauseMeaningResolved"]!=true).filter_map(|r|r["actualOriginalClauseText"].as_str()).collect::<Vec<_>>();if unresolved.is_empty(){unresolved.extend(clauses.iter().filter_map(|r|r["actualOriginalClauseText"].as_str()));}
  s.meaning=json!({"act":"source-conversation-clarification","actualOriginalCorrectionMeaningPortfolio":record,"actualWholeOriginalRevisionUnresolved":true,"worldFactsAsserted":false,"externalEffectsAuthorized":false});
  s.interpretations=json!(clauses.iter().flat_map(|clause|clause["actualCompleteCompetingClauseMeanings"].as_array().into_iter().flatten().map(move |row|json!({"meaning":row["meaning"],"actualOriginalClauseSpan":clause["actualOriginalFullSourceLocalSpan"],"actualOriginalClauseLanguage":row["sourceEvidence"]["language"],"actualUnselectedCorrectionMeaning":true,"externalEffectsAuthorized":false}))).collect::<Vec<_>>());
  s.language=record["language"].as_str().unwrap_or("en").into();
  let intro=match s.language.as_str(){"fr"=>"Je reconnais la correction, mais le sens de ces passages reste incertain :","de"=>"Ich erkenne die Korrektur, aber diese Abschnitte sind noch nicht eindeutig:","ja"=>"訂正の意図は認識しましたが、次の部分の意味を確定できません。",_=>"I recognize the correction, but these passages are not yet understood unambiguously:"};
  if !unresolved.is_empty(){s.responses.push(json!({"text":format!("{intro}\n{}",unresolved.join("\n")),"state":"clarification"}));}
  reject(s,"source-correction-original-clause-meaning-unresolved",json!({"actualOriginalCorrectionClauseLanguagePortfolio":portfolio,"actualNoPartialRevisionApplied":true,"earlierFactsPreserved":true}));return Ok(true);
 }

 let atoms=decode::<Vec<Atom>>(&record["foreignMeaning"]["atoms"],"multilingual correction source")?;if atoms.is_empty()||atoms.iter().any(|a|a.validate(true).is_err()){return Ok(false);}
 let plan=plan_record(s,&record,&atoms)?;save_plan(s,&plan)?;s.phase="cross-context-correction-resolve".into();s.blocker=Value::Null;s.pending=None;s.total_work=s.total_work.saturating_add(1);Ok(true)
}
pub(super) fn roots(s:&Interaction)->BTreeSet<String>{
 let r=&s.discourse[FIELD];let mut roots=pragmatic_revision::roots(s);roots.extend(super::scoped_predication::scoped_choice_roots(s));let active=&s.discourse[ACQUIRE_FIELD];roots.extend(active["originalSource"].as_str().map(str::to_owned));for d in active["domains"].as_array().into_iter().flatten(){for target in d["candidates"].as_array().into_iter().flatten(){roots.extend(target["priorSources"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));}}roots.extend(role_discourse::roots(&r["foreignMeaning"]));roots.extend(multilingual_references::roots(&r["foreignMeaning"]));
 if let Some(id)=r["originalSource"].as_str().filter(|v|registered_utterance(v)){roots.insert(id.to_owned());}
 for row in r["choices"].as_array().into_iter().flatten(){
  for target in row["batchTargets"].as_array().into_iter().flatten(){roots.extend(mapping_roots(&target["mappingPath"]));roots.extend(target["priorSources"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));}
  roots.extend(mapping_roots(&row["mappingPath"]));roots.extend(row["priorSources"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));
 }roots
}

pub(super) fn reviewed_historical_corrections(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<Vec<Value>,String>{historical::project_recalled(s,grant,cancel)}

/// Shared factor solver uses the same exact owner-fact identity and
/// independently qualified cross-language role mappings as ordinary repairs.
/// A lexical-only proposal remains an explicit choice, never automatic.
pub(super) fn factorized_targets(s:&Interaction,atom:&Atom,grant:&Value,c:&AtomicBool)->Result<Vec<Value>,String>{candidate_targets(s,atom,grant,c)}
pub(super) fn factorized_target_automatic(row:&Value)->bool{automatic(row)}
fn marker_evidence(language:&str,prefix:&str,memory:u64,c:&AtomicBool)->Result<Vec<Value>,String>{
 let mut evidence=vec![];
 if language=="en"{let mut bank=control_language_structure::lexical_knowledge::Bank::new(memory/4);
  static ANCHORS:std::sync::OnceLock<std::sync::Mutex<Option<BTreeSet<String>>>>=std::sync::OnceLock::new();
  let cache=ANCHORS.get_or_init(||std::sync::Mutex::new(None));let retained=cache.lock().ok().and_then(|v|v.clone());
  let anchors=if let Some(v)=retained{v}else{let mut v=BTreeSet::new();for(w,p)in[("correction","n"),("rectification","n"),("revision","n"),("actually","r"),("rather","r"),("in fact","r"),("no","r")]{v.extend(bank.original_candidates(w,p,c)?.into_keys());}if let Ok(mut row)=cache.lock(){*row=Some(v.clone());}v};
  for p in ["n","r"]{for id in bank.original_candidates(&prefix.to_lowercase(),p,c)?.into_keys().filter(|v|anchors.contains(v)){if let Some(row)=bank.original_concept(&id,c)?{evidence.push(row);}}}
 }else{let mut bank=control_language_structure::interlingual_bank::Bank::new(memory/2);evidence=bank.english_senses(language,&prefix.to_lowercase(),None,c)?.into_iter().filter(marker).collect();}
 Ok(evidence)
}
fn explicit_repair_concept(rows:&[Value])->bool{rows.iter().any(|r|r.get("originalSynset").unwrap_or(&r["englishOriginalConcept"]["originalSynset"])["members"].as_array().into_iter().flatten().filter_map(Value::as_str).any(|w|matches!(w.replace('_'," ").as_str(),"correction"|"rectification"|"revision"|"rather"|"no")))}
/// A detached nominal repair heading may contain modifiers and an exact
/// source topic ("correction for …"), not just an invariant one-word
/// prefix. Acquire the actual native grammatical head, retain the topic
/// description and all original bytes, and never turn the heading alone
/// into an instruction to replace a retained proposition.
fn nominal_repair_heading(s:&Interaction,language:&str,prefix:&str,start:usize,end:usize,width:usize,memory:u64,c:&AtomicBool)->Result<Option<Value>,String>{
 if s.text.get(start..end).is_none_or(|v|v.trim()!=prefix){return Ok(None);}let model=if language=="en"{match control_language_structure::embedded::model(memory){Ok(m)=>m,Err(e)if e.starts_with("E_RESOURCE")=>return Ok(None),Err(e)=>return Err(e)}}else{match control_language_structure::multilingual_pack::get(language,memory){Ok(Some(p))=>&p.model,Ok(None)=>return Ok(None),Err(e)if e.starts_with("E_RESOURCE")=>return Ok(None),Err(e)=>return Err(e)}};
 let graph=control_language_structure::analyze(model,prefix,memory/4,c)?;let Some(nodes)=graph["tokens"].as_array()else{return Ok(None);};let roots=nodes.iter().filter(|n|n["head"]==0).collect::<Vec<_>>();let [root]=roots.as_slice()else{return Ok(None);};if root["partOfSpeech"]!="NOUN"||nodes.iter().any(|n|n["partOfSpeech"]=="VERB"||n["partOfSpeech"]=="AUX"||n["relation"]=="neg"||n["tag"].as_str().is_some_and(|t|t.contains("Polarity=Neg")||t.contains("Mood=Imp")||t.contains("PronType=Int"))){return Ok(None);}
 let mut spans=Vec::new();for n in nodes{let Some((a,b))=n["byteSpan"][0].as_u64().zip(n["byteSpan"][1].as_u64())else{return Ok(None);};if prefix.get(a as usize..b as usize)!=n["surface"].as_str(){return Ok(None);}spans.push((a as usize,b as usize));}spans.sort();let mut offset=0;for(a,b)in spans{if a<offset||prefix.get(offset..a).is_none_or(|s|!s.trim().is_empty()){return Ok(None);}offset=b;}if prefix.get(offset..).is_none_or(|s|!s.trim().is_empty()){return Ok(None);}
 let forms=super::source_lexical_forms::token_forms(model,root,memory/4)?;let mut evidence=vec![];for lemma in forms.keys(){let rows=marker_evidence(language,lemma,memory,c)?;if explicit_repair_concept(&rows){evidence.extend(rows);}}if evidence.is_empty(){return Ok(None);}
 let topics=nodes.iter().filter(|n|n["head"]==root["id"]&&matches!(n["relation"].as_str(),Some("nmod"|"obl"|"nmod:poss"))&&matches!(n["partOfSpeech"].as_str(),Some("NOUN"|"PROPN"))).collect::<Vec<_>>();
 if topics.is_empty(){return Ok(None);}let mut topic_evidence=Vec::new();for term in topics{let forms=super::source_lexical_forms::token_forms(model,term,memory/4)?;topic_evidence.push(json!({"actualOriginalTopicToken":term,"actualOriginalTopicLexicalForms":forms,"actualTopicAttachmentToRepairHead":term["head"],"actualTopicNotPriorFactIdentity":true}));}
 Ok(Some(json!({"originalMarkerText":prefix,"originalMarkerSpan":[start,end],"originalDelimitedScopeStart":end+width,"actualSourceLexicalSenses":evidence,"actualOriginalRevisionIntent":true,"delimitedRepairMarker":true,"actualExplicitCorrectionConcept":true,"actualNominalRepairHeading":true,"actualOriginalHeadingStructure":graph,"actualOriginalRepairHead":root,"actualOriginalRepairTopicDescriptions":topic_evidence,"actualOriginalSourceTopicNotAutomaticRetractionAuthority":true,"lexicalSenseNotRoleEquivalence":true})))
}
pub(super) fn factorized_marker(s:&Interaction,language:&str,grant:&Value,c:&AtomicBool)->Result<Option<Value>,String>{
 let raw=s.text.trim_start();if raw.is_empty(){return Ok(None);}
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);if memory/4<control_language_structure::lexical_knowledge::minimum_verification_memory()?{return Ok(None);}let start=s.text.len()-raw.len();
 if let Some(delimiter)=raw.find([',',':','、','：']){
  let prefix=raw[..delimiter].trim();if !prefix.is_empty(){
   let evidence=marker_evidence(language,prefix,memory,c)?;let end=start+delimiter;let width=raw[delimiter..].chars().next().map(char::len_utf8).unwrap_or(1);if !evidence.is_empty(){return Ok(Some(json!({"originalMarkerText":prefix,"originalMarkerSpan":[start,end],"originalDelimitedScopeStart":end+width,"actualSourceLexicalSenses":evidence,"actualOriginalRevisionIntent":true,"delimitedRepairMarker":true,"actualExplicitCorrectionConcept":explicit_repair_concept(&evidence),"lexicalSenseNotRoleEquivalence":true})));}if let Some(row)=nominal_repair_heading(s,language,prefix,start,end,width,memory,c)?{return Ok(Some(row));}}
 }
 // Source language morphology and syntax, rather than punctuation, can
 // also establish an original detached discourse operator. Only activate
 // the grammatical parse when the actual first lexical occurrence carries
 // an original repair operator concept and there is retained context.
 if s.knowledge.bases.is_empty()&&s.discourse["source"].is_null(){return Ok(None);}
 let length=raw.find(char::is_whitespace).unwrap_or(raw.len());let first=raw[..length].trim_matches(|ch:char|matches!(ch,','|':'|'、'|'：'|'.'|'!'|'?'));if first.is_empty(){return Ok(None);}
 let evidence=marker_evidence(language,first,memory,c)?;if evidence.is_empty(){return Ok(None);}
 let model=if language=="en"{match control_language_structure::embedded::model(memory){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")=>return Ok(None),Err(e)=>return Err(e)}}else{match control_language_structure::multilingual_pack::get(language,memory){Ok(Some(v))=>&v.model,Ok(None)=>return Ok(None),Err(e)if e.starts_with("E_RESOURCE")=>return Ok(None),Err(e)=>return Err(e)}};
 let graph=control_language_structure::analyze(model,&s.text,memory/2,c)?;let Some(node)=graph["tokens"].as_array().into_iter().flatten().find(|r|r["byteSpan"][0].as_u64()==Some(start as u64)&&r["surface"].as_str().is_some_and(|v|v.eq_ignore_ascii_case(first))&&matches!(r["partOfSpeech"].as_str(),Some("ADV"|"INTJ"|"PART"))&&matches!(r["relation"].as_str(),Some("discourse"|"advmod"|"parataxis")))else{return Ok(None);};
 let Some(end)=node["byteSpan"][1].as_u64().and_then(|v|usize::try_from(v).ok())else{return Ok(None);};if s.text.get(start..end)!=Some(node["surface"].as_str().unwrap_or(""))||s.text.get(end..).is_none_or(|v|v.trim().is_empty()){return Ok(None);}
 Ok(Some(json!({"originalMarkerText":first,"originalMarkerSpan":[start,end],"originalDelimitedScopeStart":end,"actualOriginalSourceGrammaticalOperator":node,"actualOriginalSourceStructureRevision":model.revision,"actualSourceMarkerGrammaticalBoundary":true,"actualSourceLexicalSenses":evidence,"actualOriginalRevisionIntent":true,"delimitedRepairMarker":false,"actualExplicitCorrectionConcept":explicit_repair_concept(&evidence),"lexicalSenseNotRoleEquivalence":true})))
}
/// Transfer a correction to an independently acquired earlier clause of
/// the same original utterance. The earlier clause has not become a
/// world fact. Source-disjoint role paths qualify a reading; an original
/// bilingual lexical/role overlap alone remains an explicit owner choice.
pub(super) fn factorized_local_projections(s:&Interaction,original:&Atom,prior:&Atom,grant:&Value,c:&AtomicBool)->Result<Vec<Value>,String>{
 if original.predicate=="be"&&prior.predicate=="be"{
  if original.arguments.first()!=prior.arguments.first()||original==prior{return Ok(vec![]);}
  if prior.opposite()==*original{return Ok(vec![json!({"replacementAtom":original,"actualExactSameOriginalConcept":true,"sourceDisjointValidated":true})]);}
  if let Some(mapping)=class_concept_mapping(original,prior,grant,c)?{let qualified=mapping["actualCompleteExactSourceConceptIdentity"]==true;return Ok(vec![json!({"replacementAtom":prior.opposite(),"sourceLexicalMapping":mapping,"actualSourceClassConceptMapping":true,"sourceDisjointValidated":qualified})]);}
  if !original.negative&&!prior.negative&&original.arguments!=prior.arguments{return Ok(vec![json!({"replacementAtom":original,"sourceLexicalMapping":{"actualDistinctClassOrPropertyNotExclusive":true,"requiresOwnerConfirmation":true,"originalForeignAtom":original},"sourceDisjointValidated":false})]);}
  return Ok(vec![]);
 }

 let compatible=|a:&Atom|a.predicate==prior.predicate&&a.arguments.len()==prior.arguments.len()&&*a!=*prior&&if a.negative||a.arguments==prior.arguments{a.arguments==prior.arguments&&a.negative!=prior.negative}else{!prior.negative&&a.arguments.len()>1&&a.arguments.iter().zip(&prior.arguments).filter(|(x,y)|x!=y).count()==1};
 let mut candidates=BTreeMap::<String,Value>::new();if compatible(original){candidates.insert(original.key(),json!({"replacementAtom":original,"actualExactSameOriginalPredicate":true,"sourceDisjointValidated":true}));}
 for row in role_equivalence_learning::correction_candidates(s,original,c){let Ok(a)=decode::<Atom>(&row["atom"],"source-local qualified role projection")else{continue;};if compatible(&a){candidates.entry(a.key()).or_insert_with(||json!({"replacementAtom":a,"mappingPath":row["mappingPath"],"sourceDisjointValidated":true}));}}
 if !candidates.is_empty(){return Ok(candidates.into_values().collect());}
 let Some((language,lemma))=original.predicate.split_once(':').filter(|(l,w)|matches!(*l,"fr"|"de")&&!w.contains(':'))else{return Ok(vec![]);};if prior.predicate.contains(':'){return Ok(vec![]);}let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);if memory/4<control_language_structure::lexical_knowledge::minimum_verification_memory()?{return Err("E_RESOURCE: native correction source role lexical bank".into());}
 let mut inter=control_language_structure::interlingual_bank::Bank::new(memory/2);let mut english=control_language_structure::lexical_knowledge::Bank::new(memory/4);
 for sense in inter.english_senses(language,lemma,Some("VERB"),c)?{if !marker_members(&sense).iter().any(|w|w==&prior.predicate){continue;}let synset=sense["englishSourceSynset"].as_str().unwrap_or("");let Some(role)=super::interlingual_dialogue::english_role_witness(&mut english,&prior.predicate,synset,c)?else{continue;};let candidate=Atom{predicate:prior.predicate.clone(),arguments:original.arguments.clone(),negative:original.negative};if compatible(&candidate){candidates.entry(candidate.key()).or_insert_with(||json!({"replacementAtom":candidate,"sourceLexicalMapping":{"originalForeignAtom":original,"originalSense":sense,"targetNativeRoleWitness":role,"independentRoleMappingEstablished":false,"requiresOwnerConfirmation":true},"sourceDisjointValidated":false}));}}
 Ok(candidates.into_values().collect())
}
