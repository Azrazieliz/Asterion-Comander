//! Native original goal-role relevance to unfamiliar source fields and artifact roles.
//! This is an independently acquired lexical concept bridge, not a provider
//! classifier, inferred response value, or permission to contact a service.
use serde_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet};
use std::sync::atomic::{AtomicBool,Ordering};
use control_language_structure::{lexical_knowledge,interlingual_bank};
type R<T>=Result<T,String>;
#[derive(Clone)]struct Role{word:String,span:Value,kind:String,concepts:BTreeMap<String,Value>}
pub(super) struct Matcher{roles:Vec<Role>,english:lexical_knowledge::Bank,foreign:interlingual_bank::Bank,cached:BTreeMap<String,BTreeMap<String,Value>>,cache_bytes:u64,cache_memory:u64,remaining:u64,initial:u64,source_sha:String,language:String,structure_revision:String,contract_sha:String,deferred:bool}
fn stopped(c:&AtomicBool)->R<()>{if c.load(Ordering::Acquire){Err("E_CANCELLED: native service objective concept acquisition".into())}else{Ok(())}}
fn span(v:&Value,text:&str)->Option<(usize,usize)>{let a=usize::try_from(v[0].as_u64()?).ok()?;let b=usize::try_from(v[1].as_u64()?).ok()?;(a<b&&text.get(a..b).is_some()).then_some((a,b))}
fn pos(v:&Value)->Option<(&'static str,&'static str)>{match v.as_str()?{"NOUN"|"PROPN"=>Some(("n","NOUN")),"ADJ"=>Some(("a","ADJ")),"VERB"=>Some(("v","VERB")),_=>None}}
impl Matcher{
 pub(super) fn acquire(text:&str,memory:u64,work:u64,c:&AtomicBool)->R<Option<Self>>{Self::acquire_roles(text,None,false,memory,work,c)}
 pub(super) fn acquire_scoped(text:&str,language:Option<&str>,memory:u64,work:u64,c:&AtomicBool)->R<Option<Self>>{Self::acquire_roles(text,language,true,memory,work,c)}
 fn acquire_roles(text:&str,language_hint:Option<&str>,include_predicates:bool,memory:u64,work:u64,c:&AtomicBool)->R<Option<Self>>{
  stopped(c)?;let cost=text.chars().count()as u64*4+32;if cost>work||memory<16<<20{return Ok(None);}
  let native_minimum=control_language_structure::language_id_runtime::minimum_memory()?;let identifier_memory=if include_predicates&&native_minimum<=memory/2{(memory/4).max(native_minimum)}else{memory/4};let fallback=language_hint.filter(|v|matches!(*v,"en"|"fr"|"de"|"ja")).unwrap_or("en");let language=match control_language_structure::language_id_runtime::identify(text,identifier_memory){Ok(value)=>value["language"].as_str().filter(|v|matches!(*v,"en"|"fr"|"de"|"ja")&&value["relativeSourceEvidenceQualified"]==true&&value["sourceEvidenceQualified"]==true).unwrap_or(fallback).to_owned(),Err(e)if e.starts_with("E_RESOURCE")=>fallback.into(),Err(e)=>return Err(e)};
  let model=if language=="en"{match control_language_structure::embedded::model(memory/2){Ok(m)=>m,Err(e)if e.starts_with("E_RESOURCE")=>return Ok(None),Err(e)=>return Err(e)}}else{match control_language_structure::multilingual_pack::get(&language,memory/2){Ok(Some(p))=>&p.model,Ok(None)=>return Ok(None),Err(e)if e.starts_with("E_RESOURCE")=>return Ok(None),Err(e)=>return Err(e)}};
  let contract=match control_language_structure::discourse::original_request_contract(model,text,memory,c){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")=>return Ok(None),Err(e)=>return Err(e)};
  let mut english=lexical_knowledge::Bank::new(memory/4);let mut foreign=interlingual_bank::Bank::new(memory/3);
  let mut remaining=work-cost;let mut roles=Vec::new();let mut seen=BTreeSet::new();let mut deferred=false;
  let tokens=contract["sourceTokens"].as_array().map(Vec::as_slice).unwrap_or(&[]);
  for row in control_language_structure::discourse::requested_content_clauses(&contract){
   let mut original_roles=row["originalArgumentRoles"].as_array().cloned().unwrap_or_default();if include_predicates&&row["predicateSpan"].is_array(){original_roles.push(json!({"role":"predicate","originalSpan":row["predicateSpan"]}));}
   for role in &original_roles{
    stopped(c)?;let role_name=role["role"].as_str().unwrap_or("");if !matches!(role_name,"obj"|"iobj"|"object"|"nsubj"|"nsubj:pass"|"subject"|"obl"|"obl:arg"|"predicate"){continue;}
    let Some((a,b))=span(&role["originalSpan"],text)else{continue;};
    let local=tokens.iter().filter(|t|span(&t["originalSpan"],text).is_some_and(|(lo,hi)|lo>=a&&hi<=b)).collect::<Vec<_>>();
    let ids=local.iter().filter_map(|t|t["tokenId"].as_u64()).collect::<BTreeSet<_>>();
    let heads=local.iter().filter(|t|t["predictedParent"].as_u64().is_none_or(|id|!ids.contains(&id))).collect::<Vec<_>>();
    for token in heads{
     if remaining==0{deferred=true;break;}remaining-=1;
     let Some((lo,hi))=span(&token["originalSpan"],text)else{continue;};let raw=&text[lo..hi];let Some((lexpos,sourcepos))=pos(&token["partOfSpeech"])else{continue;};
     if (lexpos=="v"&&role_name!="predicate")||!seen.insert((lo,hi,role_name.to_owned())){continue;}
     let mut concepts=BTreeMap::new();
     if language=="en"{
      let mut forms=model.semantic.as_ref().map(|m|m.lemmas(raw)).unwrap_or_default();forms.push(raw.to_lowercase());forms.sort();forms.dedup();
      for word in forms{if remaining==0{deferred=true;break;}remaining-=1;match english.original_candidates(&word,lexpos,c){Ok(ids)=>for id in ids.keys(){if remaining==0{deferred=true;break;}remaining-=1;if let Ok(Some(witness))=english.original_concept(id,c){concepts.entry(id.clone()).or_insert(witness);}},Err(e)if e.starts_with("E_CANCELLED")=>return Err(e),Err(_)=>{deferred=true;}}}
     }else{
      match foreign.english_senses(&language,raw,Some(sourcepos),c){Ok(rows)=>for witness in rows{if remaining==0{deferred=true;break;}remaining-=1;if let Some(id)=witness["englishSourceSynset"].as_str(){concepts.entry(id.to_owned()).or_insert(witness);}},Err(e)if e.starts_with("E_CANCELLED")=>return Err(e),Err(_)=>deferred=true}
     }
     if !concepts.is_empty(){roles.push(Role{word:raw.into(),span:json!([lo,hi]),kind:role_name.into(),concepts});}
    }
   }
  }
  if roles.is_empty()||deferred{return Ok(None);}
  let structure_revision=model.revision.clone();let contract_sha=asterion_store::persistence::hash(contract.to_string().as_bytes());
  Ok(Some(Self{roles,english,foreign,cached:BTreeMap::new(),cache_bytes:0,cache_memory:memory/8,remaining,initial:work,source_sha:asterion_store::persistence::hash(text.as_bytes()),language,structure_revision,contract_sha,deferred}))
 }
 pub(super) fn used(&self)->u64{self.initial.saturating_sub(self.remaining)}
 pub(super) fn deferred(&self)->bool{self.deferred}
 pub(super) fn field(&mut self,label:&str,hint:&str,c:&AtomicBool)->R<Option<Value>>{self.field_language(label,hint,"en",false,c)}
 pub(super) fn field_for_language(&mut self,label:&str,hint:&str,language:&str,c:&AtomicBool)->R<Option<Value>>{self.field_language(label,hint,language,true,c)}
 /// Ground lexical evidence against actual source roles, not an anonymous
 /// bag of description words. Distinct predicate/subject/object occurrences
 /// retain their own source spans even when they share the same spelling.
 /// This produces a conditional source alignment, never an identity proof.
 pub(super) fn attributed_clause(&mut self,body:&Value,c:&AtomicBool)->R<Option<Value>>{
  if body["schema"]!="asterion.control.original-attributed-clause-meaning/1"||body["conditionalOrModalScopeNotFlattened"]!=true{return Ok(None);}let lang=body["actualSourceLanguage"].as_str().unwrap_or("en");let predicate=body["actualOriginalPredicateSurface"].as_str().unwrap_or("");let args=body["actualOriginalRoleWitnesses"].as_array().cloned().unwrap_or_default();let hint=args.iter().filter_map(|r|r["actualOriginalRolePhrase"].as_str()).collect::<Vec<_>>().join(" ");let Some(mut evidence)=self.field_for_language(predicate,&hint,lang,c)?else{return Ok(None);};
  let mut source_roles=BTreeMap::<String,Vec<Value>>::new();for term in super::contract_source::tokens(predicate){source_roles.entry(term).or_default().push(json!({"actualOriginalSourceStructuralRole":"predicate","actualOriginalSourceRoleSpan":body["actualOriginalPredicateSpan"],"actualOriginalSourceRoleText":predicate}));}for row in args{let Some(label)=row["role"].as_str()else{continue;};let Some(phrase)=row["actualOriginalRolePhrase"].as_str()else{continue;};for term in super::contract_source::tokens(phrase){let role=json!({"actualOriginalSourceStructuralRole":label,"actualOriginalSourceRoleSpan":row["actualOriginalRoleHeadSpan"],"actualOriginalSourceRoleText":phrase,"actualOriginalSourceRoleCoveredTokenSpans":row["actualOriginalRoleTokenSpans"],"actualEmbeddedSourceClause":row["actualEmbeddedClauseRole"]});let values=source_roles.entry(term).or_default();if !values.contains(&role){values.push(role);}}}
  let mut aligned=BTreeSet::<String>::new();let mut unique=BTreeSet::<String>::new();let mut ambiguous=0usize;let mut unsupported=0usize;let compatible=|goal:&str,source:&str|{let goal=goal.split(':').next().unwrap_or("");let source=source.split(':').next().unwrap_or("");goal==source||matches!((goal,source),("object","obj")|("subject","nsubj")|("nsubj","subject")|("obj","object"))};if let Some(rows)=evidence["actualOriginalRoleMeaningCandidates"].as_array_mut(){for witness in rows{stopped(c)?;let term=witness["actualOriginalServiceFieldLabelTerm"].as_str().unwrap_or("");let goal=witness["actualOriginalGoalRole"].as_str().unwrap_or("");let alternatives=source_roles.get(term).cloned().unwrap_or_default();let matching=alternatives.iter().filter(|r|r["actualOriginalSourceStructuralRole"].as_str().is_some_and(|role|compatible(goal,role))).cloned().collect::<Vec<_>>();if alternatives.is_empty(){unsupported+=1;}if alternatives.len()>1{ambiguous+=1;}if !matching.is_empty(){aligned.insert(witness["actualOriginalGoalRoleSpan"].to_string());}if matching.len()==1&&alternatives.len()==1&&witness["unambiguousOriginalLexicalConceptAgreement"]==true{unique.insert(witness["actualOriginalGoalRoleSpan"].to_string());}witness["actualMatchedOriginalSourceRoleAlternatives"]=json!(alternatives);witness["actualStructurallyAlignedSourceRoleAlternatives"]=json!(matching);witness["actualSourceArgumentIdentityNotEstablishedByLexicalAlignment"]=json!(true);}}
  evidence["actualOriginalSyntacticRoleAlignedGoalCount"]=json!(aligned.len());evidence["actualUniqueLexicalAndStructuralRoleAlignmentCount"]=json!(unique.len());evidence["actualAmbiguousOriginalSourceTermOccurrenceCount"]=json!(ambiguous);evidence["actualOriginalRoleTermOccurrenceUnresolvedCount"]=json!(unsupported);evidence["actualSourceScopeOperatorsPreserved"]=json!({"actualOriginalLocalOperatorWitnesses":body["actualOriginalLocalOperatorWitnesses"],"actualOriginalClauseMarkers":body["actualOriginalClauseMarkers"],"actualOriginalRelatedClauseScopes":body["actualOriginalRelatedClauseScopes"],"actualCompetingScopeAlternatives":body["actualCompetingOriginalSourceRoleAndOperatorAlternatives"]});Ok(Some(evidence))
 }

 fn field_language(&mut self,label:&str,hint:&str,language:&str,include_verbs:bool,c:&AtomicBool)->R<Option<Value>>{
  if !matches!(language,"en"|"fr"|"de"|"ja"){return Ok(None);}
  let labels=super::contract_source::tokens(label);let clues=super::contract_source::tokens(hint);
  let mut witnesses=Vec::new();let mut goal_roles=BTreeSet::new();let mut matching_ids=BTreeSet::new();let mut field_complete=true;
  for word in labels.union(&clues){stopped(c)?;if self.remaining==0{self.deferred=true;field_complete=false;break;}self.remaining-=1;
   let key=format!("{language}:{}:{word}",include_verbs);let inv=if let Some(row)=self.cached.get(&key){row.clone()}else{
    let mut ids=BTreeMap::<String,Value>::new();let kinds=if include_verbs{&[("n","NOUN"),("a","ADJ"),("v","VERB")][..]}else{&[("n","NOUN"),("a","ADJ")][..]};for &(pos,source_pos) in kinds{if self.remaining==0{self.deferred=true;field_complete=false;break;}self.remaining-=1;
     if language=="en"{match self.english.original_candidates(word,pos,c){Ok(values)=>for(id,_)in values{ids.insert(id,Value::Null);},Err(e)if e.starts_with("E_CANCELLED")=>return Err(e),Err(_)=>{self.deferred=true;field_complete=false;}}}
     else{match self.foreign.english_senses(language,word,Some(source_pos),c){Ok(values)=>for witness in values{if let Some(id)=witness["englishSourceSynset"].as_str(){ids.entry(id.to_owned()).or_insert(witness);}},Err(e)if e.starts_with("E_CANCELLED")=>return Err(e),Err(_)=>{self.deferred=true;field_complete=false;}}}
    }if !field_complete{return Ok(None);}let extent=(key.len()as u64).saturating_add(128).saturating_add(serde_json::to_vec(&ids).map_err(|e|e.to_string())?.len()as u64*4);if self.cache_bytes.saturating_add(extent)<=self.cache_memory{self.cache_bytes+=extent;self.cached.insert(key,ids.clone());}ids
   };
   if inv.is_empty(){continue;}
   for role in &self.roles{if self.remaining==0{self.deferred=true;field_complete=false;break;}self.remaining-=1;
    let shared=role.concepts.keys().filter(|id|inv.contains_key(*id)).cloned().collect::<Vec<_>>();if shared.is_empty(){continue;}
    let mut exact=Vec::new();for id in &shared{if self.remaining==0{self.deferred=true;field_complete=false;break;}self.remaining-=1;
     match self.english.original_concept(id,c){Ok(Some(field))=>{exact.push(json!({"actualSharedOriginalLexicalConceptId":id,"originalGoalRoleConceptWitness":role.concepts[id],"actualOriginalFieldConceptWitness":field,"actualOriginalComparedSourceLanguage":language,"actualOriginalForeignFieldConceptWitness":inv.get(id)}));matching_ids.insert(id.clone());},Err(e)if e.starts_with("E_CANCELLED")=>return Err(e),_=>{self.deferred=true;field_complete=false;}}
    }
    if exact.is_empty(){continue;}goal_roles.insert(role.span.to_string());witnesses.push(json!({"actualOriginalGoalRole":role.kind,"exactOriginalGoalRoleText":role.word,"actualOriginalGoalRoleSpan":role.span,"actualOriginalServiceFieldLabelTerm":word,"actualOriginalFieldLabelNotDescription":labels.contains(word),"actualGoalOriginalSenseInventoryCount":role.concepts.len(),"actualFieldOriginalSenseInventoryCount":inv.len(),"actualOriginalSharedConceptWitnesses":exact,"unambiguousOriginalLexicalConceptAgreement":role.concepts.len()==1&&inv.len()==1&&shared.len()==1}));
   }
  }
  if witnesses.is_empty()||!field_complete{return Ok(None);}
  Ok(Some(json!({"schema":"asterion.control.native-original-service-output-role-grounding/1","actualOriginalObjectiveSha256":self.source_sha,"actualOriginalGoalLanguage":self.language,"actualOriginalNativeStructureRevision":self.structure_revision,"actualOriginalStructuralContractSha256":self.contract_sha,"actualOriginalServiceFieldLabel":label,"actualOriginalServiceFieldHint":hint,"actualComparedOriginalSourceLanguage":language,"actualMatchedOriginalGoalRoleCount":goal_roles.len(),"actualSharedOriginalLexicalConceptCount":matching_ids.len(),"actualOriginalRoleMeaningCandidates":witnesses,"actualOriginalRelevantRoleAndFieldInventoryComplete":true,"fieldSemanticRoleNotServiceResponseTruth":true,"networkOrConnectorExecutionAuthorized":false})))
 }
}
