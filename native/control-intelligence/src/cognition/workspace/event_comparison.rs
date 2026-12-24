//! Compare original attributed events by the actual admitted role structures.
//! Do not infer absent roles, chronological order, or external truth.
use super::*;
#[derive(Default)]struct Event{source:String,statement:String,lemma:String,roles:BTreeMap<String,String>,fact_ids:Vec<String>,invalid:bool}
fn tokens(v:&str)->Vec<String>{v.split(|c:char|!c.is_alphanumeric()).filter(|s|!s.is_empty()).map(str::to_lowercase).collect()}
fn contains(hay:&[String],needle:&str)->bool{let v=tokens(needle);!v.is_empty()&&hay.windows(v.len()).any(|x|x==v)}
fn role_name(s:&str)->String{match s{"subject"=>"actor".into(),"object"=>"object".into(),"indirect-object"=>"recipient".into(),"temporal"=>"time".into(),"location"=>"location".into(),"predicate"=>"action".into(),v=>v.strip_prefix("oblique:").map(|p|format!("{p} relationship")).unwrap_or_else(||v.into())}}
fn records(s:&Interaction,cancel:&AtomicBool)->Result<BTreeMap<String,Event>,String>{
 let mut rows=BTreeMap::<String,Event>::new();
 for fact in &s.knowledge.bases{
  if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: attributed event comparison".into());}
  if fact.atom.negative||!fact.valid.contains(s.time)||!matches!(fact.epistemic,Epistemic::Observed|Epistemic::Trusted|Epistemic::Acquired)||fact.sources.len()!=1||!matches!(fact.atom.predicate.as_str(),"event_relation"|"event_argument"|"event_source_statement"){continue;}
  let a=&fact.atom.arguments;let Some(id)=a.first().and_then(Value::as_str).filter(|v|v.starts_with("event:"))else{continue;};let Some(v)=a.get(1).and_then(Value::as_str)else{continue;};
  let e=rows.entry(id.into()).or_default();if e.source.is_empty(){e.source=fact.sources[0].clone();}else if e.source!=fact.sources[0]{e.invalid=true;}
  e.fact_ids.push(fact.id.clone());
  match fact.atom.predicate.as_str(){
   "event_relation"=>{if !e.lemma.is_empty()&&e.lemma!=v{e.invalid=true;}e.lemma=v.into();},
   "event_source_statement"=>{if !e.statement.is_empty()&&e.statement!=v{e.invalid=true;}e.statement=v.into();},
   _=>if let Some(value)=a.get(2).and_then(Value::as_str){if e.roles.insert(v.into(),value.into()).is_some_and(|old|old!=value){e.invalid=true;}}
  }
 }
 rows.retain(|_,e|!e.invalid&&!e.source.is_empty()&&!e.statement.is_empty()&&!e.lemma.is_empty()&&e.roles.contains_key("subject")&&e.roles.contains_key("object"));Ok(rows)
}
pub(super) fn answer(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{
 let query=tokens(&s.text);let has=|v:&str|query.iter().any(|t|t==v);
 if !["event","events","occurrence","occurrences","incidents","incident","reports","reported"].iter().any(|v|has(v)){return Ok(false);}
 let operation=if ["compare","difference","differences","different","contrast","differ"].iter().any(|v|has(v)){"compare"}else if ["common","similar","similarities","shared","same"].iter().any(|v|has(v)){"common"}else if ["summarize","summary","recap","summarise"].iter().any(|v|has(v)){"summary"}else{return Ok(false);};
 let rows=records(s,cancel)?;if rows.len()<2{return Ok(false);}
 let named=rows.iter().flat_map(|(_,e)|e.roles.values()).filter(|v|contains(&query,v)).cloned().collect::<BTreeSet<_>>();
 if named.is_empty()&&["involving","about","concerning"].iter().any(|v|has(v)){return Ok(false);}
 // Actual source-role text is the only selection signal; the query may
 // name multiple actors/objects. No presumed identity from pronouns.
 let chosen=rows.iter().filter(|(_,e)|named.is_empty()||e.roles.values().any(|v|named.contains(v))).collect::<Vec<_>>();
 if chosen.len()<2||chosen.len()>128{return Ok(false);}
 let needed=chosen.iter().map(|(_,e)|e.statement.len()+e.roles.iter().map(|(r,v)|r.len()+v.len()).sum::<usize>()+e.fact_ids.iter().map(String::len).sum::<usize>()).sum::<usize>().saturating_mul(16);
 if needed as u64>grant["memoryBytes"].as_u64().unwrap_or(64<<20){return Ok(false);}
 let mut by_role=BTreeMap::<String,BTreeMap<String,Vec<String>>>::new();
 for (id,event) in &chosen{for(r,v)in &event.roles{by_role.entry(r.clone()).or_default().entry(v.clone()).or_default().push((*id).clone());}by_role.entry("predicate".into()).or_default().entry(event.lemma.clone()).or_default().push((*id).clone());}
 let mut shared=vec![];let mut differences=vec![];let mut incomplete=vec![];
 for (role,values)in by_role{let present=values.values().map(Vec::len).sum::<usize>();if present==chosen.len()&&values.len()==1{let(v,ids)=values.into_iter().next().unwrap();shared.push(json!({"role":role,"value":v,"events":ids}));}else if values.len()>1{differences.push(json!({"role":role,"groups":values,"reportedFor":present,"missingFor":chosen.len()-present}));}else{incomplete.push(json!({"role":role,"reportedFor":present,"missingFor":chosen.len()-present}));}}
 let statements=chosen.iter().map(|(id,e)|json!({"event":id,"source":e.source,"statement":e.statement,"factIds":e.fact_ids,"roles":e.roles,"predicate":e.lemma})).collect::<Vec<_>>();
 let mut result=format!("Across {} events you reported",chosen.len());
 if !named.is_empty(){result.push_str(&format!(" involving {}",named.into_iter().collect::<Vec<_>>().join(", ")));}result.push(':');
 if operation=="summary"{for r in &statements{result.push_str(&format!("\n• {}",r["statement"].as_str().unwrap_or("")));}}
 else{
  if shared.is_empty(){result.push_str(" I found no role value shared by all of them.");}else{result.push_str("\nShared: ");result.push_str(&shared.iter().map(|r|format!("{} = {}",role_name(r["role"].as_str().unwrap_or("")),r["value"].as_str().unwrap_or(""))).collect::<Vec<_>>().join("; "));result.push('.');}
  if operation=="compare"{if differences.is_empty(){result.push_str("\nNo differing reported role values were established.");}else{result.push_str("\nDifferences: ");result.push_str(&differences.iter().map(|r|{let values=r["groups"].as_object().unwrap();format!("{} ({})",role_name(r["role"].as_str().unwrap_or("")),values.keys().cloned().collect::<Vec<_>>().join(" versus "))}).collect::<Vec<_>>().join("; "));result.push('.');}}
  if !incomplete.is_empty()||differences.iter().any(|r|r["missingFor"].as_u64().unwrap_or(0)>0){result.push_str(" Some roles were not stated for every event; missing details are not differences.");}
 }
 let sources=chosen.iter().map(|(_,e)|e.source.clone()).collect::<BTreeSet<_>>();
 s.meaning=json!({"act":"attributed-event-comparison","composition":"shared-event-role-comparison/1","operation":operation,"utteranceSource":s.source,"operandSources":sources});
 s.answers=json!({"status":"attributed-event-comparison","schema":"asterion.control.attributed-event-comparison/1","operation":operation,"events":statements,"sharedRoles":shared,"differingRoles":differences,"incompleteRoles":incomplete,"sourceTruthIndependentlyEstablished":false,"externalEffectsAuthorized":false});
 s.responses.push(json!({"text":result}));s.phase="done".into();s.blocker=Value::Null;s.pending=None;experience(s,"language.attributed-event-comparison",1,Some(true),Value::Null);Ok(true)
}
