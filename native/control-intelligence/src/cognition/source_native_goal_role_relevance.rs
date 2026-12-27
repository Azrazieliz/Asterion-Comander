//! Native original goal-role relevance to unfamiliar source fields and artifact roles.
//! This is an independently acquired lexical concept bridge, not a provider
//! classifier, inferred response value, or permission to contact a service.
use serde_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet};
use std::sync::atomic::{AtomicBool,Ordering};
use control_language_structure::{lexical_knowledge,interlingual_bank};
type R<T>=Result<T,String>;
#[derive(Clone)]struct Role{word:String,span:Value,kind:String,concepts:BTreeMap<String,Value>}
pub(super) struct Matcher{roles:Vec<Role>,english:lexical_knowledge::Bank,cached:BTreeMap<String,BTreeSet<String>>,remaining:u64,initial:u64,source_sha:String,language:String,structure_revision:String,contract_sha:String,deferred:bool}
fn stopped(c:&AtomicBool)->R<()>{if c.load(Ordering::Acquire){Err("E_CANCELLED: native service objective concept acquisition".into())}else{Ok(())}}
fn span(v:&Value,text:&str)->Option<(usize,usize)>{let a=usize::try_from(v[0].as_u64()?).ok()?;let b=usize::try_from(v[1].as_u64()?).ok()?;(a<b&&text.get(a..b).is_some()).then_some((a,b))}
fn pos(v:&Value)->Option<(&'static str,&'static str)>{match v.as_str()?{"NOUN"|"PROPN"=>Some(("n","NOUN")),"ADJ"=>Some(("a","ADJ")),"VERB"=>Some(("v","VERB")),_=>None}}
impl Matcher{
 pub(super) fn acquire(text:&str,memory:u64,work:u64,c:&AtomicBool)->R<Option<Self>>{
  stopped(c)?;let cost=text.chars().count()as u64*4+32;if cost>work||memory<16<<20{return Ok(None);}
  let language=match control_language_structure::language_id_runtime::identify(text,memory/4){Ok(value)=>value["bestCandidate"].as_str().filter(|v|matches!(*v,"fr"|"de"|"ja")&&value["relativeSourceEvidenceQualified"]==true&&value["sourceEvidenceQualified"]==true).unwrap_or("en").to_owned(),Err(e)if e.starts_with("E_RESOURCE")=>"en".into(),Err(e)=>return Err(e)};
  let model=if language=="en"{match control_language_structure::embedded::model(memory/2){Ok(m)=>m,Err(e)if e.starts_with("E_RESOURCE")=>return Ok(None),Err(e)=>return Err(e)}}else{match control_language_structure::multilingual_pack::get(&language,memory/2){Ok(Some(p))=>&p.model,Ok(None)=>return Ok(None),Err(e)if e.starts_with("E_RESOURCE")=>return Ok(None),Err(e)=>return Err(e)}};
  let contract=match control_language_structure::discourse::original_request_contract(model,text,memory,c){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")=>return Ok(None),Err(e)=>return Err(e)};
  let mut english=lexical_knowledge::Bank::new(memory/4);let mut foreign=interlingual_bank::Bank::new(memory/3);
  let mut remaining=work-cost;let mut roles=Vec::new();let mut seen=BTreeSet::new();let mut deferred=false;
  let tokens=contract["sourceTokens"].as_array().map(Vec::as_slice).unwrap_or(&[]);
  for row in control_language_structure::discourse::requested_content_clauses(&contract){
   for role in row["originalArgumentRoles"].as_array().into_iter().flatten(){
    stopped(c)?;let role_name=role["role"].as_str().unwrap_or("");if !matches!(role_name,"obj"|"iobj"|"object"|"nsubj"|"nsubj:pass"|"subject"|"obl"|"obl:arg"){continue;}
    let Some((a,b))=span(&role["originalSpan"],text)else{continue;};
    let local=tokens.iter().filter(|t|span(&t["originalSpan"],text).is_some_and(|(lo,hi)|lo>=a&&hi<=b)).collect::<Vec<_>>();
    let ids=local.iter().filter_map(|t|t["tokenId"].as_u64()).collect::<BTreeSet<_>>();
    let heads=local.iter().filter(|t|t["predictedParent"].as_u64().is_none_or(|id|!ids.contains(&id))).collect::<Vec<_>>();
    for token in heads{
     if remaining==0{deferred=true;break;}remaining-=1;
     let Some((lo,hi))=span(&token["originalSpan"],text)else{continue;};let raw=&text[lo..hi];let Some((lexpos,sourcepos))=pos(&token["partOfSpeech"])else{continue;};
     if lexpos=="v"||!seen.insert((lo,hi,role_name.to_owned())){continue;}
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
  Ok(Some(Self{roles,english,cached:BTreeMap::new(),remaining,initial:work,source_sha:asterion_store::persistence::hash(text.as_bytes()),language,structure_revision,contract_sha,deferred}))
 }
 pub(super) fn used(&self)->u64{self.initial.saturating_sub(self.remaining)}
 pub(super) fn deferred(&self)->bool{self.deferred}
 pub(super) fn field(&mut self,label:&str,hint:&str,c:&AtomicBool)->R<Option<Value>>{
  let labels=super::contract_source::tokens(label);let clues=super::contract_source::tokens(hint);
  let mut witnesses=Vec::new();let mut goal_roles=BTreeSet::new();let mut matching_ids=BTreeSet::new();let mut field_complete=true;
  for word in labels.union(&clues){stopped(c)?;if self.remaining==0{self.deferred=true;field_complete=false;break;}self.remaining-=1;
   let inv=if let Some(row)=self.cached.get(word){row.clone()}else{
    let mut ids=BTreeSet::new();for pos in ["n","a"]{if self.remaining==0{self.deferred=true;field_complete=false;break;}self.remaining-=1;
     match self.english.original_candidates(word,pos,c){Ok(values)=>ids.extend(values.into_keys()),Err(e)if e.starts_with("E_CANCELLED")=>return Err(e),Err(_)=>{self.deferred=true;field_complete=false;}}
    }if !field_complete{return Ok(None);}self.cached.insert(word.clone(),ids.clone());ids
   };
   if inv.is_empty(){continue;}
   for role in &self.roles{if self.remaining==0{self.deferred=true;field_complete=false;break;}self.remaining-=1;
    let shared=role.concepts.keys().filter(|id|inv.contains(*id)).cloned().collect::<Vec<_>>();if shared.is_empty(){continue;}
    let mut exact=Vec::new();for id in &shared{if self.remaining==0{self.deferred=true;field_complete=false;break;}self.remaining-=1;
     match self.english.original_concept(id,c){Ok(Some(field))=>{exact.push(json!({"actualSharedOriginalLexicalConceptId":id,"originalGoalRoleConceptWitness":role.concepts[id],"actualOriginalFieldConceptWitness":field}));matching_ids.insert(id.clone());},Err(e)if e.starts_with("E_CANCELLED")=>return Err(e),_=>{self.deferred=true;field_complete=false;}}
    }
    if exact.is_empty(){continue;}goal_roles.insert(role.span.to_string());witnesses.push(json!({"actualOriginalGoalRole":role.kind,"exactOriginalGoalRoleText":role.word,"actualOriginalGoalRoleSpan":role.span,"actualOriginalServiceFieldLabelTerm":word,"actualOriginalFieldLabelNotDescription":labels.contains(word),"actualGoalOriginalSenseInventoryCount":role.concepts.len(),"actualFieldOriginalSenseInventoryCount":inv.len(),"actualOriginalSharedConceptWitnesses":exact,"unambiguousOriginalLexicalConceptAgreement":role.concepts.len()==1&&inv.len()==1&&shared.len()==1}));
   }
  }
  if witnesses.is_empty()||!field_complete{return Ok(None);}
  Ok(Some(json!({"schema":"asterion.control.native-original-service-output-role-grounding/1","actualOriginalObjectiveSha256":self.source_sha,"actualOriginalGoalLanguage":self.language,"actualOriginalNativeStructureRevision":self.structure_revision,"actualOriginalStructuralContractSha256":self.contract_sha,"actualOriginalServiceFieldLabel":label,"actualOriginalServiceFieldHint":hint,"actualMatchedOriginalGoalRoleCount":goal_roles.len(),"actualSharedOriginalLexicalConceptCount":matching_ids.len(),"actualOriginalRoleMeaningCandidates":witnesses,"actualOriginalRelevantRoleAndFieldInventoryComplete":true,"fieldSemanticRoleNotServiceResponseTruth":true,"networkOrConnectorExecutionAuthorized":false})))
 }
}
