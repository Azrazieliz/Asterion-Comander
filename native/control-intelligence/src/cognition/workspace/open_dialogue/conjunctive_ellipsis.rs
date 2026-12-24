//! Reopen a previously grounded conjunctive question under an explicit
//! discourse substitution. The logical graph, joins, answer projection,
//! class constraints and polarity survive the follow-up unchanged.
use super::*;
const SCHEMA:&str="asterion.control.conjunctive-discourse-substitution/1";
fn known_entity(s:&Interaction,name:&str)->bool{
 s.knowledge.bases.iter().any(|f|f.valid.contains(s.time)&&f.atom.arguments.iter().enumerate().any(|(slot,v)|v.as_str()==Some(name)&&!(f.atom.predicate=="be"&&slot==1)))
}
fn nominal(s:&Interaction,phrase:&str)->Option<Value>{
 if phrase.is_empty()||!phrase.chars().all(|c|c.is_alphabetic()||c.is_whitespace()||matches!(c,'-'|'\''|'’')){return None;}
 let value=dialogue::open_frame_term(s,phrase,0,true).ok()?;
 if !known_entity(s,value.as_str()?){return None;}Some(value)
}
pub(super) fn begin(s:&mut Interaction)->Result<bool,String>{
 if !registered_utterance(&s.source)||!s.meaning.is_null()||s.discourse["independentFocus"]!=true{return Ok(false);}
 let prior=&s.discourse["meaning"];if prior["act"]!="query"||prior["openEventFrame"].is_object(){return Ok(false);}
 let Some(rows)=prior["atoms"].as_array().filter(|v|v.len()>1)else{return Ok(false);};
 if prior["reviewedSourceQuery"].is_object()||prior["explain"]==true{return Ok(false);}
 let Some(root)=s.discourse["source"].as_str().filter(|v|registered_utterance(v))else{return Ok(false);};
 let mut atoms=rows.iter().map(|r|decode::<Atom>(r,"prior conjunctive question")).collect::<Result<Vec<_>,_>>()?;
 if !atoms.iter().any(|a|a.arguments.iter().any(|v|v["var"]=="answer")){return Ok(false);}
 let mut anchors=BTreeSet::<String>::new();
 for a in &atoms{for (slot,arg) in a.arguments.iter().enumerate(){
  if a.predicate=="be"&&slot==1{continue;}
  if let Some(name)=arg.as_str().filter(|n|known_entity(s,n)){anchors.insert(name.into());}
 }}
 if anchors.is_empty(){return Ok(false);}
 let original=s.text.trim();let Some(question)=original.strip_suffix('?')else{return Ok(false);};
 let lower=question.to_ascii_lowercase();let prefix=if lower.starts_with("and "){"and "}else if lower.starts_with("what about "){"what about "}else{return Ok(false);};
 let tail=&question[prefix.len()..];
 let (mention,contrast)=if let Some(at)=lower[prefix.len()..].find(" instead of "){
  let i=prefix.len()+at;(&question[prefix.len()..i],Some(&question[i+12..]))
 }else{(tail,None)};
 let mention=mention.trim();let Some(replacement)=nominal(s,mention)else{return Ok(false);};
 let chosen=if let Some(c)=contrast{
  let Some(v)=nominal(s,c.trim())else{return Ok(false);};let Some(n)=v.as_str().filter(|n|anchors.contains(*n))else{return Ok(false);};n.to_owned()
 }else if anchors.len()==1{anchors.iter().next().unwrap().clone()}
 else{
  // Multiple independent referents cannot be silently collapsed by a
  // follow-up. The owner can disambiguate by naming the replaced anchor.
  s.responses.push(json!({"text":format!("Which earlier reference should {} replace: {}?",mention,anchors.iter().cloned().collect::<Vec<_>>().join(", "))}));
  reject(s,"conjunctive-reference-ambiguity",json!({"newMention":replacement,"options":anchors,"originalQuestionSource":root,"suggestedReply":format!("And {} instead of [reference]?",mention)}));
  return Ok(true);
 };
 if replacement==json!(chosen){return Ok(false);}
 let mut substitutions=vec![];
 for (row,a) in atoms.iter_mut().enumerate(){for (slot,arg) in a.arguments.iter_mut().enumerate(){
  if a.predicate=="be"&&slot==1{continue;}
  if arg.as_str()==Some(chosen.as_str()){*arg=replacement.clone();substitutions.push(json!({"atomIndex":row,"argumentIndex":slot}));}
 }a.validate(false)?;}
 if substitutions.is_empty(){return Ok(false);}
 let offset=s.text.len()-s.text.trim_start().len()+prefix.len()+tail.len()-tail.trim_start().len();
 let receipt=json!({"schema":SCHEMA,"priorQuestionSource":root,"currentQuestionSource":s.source,"newMentionSpan":[offset,offset+mention.len()],"replacedAnchor":chosen,"replacement":replacement,"substitutedRoles":substitutions,"priorAtoms":rows,"completeSourceCoverage":true,"answerProjectionPreserved":true,"classAndJoinConstraintsPreserved":true});
 let mut meaning=prior.clone();meaning["atoms"]=json!(atoms);
 if let Some(obj)=meaning.as_object_mut(){for key in ["openEllipsis","openSourceAdmission","clarifiedBy","neuralCandidates","lexicalCorrection"]{obj.remove(key);}}
 meaning["openSourceAdmission"]=json!({"originalUtteranceSource":s.source,"priorQuestionSource":root,"contextualSubstitution":true,"externalEffectsAuthorized":false});
 meaning["conjunctiveDiscourseSubstitution"]=receipt.clone();
 s.meaning=meaning;s.interpretations=json!([{"meaning":s.meaning,"conjunctiveDiscourseSubstitution":receipt,"externalEffectsAuthorized":false}]);
 s.pending=None;s.phase="interpret".into();s.blocker=Value::Null;
 experience(s,"language.conjunctive-discourse-substitution",1,Some(true),Value::Null);Ok(true)
}
