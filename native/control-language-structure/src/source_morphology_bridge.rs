//! Learn an independent lexical witness for grammatical features deliberately
//! omitted by a compact native tagger. Preserve missing and contradictory
//! evidence; never infer a person, gender, role, or sense from absence. Not
//! an external model, no inference-time annotation, doc name or entity IDs.
use serde::{Deserialize,Serialize};use std::collections::{BTreeMap,BTreeSet};use std::sync::atomic::{AtomicBool,Ordering};use sha2::{Sha256,Digest};
#[derive(Serialize,Deserialize)]pub struct Attestation{pub value:String,pub original_occurrences:u32,pub original_form_occurrences:u32,pub distinct_documents:u16}
#[derive(Serialize,Deserialize)]pub struct Bank{pub schema:String,pub original_sha256:String,pub held_genre:String,pub fit_documents:usize,pub tokens:u64,pub entries:BTreeMap<String,BTreeMap<String,Attestation>>,pub source_license_review_required:bool}
#[derive(Default)]struct Count{n:u32,docs:u16,last:usize}
#[derive(Default)]struct Form{n:u32,features:BTreeMap<String,BTreeMap<String,Count>>}
fn key(pos:&str,word:&str)->String{format!("{pos}\u{1f}{}",word.to_lowercase())}
pub fn acquire(text:&str,expected:&str,exclude:&str,cancel:&AtomicBool)->Result<Bank,String>{let sh=format!("{:x}",Sha256::digest(text.as_bytes()));if sh!=expected||text.len()>48<<20{return Err("E_SOURCE: original morphology source digest or size".into());}let mut doc=0usize;let mut in_scope=false;let mut ids=BTreeSet::new();let mut map=BTreeMap::<String,Form>::new();let mut tokens=0;
 for l in text.lines(){if let Some(d)=l.strip_prefix("# newdoc id = "){if !ids.insert(d){return Err("E_SOURCE: repeated original document identity".into());}in_scope=d.split('_').nth(1).is_some_and(|v|v!=exclude);if in_scope{doc+=1;}continue;}if !in_scope||l.is_empty()||l.starts_with('#'){continue;}if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: native source morphology".into());}let x=l.split('\t').collect::<Vec<_>>();if x.len()!=10||x[0].parse::<u32>().is_err()||!matches!(x[3],"PRON"|"NOUN"|"PROPN"|"VERB"|"AUX"|"ADJ"|"ADP"|"DET"|"ADV")||x[1].len()>96||x[1].contains('@')||x[1].contains("://"){continue;}
  tokens+=1;let form=map.entry(key(x[3],x[1])).or_default();form.n+=1;let lemma=x[2].to_lowercase();let mut f=vec![("lemma",lemma.as_str())];f.extend(x[5].split('|').filter_map(|s|s.split_once('=')).filter(|(k,_)|matches!(*k,"Person"|"PronType"|"Gender"|"Number")));for(k,v)in f{if v=="_"||v.is_empty()||v.contains(','){continue;}let c=form.features.entry(k.into()).or_default().entry(v.into()).or_default();c.n+=1;if c.last!=doc{c.last=doc;c.docs+=1;}}
 }let mut entries=BTreeMap::new();for(k,f)in map{let mut fields=BTreeMap::new();for(name,vs)in f.features{let Some((value,c))=vs.into_iter().max_by_key(|(_,c)|c.n)else{continue;};if c.docs>=3&&c.n as u64*100>=f.n as u64*95{fields.insert(name,Attestation{value,original_occurrences:c.n,original_form_occurrences:f.n,distinct_documents:c.docs});}}if !fields.is_empty(){entries.insert(k,fields);}}
 Ok(Bank{schema:"asterion.control.independently-attested-source-morphology/1".into(),original_sha256:sh,held_genre:exclude.into(),fit_documents:doc,tokens,entries,source_license_review_required:true})
}
impl Bank{pub fn evidence(&self,pos:&str,word:&str,field:&str)->Option<&Attestation>{self.entries.get(&key(pos,word))?.get(field)}}
