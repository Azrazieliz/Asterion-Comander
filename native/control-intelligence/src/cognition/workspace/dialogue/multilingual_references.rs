//! Shared discourse references from original language morphology. A foreign
//! pronoun is not a new literal entity. A third-person reading needs a live,
//! independently grounded antecedent; unresolved alternatives are preserved.
use super::*;
fn feature<'a>(tag:&'a str,key:&str)->Option<&'a str>{tag.split('|').find_map(|v|v.split_once('=').filter(|(k,_)|*k==key).map(|(_,v)|v))}
pub(super) fn profile(node:&Value,inventory:&Value)->Option<(String,String,Value)>{
 if node["partOfSpeech"]!="PRON"{return None;}
 let raw=node["surface"].as_str()?.to_lowercase();let tag=node["tag"].as_str().unwrap_or("");
 let source=inventory["pronounProfiles"].get(&raw)?.as_object()?;
 let persons=source.iter().filter_map(|(k,v)|{let (p,n)=k.split_once(':')?;let count=v.as_u64()?;if count==0||!matches!(p,"1"|"2"|"3")||!matches!(n,"Sing"|"Plur"){return None;}if feature(tag,"Person").is_some_and(|x|x!=p)||feature(tag,"Number").is_some_and(|x|x!=n){return None;}Some((p.to_owned(),n.to_owned(),count))}).collect::<Vec<_>>();
 let [(person,number,count)]=persons.as_slice()else{return None;};
 Some((person.clone(),number.clone(),json!({"originalForm":raw,"originalSpan":node["byteSpan"],"morphologicalProfile":tag,"person":person,"number":number,"sourceObservations":count,"sourceInventoryRevision":inventory["revision"],"sourceFitSha256":inventory["fitSha256"]})))
}
pub(super) fn participant(node:&Value,inventory:&Value)->Option<&'static str>{
 let(p,n,_)=profile(node,inventory)?;match(p.as_str(),n.as_str()){("1","Sing"|"Plur")=>Some("owner"),("2",_)=>Some("assistant"),_=>None}
}
fn supported(s:&Interaction,atom:&Atom)->Vec<Value>{
 let mut out=vec![];if s.knowledge.beliefs.iter().flatten().any(|b|b.atom==atom.opposite()&&!b.epistemic.conditional()&&b.valid.contains(s.time)){return out;}
 for b in s.knowledge.beliefs.iter().flatten().filter(|b|b.atom==*atom&&!b.epistemic.conditional()&&b.valid.contains(s.time)){out.push(json!({"atom":b.atom,"id":b.id,"sources":b.sources}));if out.len()>=8{break;}}
 out
}
fn entities(s:&Interaction,slot:usize)->BTreeMap<String,Value>{
 // Pronoun subject and object have different grammatical slots but can
 // refer to any focused participant. Prefer the corresponding slot only if
 // it yields a unique independently supported referent in the newest frame.
 let rows=s.discourse["groundedDiscourseHistory"].as_array().cloned().unwrap_or_default();
 for frame in rows{
  let Some(src)=frame["utteranceSource"].as_str().filter(|v|registered_utterance(v))else{continue;};let mut all=BTreeMap::new();let mut matching=BTreeMap::new();
  for r in frame["atoms"].as_array().into_iter().flatten(){
   let Ok(atom)=decode::<Atom>(&r["atom"],"multilingual reference antecedent")else{continue;};let witnesses=supported(s,&atom);if witnesses.is_empty(){continue;}
   for(i,a)in atom.arguments.iter().enumerate(){if atom.predicate=="be"&&i>0||atom.predicate=="event_argument"&&i!=2||matches!(atom.predicate.as_str(),"event_relation"|"event_grammatical_tense"|"event_source_statement"){continue;}
    let Some(name)=a.as_str().filter(|v|!matches!(*v,"i"|"me"|"you"|"we"|"us"))else{continue;};
    let evidence=json!({"entity":name,"utteranceSource":src,"mentionWitnesses":witnesses,"classWitnesses":[],"originalAntecedentAtom":atom,"currentProofRevalidated":true});
    all.entry(name.to_owned()).or_insert(evidence.clone());if i==slot{matching.entry(name.to_owned()).or_insert(evidence);}
   }
  }
  if all.len()==1{return all;}if !all.is_empty(){for (name,value) in &mut all{value["sameGrammaticalSlotAsPrior"]=json!(matching.contains_key(name));}return all;}
 }
 intent_context::active_reference_candidates(s)
}
/// First/second person preserve conversational identity; a plural third
/// person is not flattened into a singular entity. Third-person ambiguity
/// is explicit and never promoted to an attributed statement.
pub(super) fn resolve(s:&Interaction,node:&Value,inventory:&Value,slot:usize)->Option<Result<(Value,Value),Value>>{
 if node["partOfSpeech"]!="PRON"{return None;}
 let Some((person,number,morphology))=profile(node,inventory)else{return Some(Err(json!({"kind":"foreign-pronoun-unqualified","originalSpan":node["byteSpan"],"surface":node["surface"]})));};
 if person=="1"||person=="2"{
  let entity=if person=="2"{"you"}else if number=="Sing"{"i"}else{"we"};
  return Some(Ok((json!(entity),json!({"entity":entity,"sourceMorphology":morphology,"participantDeixis":true,"slot":slot,"originalMentionSpan":node["byteSpan"]}))));
 }
 if number!="Sing"{return Some(Err(json!({"kind":"foreign-plural-reference-unresolved","sourceMorphology":morphology,"groupIdentityNotAssumed":true})));}
 let mut candidates=entities(s,slot);
 let selected=s.discourse["namedReferences"][format!("foreign-role:{slot}")]["value"].as_str();
 if candidates.len()==1||selected.is_some_and(|v|candidates.contains_key(v)){
  let(entity,evidence)=if let Some(v)=selected.filter(|v|candidates.contains_key(*v)){(v.to_owned(),candidates.remove(v).unwrap())}else{candidates.into_iter().next().unwrap()};
  return Some(Ok((json!(entity),json!({"entity":entity,"sourceMorphology":morphology,"evidence":evidence,"slot":slot,"originalMentionSpan":node["byteSpan"]}))));
 }
 Some(Err(json!({"kind":"foreign-reference-ambiguity","sourceMorphology":morphology,"slot":slot,"options":candidates.keys().collect::<Vec<_>>(),"sourceWitnesses":candidates,"originalMentionSpan":node["byteSpan"]})))
}
pub(super) fn roots(v:&Value)->BTreeSet<String>{let mut out=BTreeSet::new();for r in v["multilingualDiscourseReferences"].as_array().into_iter().flatten(){if let Some(root)=r["evidence"]["utteranceSource"].as_str(){out.insert(root.to_owned());}out.extend(r["evidence"]["sourceRoots"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));for w in r["evidence"]["mentionWitnesses"].as_array().into_iter().flatten(){out.extend(w["sources"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));}}out}
