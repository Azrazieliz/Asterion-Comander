//! Current authorized source document semantic span reuse. A new question
//! still selects its own exact source spans; prior successful interpretations
//! are loaded only if original source, native model and current retained
//! conditional claims are identical. Completely unresolved reads are never cached. Exact partial source role
//! evidence may be reused without becoming a complete proposition.
use super::*;
const FIELD:&str="actualExactNativeDocumentSpanReadings";
fn hash(v:&Value)->String{asterion_store::persistence::hash(v.to_string().as_bytes())}
fn parser(s:&Interaction)->String{hash(&json!([env!("CONTROL_BUILD_INPUTS_SHA256"),s.model]))}
fn identity(source:&Source,parser:&str)->Value{json!([source.source_root,source.source_revision,source.source_sha256,source.language,parser])}
fn digest_row(row:&Value)->String{hash(&json!([row["sourceIdentity"],row["record"],row["factDigestPins"],row["ruleDigestPins"]]))}
fn verified<'a>(s:&'a Interaction,source:&Source,row:&Value,parser:&str)->Option<(Vec<Fact>,Vec<Rule>)>{
 if row["sourceIdentity"]!=identity(source,parser)||row["digest"]!=digest_row(row){return None;}
 let record=&row["record"];let partial=record["state"]=="source-attributed-partial";if !partial&&record["state"]!="understood"||record["sourceRoot"]!=source.source_root||record["sourceRevision"]!=source.source_revision||record["sourceSha256"]!=source.source_sha256{return None;}
 let(a,b)=record["byteStart"].as_u64().zip(record["byteEnd"].as_u64())?;let span=source.text.get(a as usize..b as usize)?;if span.trim().is_empty(){return None;}
 let mut facts=Vec::new();let mut rules=Vec::new();
 for p in row["factDigestPins"].as_array()?{let id=p["id"].as_str()?;let stored=s.knowledge.bases.iter().find(|f|f.id==id&&f.epistemic==Epistemic::Hypothesis&&f.sources.contains(&source.source_root))?;
  if p["digest"]!=hash(&json!(stored))||!stored.valid.contains(s.time){return None;}facts.push(stored.clone());}
 for p in row["ruleDigestPins"].as_array()?{let id=p["id"].as_str()?;let stored=s.knowledge.rules.iter().find(|r|r.id==id&&r.epistemic==Epistemic::Hypothesis&&r.sources.contains(&source.source_root))?;
  if p["digest"]!=hash(&json!(stored)){return None;}rules.push(stored.clone());}
 if facts.is_empty()&&rules.is_empty(){return None;}if partial{if !rules.is_empty()||facts.iter().any(|f|{let body=f.atom.arguments.get(1).unwrap_or(&Value::Null);f.atom.negative||f.atom.predicate!="source_attributed_scoped_clause"||f.atom.arguments.first().and_then(Value::as_str)!=Some(source.source_root.as_str())||body["schema"]!="asterion.control.original-attributed-clause-meaning/1"||body["actualOriginalSentenceText"]!=span||body["actualOriginalSentenceSha256"]!=asterion_store::persistence::hash(span.as_bytes())||body["wholeSentenceTruthEstablished"]!=false}){return None;}}Some((facts,rules))
}
pub(super) fn current(s:&Interaction,source:&Source,memory:u64)->Result<Vec<Value>,String>{
 let rows=s.discourse[FIELD].as_array().map(Vec::as_slice).unwrap_or(&[]);if rows.is_empty(){return Ok(vec![]);}let parser=parser(s);let mut out=vec![];let mut extent=0u64;
 for row in rows{let Some((facts,rules))=verified(s,source,row,&parser)else{continue;};let candidate=json!({"record":row["record"],"facts":facts,"rules":rules});
  let bytes=crate::cognition::engineering::resident_bytes(&candidate)?;if extent.saturating_add(bytes)>memory/16{continue;}extent+=bytes;out.push(candidate);
 }Ok(out)
}
pub(super) fn retain(s:&mut Interaction,source_index:usize,result:&Value,memory:u64)->Result<(),String>{
 let Some(source)=s.evidence.sources.get(source_index)else{return Ok(());};if source.kind!="document"||source.historical_owner_provenance()?.is_some()||result["complete"]!=true{return Ok(());}
 let parser=parser(s);let source_pin=identity(source,&parser);let mut rows=s.discourse[FIELD].as_array().cloned().unwrap_or_default();
 for record in result["records"].as_array().into_iter().flatten().filter(|v|matches!(v["state"].as_str(),Some("understood"|"source-attributed-partial"))){
  let ids=|key:&str|record[key].as_array().into_iter().flatten().filter_map(Value::as_str).collect::<BTreeSet<_>>();
  let fids=ids("factIds");let rids=ids("ruleIds");let facts=s.knowledge.bases.iter().filter(|f|fids.contains(f.id.as_str())).map(|f|json!({"id":f.id,"digest":hash(&json!(f))})).collect::<Vec<_>>();
  let rules=s.knowledge.rules.iter().filter(|r|rids.contains(r.id.as_str())).map(|r|json!({"id":r.id,"digest":hash(&json!(r))})).collect::<Vec<_>>();
  if facts.len()!=fids.len()||rules.len()!=rids.len()||facts.is_empty()&&rules.is_empty(){continue;}
  let mut entry=json!({"sourceIdentity":source_pin,"record":record,"factDigestPins":facts,"ruleDigestPins":rules});entry["digest"]=json!(digest_row(&entry));
  if verified(s,source,&entry,&parser).is_none(){continue;}rows.retain(|r|r["sourceIdentity"]!=source_pin||r["record"]["id"]!=record["id"]);rows.insert(0,entry);
 }
 let mut admitted=Vec::new();let mut used=0u64;for row in rows{let bytes=crate::cognition::engineering::resident_bytes(&row)?;if used.saturating_add(bytes)>memory/32{continue;}used+=bytes;admitted.push(row);}
 if !s.discourse.is_object(){s.discourse=json!({});}s.discourse[FIELD]=json!(admitted);Ok(())
}
