//! Canonical argument-role projection for explicit present event passives.
//! Independent source morphology/dependency roles establish the construction;
//! no agent, lexical sense, temporal state or world identity is invented.
use crate::StructureModel;
use serde_json::{json,Value};
use std::collections::BTreeSet;
pub struct PassiveRoles{pub head:u64,pub agent:u64,pub patient:u64,pub case:u64,pub operators:BTreeSet<u64>,pub negative:bool,pub evidence:Value}
fn id(n:&Value)->Option<u64>{n["id"].as_u64()}
fn text<'a>(n:&Value,raw:&'a str)->Option<&'a str>{let a=n["byteSpan"][0].as_u64()?as usize;let b=n["byteSpan"][1].as_u64()?as usize;let v=raw.get(a..b)?;(n["surface"].as_str()==Some(v)).then_some(v)}
pub fn explicitly_quantified(n:&Value)->bool{let tag=n["tag"].as_str().unwrap_or("");tag.contains("PronType=Tot")||tag.contains("PronType=Neg")||tag.contains("NumType=")||n["partOfSpeech"]=="NUM"||n["relation"]=="nummod"||tag.contains("PronType=Ind")&&n["partOfSpeech"]=="DET"}
/// A passive without an explicit agent is not the same as a grounded binary
/// proposition. A state/result passive is also not normalized into an event.
/// Keep only actual grammatical present event passives with complete original
/// finite auxiliary, agent marking and polarity coverage.
pub fn present_passive(model:&StructureModel,graph:&Value,raw:&str)->Option<PassiveRoles>{
 if !matches!(model.language.as_str(),"en"|"fr"|"de"){return None;}let nodes=graph["tokens"].as_array()?;if nodes.len()>96||nodes.iter().any(|n|text(n,raw).is_none()){return None;}
 let root=nodes.iter().find(|n|n["head"]==0&&n["partOfSpeech"]=="VERB")?;let head=id(root)?;let tag=root["tag"].as_str()?;if !tag.contains("VerbForm=Part")||tag.contains("Mood=Imp"){return None;}
 let children=nodes.iter().filter(|n|n["head"].as_u64()==Some(head)).collect::<Vec<_>>();let patients=children.iter().copied().filter(|n|n["relation"]=="nsubj:pass").collect::<Vec<_>>();let agents=children.iter().copied().filter(|n|n["relation"]=="obl:agent").collect::<Vec<_>>();let auxiliaries=children.iter().copied().filter(|n|n["relation"]=="aux:pass"&&n["partOfSpeech"]=="AUX").collect::<Vec<_>>();let ([patient],[agent],[aux])=(patients.as_slice(),agents.as_slice(),auxiliaries.as_slice())else{return None;};let(patient_id,agent_id,aux_id)=(id(patient)?,id(agent)?,id(aux)?);
 let aux_tag=aux["tag"].as_str()?;if !aux_tag.contains("VerbForm=Fin")||!aux_tag.contains("Tense=Pres")||!aux_tag.contains("Mood=Ind"){return None;}
 let aux_lemma=match model.language.as_str(){"en"=>"be","fr"=>"être","de"=>"werden",_=>return None};let aux_form=text(aux,raw)?.to_lowercase();let lemmas=model.semantic.as_ref()?.lemmas(&aux_form);if aux_form!=aux_lemma&&!lemmas.iter().any(|x|x==aux_lemma){return None;}
 let cases=nodes.iter().filter(|n|n["head"].as_u64()==Some(agent_id)&&n["relation"]=="case"&&n["partOfSpeech"]=="ADP").collect::<Vec<_>>();let [case]=cases.as_slice()else{return None;};let case_id=id(case)?;let case_form=text(case,raw)?.to_lowercase();if !matches!((model.language.as_str(),case_form.as_str()),("en","by")|("fr","par")|("de","von")){return None;}if nodes.iter().any(|n|n["head"].as_u64()==Some(aux_id)||n["head"].as_u64()==Some(case_id)){return None;}
 let mut operators=BTreeSet::from([head,aux_id,case_id]);let mut negative_tokens=vec![];
 for n in children{let i=id(n)?;if i==patient_id||i==agent_id||i==aux_id{continue;}if n["relation"]=="punct"{operators.insert(i);continue;}let surface=text(n,raw)?.to_lowercase();if matches!(n["relation"].as_str(),Some("advmod"|"neg"))&&nodes.iter().all(|q|q["head"].as_u64()!=Some(i))&&matches!((model.language.as_str(),surface.as_str()),("en","not"|"n't")|("fr","ne"|"n'"|"n’"|"pas")|("de","nicht")){negative_tokens.push((i,surface));operators.insert(i);continue;}return None;}
 let negative=match(model.language.as_str(),negative_tokens.as_slice()){(_,[])=>false,("en",[(_,w)]) if matches!(w.as_str(),"not"|"n't")=>true,("de",[(_,w)]) if w=="nicht"=>true,("fr",rows) if rows.len()<=2&&rows.iter().filter(|(_,w)|w=="pas").count()==1&&rows.iter().all(|(_,w)|matches!(w.as_str(),"ne"|"n'"|"n’"|"pas"))=>true,_=>return None};
 Some(PassiveRoles{head,agent:agent_id,patient:patient_id,case:case_id,operators,negative,evidence:json!({"schema":"asterion.control.source-agent-patient-alternation/1","sourceLanguage":model.language,"sourceStructureRevision":model.revision,"actualOriginalPredicate":root,"actualPatientSubject":patient,"actualAgentOblique":agent,"actualPassiveAuxiliary":aux,"originalPassiveAuxiliaryLemma":aux_lemma,"actualOriginalAgentMarker":case,"actualNegativeScopeTokens":negative_tokens,"canonicalRoleOrder":["agent","patient"],"sourceVoiceAlternation":true,"presentEventPassive":true,"unexpressedAgentNotInvented":true,"entityIdentityNotEstablished":true,"quantifierAdmissionSeparate":true,"worldFactsAsserted":false,"externalEffectsAuthorized":false})})
}
