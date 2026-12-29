//! Reuse owner-acquired native semantic constructions through an exact
//! independently reviewed cross-language grammatical role program. This
//! constructs a conditional original-query hypothesis, never an English
//! translation of source bytes or a fact/authority mutation.
use super::*;

fn donor_operator_scope(model:&control_language_structure::StructureModel,original:&str,proof:&Value,frame:&control_language_structure::meaning::Frame,memory:u64,c:&AtomicBool)->Result<Option<Value>,String>{
 let graph=control_language_structure::analyze(model,original,memory,c)?;let Some(nodes)=graph["tokens"].as_array()else{return Ok(None);};
 let mut covered=BTreeSet::<u64>::new();for role in proof["resolvedRoles"].as_array().into_iter().flatten(){let Some((a,b))=role["sourceSpan"][0].as_u64().zip(role["sourceSpan"][1].as_u64())else{return Ok(None);};if original.get(a as usize..b as usize)!=role["originalSurface"].as_str(){return Ok(None);}for id in role["sourceTokens"].as_array().into_iter().flatten().filter_map(Value::as_u64){if !nodes.iter().any(|n|n["id"]==id&&n["byteSpan"][0].as_u64().zip(n["byteSpan"][1].as_u64()).is_some_and(|(x,y)|a<=x&&y<=b)){return Ok(None);}covered.insert(id);}}
 let mut witnesses=Vec::new();let mut finite_present=false;
 for node in nodes{if c.load(Ordering::Acquire){return Err("E_CANCELLED: acquired frame original operator scope".into());}let tag=node["tag"].as_str().unwrap_or("");let pos=node["partOfSpeech"].as_str().unwrap_or("");let relation=node["relation"].as_str().unwrap_or("");
  // The ordinary native relational inquiry here has no explicit event
  // time, modality or additional operator. Preserve donor polarity and
  // question variable force, and defer tensed or richer source operators.
  if matches!(pos,"VERB"|"AUX")&&(tag.contains("Tense=Past")||tag.contains("Tense=Fut")||tag.contains("Mood=Cnd")||tag.contains("Mood=Sub")||tag.contains("Mood=Imp")){return Ok(None);}
  if matches!(pos,"VERB"|"AUX")&&tag.contains("Tense=Pres")&&tag.contains("VerbForm=Fin"){finite_present=true;}
  if covered.contains(&node["id"].as_u64().unwrap_or(0)){continue;}
  let surface=node["surface"].as_str().unwrap_or("").to_lowercase();if !frame.functional_witnesses.contains(&(relation.to_owned(),surface)){return Ok(None);}
  let kind=if pos=="PUNCT"{"punctuation"}else if matches!(pos,"PRON"|"ADV"|"DET")&&tag.contains("PronType=Int"){"original-interrogative-role"}else if pos=="AUX"&&matches!(relation,"aux"|"cop")&&tag.contains("Tense=Pres")&&tag.contains("VerbForm=Fin"){"original-finite-present-auxiliary"}else if tag.contains("Polarity=Neg")&&frame.polarity{"original-negative-polarity"}else{return Ok(None);};
  witnesses.push(json!({"actualOriginalDonorOperator":node,"actualOriginalSemanticFunction":kind}));
 }
 if !finite_present{return Ok(None);}Ok(Some(json!({"actualOriginalDonorSourceSha256":asterion_store::persistence::hash(original.as_bytes()),"actualOriginalDonorStructureRevision":model.revision,"actualOriginalDonorFunctionalWitnesses":witnesses,"actualOriginalDonorPresentQuestionOnly":true,"actualOriginalDonorPolarity":frame.polarity})))
}

