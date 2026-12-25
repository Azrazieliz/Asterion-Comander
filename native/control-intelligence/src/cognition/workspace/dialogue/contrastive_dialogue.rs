//! Generate a discriminating question from the live evidence behind a real
//! suspended reference. Replan on each reply. A missing observation never
//! means no, an ambiguous answer does not select an arbitrary entity, and
//! no grant or external action is created.
use super::*;
const FIELD:&str="activeEvidenceQuestion";
fn choices(detail:&Value)->Option<Vec<String>>{
 if !matches!(detail["kind"].as_str(),Some("named-reference"|"reference-resolution")){return None;}
 let names=detail["options"].as_array()?.iter().map(|n|n.as_str().map(str::to_owned)).collect::<Option<Vec<_>>>()?;
 ((2..=12).contains(&names.len())&&names.iter().all(|n|!n.is_empty()&&n.len()<256)).then_some(names)
}
fn decision(s:&Interaction,options:&[String],grant:&Value,cancel:&AtomicBool)->Result<Option<Value>,String>{
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);if memory<12<<20||s.knowledge.bases.len()>4096{return Ok(None);}
 let mut rows=vec![];let mut held=0usize;
 for fact in &s.knowledge.bases{if cancel.load(std::sync::atomic::Ordering::Acquire){return Err("E_CANCELLED: conversational evidence discrimination".into());}
  if fact.epistemic.conditional()||!fact.valid.contains(s.time)||fact.sources.is_empty()||fact.atom.arguments.len()!=2||!fact.atom.predicate.chars().all(char::is_alphabetic){continue;}
  for slot in 0..2{let(Some(entity),Some(other))=(fact.atom.arguments[slot].as_str(),fact.atom.arguments[1-slot].as_str())else{continue;};
   if !options.iter().any(|o|o==entity)||options.iter().any(|o|o==other){continue;}
   let row=json!({"entity":entity,"value":!fact.atom.negative,"attribute":{"predicate":fact.atom.predicate,"slot":slot,"other":other},"evidence":{"id":fact.id,"atom":fact.atom,"sources":fact.sources,"valid":fact.valid,"epistemic":fact.epistemic}});
   held+=serde_json::to_vec(&row).map_err(|e|e.to_string())?.len();if held.saturating_mul(16)>memory as usize/3{return Ok(None);}rows.push(row);
  }
 }
 control_language_structure::contrastive_inquiry::plan(options,&rows,cancel)
}
fn readable(s:&Interaction,p:&Value,grant:&Value,cancel:&AtomicBool)->Result<Option<(String,Value)>,String>{
 let attr=&p["attribute"];let Some(slot)=attr["slot"].as_u64()else{return Ok(None);};
 if attr["predicate"]=="be"&&slot==0{let Some(label)=attr["other"].as_str().filter(|l|!l.is_empty()&&l.len()<160&&l.chars().all(|c|c.is_alphanumeric()||matches!(c,' '|'-'|'\'')))else{return Ok(None);};
  return Ok(Some((format!("Does “{label}” describe the one you mean?"),json!({"classDescription":label,"sourceAttribute":attr}))));}
 let Some(row)=p["sourceEvidence"].as_array().and_then(|r|r.iter().find(|r|r["value"]==true))else{return Ok(None);};
 let Some(replay)=open_realization::realize(s,&row["evidence"]["atom"],grant,cancel)?else{return Ok(None);};
 let Some(raw)=replay["text"].as_str()else{return Ok(None);};let pos=&replay["structuralReplay"][if slot==0{"subjectSpan"}else{"objectSpan"}];
 let(Some(a),Some(b))=(pos[0].as_u64(),pos[1].as_u64())else{return Ok(None);};let(Some(before),Some(after))=(raw.get(..a as usize),raw.get(b as usize..))else{return Ok(None);};
 let clause=format!("{before}{}{after}",if a==0{"The one you mean"}else{"the one you mean"});
 Ok(Some((format!("Is this right: “{}”?",clause.trim_end_matches('.')),json!({"sourceStructuralReplay":replay,"replacedRole":slot,"replacedSpan":pos}))))
}
pub(super) fn offer(s:&Interaction,detail:&Value,grant:&Value,cancel:&AtomicBool)->Result<Option<Value>,String>{
 let Some(names)=choices(detail)else{return Ok(None);};let Some(plan)=decision(s,&names,grant,cancel)?else{return Ok(None);};let Some((question,realization))=readable(s,&plan,grant,cancel)?else{return Ok(None);};
 Ok(Some(json!({"plan":plan,"question":question,"realization":realization,"planDigest":digest("control.source-discrimination",&plan)?})))
}
pub(super) fn put(detail:&mut Value,offer:&Value){detail[FIELD]=offer.clone();}
pub(super) fn roots(detail:&Value)->impl Iterator<Item=&str>{detail[FIELD]["plan"]["sourceRoots"].as_array().into_iter().flatten().filter_map(Value::as_str)}
fn polarity(text:&str)->Option<bool>{match text.trim().trim_end_matches(['.','!']).trim().to_lowercase().as_str(){"yes"|"yes, that's right"|"that's right"=>Some(true),"no"|"no, that's not right"|"that's not right"=>Some(false),_=>None}}
pub(super) fn pending(s:&Interaction)->bool{s.discourse["clarification"]["detail"][FIELD].is_object()&&polarity(&s.text).is_some()}
/// Restore source identity only after rebuilding the exact source-grounded
/// decision. Multiple survivors trigger a new question, not a selection.
pub(super) fn answer(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<Option<(usize,Value)>,String>{
 let pending=s.discourse["clarification"].clone();let detail=&pending["detail"];let recorded=&detail[FIELD];let Some(yes)=polarity(&s.text)else{return Ok(None);};let Some(names)=choices(detail)else{return Ok(None);};
 let Some(plan)=decision(s,&names,grant,cancel)?else{return Ok(None);};if recorded["plan"]!=plan||recorded["planDigest"]!=digest("control.source-discrimination",&plan)?{return Ok(None);}
 let Some(survivors)=plan[if yes{"ifYes"}else{"ifNo"}].as_array()else{return Ok(None);};let mut evidence=json!({"originalQuestion":recorded["question"],"sourceGroundedDecision":plan,"replyValue":yes,"replySource":s.source,"narrowedAlternatives":survivors,"externalEffectsAuthorized":false});
 if let [v]=survivors.as_slice(){return Ok(names.iter().position(|k|v.as_str()==Some(k)).map(|at|(at,evidence)));}
 let mut next=detail.clone();next["options"]=json!(survivors);next.as_object_mut().map(|m|m.remove(FIELD));let mut roots=super::super::reference_sources(&pending).map(str::to_owned).collect::<BTreeSet<_>>();roots.insert(s.source.clone());roots.extend(self::roots(detail).map(str::to_owned));
 let mut question=format!("Which one do you mean: {}?",survivors.iter().filter_map(Value::as_str).collect::<Vec<_>>().join(", "));
 if let Some(offer)=offer(s,&next,grant,cancel)?{question=offer["question"].as_str().unwrap_or(&question).to_owned();put(&mut next,&offer);roots.extend(self::roots(&next).map(str::to_owned));}
 evidence["originalOptions"]=detail["options"].clone();s.discourse["clarification"]["detail"]=next.clone();s.discourse["clarification"]["referenceSources"]=json!(roots);s.discourse["clarification"]["lastEvidenceSelection"]=evidence;s.responses.push(json!({"state":"clarification","text":question}));reject(s,"reference-resolution",next);Ok(None)
}
