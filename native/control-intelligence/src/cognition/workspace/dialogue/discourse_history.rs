//! Bounded grounded discourse focus memory. This is not a new factual
//! database: every antecedent is revalidated against live native proof
//! witnesses and typed descriptions are resolved by actual class evidence.
use super::*;
const FIELD:&str="groundedDiscourseHistory";
const SCHEMA:&str="asterion.control.grounded-discourse-history/1";
const MAX_FRAMES:usize=24;
const MAX_ATOMS:usize=64;
fn entity_mentions(atom:&Atom)->impl Iterator<Item=&str>{
 atom.arguments.iter().enumerate().filter(move |(slot,_)|match atom.predicate.as_str(){
  "event_argument"=>*slot==2,"event_relation"|"event_grammatical_tense"|"event_source_statement"=>false,
  "be"=>*slot==0,_=>true,
 }).filter_map(|(_,v)|v.as_str()).filter(|v|!matches!(*v,"i"|"me"|"you"|"we"|"us"))
}
fn live_witnesses(s:&Interaction,atom:&Atom)->Vec<Value>{
 let mut out=vec![];
 for b in s.knowledge.bases.iter().filter(|f|f.atom==*atom&&f.valid.contains(s.time)&&!f.epistemic.conditional()){
  out.push(json!({"atom":b.atom,"sources":b.sources,"id":b.id}));
 }
 for b in s.knowledge.beliefs.iter().flatten().filter(|f|f.atom==*atom&&f.valid.contains(s.time)&&!f.epistemic.conditional()){
  if !out.iter().any(|v|v["id"]==b.id){out.push(json!({"atom":b.atom,"sources":b.sources,"id":b.id}));}
 }
 out.truncate(8);out
}
fn source_span(v:&Value)->Option<(u64,u64)>{let a=v.as_array()?;if a.len()!=2{return None;}let start=a[0].as_u64()?;let end=a[1].as_u64()?;(end>start).then_some((start,end))}
fn frame(s:&str,span:Option<(u64,u64)>,rows:Vec<Value>)->Value{let mut f=json!({"schema":SCHEMA,"utteranceSource":s,"atoms":rows});if let Some((a,b))=span{f["originalUtteranceByteSpan"]=json!([a,b]);}f}
fn validate_frame(s:&Interaction,frame:&Value)->Option<Vec<(Atom,Vec<Value>)>>{
 if frame["schema"]!=SCHEMA||!registered_utterance(frame["utteranceSource"].as_str()?){return None;}
 let rows=frame["atoms"].as_array()?;if rows.is_empty()||rows.len()>MAX_ATOMS{return None;}
 let mut live=vec![];
 for row in rows{
  let atom=decode::<Atom>(&row["atom"],"past discourse proof atom").ok()?;
  if atom.validate(true).is_err(){return None;}
  let recorded=row["witnesses"].as_array()?;
  let witnesses=live_witnesses(s,&atom).into_iter().filter(|w|recorded.contains(w)).collect::<Vec<_>>();
  if !witnesses.is_empty(){live.push((atom,witnesses));}
 }
 if live.is_empty(){None}else{Some(live)}
}
/// Retain only the prior independently grounded and current independently
/// grounded frames. If evidence changes, drop revoked proof memberships
/// independently rather than treating an old source receipt as current fact.
pub(super) fn retain(s:&Interaction,discourse:&mut Value){
 let mut frames=vec![];
 for f in s.discourse[FIELD].as_array().into_iter().flatten().take(MAX_FRAMES){
  if let Some(live)=validate_frame(s,f){
   frames.push(frame(f["utteranceSource"].as_str().unwrap_or(""),source_span(&f["originalUtteranceByteSpan"]),live.into_iter().map(|(atom,witnesses)|json!({"atom":atom,"witnesses":witnesses})).collect()));
  }
 }
 if discourse["independentFocus"]==true{
  if let Some(source)=discourse["source"].as_str().filter(|id|registered_utterance(id)){
   let source=source.to_owned();let span=if source==s.source&&matches!(s.phase.as_str(),"done"|"blocked")&&s.meaning["act"]!="conversation-sequence"{Some((s.source_text_origin_offset,s.source_text_origin_offset.saturating_add(s.text.len()as u64)))}else{source_span(&discourse["focusSourceSpan"])};if let Some((a,b))=span{discourse["focusSourceSpan"]=json!([a,b]);}
   let mut seen=BTreeSet::new();let rows=discourse["focus"].as_array().into_iter().flatten().take(MAX_ATOMS).filter_map(|v|{
    let a=decode::<Atom>(v,"grounded discourse atom").ok()?;if a.validate(true).is_err()||!seen.insert(v.to_string()){return None;}
    let witnesses=live_witnesses(s,&a);(!witnesses.is_empty()).then(||json!({"atom":a,"witnesses":witnesses}))
   }).collect::<Vec<_>>();
   if !rows.is_empty(){
    frames.retain(|f|f["utteranceSource"]!=source||source_span(&f["originalUtteranceByteSpan"])!=span);
    frames.insert(0,frame(&source,span,rows));
   }
  }
 }
 frames.truncate(MAX_FRAMES);if !frames.is_empty(){discourse[FIELD]=json!(frames);}else if let Some(obj)=discourse.as_object_mut(){obj.remove(FIELD);}
}
fn class_name(v:&str)->String{
 let lower=v.to_lowercase();let mut words=lower.split_whitespace().collect::<Vec<_>>();
 if words.first().is_some_and(|w|matches!(*w,"a"|"an"|"the"|"this"|"that")){words.remove(0);}words.join(" ")
}
fn typed_witnesses(s:&Interaction,name:&str,class:&str)->Vec<Value>{
 let mut out=vec![];
 let mut classes=BTreeSet::new();for a in s.knowledge.bases.iter().map(|f|&f.atom).chain(s.knowledge.beliefs.iter().flatten().map(|b|&b.atom)){
  if a.negative||a.predicate!="be"||a.arguments.len()!=2||a.arguments[0]!=name||a.arguments[1].as_str().is_none_or(|v|class_name(v)!=class){continue;}
  if classes.insert(serde_json::to_string(a).unwrap_or_default()){
   // If the opposite is also evidenced, a typed reference cannot be
   // resolved merely by preferring the positive class assertion.
   let mut negative=a.clone();negative.negative=true;
   if live_witnesses(s,&negative).is_empty(){out.extend(live_witnesses(s,a));}
  }
 }
 out
}
pub(super) fn resolve(s:&Interaction,words:&[&str],slot:usize)->Option<Result<Value,Value>>{
 let [lead,tail @ ..]=words else{return None;};
 if !matches!(*lead,"this"|"that")||tail.is_empty(){return None;}
 if tail.iter().any(|w|!w.chars().all(|c|c.is_alphabetic()||matches!(c,'-'|'\''|'’'))){return None;}
 let class=tail.join(" ");if class.is_empty(){return None;}
 let mut frames=s.discourse[FIELD].as_array().cloned().unwrap_or_default();
 // Earlier versions of the context carry only the most recent focus.
 // Include it as a valid frame by rebuilding witnesses, never by trusting
 // an unattested prior label.
 let mut current=json!({});current["source"]=s.discourse["source"].clone();current["independentFocus"]=s.discourse["independentFocus"].clone();current["focus"]=s.discourse["focus"].clone();current["focusSourceSpan"]=s.discourse["focusSourceSpan"].clone();retain(s,&mut current);
 if let Some(rows)=current[FIELD].as_array(){frames=rows.clone();}
 // The latest utterance may contain several independently grounded clauses
 // with different referents. Recency between clauses is not an implicit
 // owner choice: consider every same-turn span before resolving a descriptor.
 let mut ordered_sources=vec![];for f in frames.iter().take(MAX_FRAMES){if let Some(source)=f["utteranceSource"].as_str(){if !ordered_sources.contains(&source){ordered_sources.push(source);}}}
 for source in ordered_sources{
  let mut candidates=BTreeMap::<String,Value>::new();for frame in frames.iter().take(MAX_FRAMES).filter(|f|f["utteranceSource"]==source){
   let Some(rows)=validate_frame(s,frame)else{continue;};
   for (atom,witnesses) in rows{for name in entity_mentions(&atom){let typed=typed_witnesses(s,name,&class);if typed.is_empty(){continue;}let row=candidates.entry(name.into()).or_insert_with(||json!({"entity":name,"mentionWitnesses":[],"classWitnesses":typed,"utteranceSource":frame["utteranceSource"],"originalMentionSpans":[]}));let retained=row["mentionWitnesses"].as_array_mut().unwrap();for w in &witnesses{if !retained.contains(w){retained.push(w.clone());}}if let Some((a,b))=source_span(&frame["originalUtteranceByteSpan"]){let span=json!([a,b]);let spans=row["originalMentionSpans"].as_array_mut().unwrap();if !spans.contains(&span){spans.push(span);}}}}
  }
  if candidates.is_empty(){continue;}
  let choice=s.discourse["namedReferences"][format!("typed-discourse:{slot}")]["value"].as_str();
  if candidates.len()==1||choice.is_some_and(|v|candidates.contains_key(v)){
   let (entity,evidence)=if let Some(chosen)=choice.filter(|v|candidates.contains_key(*v)){(chosen.to_owned(),candidates.remove(chosen).unwrap())}else{candidates.into_iter().next().unwrap()};
   return Some(Ok(json!({"entity":entity,"evidence":evidence,"descriptor":words.join(" "),"slot":slot,"schema":SCHEMA})));
  }
  return Some(Err(json!({"kind":"reference-resolution","mention":format!("typed-discourse:{slot}"),"slot":slot,"surface":words.join(" "),"options":candidates.keys().collect::<Vec<_>>(),"sourceWitnesses":candidates})));
 }
 Some(Err(json!({"kind":"typed-discourse-reference","descriptor":words.join(" "),"detail":"No current or prior independently grounded referent matches this description."})))
}
/// Attach the exact retained source receipts when a completed interpretation
/// used a demonstrated nominal descriptor. No existing meaning is modified.
pub(super) fn annotate(s:&Interaction,meaning:&mut Value){
 if !matches!(meaning["act"].as_str(),Some("query"|"assert")){return;}
 if let Some(obj)=meaning.as_object_mut(){obj.remove("groundedDiscourseReferences");}
 let words=s.text.split_whitespace().map(|w|w.trim_matches([',','.','?','!']).to_lowercase()).collect::<Vec<_>>();
 let mut receipts=vec![];
 for i in 0..words.len(){if !matches!(words[i].as_str(),"that"|"this"){continue;}
  for end in i+2..=words.len().min(i+6){
   let phrase=words[i..end].iter().map(String::as_str).collect::<Vec<_>>();
   for slot in 0..2{
    let candidate=match resolve(s,&phrase,slot){
     Some(Ok(row))=>Some(row),
     Some(Err(detail))=>meaning["clarifiedBy"]["value"].as_str().and_then(|v|{
        let evidence=detail["sourceWitnesses"].get(v)?;
        Some(json!({"entity":v,"evidence":evidence,"descriptor":phrase.join(" "),"slot":slot,"schema":SCHEMA}))
     }),
     None=>None,
    };
    if let Some(row)=candidate{
     for (atom_index,atom) in meaning["atoms"].as_array().into_iter().flatten().enumerate(){
      if atom["arguments"].as_array().and_then(|v|v.get(slot))==Some(&row["entity"]){
       let mut receipt=row.clone();receipt["atomIndex"]=json!(atom_index);
       if !receipts.contains(&receipt){receipts.push(receipt);}
      }
     }
    }
   }
  }
 }
 if !receipts.is_empty(){meaning["groundedDiscourseReferences"]=json!(receipts);}
}
/// Called after native knowledge has retracted the source, before ordinary
/// discourse objects are reset. Preserve only independently surviving frame
/// sources and verified atom witnesses; never copy a removed focus receipt.
pub(super) fn surviving(s:&Interaction,removed:&BTreeSet<String>)->Value{
 let rows=s.discourse[FIELD].as_array().into_iter().flatten().take(MAX_FRAMES).filter_map(|f|{
  let source=f["utteranceSource"].as_str()?;if removed.contains(source){return None;}
  let live=validate_frame(s,f)?;
  Some(frame(source,source_span(&f["originalUtteranceByteSpan"]),live.into_iter().map(|(atom,witnesses)|json!({"atom":atom,"witnesses":witnesses})).collect()))
 }).collect::<Vec<_>>();json!(rows)
}

/// A statement whose entity came from prior grounded discourse depends on
/// the source roots that fixed its identity. Native source withdrawal must
/// be able to remove every such dependent statement, not relabel it.
pub(super) fn reference_sources(meaning:&Value)->BTreeSet<String>{
 let mut sources=BTreeSet::new();
 for row in meaning["groundedDiscourseReferences"].as_array().into_iter().flatten(){
  if let Some(source)=row["evidence"]["utteranceSource"].as_str().filter(|v|registered_utterance(v)){sources.insert(source.into());}
  for witness in ["mentionWitnesses","classWitnesses"].into_iter().flat_map(|key|row["evidence"][key].as_array().into_iter().flatten()){
   for source in witness["sources"].as_array().into_iter().flatten().filter_map(Value::as_str){sources.insert(source.into());}
  }
 }
 sources
}
