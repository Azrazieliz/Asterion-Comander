//! Renewable native continuation acquisition over original source
//! fragments and independently retained prior query scopes. No answer
//! positivity is consulted during role selection. Cursor identity pins
//! exact source text, project, time, knowledge and prior question records.
use super::*;
const FIELD:&str="sourceEllipticalInquiryContinuationAcquisition";
const DISMISSED:&str="sourceEllipticalInquiryContinuationUnresolved";
const SCHEMA:&str="asterion.control.source-elliptical-inquiry-acquisition/1";
#[derive(Clone,Serialize,Deserialize)]
#[serde(rename_all="camelCase")]
struct Cursor{
 schema:String,source:String,text_sha:String,source_offset:u64,project:Value,knowledge_revision:String,time:Option<i64>,preferred_language:Option<String>,
 #[serde(default,skip_serializing_if="Option::is_none")]live_inquiry_packet_lease:Option<String>,
 fragments:Vec<Value>,prior_queries:Vec<Value>,fragment_index:usize,prior_index:usize,scope_index:usize,choices:BTreeMap<String,Value>,
}
fn seal(c:&Cursor)->Result<Value,String>{let body=json!(c);Ok(json!({"body":body,"digest":digest("control.source-elliptical-query-acquisition",&body)?}))}
fn store(s:&mut Interaction,c:&Cursor)->Result<(),String>{s.discourse[FIELD]=seal(c)?;Ok(())}
fn restore(s:&Interaction)->Result<Cursor,String>{let row=&s.discourse[FIELD];if row["digest"].as_str()!=Some(digest("control.source-elliptical-query-acquisition",&row["body"])?.as_str()){return Err("E_INTEGRITY: original continuation acquisition receipt".into());}
 let c:Cursor=decode(&row["body"],"original native continuation acquisition cursor")?;
 if c.schema!=SCHEMA||c.live_inquiry_packet_lease.as_deref()!=super::live_scope(s)||!super::owner_source(s,&c.source)||c.source!=s.source||c.text_sha!=asterion_store::persistence::hash(s.text.as_bytes())||c.source_offset!=s.source_text_origin_offset||c.project!=json!(super::super::super::super::meaning_context::project_identity(s))||c.knowledge_revision!=s.knowledge.revision||c.time!=s.time||c.fragment_index>c.fragments.len()||c.prior_index>c.prior_queries.len(){return Err("E_INTEGRITY: original continuation acquisition source context changed".into());}
 Ok(c)
}
pub(super) fn active(s:&Interaction)->bool{s.discourse[FIELD]["body"].is_object()}
pub(super) fn admitted_pending(s:&Interaction)->bool{s.phase=="cross-context-correction-resolve"&&s.meaning.is_null()&&restore(s).is_ok()}
pub(super) fn dismissed(s:&Interaction)->bool{let r=&s.discourse[DISMISSED];r["liveInquiryPacketLease"].as_str()==super::live_scope(s)&&r["source"]==s.source&&r["sourceSha256"]==asterion_store::persistence::hash(s.text.as_bytes())&&r["knowledgeRevision"]==s.knowledge.revision&&r["actualOriginalSourceOffset"].as_u64()==Some(s.source_text_origin_offset)}
pub(super) fn roots(s:&Interaction)->BTreeSet<String>{let mut out=BTreeSet::new();if let Ok(c)=restore(s){out.insert(c.source);for choice in c.choices.values(){super::source_witness_roots(s,&choice["sourceRoleBindingWitness"],&mut out);}for row in c.prior_queries{out.extend(row["meaningRoots"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));if let Some(source)=row["originalSource"].as_str(){out.insert(source.into());}}}out}
pub(super) fn start(s:&mut Interaction,fragments:Vec<Value>,prior_queries:Vec<Value>,preferred_language:Option<String>,grant:&Value)->Result<bool,String>{
 if fragments.is_empty()||prior_queries.is_empty(){return Ok(false);}
 let cursor=Cursor{schema:SCHEMA.into(),source:s.source.clone(),text_sha:asterion_store::persistence::hash(s.text.as_bytes()),source_offset:s.source_text_origin_offset,project:json!(super::super::super::super::meaning_context::project_identity(s)),knowledge_revision:s.knowledge.revision.clone(),time:s.time,preferred_language,live_inquiry_packet_lease:super::live_scope(s).map(str::to_owned),fragments,prior_queries,fragment_index:0,prior_index:0,scope_index:0,choices:BTreeMap::new()};
 let required=crate::cognition::workspace::serialized_extent(&cursor)?.saturating_mul(8);store(s,&cursor)?;s.phase="cross-context-correction-resolve".into();s.blocker=if required>grant["memoryBytes"].as_u64().unwrap_or(64<<20){json!({"kind":"memory","minimumMemoryBytes":required,"actualOriginalContinuationSourceRetained":true})}else{Value::Null};Ok(true)
}
fn add_choice(choices:&mut BTreeMap<String,Value>,mut row:Value,fragment:&Value,prior:&Value,preferred:Option<&str>){
 let key=json!([row["kind"],prior["queryIdentity"],row["actualRevisedNativeQuery"]]).to_string();let incoming_language=fragment["actualSourceLanguage"].as_str().unwrap_or("");let prior_language=prior["originalLanguage"].as_str().unwrap_or("");let ideal=preferred.unwrap_or(prior_language);
 let incoming=json!({"actualSourceLanguage":incoming_language,"actualOriginalFragmentEvidence":row["actualOriginalRepairFragment"],"actualSourceRoleBindingWitness":row["sourceRoleBindingWitness"],"actualChangedArgumentOccurrences":row["actualChangedArgumentOccurrences"],"actualOriginalAndContinuedRoleBindings":row["actualOriginalAndContinuedRoleBindings"],"actualSharedVariableBindingPreserved":row["actualSharedVariableBindingPreserved"]});
 if let Some(old)=choices.get_mut(&key){let mut witnesses=old["actualCompetingSourceLanguageReadings"].as_array().cloned().unwrap_or_default();if !witnesses.contains(&incoming){witnesses.push(incoming);}
  if incoming_language==ideal&&old["actualOriginalRepairFragment"]["actualSourceLanguage"]!=ideal{row["actualCompetingSourceLanguageReadings"]=json!(witnesses);*old=row;}else{old["actualCompetingSourceLanguageReadings"]=json!(witnesses);}
 }else{row["actualCompetingSourceLanguageReadings"]=json!([incoming]);choices.insert(key,row);}
}
pub(super) fn advance(s:&mut Interaction,grant:&Value,c:&AtomicBool)->Result<(),String>{
 let mut cursor=restore(s)?;let mut remaining=grant["work"].as_u64().unwrap_or(0);let initial=remaining;let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let initial_extent=crate::cognition::workspace::serialized_extent(&cursor)?.saturating_mul(8);if initial_extent>memory{s.blocker=json!({"kind":"memory","minimumMemoryBytes":initial_extent,"actualOriginalContinuationSourceRetained":true});return Ok(());}
 while cursor.fragment_index<cursor.fragments.len(){
  if c.load(Ordering::Acquire)||remaining==0{store(s,&cursor)?;s.blocker=json!({"kind":if c.load(Ordering::Acquire){"interrupted"}else{"renewable-work-grant"},"actualSourceContinuationAlternativesRetained":true,"actualOriginalFragmentOrdinal":cursor.fragment_index,"actualPriorInquiryOrdinal":cursor.prior_index,"actualOriginalRoleScopeOrdinal":cursor.scope_index});if remaining<initial{experience(s,"language.source-elliptical-query-acquisition",initial-remaining,None,Value::Null);}return Ok(());}
  if cursor.prior_index>=cursor.prior_queries.len(){cursor.fragment_index+=1;cursor.prior_index=0;cursor.scope_index=0;remaining-=1;continue;}
  let prior=&cursor.prior_queries[cursor.prior_index];let current=discourse_purpose::query_identity(s,prior["queryIdentity"].as_str().ok_or("E_STATE: continuation original query identity")?).ok_or("E_INTEGRITY: original continuation question removed")?;
  if current["digest"]!=prior["digest"]||current["query"]!=prior["query"]||current["originalSource"]!=prior["originalSource"]||!current["queryIntentSupersededBy"].is_null(){return Err("E_INTEGRITY: original continuation inquiry changed".into());}
  let scopes=super::continuation::scopes(prior)?;
  if cursor.scope_index>=scopes.len(){cursor.prior_index+=1;cursor.scope_index=0;remaining-=1;continue;}
  let fragment=&cursor.fragments[cursor.fragment_index];let mut local=grant.clone();local["work"]=json!(remaining);
  let rows=match super::continuation::plan_scope(s,fragment,prior,&scopes[cursor.scope_index],&local,c){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")||e.starts_with("E_CANCELLED")=>{store(s,&cursor)?;s.blocker=json!({"kind":if e.starts_with("E_CANCELLED"){"interrupted"}else{"primitive-grant"},"detail":e,"actualSourceContinuationRoleScopeRetained":true});if remaining<initial{experience(s,"language.source-elliptical-query-acquisition",initial-remaining,None,Value::Null);}return Ok(());},Err(e)=>return Err(e)};
  let required=crate::cognition::workspace::serialized_extent(&cursor)?.saturating_mul(8).saturating_add(crate::cognition::workspace::serialized_extent(&rows)?.saturating_mul(24));
  if required>memory{store(s,&cursor)?;s.blocker=json!({"kind":"memory","minimumMemoryBytes":required,"actualSourceContinuationAlternativesRetained":true,"actualNextOriginalRoleScope":cursor.scope_index});if remaining<initial{experience(s,"language.source-elliptical-query-acquisition",initial-remaining,None,Value::Null);}return Ok(());}
  for row in rows{add_choice(&mut cursor.choices,row,fragment,prior,cursor.preferred_language.as_deref());}cursor.scope_index+=1;remaining-=1;
 }
 let choices=cursor.choices.into_values().collect::<Vec<_>>();s.discourse.as_object_mut().map(|m|m.remove(FIELD));if remaining<initial{experience(s,"language.source-elliptical-query-acquisition",initial-remaining,Some(!choices.is_empty()),Value::Null);}
 if choices.is_empty(){s.discourse[DISMISSED]=json!({"source":s.source,"sourceSha256":asterion_store::persistence::hash(s.text.as_bytes()),"actualOriginalSourceOffset":s.source_text_origin_offset,"knowledgeRevision":s.knowledge.revision, "liveInquiryPacketLease":super::live_scope(s),"actualCompleteEllipticalRoleSearchUnqualified":true});s.phase="parse-native".into();s.blocker=Value::Null;return Ok(());}
 let mut local=grant.clone();local["work"]=json!(remaining);super::finish_choices(s,choices,true,&local,c)?;Ok(())
}
