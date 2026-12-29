//! Reuse owner-acquired native semantic constructions through an exact
//! independently reviewed cross-language grammatical role program. This
//! constructs a conditional original-query hypothesis, never an English
//! translation of source bytes or a fact/authority mutation.
use super::*;

fn donor_operator_scope(model:&control_language_structure::StructureModel,original:&str,proof:&Value,frame:&control_language_structure::meaning::Frame,operator:&Value,memory:u64,c:&AtomicBool)->Result<Option<Value>,String>{
 let graph=control_language_structure::analyze(model,original,memory,c)?;let Some(nodes)=graph["tokens"].as_array()else{return Ok(None);};
 let mut covered=BTreeSet::<u64>::new();for role in proof["resolvedRoles"].as_array().into_iter().flatten(){let Some((a,b))=role["sourceSpan"][0].as_u64().zip(role["sourceSpan"][1].as_u64())else{return Ok(None);};if original.get(a as usize..b as usize)!=role["originalSurface"].as_str(){return Ok(None);}for id in role["sourceTokens"].as_array().into_iter().flatten().filter_map(Value::as_u64){if !nodes.iter().any(|n|n["id"]==id&&n["byteSpan"][0].as_u64().zip(n["byteSpan"][1].as_u64()).is_some_and(|(x,y)|a<=x&&y<=b)){return Ok(None);}covered.insert(id);}}
 let event=operator["actualOriginalScopedEvent"].is_object();let mut event_roles=vec![];let mut functional_cases=BTreeSet::new();
 let expected_tense=if event{operator["actualOriginalScopedEvent"]["grammaticalTense"].as_str().unwrap_or("")}else{"present"};
 if !matches!(expected_tense,"present"|"past"|"future"){return Ok(None);}
 if event{
  let donor=&proof["meaningHypothesis"]["atoms"];let Some(atoms)=donor.as_array()else{return Ok(None);};let Some(slot)=frame.slots.iter().find(|r|control_language_structure::meaning::transported_event_predicate_slot(frame,r))else{return Ok(None);};
  let Some(predicate)=proof["resolvedRoles"].as_array().into_iter().flatten().find(|r|r["pointer"]==slot.pointer).and_then(|v|v["head"].as_u64())else{return Ok(None);};
  let tense=atoms.iter().filter(|v|v["predicate"]=="event_grammatical_tense").collect::<Vec<_>>();if !matches!(tense.as_slice(),[t]if t["arguments"][1]==expected_tense){return Ok(None);}
  let mut used=BTreeSet::new();
  for (index,atom) in atoms.iter().enumerate().filter(|(_,r)|r["predicate"]=="event_argument"){
   let Some(role)=atom["arguments"][1].as_str()else{return Ok(None);};let mut actual=vec![];
   for n in nodes.iter().filter(|n|n["head"].as_u64()==Some(predicate)){
    let Some(id)=n["id"].as_u64()else{continue;};let relation=n["relation"].as_str().unwrap_or("");let marker=nodes.iter().filter(|node|node["head"].as_u64()==Some(id)&&node["relation"]=="case"&&node["partOfSpeech"]=="ADP").collect::<Vec<_>>();
    let qualifies=match role{"subject"=>relation=="nsubj","object"=>relation=="obj","indirect-object"=>relation=="iobj","temporal"=>relation=="obl:tmod","location"=>relation=="obl:loc",r if r.starts_with("oblique:en:")=>matches!(relation,"obl"|"obl:arg")&&matches!(marker.as_slice(),[m]if m["surface"].as_str().is_some_and(|v|v.eq_ignore_ascii_case(r.trim_start_matches("oblique:en:")))),_=>false};
    if !qualifies{continue;}
    let pointer=format!("/atoms/{index}/arguments/2");let source=if let Some(source)=proof["resolvedRoles"].as_array().into_iter().flatten().find(|v|v["pointer"]==pointer){
     if source["value"]!=atom["arguments"][2]||!source["sourceTokens"].as_array().is_some_and(|r|r.iter().any(|v|v.as_u64()==Some(id))){continue;}json!({"actualOriginalDonorLexicalRoleBinding":source})
    }else if atom["arguments"][2]["var"].is_string()&&n["tag"].as_str().is_some_and(|v|v.contains("PronType=Int")){json!({"actualOriginalDonorInterrogativeOccurrence":n,"actualExplicitNativeEventSemanticRole":role,"actualAcquiredDonorQueryVariable":atom["arguments"][2]})}
    else{continue;};
    actual.push((id,n,marker,source));
   }
   let [(id,n,markers,role_source)]=actual.as_slice()else{return Ok(None);};if !used.insert(*id){return Ok(None);}
   let target=operator["actualNativeEventTargetRoles"].as_object().into_iter().flatten().filter(|(_,v)|v.as_str()==Some(role)).map(|(key,_)|key).collect::<Vec<_>>();let [target]=target.as_slice()else{return Ok(None);};
   if let Some((_,case))=target.split_once('['){let Some(case)=case.strip_suffix(']')else{return Ok(None);};if !matches!(markers.as_slice(),[m]if m["surface"].as_str().is_some_and(|v|v.eq_ignore_ascii_case(case))){return Ok(None);}}else if !markers.is_empty(){return Ok(None);}
   for marker in markers{if let Some(id)=marker["id"].as_u64(){functional_cases.insert(id);}}
   event_roles.push(json!({"actualOriginalDonorNativeEventRole":role,"actualOriginalDonorRoleHead":n,"actualOriginalDonorCaseMarkers":markers,"actualOriginalDonorRoleSource":role_source}));
  }
  if event_roles.is_empty(){return Ok(None);}
 }
 let mut witnesses=Vec::new();let mut finite_tenses=BTreeSet::new();
 for node in nodes{if c.load(Ordering::Acquire){return Err("E_CANCELLED: acquired frame original operator scope".into());}let tag=node["tag"].as_str().unwrap_or("");let pos=node["partOfSpeech"].as_str().unwrap_or("");let relation=node["relation"].as_str().unwrap_or("");
  if matches!(pos,"VERB"|"AUX")&&(tag.contains("Mood=Cnd")||tag.contains("Mood=Sub")||tag.contains("Mood=Imp")||!event&&(tag.contains("Tense=Past")||tag.contains("Tense=Fut"))){return Ok(None);}
  let finite=matches!(pos,"VERB"|"AUX")&&tag.contains("VerbForm=Fin");let tense=if tag.contains("Tense=Pres"){Some("present")}else if tag.contains("Tense=Past"){Some("past")}else if tag.contains("Tense=Fut"){Some("future")}else{None};
  if finite{if let Some(tense)=tense{finite_tenses.insert(tense);}}
  if covered.contains(&node["id"].as_u64().unwrap_or(0)){continue;}
  let surface=node["surface"].as_str().unwrap_or("").to_lowercase();if !frame.functional_witnesses.contains(&(relation.to_owned(),surface)){return Ok(None);}
  let kind=if pos=="PUNCT"{"punctuation"}else if matches!(pos,"PRON"|"ADV"|"DET")&&tag.contains("PronType=Int"){"original-interrogative-role"}else if pos=="AUX"&&matches!(relation,"aux"|"cop")&&finite&&tense==Some(expected_tense){"original-finite-tense-auxiliary"}else if tag.contains("Polarity=Neg")&&frame.polarity{"original-negative-polarity"}else if event&&functional_cases.contains(&node["id"].as_u64().unwrap_or(0)){"original-exact-event-role-case-marker"}else{return Ok(None);};
  witnesses.push(json!({"actualOriginalDonorOperator":node,"actualOriginalSemanticFunction":kind}));
 }
 if finite_tenses!=BTreeSet::from([expected_tense]){return Ok(None);}
 Ok(Some(json!({"actualOriginalDonorSourceSha256":asterion_store::persistence::hash(original.as_bytes()),"actualOriginalDonorStructureRevision":model.revision,"actualOriginalDonorFunctionalWitnesses":witnesses,"actualOriginalDonorPresentQuestionOnly":!event,"actualOriginalDonorGenericTense":expected_tense,"actualOriginalDonorExactEventRoleWitnesses":event_roles,"actualOriginalDonorPolarity":frame.polarity})))
}