pub(super) fn proposals(s:&Interaction,source:&BTreeMap<String,Value>,program:&Value,target_lemma:&str,lexical:&Value,operator:&Value,grant:&Value,c:&AtomicBool)->Result<Vec<Value>,String>{
 let Some(bank)=s.learning.source_semantic.active_bank(&s.model["revision"])else{return Ok(vec![]);};if !program["actualCompleteCurrentRoleInventoryMapped"].as_bool().unwrap_or(false)||program["actualConstituentProgramsIndependentlyQualified"]!=true||program["actualTargetLanguage"]!="en"||program["externalEffectsAuthorized"]!=false{return Ok(vec![]);}
 let mut mapped=BTreeMap::<String,Value>::new();let mut used=BTreeSet::<String>::new();for row in program["actualMappedRoleInventory"].as_array().into_iter().flatten(){let(Some(from),Some(to))=(row["sourceRole"].as_str(),row["targetRole"].as_str())else{return Ok(vec![]);};let Some(value)=source.get(from)else{return Ok(vec![]);};if !used.insert(from.to_owned())||mapped.insert(to.to_owned(),value.clone()).is_some(){return Ok(vec![]);}}if used.len()!=source.len()||mapped.len()!=source.len(){return Ok(vec![]);}
 // A caller supplies the actual original ILI member or independently
 // reviewed contextual target lexical correspondence, never a guess.
 let lexical_ok=lexical["englishOriginalConcept"]["originalSynset"]["members"].as_array().is_some_and(|v|v.iter().any(|m|m.as_str().is_some_and(|m|m.eq_ignore_ascii_case(target_lemma))))||lexical["targetLanguage"]=="en"&&lexical["targetLemma"].as_str()==Some(target_lemma)&&lexical["actualOriginalReviewedWorkSourceRoot"].is_string();
 if !lexical_ok{return Ok(vec![]);}
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let work=grant["work"].as_u64().unwrap_or(0);if work==0{return Ok(vec![]);}let model=match control_language_structure::embedded::model(memory/2){Ok(m)=>m,Err(e)if e.starts_with("E_RESOURCE")=>return Ok(vec![]),Err(e)=>return Err(e)};
 control_language_structure::meaning::validate_bank(model,bank)?;
 let mut rows=Vec::new();let mut extent=0u64;let mut spent=0u64;let mut seen=BTreeSet::new();
 for frame in &bank.frames{
  if c.load(Ordering::Acquire){return Err("E_CANCELLED: acquired frame role transport".into());}if frame.template["act"]!=operator["act"]||frame.root_pos!="VERB"||!frame.question{continue;}
  let Some(predicate)=frame.slots.iter().find(|r|r.path.is_empty()&&r.pointer.ends_with("/predicate"))else{continue;};
  for row in frame.source_roots.iter().filter_map(|root|s.learning.source_semantic.observations.get(root)){
   spent=spent.saturating_add(1);if spent>work{return Err("E_RESOURCE: acquired frame donor search deferred".into());}
   if row["ownerMeaningConfirmed"]!=true||row["languageModelRevision"]!=s.model["revision"]||row["meaning"]["act"]!=operator["act"]||row["meaningDigest"]!=digest("control.source-semantic-choice-meaning",&row["meaning"])?||row["hypothesis"]["meaningHypothesis"]!=row["meaning"]{continue;}
   let(Some(original),Some(source_id),Some(confirmation))=(row["originalText"].as_str(),row["originalSource"].as_str(),row["confirmationSource"].as_str())else{continue;};
   if source_id==confirmation||!frame.source_roots.contains(source_id)||!frame.source_roots.contains(confirmation)||!registered_utterance(source_id)||!registered_utterance(confirmation)||row["originalSha256"]!=asterion_store::persistence::hash(original.as_bytes()){continue;}
   let Some(role)=row["hypothesis"]["resolvedRoles"].as_array().into_iter().flatten().find(|r|r["pointer"]==predicate.pointer)else{continue;};let Some(form)=role["originalSurface"].as_str()else{continue;};let value=&role["value"];if !value.is_string()||!form.eq_ignore_ascii_case(target_lemma)&&model.semantic.as_ref().is_none_or(|space|!space.lemmas(form).iter().any(|v|v.eq_ignore_ascii_case(target_lemma))){continue;}
   let mut rebuilt=frame.template.clone();let mut valid=true;for slot in &frame.slots{let Some(v)=row["meaning"].pointer(&slot.pointer)else{valid=false;break;};let Some(at)=rebuilt.pointer_mut(&slot.pointer)else{valid=false;break;};*at=v.clone();}if !valid||rebuilt!=row["meaning"]{continue;}
   let Some(mut proposal)=control_language_structure::meaning::instantiate_transported_read_only_frame(frame,value,&mapped,operator)?else{continue;};
   let original_atoms=decode::<Vec<Atom>>(&proposal["meaning"]["atoms"],"transported learned semantic construction")?;if original_atoms.is_empty()||original_atoms.iter().any(|a|a.validate(false).is_err()){continue;}
   let Some(donor_operators)=donor_operator_scope(model,original,&row["hypothesis"],frame,memory/4,c)?else{continue;};spent=spent.saturating_add(original.len()as u64);if spent>work{return Err("E_RESOURCE: acquired frame original scope deferred".into());}
   let key=digest("control.transported-acquired-semantic-frame",&json!([proposal["meaning"],frame.id,source_id,program["actualRoleProgramIdentity"]]))?;if !seen.insert(key){continue;}
   proposal["actualOriginalConfirmedFrameDonor"]=json!({"actualOriginalDonorSource":source_id,"actualOriginalDonorConfirmationSource":confirmation,"actualOriginalDonorHash":row["originalSha256"],"actualOriginalDonorLexicalRole":role,"actualOriginalDonorOperatorScope":donor_operators,"actualIndependentFrameBankRevision":bank.revision,"actualIndependentlyAssessedFrameBank":bank.independent_selection});
   proposal["actualOriginalReviewedRoleProgram"]=program.clone();proposal["actualOriginalLexicalConceptEvidence"]=lexical.clone();proposal["actualTransportedForeignRoleValues"]=json!(mapped);proposal["actualOriginalNoUnconditionalTranslationQualified"]=json!(true);proposal["actualSourceProofRoots"]=json!(frame.source_roots);proposal["actualLocalWorkConsumed"]=json!(spent);
   extent=extent.saturating_add(crate::cognition::workspace::serialized_extent(&proposal)?.saturating_mul(8));if extent>memory/4{return Err("E_RESOURCE: complete acquired foreign-frame proposals".into());}rows.push(proposal);
  }
 }
 Ok(rows)
}
