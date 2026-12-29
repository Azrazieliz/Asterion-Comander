//! Current authorized source document semantic span reuse. A new question
//! still selects its own exact source spans; prior successful interpretations
//! are loaded only if original source, native model and current retained
//! conditional claims are identical. Completely unresolved reads are never cached. Exact partial source role
//! evidence may be reused without becoming a complete proposition.
use super::*;
const FIELD:&str="actualExactNativeDocumentSpanReadings";
use sha2::{Digest,Sha256};
use std::cell::OnceCell;
fn hash<T:Serialize>(v:&T)->String{
 struct Sink(Sha256);impl std::io::Write for Sink{fn write(&mut self,bytes:&[u8])->std::io::Result<usize>{self.0.update(bytes);Ok(bytes.len())}fn flush(&mut self)->std::io::Result<()>{Ok(())}}
 let mut sink=Sink(Sha256::new());serde_json::to_writer(&mut sink,v).expect("serializable native document pin");format!("{:x}",sink.0.finalize())
}
fn parser(s:&Interaction)->String{hash(&(env!("CONTROL_BUILD_INPUTS_SHA256"),&s.model))}
// Do not clone or serialize an entire retained world for each source span.
// A witness digest is computed once for the exact current immutable record.
struct Indexed<'a,T>{item:&'a T,digest:OnceCell<String>}
impl<'a,T:Serialize> Indexed<'a,T>{fn new(item:&'a T)->Self{Self{item,digest:OnceCell::new()}}fn digest(&self)->&str{self.digest.get_or_init(||hash(&json!(self.item)))}}
struct Witnesses<'a>{facts:BTreeMap<&'a str,Indexed<'a,Fact>>,rules:BTreeMap<&'a str,Indexed<'a,Rule>>}
impl<'a> Witnesses<'a>{fn new(s:&'a Interaction,source:&Source)->Self{
 let mut facts=BTreeMap::new();let mut rules=BTreeMap::new();
 for f in &s.knowledge.bases{if f.epistemic==Epistemic::Hypothesis&&f.sources.contains(&source.source_root){facts.entry(f.id.as_str()).or_insert_with(||Indexed::new(f));}}
 for r in &s.knowledge.rules{if r.epistemic==Epistemic::Hypothesis&&r.sources.contains(&source.source_root){rules.entry(r.id.as_str()).or_insert_with(||Indexed::new(r));}}
 Self{facts,rules}
}}
fn same_source(row:&Value,source:&Source)->bool{let v=&row["sourceIdentity"];v[0]==source.source_root&&v[1]==source.source_revision&&v[2]==source.source_sha256&&v[3]==json!(source.language)}
fn identity(source:&Source,parser:&str)->Value{json!([source.source_root,source.source_revision,source.source_sha256,source.language,parser])}
fn digest_row(row:&Value)->String{hash(&[&row["sourceIdentity"],&row["record"],&row["factDigestPins"],&row["ruleDigestPins"]])}
fn verified<'a>(s:&'a Interaction,source:&Source,row:&Value,parser:&str,witnesses:&Witnesses<'a>)->Option<(Vec<Fact>,Vec<Rule>)>{
 if row["sourceIdentity"]!=identity(source,parser)||row["digest"]!=digest_row(row){return None;}
 let record=&row["record"];let partial=record["state"]=="source-attributed-partial";if !partial&&record["state"]!="understood"||record["sourceRoot"]!=source.source_root||record["sourceRevision"]!=source.source_revision||record["sourceSha256"]!=source.source_sha256{return None;}
 let(a,b)=record["byteStart"].as_u64().zip(record["byteEnd"].as_u64())?;let span=source.text.get(a as usize..b as usize)?;if span.trim().is_empty(){return None;}
 let mut facts=Vec::new();let mut rules=Vec::new();
 for p in row["factDigestPins"].as_array()?{let id=p["id"].as_str()?;let indexed=witnesses.facts.get(id)?;let stored=indexed.item;
  if p["digest"]!=indexed.digest()||!stored.valid.contains(s.time){return None;}facts.push(stored.clone());}
 for p in row["ruleDigestPins"].as_array()?{let id=p["id"].as_str()?;let indexed=witnesses.rules.get(id)?;let stored=indexed.item;
  if p["digest"]!=indexed.digest(){return None;}rules.push(stored.clone());}
 if facts.is_empty()&&rules.is_empty(){return None;}if partial{if !rules.is_empty()||facts.iter().any(|f|{let body=f.atom.arguments.get(1).unwrap_or(&Value::Null);f.atom.negative||f.atom.predicate!="source_attributed_scoped_clause"||f.atom.arguments.first().and_then(Value::as_str)!=Some(source.source_root.as_str())||body["schema"]!="asterion.control.original-attributed-clause-meaning/1"||body["actualOriginalSentenceText"]!=span||body["actualOriginalSentenceSha256"]!=asterion_store::persistence::hash(span.as_bytes())||body["wholeSentenceTruthEstablished"]!=false}){return None;}}Some((facts,rules))
}
pub(super) fn current(s:&Interaction,source:&Source,memory:u64)->Result<Vec<Value>,String>{
 let rows=s.discourse[FIELD].as_array().map(Vec::as_slice).unwrap_or(&[]);if !rows.iter().any(|row|same_source(row,source)){return Ok(vec![]);}let parser=parser(s);let witnesses=Witnesses::new(s,source);let mut out=vec![];let mut extent=0u64;
 for row in rows.iter().filter(|row|same_source(row,source)){let Some((facts,rules))=verified(s,source,row,&parser,&witnesses)else{continue;};let candidate=json!({"record":row["record"],"facts":facts,"rules":rules});
  let bytes=crate::cognition::engineering::resident_bytes(&candidate)?;if extent.saturating_add(bytes)>memory/16{continue;}extent+=bytes;out.push(candidate);
 }Ok(out)
}
pub(super) fn retain(s:&mut Interaction,source_index:usize,result:&Value,memory:u64)->Result<(),String>{
 let Some(source)=s.evidence.sources.get(source_index)else{return Ok(());};if source.kind!="document"||source.historical_owner_provenance()?.is_some()||result["complete"]!=true{return Ok(());}
 let parser=parser(s);let source_pin=identity(source,&parser);let witnesses=Witnesses::new(s,source);let mut new_rows=BTreeMap::new();let mut order=Vec::new();
 for record in result["records"].as_array().into_iter().flatten().filter(|v|matches!(v["state"].as_str(),Some("understood"|"source-attributed-partial"))){
  let ids=|key:&str|record[key].as_array().into_iter().flatten().filter_map(Value::as_str).collect::<BTreeSet<_>>();
  let fids=ids("factIds");let rids=ids("ruleIds");let facts=fids.iter().filter_map(|id|witnesses.facts.get(id).map(|f|json!({"id":id,"digest":f.digest()}))).collect::<Vec<_>>();
  let rules=rids.iter().filter_map(|id|witnesses.rules.get(id).map(|r|json!({"id":id,"digest":r.digest()}))).collect::<Vec<_>>();
  if facts.len()!=fids.len()||rules.len()!=rids.len()||facts.is_empty()&&rules.is_empty(){continue;}
  let mut entry=json!({"sourceIdentity":source_pin,"record":record,"factDigestPins":facts,"ruleDigestPins":rules});entry["digest"]=json!(digest_row(&entry));
  if verified(s,source,&entry,&parser,&witnesses).is_none(){continue;}let Some(id)=record["id"].as_str()else{continue;};new_rows.insert(id,entry);order.push(id);
 }
 let replaced=new_rows.keys().copied().collect::<BTreeSet<_>>();let old=s.discourse[FIELD].as_array().map(Vec::as_slice).unwrap_or(&[]);
 let mut admitted=Vec::new();let mut used=0u64;
 for id in order.into_iter().rev(){let Some(row)=new_rows.remove(id)else{continue;};let bytes=crate::cognition::engineering::resident_bytes(&row)?;if used.saturating_add(bytes)>memory/32{continue;}used+=bytes;admitted.push(row);}
 for row in old{if row["sourceIdentity"]==source_pin&&row["record"]["id"].as_str().is_some_and(|id|replaced.contains(id)){continue;}let bytes=crate::cognition::engineering::resident_bytes(row)?;if used.saturating_add(bytes)>memory/32{continue;}used+=bytes;admitted.push(row.clone());}
 if !s.discourse.is_object(){s.discourse=json!({});}s.discourse[FIELD]=json!(admitted);Ok(())
}