pub(super) fn proposals(s:&Interaction,source:&BTreeMap<String,Value>,program:&Value,target_lemma:&str,lexical:&Value,operator:&Value,grant:&Value,c:&AtomicBool)->Result<(Vec<Value>,u64,bool),String>{
 let Some(bank)=s.learning.source_semantic.active_bank(&s.model["revision"])else{return Ok((vec![],0,false));};if !program["actualCompleteCurrentRoleInventoryMapped"].as_bool().unwrap_or(false)||program["actualConstituentProgramsIndependentlyQualified"]!=true||program["actualTargetLanguage"]!="en"||program["externalEffectsAuthorized"]!=false{return Ok((vec![],0,false));}
 let mut mapped=BTreeMap::<String,Value>::new();let mut used=BTreeSet::<String>::new();for row in program["actualMappedRoleInventory"].as_array().into_iter().flatten(){let(Some(from),Some(to))=(row["sourceRole"].as_str(),row["targetRole"].as_str())else{return Ok((vec![],0,false));};let Some(value)=source.get(from)else{return Ok((vec![],0,false));};if !used.insert(from.to_owned())||mapped.insert(to.to_owned(),value.clone()).is_some(){return Ok((vec![],0,false));}}if used.len()!=source.len()||mapped.len()!=source.len(){return Ok((vec![],0,false));}
 // A caller supplies the actual original ILI member or independently
 // reviewed contextual target lexical correspondence, never a guess.
 let lexical_ok=lexical["englishOriginalConcept"]["originalSynset"]["members"].as_array().is_some_and(|v|v.iter().any(|m|m.as_str().is_some_and(|m|m.eq_ignore_ascii_case(target_lemma))))||lexical["targetLanguage"]=="en"&&lexical["targetLemma"].as_str()==Some(target_lemma)&&lexical["actualOriginalReviewedWorkSourceRoot"].is_string();
 if !lexical_ok{return Ok((vec![],0,false));}
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let work=grant["work"].as_u64().unwrap_or(0);if work==0{return Ok((vec![],0,false));}let model=match control_language_structure::embedded::model(memory/2){Ok(m)=>m,Err(e)if e.starts_with("E_RESOURCE")=>return Ok((vec![],0,true)),Err(e)=>return Err(e)};
 control_language_structure::meaning::validate_bank(model,bank)?;
 let mut rows=Vec::new();let mut extent=0u64;let mut spent=0u64;let mut seen=BTreeSet::new();
 for frame in &bank.frames{
  if spent>=work{return Ok((rows,spent,true));}spent=spent.saturating_add(1);
  if c.load(Ordering::Acquire){return Err("E_CANCELLED: acquired frame role transport".into());}if frame.template["act"]!=operator["act"]||frame.root_pos!="VERB"||!frame.question{continue;}
  let Some(predicate)=frame.slots.iter().find(|r|if operator["actualOriginalScopedEvent"].is_object(){control_language_structure::meaning::transported_event_predicate_slot(frame,r)}else{r.path.is_empty()&&r.pointer.ends_with("/predicate")})else{continue;};
  for row in frame.source_roots.iter().filter_map(|root|s.learning.source_semantic.observations.get(root)){
   if spent>=work{return Ok((rows,spent,true));}spent=spent.saturating_add(1);
   if row["ownerMeaningConfirmed"]!=true||row["languageModelRevision"]!=s.model["revision"]||row["meaning"]["act"]!=operator["act"]||row["meaningDigest"]!=digest("control.source-semantic-choice-meaning",&row["meaning"])?||row["hypothesis"]["meaningHypothesis"]!=row["meaning"]{continue;}
   let(Some(original),Some(source_id),Some(confirmation))=(row["originalText"].as_str(),row["originalSource"].as_str(),row["confirmationSource"].as_str())else{continue;};
   if source_id==confirmation||!frame.source_roots.contains(source_id)||!frame.source_roots.contains(confirmation)||!registered_utterance(source_id)||!registered_utterance(confirmation)||row["originalSha256"]!=asterion_store::persistence::hash(original.as_bytes()){continue;}
   let Some(role)=row["hypothesis"]["resolvedRoles"].as_array().into_iter().flatten().find(|r|r["pointer"]==predicate.pointer)else{continue;};let Some(form)=role["originalSurface"].as_str()else{continue;};let value=&role["value"];if !value.is_string()||!form.eq_ignore_ascii_case(target_lemma)&&model.semantic.as_ref().is_none_or(|space|!space.lemmas(form).iter().any(|v|v.eq_ignore_ascii_case(target_lemma))){continue;}
   let mut rebuilt=frame.template.clone();let mut valid=true;for slot in &frame.slots{let Some(v)=row["meaning"].pointer(&slot.pointer)else{valid=false;break;};let Some(at)=rebuilt.pointer_mut(&slot.pointer)else{valid=false;break;};*at=v.clone();}if !valid||rebuilt!=row["meaning"]{continue;}
   let Some(mut proposal)=control_language_structure::meaning::instantiate_transported_read_only_frame(frame,value,&mapped,operator)?else{continue;};
   let original_atoms=decode::<Vec<Atom>>(&proposal["meaning"]["atoms"],"transported learned semantic construction")?;if original_atoms.is_empty()||original_atoms.iter().any(|a|a.validate(false).is_err()){continue;}
   let scope_work=original.len()as u64;if spent.saturating_add(scope_work)>work{return Ok((rows,spent,true));}spent=spent.saturating_add(scope_work);let Some(donor_operators)=donor_operator_scope(model,original,&row["hypothesis"],frame,operator,memory/4,c)?else{continue;};
   let key=digest("control.transported-acquired-semantic-frame",&json!([proposal["meaning"],frame.id,source_id,program["actualRoleProgramIdentity"]]))?;if !seen.insert(key){continue;}
   proposal["actualOriginalConfirmedFrameDonor"]=json!({"actualOriginalDonorSource":source_id,"actualOriginalDonorConfirmationSource":confirmation,"actualOriginalDonorHash":row["originalSha256"],"actualOriginalDonorLexicalRole":role,"actualOriginalDonorOperatorScope":donor_operators,"actualIndependentFrameBankRevision":bank.revision,"actualIndependentlyAssessedFrameBank":bank.independent_selection});
   proposal["actualOriginalReviewedRoleProgram"]=program.clone();proposal["actualOriginalLexicalConceptEvidence"]=lexical.clone();proposal["actualTransportedForeignRoleValues"]=json!(mapped);proposal["actualOriginalNoUnconditionalTranslationQualified"]=json!(true);proposal["actualSourceProofRoots"]=json!(frame.source_roots);proposal["actualLocalWorkConsumed"]=json!(spent);
   extent=extent.saturating_add(crate::cognition::workspace::serialized_extent(&proposal)?.saturating_mul(8));if extent>memory/4{return Ok((rows,spent,true));}rows.push(proposal);
  }
 }
 Ok((rows,spent,false))
}
