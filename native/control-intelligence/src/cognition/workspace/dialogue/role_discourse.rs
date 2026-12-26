//! Role-based pragmatic reference without equating a speaker and an
//! institution. Only live native source participants, compatible morphology
//! and explicitly possessed subject scope license the proposed reference.
use super::*;
const FIELD:&str="sourceRoleDiscourse";
fn source_row(s:&Interaction,p:&Value,source:&str,atoms:&[Atom])->Option<Value>{
 let entity=p["entity"].as_str()?;if entity.is_empty(){return None;}
 let role=p["role"].as_str()?;let slot=match role{"subject"=>0,"object"=>1,_=>return None};
 let witnesses=s.knowledge.bases.iter().filter(|f|f.valid.contains(s.time)&&!f.epistemic.conditional()&&f.sources.iter().any(|v|v==source)&&atoms.contains(&f.atom)&&if f.atom.predicate=="event_argument"{f.atom.arguments.get(1).and_then(Value::as_str)==Some(role)&&f.atom.arguments.get(2).and_then(Value::as_str)==Some(entity)}else if f.atom.predicate.starts_with("event_"){false}else{f.atom.arguments.get(slot).and_then(Value::as_str)==Some(entity)}).map(|f|json!({"factId":f.id,"atom":f.atom,"sources":f.sources})).take(8).collect::<Vec<_>>();
 if witnesses.is_empty(){return None;}
 Some(json!({"ownerSource":source,"participant":p,"actualSourceRoleWitnesses":witnesses}))
}
fn valid(s:&Interaction,r:&Value)->bool{
 let Some(src)=r["ownerSource"].as_str().filter(|v|registered_utterance(v))else{return false;};
 r["actualSourceRoleWitnesses"].as_array().is_some_and(|v|!v.is_empty()&&v.iter().all(|w|s.knowledge.bases.iter().any(|f|w["factId"]==f.id&&w["atom"]==json!(f.atom)&&f.sources.iter().any(|v|v==src)&&!f.epistemic.conditional()&&f.valid.contains(s.time))))
}
pub(super) fn retain(s:&Interaction,discourse:&mut Value){
 let mut prior=s.discourse[FIELD].as_array().into_iter().flatten().filter(|r|valid(s,r)).cloned().collect::<Vec<_>>();
 if s.meaning["act"]=="assert"&&s.phase=="done"&&registered_utterance(&s.source){
  let atoms=atoms(&s.meaning).unwrap_or_default();let mut new=s.meaning["sourceRoleParticipants"].as_array().into_iter().flatten().filter_map(|p|source_row(s,p,&s.source,&atoms)).collect::<Vec<_>>();
  // Multiple sentences share an utterance source; retain distinct facts
  // rather than erasing the first clause when the next clause is admitted.
  new.retain(|r|!prior.contains(r));new.append(&mut prior);prior=new;
 }
 prior.truncate(48);if !prior.is_empty(){discourse[FIELD]=json!(prior);}else{discourse.as_object_mut().map(|m|m.remove(FIELD));}
}
pub(super) fn surviving(s:&Interaction,removed:&BTreeSet<String>)->Value{json!(s.discourse[FIELD].as_array().into_iter().flatten().filter(|r|valid(s,r)&&r["ownerSource"].as_str().is_some_and(|v|!removed.contains(v))).cloned().collect::<Vec<_>>())}
fn number(p:&Value)->Option<&str>{let tag=p["sourceHeadTag"].as_str()?;if tag.contains("Number=Sing"){Some("singular")}else if tag.contains("Number=Plur"){Some("plural")}else{None}}
pub(super) fn resolve(s:&Interaction,word:&str,slot:usize,ask:bool)->Option<Value>{
 if slot!=0{return None;}
 let collective=ask&&word=="we";if !collective&&!matches!(word,"it"|"they"|"this"|"that"){return None;}
 let latest=s.discourse["source"].as_str();
 let mut candidates=BTreeMap::<String,Value>::new();
 for r in s.discourse[FIELD].as_array().into_iter().flatten().filter(|r|valid(s,r)&&r["participant"]["role"]=="subject"){
  if !collective&&latest.is_some_and(|v|r["ownerSource"]!=v){continue;}
  let p=&r["participant"];let name=p["entity"].as_str()?;if matches!(name,"i"|"me"|"you"|"we"|"us"|"they"){continue;}
  let compatible=if collective{p["sourcePossessiveMarkers"].as_array().into_iter().flatten().any(|m|m["tag"].as_str().is_some_and(|t|t.contains("Person=1")&&t.contains("Number=Plur"))||m["surface"].as_str().is_some_and(|v|v.eq_ignore_ascii_case("our")))}
  else{match word{"it"=>number(p)!=Some("plural"),"they"=>number(p)!=Some("singular"),_=>true}};
  if compatible{candidates.entry(name.into()).or_insert_with(||json!({"entity":name,"sourceRoleReference":r,"referenceExpression":word,"ownerCollectiveScopeProjection":collective,"speakerEntityNotEquatedWithParticipant":collective,"pragmaticReadingNotFactualIdentity":true}));}
 }
 if candidates.len()==1{candidates.into_values().next()}else{None}
}
/// A definite description may omit older source-attested modifiers while
/// retaining the actual nominal head. The selected identity is a contextual
/// reading, never a new assertion that all things in that category coincide.
pub(super) fn nominal_resolution(s:&Interaction,phrase:&str,slot:usize,ask:bool)->Option<Result<Value,Value>>{
 let words=phrase.split_whitespace().map(str::to_lowercase).collect::<Vec<_>>();let (lead,rest)=words.split_first()?;
 if !matches!(lead.as_str(),"the"|"this"|"that"|"these"|"those")||rest.is_empty(){return None;}
 let role=if slot==0{"subject"}else{"object"};let head=rest.last()?;let latest=s.discourse["source"].as_str();let mut candidates=BTreeMap::new();
 for r in s.discourse[FIELD].as_array().into_iter().flatten().filter(|r|valid(s,r)&&r["participant"]["role"]==role){
  let p=&r["participant"];let Some(name)=p["entity"].as_str()else{continue;};let Some(actual_head)=p["sourceHeadSurface"].as_str()else{continue;};
  if !actual_head.eq_ignore_ascii_case(head){continue;}let names=name.split_whitespace().map(str::to_lowercase).collect::<BTreeSet<_>>();
  if !rest.iter().all(|w|names.contains(w)){continue;}
  let exact=rest.join(" ")==name||words.join(" ")==name;let recent=latest.is_some_and(|v|r["ownerSource"]==v);
  if !ask&&!exact&&!recent{continue;}
  candidates.entry(name.to_owned()).or_insert_with(||json!({"entity":name,"sourceRoleReference":r,"referenceExpression":phrase,"originalNominalHead":actual_head,"exactSourceModifierSubset":true,"recentSourceRole":recent,"pragmaticReadingNotFactualIdentity":true}));
 }
 if candidates.is_empty(){return None;}
 if candidates.len()==1{return Some(Ok(candidates.into_values().next().unwrap()));}
 let recent=candidates.values().filter(|r|r["recentSourceRole"]==true).cloned().collect::<Vec<_>>();if let [r]=recent.as_slice(){return Some(Ok(r.clone()));}
 Some(Err(json!({"kind":"reference-resolution","mention":format!("source-role-description:{slot}"),"slot":slot,"surface":phrase,"options":candidates.keys().collect::<Vec<_>>(),"sourceWitnesses":candidates})))
}
pub(super) fn annotate(s:&Interaction,meaning:&mut Value){
 if !matches!(meaning["act"].as_str(),Some("assert"|"query"|"count-query"|"alternative-query")){return;}let ask=meaning["act"]!="assert";let words=s.text.split(|c:char|!c.is_alphabetic()).map(str::to_lowercase).collect::<BTreeSet<_>>();
 let mut references=vec![];for word in words{if let Some(r)=resolve(s,&word,0,ask){if atoms(meaning).unwrap_or_default().iter().any(|a|a.arguments.first()==Some(&r["entity"])){references.push(r);}}}
 let text=s.text.split_whitespace().map(|w|w.trim_matches(|c:char|!c.is_alphanumeric()).to_lowercase()).collect::<Vec<_>>();
 for (i,w) in text.iter().enumerate(){if !matches!(w.as_str(),"the"|"this"|"that"|"these"|"those"){continue;}for end in i+2..=(i+5).min(text.len()){let phrase=text[i..end].join(" ");for slot in 0..2{if let Some(Ok(r))=nominal_resolution(s,&phrase,slot,ask){if atoms(meaning).unwrap_or_default().iter().any(|a|a.arguments.get(slot)==Some(&r["entity"]))&&!references.contains(&r){references.push(r);}}}}}
 if !references.is_empty(){meaning["sourcePragmaticRoleReferences"]=json!(references);}
}
pub(super) fn roots(meaning:&Value)->BTreeSet<String>{meaning["sourcePragmaticRoleReferences"].as_array().into_iter().flatten().filter_map(|r|r["sourceRoleReference"]["ownerSource"].as_str().filter(|v|registered_utterance(v)).map(str::to_owned)).collect()}
