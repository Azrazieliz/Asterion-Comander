//! Shared discourse references from original language morphology. A foreign
//! pronoun is not a new literal entity. A third-person reading needs a live,
//! independently grounded antecedent; unresolved alternatives are preserved.
use super::*;
mod description;
pub(super) fn evaluate_description(descriptor:&Value,rows:&[(Atom,Value)],memory:u64,c:Option<&AtomicBool>)->Result<BTreeMap<String,Value>,String>{description::evaluate(descriptor,rows,memory,c)}
pub(super) fn description_witnesses(binding:&Value)->Vec<Value>{description::all_witnesses(binding)}
fn feature<'a>(tag:&'a str,key:&str)->Option<&'a str>{tag.split('|').find_map(|v|v.split_once('=').filter(|(k,_)|*k==key).map(|(_,v)|v))}
fn profiles(node:&Value,inventory:&Value)->Vec<(String,String,Value)>{if node["partOfSpeech"]!="PRON"{return vec![];}let Some(raw)=node["surface"].as_str().map(str::to_lowercase)else{return vec![];};let tag=node["tag"].as_str().unwrap_or("");let Some(source)=inventory["pronounProfiles"].get(&raw).and_then(Value::as_object)else{return vec![];};source.iter().filter_map(|(k,v)|{let(p,n)=k.split_once(':')?;let count=v.as_u64()?;if count==0||!matches!(p,"1"|"2"|"3")||!matches!(n,"Sing"|"Plur"){return None;}if feature(tag,"Person").is_some_and(|x|x!=p)||feature(tag,"Number").is_some_and(|x|x!=n){return None;}Some((p.to_owned(),n.to_owned(),json!({"originalForm":raw,"originalSpan":node["byteSpan"],"morphologicalProfile":tag,"person":p,"number":n,"sourceObservations":count,"sourceInventoryRevision":inventory["revision"],"sourceFitSha256":inventory["fitSha256"]})))}).collect()}
/// Exact original source morphology is independent of the predictive
/// dependency tag, whose compact dimensions omit several agreement features.
pub(super) fn original_token_morphology(s:&Interaction,node:&Value,inventory:&Value)->Option<Value>{
 let language=inventory["language"].as_str()?;if s.meaning_memory_grant==0||!control_language_structure::multilingual_pack::loaded(language){return None;}
 let pack=control_language_structure::multilingual_pack::get(language,s.meaning_memory_grant).ok()??;if pack.surface["revision"]!=inventory["revision"]{return None;}
 control_language_structure::source_morphosyntax::token_profiles(pack,node,s.meaning_memory_grant/4).ok()?
}
pub(super) fn retained_role_morphology(s:&Interaction,participant:&Value,language:&str)->Option<Value>{
 let original=&participant["actualSourceMorphologicalFeatures"];if !original.is_object(){return None;}
 let surface=participant["sourceHeadSurface"].as_str()?;let tag=participant["sourceHeadTag"].as_str()?;let pos=tag.split('|').next()?;let relation=original["actualSourceDependencyRelation"].as_str()?;
 if !control_language_structure::multilingual_pack::loaded(language)||s.meaning_memory_grant==0{return None;}
 let pack=control_language_structure::multilingual_pack::get(language,s.meaning_memory_grant).ok()??;
 let token=json!({"surface":surface,"tag":tag,"partOfSpeech":pos,"relation":relation,"byteSpan":original["originalTokenSpan"]});
 let current=original_token_morphology(s,&token,&pack.surface)?;
 if current["qualification"]!=original["qualification"]||current["actualOriginalRoleCompatibleProfiles"]!=original["actualOriginalRoleCompatibleProfiles"]||current["actualExactSourceDependencyRelation"]!=original["actualExactSourceDependencyRelation"]{return None;}Some(current)
}
/// An exact original source profile outranks the predictive compact tag.
/// If acquired role-compatible profiles disagree, preserve the unresolved
/// feature instead of manufacturing one from the model's best tag.
pub(super) fn qualified_feature(source:Option<&Value>,tag:&str,key:&str)->Option<String>{
 if let Some(source)=source.filter(|v|v["actualExactSourceDependencyRelation"]==true&&v["actualOriginalRoleCompatibleProfiles"].as_array().is_some_and(|r|!r.is_empty())){
  return control_language_structure::source_morphosyntax::unique_feature(source,key);
 }
 feature(tag,key).map(str::to_owned)
}
fn contextual_profiles(s:&Interaction,node:&Value,inventory:&Value)->Vec<(String,String,Value)>{
 let generic=profiles(node,inventory);let Some(source)=original_token_morphology(s,node,inventory).filter(|r|r["actualExactSourceDependencyRelation"]==true)else{return generic;};
 let Some(rows)=source["actualOriginalRoleCompatibleProfiles"].as_array()else{return generic;};let mut actual=BTreeMap::<(String,String),Value>::new();
 for row in rows{let Some((p,n))=row["features"]["Person"].as_str().zip(row["features"]["Number"].as_str())else{continue;};for person in p.split(',').filter(|v|matches!(*v,"1"|"2"|"3")){for number in n.split(',').filter(|v|matches!(*v,"Sing"|"Plur")){
  actual.entry((person.into(),number.into())).or_insert_with(||json!({"actualOriginalRoleSpecificMorphologicalProfile":row,"actualOriginalRoleSpecificMorphology":source,"originalForm":node["surface"],"originalSpan":node["byteSpan"],"person":person,"number":number,"sourceInventoryRevision":inventory["revision"],"sourceFitSha256":inventory["fitSha256"],"actualIndependentRoleObservation":true}));
 }}}
 if actual.is_empty(){return generic;}
 let compatible=generic.iter().filter(|(p,n,_)|actual.contains_key(&(p.clone(),n.clone()))).cloned().collect::<Vec<_>>();let conflict=!generic.is_empty()&&compatible.is_empty();
 // Exact source-role evidence can supply a genuinely observed pronoun
 // profile absent from a narrow generic inventory. A disagreement with
 // generic morphology is not silently discarded; both readings remain.
 let mut result=if conflict{generic}else{compatible};
 for ((person,number),receipt) in actual{if let Some(row)=result.iter_mut().find(|(p,n,_)|p==&person&&n==&number){row.2["actualOriginalRoleSpecificMorphology"]=source.clone();row.2["actualIndependentRoleProfile"]=receipt;}
  else if result.is_empty()||conflict||result.iter().all(|(p,n,_)|p!=&person||n!=&number){result.push((person,number,receipt));}}
 if conflict{for(_,_,receipt)in &mut result{receipt["actualOriginalRoleMorphologyConflictsWithGenericInventory"]=json!(true);}}
 result
}

