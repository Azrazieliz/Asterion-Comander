//! Original multilingual scoped question acquisition. Reuse the native
//! ordinary factorized interpreter without dispatching its actions or
//! mutating the research evidence world. English mapping is permitted only
//! through independently attested unambiguous original lexical roles.
use super::*;
pub(super) fn map_lexical_query(atoms:&[Atom],knowledge:&ReasonState,memory:u64,c:&AtomicBool)->Result<Option<(Vec<Atom>,Vec<Value>)>,String>{
 let mut vocabulary=BTreeMap::<usize,BTreeSet<String>>::new();for a in knowledge.bases.iter().map(|f|&f.atom).chain(knowledge.rules.iter().flat_map(|r|r.premises.iter().chain(std::iter::once(&r.conclusion)))){vocabulary.entry(a.arguments.len()).or_default().insert(a.predicate.clone());}
 let mut foreign=control_language_structure::interlingual_bank::Bank::new(memory/2);let mut english=control_language_structure::lexical_knowledge::Bank::new(memory/2);let mut mapped=Vec::new();let mut proofs=Vec::new();
 for atom in atoms{if c.load(Ordering::Acquire){return Err("E_CANCELLED: scoped multilingual original argument mapping".into());}
  let names=vocabulary.get(&atom.arguments.len());if names.is_some_and(|v|v.contains(&atom.predicate)){mapped.push(atom.clone());continue;}
  let Some((language,lemma))=atom.predicate.split_once(':').filter(|(l,p)|matches!(*l,"fr"|"de"|"ja")&&!p.contains(':'))else{mapped.push(atom.clone());continue;};let Some(names)=names else{mapped.push(atom.clone());continue;};
  let source=match foreign.source_lemma_evidence(language,lemma,Some("VERB"),c){Ok(v)=>v,Err(e)if e.starts_with("E_CANCELLED")=>return Err(e),Err(_)=>{mapped.push(atom.clone());continue;}};if source["originalUnmappedSourceSenseRows"].as_array().is_none_or(|v|!v.is_empty()){mapped.push(atom.clone());continue;}
  let senses=match foreign.english_senses(language,lemma,Some("VERB"),c){Ok(v)=>v,Err(e)if e.starts_with("E_CANCELLED")=>return Err(e),Err(_)=>{mapped.push(atom.clone());continue;}};let ids=senses.iter().filter_map(|r|r["englishSourceSynset"].as_str()).collect::<BTreeSet<_>>();
  if ids.len()!=1{mapped.push(atom.clone());continue;}let target=*ids.first().unwrap();
  let mut candidates=Vec::new();let mut complete=true;for name in names.iter().filter(|n|!n.contains(':')){
   let meanings=match english.original_candidates(name,"v",c){Ok(v)=>v,Err(e)if e.starts_with("E_CANCELLED")=>return Err(e),Err(_)=>{complete=false;continue;}};if meanings.len()==1&&meanings.contains_key(target){match english.original_verb_role_witness(name,target,atom.arguments.len(),c){Ok(Some(_))=>candidates.push(name),Err(e)if e.starts_with("E_CANCELLED")=>return Err(e),Err(_)=>complete=false,Ok(None)=>{}}}
  }
  if !complete||candidates.len()!=1{mapped.push(atom.clone());continue;}let target_name=candidates[0];let mut translated=atom.clone();translated.predicate=target_name.clone();
  proofs.push(json!({"actualOriginalForeignPredicate":atom.predicate,"actualIndependentlyAttestedEnglishPredicate":target_name,"actualSharedOriginalLexicalConcept":target,"actualExactNativeOriginalAtom":atom,"actualScopedCanonicalAtom":translated,"completeSourceSenseCoverageRequired":true,"actualOriginalArgumentOrderPreserved":true,"currentAnswerEvidenceUsedToSelectMeaning":false,"worldFactsAsserted":false}));mapped.push(translated);
 }Ok(Some((mapped,proofs)))
}
fn empty_semantic_scope(value:&Value)->bool{match value{Value::Null=>true,Value::Array(v)=>v.is_empty(),Value::Object(v)=>v.is_empty(),_=>false}}
/// Only the exact common conjunctive query representation is transported.
/// Preserve its supported exclusion rather than erasing it, and reject
/// typed/conditional/modal/reference-dependent obligations this executor
/// cannot faithfully represent. They remain native unresolved meaning.
fn source_query_projection_supported(m:&Value)->bool{
 m["act"]=="query"&&["sourceTypedAnswerConstraint","sourceTypedAnswerConstraints","classConstraints","queryClassConstraints","multilingualDiscourseReferences","sourcePragmaticRoleReferences","openEventFrame","purposeExplanation","scenarioSource","sourceModalScope","actualSourceScopedPredication","isolatedConditionalScope","supersedesFact","supersedesFacts"].iter().all(|k|empty_semantic_scope(&m[*k]))&&m["relativeConjunction"]!=true
}
fn project_query(m:&Value,atoms:&[Atom])->Result<Option<Value>,String>{
 if !source_query_projection_supported(m)||atoms.is_empty(){return Ok(None);}
 let exclusion=m.get("excludedBinding").filter(|v|!v.is_null());
 if query::validate_exclusion(atoms,exclusion).is_err(){return Ok(None);}
 let mut meaning=json!({"act":"query","atoms":atoms});if let Some(excluded)=exclusion{meaning["excludedBinding"]=excluded.clone();}
 Ok(Some(meaning))
}
fn complete_source_query_coverage(m:&Value,source_id:&str,source_sha:&str)->bool{
 let joint=&m["actualFactorizedJointDiscourse"];
 if joint.is_object(){joint["originalSource"]==source_id&&joint["originalTextSha256"]==source_sha&&joint["actualNoCartesianExpansion"]==true&&joint["actualSelectedSourceClauseFactors"].as_array().is_some_and(|v|!v.is_empty()&&v.iter().all(|r|r["completeSourceCoverage"]==true))}
 else{m["foreignRoleShape"]["completeSourceCoverage"]==true||m["completeSourceCoverage"]==true}
}
pub(super) fn acquire(q:&Value,c:&AtomicBool)->Result<Value,String>{
 let original=q["question"].as_str().ok_or("E_INPUT: original scoped foreign question")?;let source=q["source"].as_str().ok_or("E_SCOPE: original scoped source question identity")?;let language=q["language"].as_str().filter(|l|matches!(*l,"fr"|"de"|"ja")).ok_or("E_INPUT: original scoped question language")?;
 let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(64<<20);let work=q["grant"]["work"].as_u64().unwrap_or(4096);
 let source_id=format!("utterance:{}",digest("control.scoped-foreign-question",&json!([source,original,language]))?);
 let identity=digest("control.scoped-foreign-question-input",&json!([source,original,language,q["model"]["revision"],q["knowledge"]["revision"]]))?;
 let mut temporary=if let Some(cursor)=q.get("cursor").filter(|p|p.is_object()){
  if cursor["actualOriginalScopedQuestionIdentity"]!=identity{return Err("E_REVISION: scoped foreign question cursor changed".into());}
  let cp=&cursor["checkpoint"];if cp["digest"]!=digest("control.interaction.checkpoint",&cp["value"])?{return Err("E_REVISION: scoped foreign question interaction checksum".into());}let state=decode::<Interaction>(&cp["value"],"original foreign question cursor")?;if state.source!=source_id||state.text!=original||state.model!=q["model"]||q["knowledge"]["revision"]!=state.knowledge.revision{return Err("E_SCOPE: scoped foreign question source or evidence changed".into());}state
 }else{open(&json!({"text":original,"sourceId":source_id,"language":language,"model":q["model"],"knowledge":q["knowledge"]}),c)?};
 let grant=json!({"memoryBytes":memory,"work":work});let mut used=0u64;
 if temporary.phase=="parse-native"||temporary.phase=="parse"{
  if work==0{return Ok(json!({"state":"suspended","actualOriginalQuestionIdentity":identity,"cursor":{"actualOriginalScopedQuestionIdentity":identity,"checkpoint":seal(&temporary)?},"blocker":{"kind":"renewable-work-grant","minimumWork":1},"actualWorkThisGrant":0,"externalEffectsAuthorized":false}));}
  let before=temporary.total_work;let admitted=dialogue::foreign_factorized_first(&mut temporary,&grant,c)?;let handled=admitted||dialogue::foreign_first(&mut temporary,&grant,c)?;
  used=temporary.total_work.saturating_sub(before).max(1);
  if !handled{return Ok(json!({"state":"unresolved","actualOriginalQuestionIdentity":identity,"actualWorkThisGrant":used,"externalEffectsAuthorized":false}));}
 }
 if temporary.phase=="joint-discourse-acquire"&&used<work{let before=temporary.total_work;let mut remaining=grant.clone();remaining["work"]=json!(work-used);open_dialogue::advance_joint_reference(&mut temporary,&remaining,c)?;used=used.saturating_add(temporary.total_work.saturating_sub(before).max(1));}
 if temporary.phase=="joint-discourse-acquire"{return Ok(json!({"state":"suspended","actualOriginalQuestionIdentity":identity,"cursor":{"actualOriginalScopedQuestionIdentity":identity,"checkpoint":seal(&temporary)?},"blocker":temporary.blocker,"actualWorkThisGrant":used,"externalEffectsAuthorized":false}));}
 // Only an interpreted exact conjunctive native query is returned. Typed
 // class scopes, unresolved references, assertion or action modes remain
 // ordinary unanswered source evidence rather than losing their semantics.
 if temporary.phase!="interpret"||!temporary.compound.is_null()||!source_query_projection_supported(&temporary.meaning){return Ok(json!({"state":"unresolved","actualOriginalQuestionIdentity":identity,"actualRetainedNativeMeaning":temporary.meaning,"actualWorkThisGrant":used,"externalEffectsAuthorized":false}));}
 let m=&temporary.meaning;
 // Every selected factor must have independently complete source coverage,
 // not just a nonempty portfolio. Match the ordinary native source scope.
 let source_sha=asterion_store::persistence::hash(original.as_bytes());
 if !complete_source_query_coverage(m,&source_id,&source_sha){return Ok(json!({"state":"unresolved","actualOriginalQuestionIdentity":identity,"actualWorkThisGrant":used,"externalEffectsAuthorized":false}));}
 let atoms:Vec<Atom>=decode(&m["atoms"],"scoped native foreign query")?;if atoms.is_empty(){return Ok(json!({"state":"unresolved","actualOriginalQuestionIdentity":identity,"actualWorkThisGrant":used,"externalEffectsAuthorized":false}));}for a in &atoms{a.validate(false)?;}
 let Some((canonical,scope))=map_lexical_query(&atoms,&temporary.knowledge,memory,c)?else{return Ok(json!({"state":"unresolved","actualOriginalQuestionIdentity":identity,"actualWorkThisGrant":used,"externalEffectsAuthorized":false}));};
 let Some(projected)=project_query(m,&canonical)?else{return Ok(json!({"state":"unresolved","actualOriginalQuestionIdentity":identity,"actualWorkThisGrant":used,"externalEffectsAuthorized":false}));};
 Ok(json!({"state":"completed","reading":{"meaning":projected,"actualOriginalNativeForeignMeaning":m,"originalSha256":source_sha,"actualSourceRoleEvidence":temporary.interpretations,"actualExactScopedLexicalIdentityMappings":scope,"actualSource":source,"actualOriginalSourceLanguage":language,"actualCompleteOriginalSourceReading":true,"sharedStructuralInterpreter":true,"completeTokenCoverage":true,"sourceTruthIndependentlyEstablished":false,"worldFactsAsserted":false,"externalEffectsAuthorized":false},"actualWorkThisGrant":used.max(1),"externalEffectsAuthorized":false}))
}
