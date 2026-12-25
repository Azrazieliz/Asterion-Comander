//! A short-lived question-under-discussion agenda for genuine interruptions.
//! Archive only fully interpreted, read-only questions with an unresolved
//! referent. A new task must never execute an old operation. Ordinary "yes"
//! and ordinals cannot silently answer a dormant question across a topic
//! switch. Explicit self-repair by a named referent may resume a unique
//! compatible question; multiple matches require the owner's selection.
//! Reparse the original request in its previous discourse focus, then use
//! current knowledge/proof. Source retraction discards the agenda by default.
use super::*;
const FIELD:&str="openDiscourseQuestions";const CHOICE:&str="pendingDiscourseQuestionSelection";const SCHEMA:&str="asterion.control.open-source-question-agenda-entry/1";
fn active(s:&Interaction)->Option<Value>{let p=&s.discourse["clarification"];validate(p).then(||p.clone())}
fn validate(p:&Value)->bool{
 let d=&p["detail"];let f=&d["originalUnresolvedSourceFrame"];let(Some(source),Some(text),Some(options),Some(capture))=(p["requestSource"].as_str(),p["text"].as_str(),d["options"].as_array(),p["originalAgendaContext"].as_object())else{return false;};
 if !registered_utterance(source)||text.len()>4096||!text.trim_end().ends_with('?')||!(2..=12).contains(&options.len())||d["kind"]!="reference-resolution"||f["originalSource"]!=source||f["queryTemplate"]["act"]!="query"||f["worldFactsAsserted"]!=false||f["externalEffectsAuthorized"]!=false||capture.get("schema").and_then(Value::as_str)!=Some(SCHEMA){return false;}
 let context=&p["originalAgendaContext"]["view"];let Some(focus)=context["focus"].as_array()else{return false;};if !(1..=64).contains(&focus.len())||serde_json::to_vec(p).map_or(true,|v|v.len()>96<<10){return false;}
 let bytes=digest("control.open-reference-source",&json!(text)).ok();let seal=digest("control.original-question-context",&json!([source,text,context])).ok();
 f["textFingerprint"].as_str()==bytes.as_deref()&&p["originalAgendaContext"]["exactContextDigest"].as_str()==seal.as_deref()&&super::super::reference_sources(p).any(|s|s==source)
}
pub(super) fn capture(s:&Interaction)->Result<Value,String>{let prior=focus(s);if prior.is_empty()||prior.len()>64{return Ok(Value::Null);}let names=prior.iter().flat_map(|atom|atom["arguments"].as_array().into_iter().flatten().filter_map(Value::as_str)).collect::<BTreeSet<_>>();
 let labels=s.discourse["labels"].as_object().into_iter().flat_map(|m|m.iter()).filter(|(k,_)|names.contains(k.as_str())).map(|(k,v)|(k.clone(),v.clone())).collect::<serde_json::Map<String,Value>>();
 let view=json!({"focus":prior,"labels":labels,"source":s.discourse["source"]});if serde_json::to_vec(&view).map_err(|e|e.to_string())?.len()>24<<10{return Ok(Value::Null);}let d=digest("control.original-question-context",&json!([s.source,s.text,view]))?;
 Ok(json!({"schema":SCHEMA,"view":view,"exactContextDigest":d}))
}
fn entries(s:&Interaction)->Vec<Value>{s.discourse[FIELD].as_array().into_iter().flatten().filter(|p|validate(p)).take(4).cloned().collect()}
fn retain(v:&mut Vec<Value>,p:Value){v.retain(|e|e["requestSource"]!=p["requestSource"]);if v.len()>=4{v.remove(0);}v.push(p);}
fn write(s:&mut Interaction,items:&[Value]){if !s.discourse.is_object(){s.discourse=json!({});}if items.is_empty(){if let Some(d)=s.discourse.as_object_mut(){d.remove(FIELD);}}else{s.discourse[FIELD]=json!(items);}}
fn explicit_name<'a>(s:&'a str)->Option<&'a str>{let t=s.trim().trim_end_matches(['.','!']).trim();let(a,rest)=t.split_once(char::is_whitespace)?;let(b,name)=rest.trim_start().split_once(char::is_whitespace)?;let name=name.trim();(self_repair_lead(a,b)&&!name.is_empty()&&name.len()<=256).then_some(name)}
fn option_value(record:&Value,name:&str)->Option<(usize,String)>{let opt=record["detail"]["options"].as_array()?;let mut c=opt.iter().enumerate().filter(|(_,v)|v.as_str().is_some_and(|s|s.eq_ignore_ascii_case(name)));let(i,v)=c.next()?;c.next().is_none().then(||(i,v.as_str().unwrap_or("").into()))}
fn restore(s:&mut Interaction,grant:&Value,cancel:&AtomicBool,mut record:Value,choice:usize,asserted_source:&str,matching:Value,items:&mut Vec<Value>)->Result<bool,String>{
 if !validate(&record)||!registered_utterance(asserted_source)||record["detail"]["options"].get(choice).is_none(){return Ok(false);}
 items.retain(|p|p["requestSource"]!=record["requestSource"]);write(s,items);record["resumedFromDiscourseAgenda"]=json!(true);record["distinctOwnerChoiceSource"]=json!(asserted_source);let mut roots=super::super::reference_sources(&record).map(str::to_owned).collect::<BTreeSet<_>>();roots.insert(asserted_source.to_owned());roots.insert(s.source.clone());record["referenceSources"]=json!(roots);
 s.discourse["clarification"]=record;s.discourse["clarification"]["restoredNamedOption"]=json!({"index":choice,"selectorSource":s.source,"referringReplySource":asserted_source,"exactEarlierQuestion":matching});if let Some(d)=s.discourse.as_object_mut(){d.remove(CHOICE);}
 // Immediately enter the existing original-byte parser. The choice is never
 // offered as its own assertion, capability or command to another route.
 interpret(s,grant,cancel)
}
pub(super) fn prepare(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{
 if !s.objective_analysis_authorized||!registered_utterance(&s.source)||!s.meaning.is_null()||!matches!(s.language.as_str(),"en"|"auto"){return Ok(false);}
 let mut items=entries(s);let immediate=active(s);if s.discourse["clarification"].is_object()&&immediate.is_none(){return Ok(false);}
 if let Some(q)=s.discourse.get(CHOICE).filter(|v|v.is_object()).cloned(){let opts=q["questionTexts"].as_array().cloned().unwrap_or_default();
  if let Some(i)=select_option(&s.text,&opts){let Some(source)=q["questionSources"].get(i).and_then(Value::as_str)else{return Ok(false);};let Some(name)=q["explicitEntity"].as_str()else{return Ok(false);};let Some(original_reply)=q["groundedReplySource"].as_str()else{return Ok(false);};
   if let Some(record)=items.iter().find(|p|p["requestSource"]==source).cloned(){if let Some((at,_))=option_value(&record,name){return restore(s,grant,cancel,record,at,original_reply,q["questionTexts"][i].clone(),&mut items);}}
  }
  // An unrelated new turn is not a selection. The original items still exist.
  if let Some(d)=s.discourse.as_object_mut(){d.remove(CHOICE);}
 }
 if let Some(p)=immediate.as_ref(){if let Some(opts)=p["detail"]["options"].as_array(){if explicit_name(&s.text).is_none()&&(select_option(&s.text,opts).is_some()||contrastive_dialogue::pending(s)){return Ok(false);}}}
 let named=explicit_name(&s.text).map(str::to_owned);if let Some(p)=immediate.clone(){retain(&mut items,p);}
 if let Some(name)=named{let eligible=items.iter().filter_map(|p|option_value(p,&name).map(|(i,_)|(p.clone(),i))).collect::<Vec<_>>();
  if let[(record,i)]=eligible.as_slice(){if immediate.as_ref().is_some_and(|p|p["requestSource"]==record["requestSource"]){return Ok(false);}
   let source=s.source.clone();return restore(s,grant,cancel,record.clone(),*i,&source,record["text"].clone(),&mut items);}
  if eligible.len()>1{
   let labels=eligible.iter().map(|(r,_)|r["text"].clone()).collect::<Vec<_>>();let source_ids=eligible.iter().map(|(r,_)|r["requestSource"].clone()).collect::<Vec<_>>();write(s,&items);if let Some(d)=s.discourse.as_object_mut(){d.remove("clarification");}
   s.discourse[CHOICE]=json!({"explicitEntity":name,"groundedReplySource":s.source,"questionSources":source_ids,"questionTexts":labels});let list=labels.iter().enumerate().filter_map(|(i,t)|t.as_str().map(|t|format!("{}: {t}",i+1))).collect::<Vec<_>>().join(" / ");
   s.responses.push(json!({"state":"clarification","text":format!("Which earlier question did you mean? {list}")}));reject(s,"multiple-open-reference-questions",json!({"questions":labels,"referenceNotSelected":true,"worldFactsAsserted":false}));return Ok(true);
  }
 }
 if immediate.is_some(){write(s,&items);if let Some(d)=s.discourse.as_object_mut(){d.remove("clarification");}}
 Ok(false)
}
pub(super) fn carry(s:&Interaction,out:&mut Value){let remaining=entries(s);if !remaining.is_empty(){if !out.is_object(){*out=json!({});}out[FIELD]=json!(remaining);}if let Some(q)=s.discourse.get(CHOICE).filter(|v|v.is_object()){if !out.is_object(){*out=json!({});}out[CHOICE]=q.clone();}}
pub(super) fn roots(s:&Interaction)->impl Iterator<Item=&str>{s.discourse[FIELD].as_array().into_iter().flatten().take(4).filter(|p|validate(p)).flat_map(super::super::reference_sources).chain(s.discourse[CHOICE]["groundedReplySource"].as_str())}
/// Use just the original question's overt mentions while reparsing; the
/// current epistemic store and learned vocabulary are not rolled back.
pub(super) fn reading_view(s:&mut Interaction,record:&Value)->Option<Vec<(String,Option<Value>)>>{if record["resumedFromDiscourseAgenda"]!=true||!validate(record){return None;}let view=&record["originalAgendaContext"]["view"];let d=s.discourse.as_object_mut()?;let mut old=vec![];for k in["focus","labels","source"]{let prior=d.insert(k.into(),view[k].clone());old.push((k.into(),prior));}Some(old)}
pub(super) fn restore_view(s:&mut Interaction,prior:Option<Vec<(String,Option<Value>)>>){if let(Some(d),Some(fields))=(s.discourse.as_object_mut(),prior){for(k,v)in fields{if let Some(value)=v{d.insert(k,value);}else{d.remove(&k);}}}}