pub(super) fn profile(node:&Value,inventory:&Value)->Option<(String,String,Value)>{let mut rows=profiles(node,inventory);if rows.len()==1{rows.pop()}else{None}}
pub(super) fn participant(node:&Value,inventory:&Value)->Option<&'static str>{
 let(p,n,_)=profile(node,inventory)?;match(p.as_str(),n.as_str()){("1","Sing"|"Plur")=>Some("owner"),("2",_)=>Some("assistant"),_=>None}
}
/// Every source-qualified person/number interpretation is evaluated over
/// the same actual occurrence. Direct conversational deixis and actual
/// third-person antecedents remain distinct alternatives; a plural form
/// may refer to a source-established plural entity but never invents one.
pub(super) fn resolve(s:&Interaction,node:&Value,inventory:&Value,slot:usize)->Option<Result<(Value,Value),Value>>{resolve_in_source(s,node,inventory,slot,&s.text)}
pub(super) fn resolve_in_source(s:&Interaction,node:&Value,inventory:&Value,slot:usize,original_clause:&str)->Option<Result<(Value,Value),Value>>{
 resolve_in_source_scoped(s,node,inventory,slot,original_clause,&Value::Null)
}
pub(super) fn resolve_in_source_scoped(s:&Interaction,node:&Value,inventory:&Value,slot:usize,original_clause:&str,anchors:&Value)->Option<Result<(Value,Value),Value>>{resolve_in_source_scoped_cancelable(s,node,inventory,slot,original_clause,anchors,None)}
pub(super) fn resolve_in_source_scoped_cancelable(s:&Interaction,node:&Value,inventory:&Value,slot:usize,original_clause:&str,anchors:&Value,cancel:Option<&AtomicBool>)->Option<Result<(Value,Value),Value>>{
 if node["partOfSpeech"]!="PRON"{return None;}if cancel.is_some_and(|c|c.load(Ordering::Acquire)){return Some(Err(json!({"kind":"foreign-reference-acquisition-interrupted","actualOriginalSourceReferencePreserved":true,"originalSpan":node["byteSpan"],"options":[]})));}let profiles=contextual_profiles(s,node,inventory);if profiles.is_empty(){return Some(Err(json!({"kind":"foreign-pronoun-unqualified","originalSpan":node["byteSpan"],"surface":node["surface"]})));}
 let language=inventory["language"].as_str().unwrap_or(&s.language).to_owned();let form=node["surface"].as_str()?.to_lowercase();let numbers=profiles.iter().filter(|(p,_,_)|p=="3").map(|(_,n,_)|n.clone()).collect::<BTreeSet<_>>();let actual_morphology=original_token_morphology(s,node,inventory);let genders=qualified_feature(actual_morphology.as_ref(),node["tag"].as_str().unwrap_or(""),"Gender").filter(|g|matches!(g.as_str(),"Masc"|"Fem"|"Neut"|"Com"));let local=node["byteSpan"][0].as_u64().zip(node["byteSpan"][1].as_u64());let shift=if original_clause==s.text{Some(0u64)}else{let spans=s.text.match_indices(original_clause).map(|(i,_)|i as u64).take(2).collect::<Vec<_>>();if let [i]=spans.as_slice(){Some(*i)}else{None}};let span=local.zip(shift).map(|((a,b),i)|json!([a.saturating_add(i),b.saturating_add(i)])).unwrap_or_default();let p=referent_context::Profile{language,form:form.clone(),numbers,gender:genders,slot,span:span.clone(),source_morphology:json!({"actualOriginalMorphologicalAlternatives":profiles,"originalSourceToken":node,"actualOriginalSourceMorphology":actual_morphology,"actualCurrentExplicitRoleOccurrences":anchors})};let key=referent_context::occurrence_key(s,&p);if key.is_none()&&!p.numbers.is_empty(){return Some(Err(json!({"kind":"foreign-pronoun-original-occurrence-unresolved","originalMentionSpan":span})));}let key=key.unwrap_or_else(||"generated-grammatical-participant-replay".into());let mut candidates=BTreeMap::<String,Value>::new();
 for(person,number,morphology) in &profiles{if person=="3"{continue;}let entity=if person=="2"{"you"}else if number=="Sing"{"i"}else{"we"};candidates.entry(entity.into()).or_insert_with(||json!({"entity":entity,"sourceMorphology":morphology,"participantDeixis":true,"actualSourceOccurrenceIdentity":key,"slot":slot,"originalMentionSpan":span}));}
 if !p.numbers.is_empty(){for (name,evidence) in referent_context::candidates_with_cancel(s,&p,cancel){let row=json!({"entity":name,"sourceMorphology":p.source_morphology,"evidence":evidence,"slot":slot,"actualSourceOccurrenceIdentity":key,"originalMentionSpan":span,"actualRequestedSourceNumbers":p.numbers,"actualRequestedSourceGender":p.gender});candidates.insert(name,row);}}
 let morphology_conflict=profiles.iter().any(|(_,_,r)|r["actualOriginalRoleMorphologyConflictsWithGenericInventory"]==true);let selected=s.discourse["namedReferences"][&key]["value"].as_str();let explicit_choice=selected.is_some_and(|v|candidates.contains_key(v));let contextual=if morphology_conflict||candidates.values().any(|v|v["participantDeixis"]==true){None}else{let mut choices=candidates.iter().filter(|(_,r)|r["evidence"]["actualSourceRoleContextSelection"]["actualCompleteRetainedSourceRoleSearch"]==true&&r["evidence"]["actualReferenceRequiresExplicitChoice"]!=true);choices.next().and_then(|(name,_)|choices.next().is_none().then(||name.clone()))};if candidates.len()==1&&!morphology_conflict&&candidates.values().next().is_some_and(|r|r["evidence"]["actualReferenceRequiresExplicitChoice"]!=true)||explicit_choice||contextual.is_some(){let(entity,mut row)=if let Some(chosen)=selected.filter(|v|candidates.contains_key(*v)){(chosen.to_owned(),candidates.remove(chosen).unwrap())}else if let Some(name)=contextual{let row=candidates.remove(&name).unwrap();(name,row)}else{candidates.into_iter().next().unwrap()};if row["evidence"].is_object(){row["evidence"]["actualOwnerConfirmedSourceOccurrenceReference"]=json!(explicit_choice);}return Some(Ok((json!(entity),row)));}
 Some(Err(json!({"kind":"foreign-reference-ambiguity","mention":key,"sourceMorphology":p.source_morphology,"slot":slot,"options":candidates.keys().collect::<Vec<_>>(),"sourceWitnesses":candidates,"originalMentionSpan":span,"actualRequestedSourceNumbers":p.numbers,"actualRequestedSourceGender":p.gender,"actualOriginalMorphologicalEvidenceConflict":morphology_conflict,"groupIdentityNotAssumed":true})))
}
/// A definite/demonstrative nominal description denotes an established
/// contextual entity only if its independently acquired nominal morphology
/// and exact native class membership both hold. Source-specific lexical
/// concepts are mapped by the existing proof-producing taxonomy, never by
/// a guessed cross-language string match. All eligible identities survive.
pub(super) fn resolve_nominal(s:&Interaction,nodes:&[Value],head:&Value,inventory:&Value,slot:usize,text:&str,raw:&str,local_span:&Value,ids:&BTreeSet<u64>,cancel:Option<&AtomicBool>,preserve:bool)->Option<Result<(Value,Value),Value>>{
 if head["partOfSpeech"]!="NOUN"||!registered_utterance(&s.source){return None;}let hid=head["id"].as_u64()?;
 let markers=nodes.iter().filter(|n|n["head"].as_u64()==Some(hid)&&n["relation"]=="det"&&n["partOfSpeech"]=="DET").filter_map(|n|{let source=original_token_morphology(s,n,inventory);let definite=source.as_ref().filter(|r|r["actualExactSourceDependencyRelation"]==true).is_some_and(|r|{let rows=r["actualOriginalRoleCompatibleProfiles"].as_array();rows.is_some_and(|rows|!rows.is_empty()&&rows.iter().all(|p|p["features"]["Definite"]=="Def"||p["features"]["PronType"]=="Dem"))})||feature(n["tag"].as_str().unwrap_or(""),"Definite")==Some("Def")||feature(n["tag"].as_str().unwrap_or(""),"PronType")==Some("Dem");definite.then_some((n,source))}).collect::<Vec<_>>();let [(marker,marker_morphology)]=markers.as_slice()else{return None;};
 if !ids.contains(&marker["id"].as_u64()?){return None;}
 let shift=if text==s.text{0}else{let hits=s.text.match_indices(text).map(|(i,_)|i as u64).take(2).collect::<Vec<_>>();let [i]=hits.as_slice()else{return None;};*i};
 let (a,b)=local_span[0].as_u64()?.checked_add(shift).zip(local_span[1].as_u64()?.checked_add(shift))?;if s.text.get(a as usize..b as usize)!=Some(raw){return None;}
 let language=inventory["language"].as_str()?;if !control_language_structure::multilingual_pack::loaded(language){return None;}
 let pack=control_language_structure::multilingual_pack::get(language,s.meaning_memory_grant).ok()??;if pack.surface["revision"]!=inventory["revision"]{return None;}
 let alias_slot=super::semantic_context::native_role_slot(head["relation"].as_str().unwrap_or("")).unwrap_or(slot);let alias=super::semantic_context::scoped_nominal_alias_resolution(s,raw,language,alias_slot,&json!([a,b]));let descriptor=match description::acquire(s,pack,nodes,head,marker,ids,text,&json!([a,b]),cancel){Some(v)=>v,None if alias.is_some()=>Value::Null,None=>return None};
 let noun_morphology=original_token_morphology(s,head,inventory);let number=qualified_feature(noun_morphology.as_ref(),head["tag"].as_str().unwrap_or(""),"Number");let gender=qualified_feature(noun_morphology.as_ref(),head["tag"].as_str().unwrap_or(""),"Gender");
 let profile=referent_context::Profile{language:language.into(),form:raw.to_lowercase(),numbers:number.filter(|n|matches!(n.as_str(),"Sing"|"Plur")).map(|n|BTreeSet::from([n])).unwrap_or_default(),gender,slot,span:json!([a,b]),source_morphology:json!({"actualOriginalNominalHead":head,"actualOriginalDefiniteMarker":marker,"actualOriginalDeterminerSourceMorphology":marker_morphology,"actualOriginalNominalSourceMorphology":noun_morphology,"actualSourceNominalDescription":descriptor,"nativeModelRevision":pack.model.revision,"sourceFitSha256":inventory["fitSha256"]})};
 let key=referent_context::occurrence_key(s,&profile)?;let mut candidates=BTreeMap::<String,Value>::new();let roles=role_discourse::live_roles(s);
 let proofs=s.knowledge.live_relation_beliefs("be",2,s.time).filter(|b|!b.epistemic.conditional()).map(|b|(b.atom.clone(),json!({"id":b.id,"atom":b.atom,"sources":b.sources}))).collect::<Vec<_>>();
 let mut resource_gap=None;
 let bindings=if descriptor.is_null(){BTreeMap::new()}else{match description::evaluate(&descriptor,&proofs,s.meaning_memory_grant,cancel){Ok(v)=>v,Err(e)=>{resource_gap=Some(e);BTreeMap::new()}}};
 for (entity,binding) in bindings{
  let Some(agreement)=referent_context::agreement(s,&profile,&entity,&roles)else{continue;};let witnesses=description::all_witnesses(&binding);
  if witnesses.is_empty(){continue;}
  let roots=witnesses.iter().flat_map(|w|w["sources"].as_array().into_iter().flatten().filter_map(Value::as_str)).map(str::to_owned).collect::<BTreeSet<_>>();
  let source=roots.iter().find(|r|registered_utterance(r)).cloned();
  let qualified=binding["actualCompleteDescriptionSupported"]==true;
  candidates.insert(entity.clone(),json!({"entity":entity,"sourceMorphology":profile.source_morphology,"slot":slot,"actualSourceOccurrenceIdentity":key,"originalMentionSpan":[a,b],"actualRequestedSourceNumbers":profile.numbers,"actualRequestedSourceGender":profile.gender,"actualNativeClassDescriptionReference":true,"actualSourceNominalDescription":descriptor,"actualAutomaticReferenceQualified":qualified,"evidence":{"entity":entity,"utteranceSource":source,"sourceRoots":roots,"mentionWitnesses":witnesses,"classWitnesses":witnesses,"actualSourceAgreement":agreement,"actualNoAnswerBasedIdentitySelection":true,"actualSourceDescriptionBinding":binding,"actualSourceNominalDescription":descriptor,"actualAutomaticReferenceQualified":qualified}}));
 }
 if let Some(alias)=alias{let rows=match alias{Ok(row)=>row["entity"].as_str().map(|name|BTreeMap::from([(name.to_owned(),row.clone())])).unwrap_or_default(),Err(row)=>row["sourceWitnesses"].as_object().into_iter().flat_map(|m|m.iter().map(|(k,v)|(k.clone(),v.clone()))).collect::<BTreeMap<_,_>>()};for(entity,mut evidence)in rows{let Some(agreement)=referent_context::agreement(s,&profile,&entity,&roles)else{continue;};evidence["actualSourceAgreement"]=agreement;evidence["actualAutomaticReferenceQualified"]=json!(true);if let Some(row)=candidates.get_mut(&entity){let mut roots=row["evidence"]["sourceRoots"].as_array().cloned().unwrap_or_default();for root in evidence["sourceRoots"].as_array().into_iter().flatten(){if !roots.contains(root){roots.push(root.clone());}}row["evidence"]["sourceRoots"]=json!(roots);let mut witnesses=row["evidence"]["mentionWitnesses"].as_array().cloned().unwrap_or_default();for witness in evidence["mentionWitnesses"].as_array().into_iter().flatten(){if !witnesses.contains(witness){witnesses.push(witness.clone());}}row["evidence"]["mentionWitnesses"]=json!(witnesses);row["actualIndependentUnchangedScopedRoleAlias"]=evidence.clone();row["evidence"]["actualIndependentUnchangedScopedRoleAlias"]=evidence;row["actualAutomaticReferenceQualified"]=json!(true);row["evidence"]["actualAutomaticReferenceQualified"]=json!(true);}else{candidates.insert(entity.clone(),json!({"entity":entity,"sourceMorphology":profile.source_morphology,"slot":slot,"actualSourceOccurrenceIdentity":key,"originalMentionSpan":[a,b],"actualOriginalMention":raw,"actualRequestedSourceNumbers":profile.numbers,"actualRequestedSourceGender":profile.gender,"actualNativeClassDescriptionReference":false,"actualSourceScopedCorrectionRoleAlias":true,"actualSourceNominalDescription":descriptor,"actualAutomaticReferenceQualified":true,"evidence":evidence}));}}}
 // A still-unresolved definite description can refer to an earlier
 // independently parsed clause of this same utterance. Preserve its
 // source scope and restrictions for the joint interpreter rather than
 // converting the descriptive phrase into an invented literal identifier.
 if candidates.is_empty()&&resource_gap.is_none()&&ids.len()==2{
  let earliest=nodes.iter().filter_map(|n|n["byteSpan"][0].as_u64()).min().unwrap_or(0);
  // No independently selected prior class clause exists at this site.
  // The unambiguous original nominal role can remain a literal source
  // label, preserving the existing ordinary first-use conversation path.
  if !preserve||earliest==0&&proofs.is_empty(){return None;}
 }
 let selected=s.discourse["namedReferences"][&key]["value"].as_str().filter(|v|candidates.contains_key(*v)).map(str::to_owned);
 let automatic=if resource_gap.is_none()&&candidates.len()==1{candidates.iter().next().filter(|(_,r)|r["actualAutomaticReferenceQualified"]==true).map(|(name,_)|name.clone())}else{None};
 if let Some(chosen)=selected.clone().or(automatic){let mut row=candidates.remove(&chosen)?;if selected.is_some(){row["evidence"]["actualOwnerConfirmedDescriptionReference"]=json!(true);}return Some(Ok((json!(chosen),row)));}
 Some(Err(json!({"kind":"foreign-reference-ambiguity","mention":key,"originalMentionSpan":[a,b],"originalMention":raw,"slot":slot,"options":candidates.keys().collect::<Vec<_>>(),"sourceWitnesses":candidates,"sourceMorphology":profile.source_morphology,"actualRequestedSourceNumbers":profile.numbers,"actualRequestedSourceGender":profile.gender,"actualNativeClassDescriptionReference":true,"actualSourceNominalDescription":descriptor,"actualAllEligibleClassMembersPreserved":resource_gap.is_none(),"actualDescriptionResourceGap":resource_gap,"actualAutomaticReferenceRequiresCompleteDescriptionProof":true})))
}
pub(super) fn roots(v:&Value)->BTreeSet<String>{let mut out=BTreeSet::new();for r in v["multilingualDiscourseReferences"].as_array().into_iter().flatten(){if let Some(root)=r["evidence"]["utteranceSource"].as_str(){out.insert(root.to_owned());}out.extend(r["evidence"]["sourceRoots"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));for w in r["evidence"]["mentionWitnesses"].as_array().into_iter().flatten(){out.extend(w["sources"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));}}out}
