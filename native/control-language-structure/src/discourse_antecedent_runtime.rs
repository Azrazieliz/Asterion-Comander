//! Ground all inputs to the learned reference ranker in original source spans
//! and native predicted grammatical features. No oracle mention boundaries,
//! gold roles, chain identities, domains or expected answers at inference.
use crate::discourse_antecedent_learning::{self as learned,Token,Candidate,Model};use serde::{Deserialize,Serialize};use serde_json::{json,Value};use std::collections::{BTreeMap,BTreeSet};use std::sync::atomic::{AtomicBool,Ordering};use sha2::{Sha256,Digest};
#[derive(Deserialize,Serialize)]pub struct Turn{pub id:String,pub text:String,pub speaker:Option<String>,pub source_graph_revision:String,pub original_text_sha256:String,pub tokens:Vec<Value>}
fn ascii_feature<'a>(tag:&'a str,key:&str)->&'a str{tag.split('|').filter_map(|s|s.split_once('=')).find(|(k,_)|*k==key).map(|(_,v)|v).unwrap_or("")}
struct Observed{token:Token,turn:usize,position:usize,origin:String,speaker:Option<String>}
pub fn read(m:&Model,turns:&[Turn],grant:u64,diagnostics:bool,cancel:&AtomicBool)->Result<Value,String>{read_with_original_morphology(m,turns,grant,diagnostics,None,cancel)}
#[derive(Serialize)]pub struct Observation{pub reference:Token,pub candidates:Vec<Candidate>,pub original_reference_span:String,pub native_source_graph_revision:String,pub original_person_witness:Value}
/// A verbal referent denotes the speaker's *description* of an event. It
/// does not establish that the event happened. Source anchors are actual
/// parsed byte spans and direct dependents, not a synthetic event label.
#[derive(Clone,Copy,PartialEq,Eq)]pub enum ReferentSpace{Nominals,NominalsAndDescribedEvents}
fn event_relation(r:&str)->bool{matches!(r,"root"|"conj"|"advcl"|"xcomp"|"ccomp"|"acl"|"parataxis")}
fn source_event(turns:&[Turn],candidate:&Candidate)->Option<Value>{
 if candidate.token.pos!="VERB"||!event_relation(&candidate.token.role){return None;}let(sid,span)=candidate.source_token.rsplit_once(':')?;let(a,b)=span.split_once('-')?;let(a,b)=(a.parse::<u64>().ok()?,b.parse::<u64>().ok()?);let t=turns.iter().find(|t|t.id==sid)?;let head=t.tokens.iter().find(|v|v["byteSpan"][0]==a&&v["byteSpan"][1]==b&&v["partOfSpeech"]=="VERB")?;let mut parts=vec![];let mut total=0usize;
 for x in t.tokens.iter().filter(|x|x["head"]==head["id"]){total+=1;if parts.len()<24{parts.push(json!({"surface":x["surface"],"sourceByteSpan":x["byteSpan"],"observedGrammaticalRelation":x["relation"]}));}}
 Some(json!({"schema":"asterion.control.source-described-event-anchor/1","originalUtterance":t.id,"originalTextSha256":t.original_text_sha256,"observedHead":head["surface"],"headByteSpan":head["byteSpan"],"headGrammaticalRelation":head["relation"],"directSourceDependents":parts,"omittedDependentCount":total.saturating_sub(24),"nativeStructureRevision":t.source_graph_revision,"truthOfDescribedEventEstablished":false,"completeSemanticEventInterpretation":false}))
}
/// Lab and ordinary dialogue read the same source frame. Learning may attach
/// an independently sourced correction AFTER extraction; this observer never
/// receives a target, a model, an annotation or a candidate identity decision.
pub fn source_frames(turns:&[Turn],grant:u64,bank:Option<&crate::source_morphology_bridge::Bank>,cancel:&AtomicBool)->Result<Vec<Observation>,String>{
 source_frames_for_scope(turns,grant,bank,ReferentSpace::Nominals,cancel)
}
pub fn source_frames_for_scope(turns:&[Turn],grant:u64,bank:Option<&crate::source_morphology_bridge::Bank>,scope:ReferentSpace,cancel:&AtomicBool)->Result<Vec<Observation>,String>{
 let events=scope==ReferentSpace::NominalsAndDescribedEvents;
 if bank.is_some_and(|b|b.schema!="asterion.control.independently-attested-source-morphology/1"||b.original_sha256.len()!=64){return Err("E_SOURCE: native original morphology identity".into());}
 if turns.is_empty()||turns.len()>12||grant<6<<20{return Err("E_RESOURCE: native discourse turns or candidate".into());}
 let mut prior=Vec::<Observed>::new();let mut frequency=BTreeMap::<String,u16>::new();let mut rows=vec![];let mut retained=0usize;let mut seen=BTreeSet::new();let mut position=0usize;
 for(si,turn)in turns.iter().enumerate(){if turn.id.is_empty()||turn.id.len()>128||!seen.insert(&turn.id)||turn.text.len()>16384||turn.tokens.len()>512||turn.source_graph_revision.is_empty()||format!("{:x}",Sha256::digest(turn.text.as_bytes()))!=turn.original_text_sha256{return Err("E_SOURCE: native discourse source identity".into());}
  let mut tokenforms=vec![];let mut last=0usize;for(i,v)in turn.tokens.iter().enumerate(){let a=v["byteSpan"][0].as_u64().ok_or("E_SOURCE: native token start")?as usize;let b=v["byteSpan"][1].as_u64().ok_or("E_SOURCE: native token end")?as usize;if v["id"].as_u64()!=Some(i as u64+1)||a<last||a>=b||turn.text.get(a..b)!=v["surface"].as_str()||v["head"].as_u64().is_none_or(|h|h as usize>turn.tokens.len()){return Err("E_SOURCE: native token span or head mismatch".into());}last=b;tokenforms.push(v["surface"].as_str().unwrap().to_lowercase());}
  let lemmas=turn.tokens.iter().enumerate().map(|(i,v)|bank.and_then(|b|b.evidence(v["partOfSpeech"].as_str().unwrap_or(""),&tokenforms[i],"lemma")).map(|x|x.value.clone()).unwrap_or_else(||tokenforms[i].clone())).collect::<Vec<_>>();
  for(i,v)in turn.tokens.iter().enumerate(){if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: native discourse token projection".into());}position+=1;
   let pos=v["partOfSpeech"].as_str().ok_or("E_SOURCE: native source tag")?;let tag=v["tag"].as_str().ok_or("E_SOURCE: native morphology")?;let b=v["byteSpan"][1].as_u64().unwrap();let a=v["byteSpan"][0].as_u64().unwrap();let source=format!("{}:{a}-{b}",turn.id);
   let word=tokenforms[i].clone();let attested=|field:&str|{let native=ascii_feature(tag,field);if !native.is_empty(){native.to_owned()}else{bank.and_then(|b|b.evidence(pos,&word,field)).map(|a|a.value.clone()).unwrap_or_default()}};let head=v["head"].as_u64().unwrap()as usize;let token=Token{word:word.clone(),lemma:lemmas[i].clone(),pos:pos.into(),role:v["relation"].as_str().unwrap_or("").split(':').next().unwrap_or("").into(),number:attested("Number"),gender:attested("Gender"),governor:head.checked_sub(1).and_then(|j|lemmas.get(j)).cloned().unwrap_or_default(),previous:i.checked_sub(1).and_then(|j|lemmas.get(j)).cloned().unwrap_or_default(),next:lemmas.get(i+1).cloned().unwrap_or_default()};
   prior.retain(|p|si-p.turn<=4&&position-p.position<=96);
   if pos=="PRON"&&((attested("Person")=="3"&&attested("PronType")=="Prs")||(events&&attested("PronType")=="Dem"))&&!prior.is_empty(){
    let candidates=prior.iter().rev().take(24).map(|p|Candidate{token:p.token.clone(),distance:(position-p.position)as u16,sentences_back:(si-p.turn)as u16,speaker_relation:match(&turn.speaker,&p.speaker){(Some(a),Some(b))if a==b=>"same",(Some(_),Some(_))=>"different",_=>"unknown"}.into(),previous_lemma_mentions:*frequency.get(&p.token.lemma).unwrap_or(&0),source_token:p.origin.clone()}).collect::<Vec<_>>();let frame=Observation{reference:token.clone(),candidates,original_reference_span:source.clone(),native_source_graph_revision:turn.source_graph_revision.clone(),original_person_witness:json!(bank.and_then(|b|b.evidence(pos,&word,"Person")))};retained=retained.saturating_add(serde_json::to_vec(&frame).map_err(|e|e.to_string())?.len());if retained.saturating_mul(8)>grant as usize{return Err("E_RESOURCE: native discourse observations exceed grant".into());}rows.push(frame);
   }
   if (matches!(pos,"NOUN"|"PROPN")||(events&&pos=="VERB"&&event_relation(&token.role)))&&!word.contains('@')&&!word.contains("://")&&word.len()<=256{*frequency.entry(token.lemma.clone()).or_default()+=1;prior.push(Observed{token,turn:si,position,origin:source,speaker:turn.speaker.clone()});if prior.len()>24{prior.remove(0);}}
  }
 }
 Ok(rows)
}
pub fn read_with_original_morphology(m:&Model,turns:&[Turn],grant:u64,diagnostics:bool,bank:Option<&crate::source_morphology_bridge::Bank>,cancel:&AtomicBool)->Result<Value,String>{
 if m.schema!="asterion.control.learned-original-discourse-antecedent-ranker/1"{return Err("E_SOURCE: discourse ranker schema".into());}let mut rows=vec![];
 let scope=match m.source["referentSpace"].as_str(){None|Some("nominal")=>ReferentSpace::Nominals,Some("nominal-and-described-event")=>ReferentSpace::NominalsAndDescribedEvents,_=>return Err("E_SOURCE: unsupported referent training scope".into())};
 for frame in source_frames_for_scope(turns,grant,bank,scope,cancel)?{let mut r=learned::rank_observed(m,&frame.reference,&frame.candidates,grant,diagnostics)?;
 if scope==ReferentSpace::NominalsAndDescribedEvents{
  if diagnostics{if let Some(opts)=r.as_object_mut().and_then(|o|o.remove("nativeNominalSourceOptions")){r["nativeSourceOptions"]=opts;}r["unacceptedTopReferentKindForMeasurementOnly"]=json!(r["unacceptedTopSourceTokenForMeasurementOnly"].as_str().and_then(|k|frame.candidates.iter().find(|c|c.source_token==k)).map(|c|if c.token.pos=="VERB"{"described-event"}else{"nominal"}));}
  if let Some(c)=r["sourceCandidateToken"].as_str().and_then(|k|frame.candidates.iter().find(|c|c.source_token==k)){if c.token.pos=="VERB"{let anchor=source_event(turns,c).ok_or("E_SOURCE: accepted event lacks original head")?;r["referentKind"]=json!("described-event");r["originalDescribedEvent"]=anchor;}else{r["referentKind"]=json!("nominal");}}
 }
 r["originalReferenceSpan"]=json!(frame.original_reference_span);r["nativeSourceGraphRevision"]=json!(frame.native_source_graph_revision);r["goldLemmaUsed"]=json!(false);r["originalSourceMorphology"]=json!(bank.map(|b|&b.original_sha256));r["originalPersonWitness"]=frame.original_person_witness;rows.push(r);}
 Ok(json!({"schema":"asterion.control.raw-source-discourse-reference-hypotheses/1","originalSourceTurns":turns.len(),"originalNativeTokens":turns.iter().map(|t|t.tokens.len()).sum::<usize>(),"referenceProposals":rows,"nativePredictedStructureNotGoldAnnotations":true,"referenceIdentityEstablished":false,"crossTurnMemoryWrite":false,"worldFactsAsserted":false,"externalEffectsAuthorized":false,"productionActivation":false}))
}
