//! Conditional acoustic readings reuse the ordinary source-role process on an isolated
//! Interaction. The original source is not an utterance, and no response, action,
//! experience, knowledge update, or newly invented source leaves this projection.
use super::*;

fn signature(m:&Value)->Option<Value>{
 let act=m["act"].as_str()?;let atoms=m["atoms"].as_array()?;
 if atoms.is_empty(){return None;}
 // Native typed atoms carry variable bindings, role identities and negation.
 // Do not compare answer prose or lexical resemblance.
 let mut pins=atoms.iter().map(|a|asterion_store::persistence::hash(a.to_string().as_bytes())).collect::<Vec<_>>();pins.sort();pins.dedup();
 Some(json!({"act":act,"atomDigests":pins,"explain":m["explain"].as_bool().unwrap_or(false)}))
}
pub(super) fn final_signature(m:&Value)->Option<Value>{signature(m)}
pub(super) fn contextual(s:&Interaction,text:&str,work:u64,memory:u64,c:&AtomicBool)->Result<Value,String>{
 if work==0||text.trim().is_empty(){return Ok(json!({"actualWork":0,"complete":false,"signatures":[]}));}
 if c.load(Ordering::Acquire){return Err("E_CANCELLED: acoustic contextual reading".into());}
 let extent=interaction_admission_extent(s)?.saturating_mul(8);
 if extent>memory/2{return Ok(json!({"actualWork":0,"complete":false,"signatures":[]}));}
 let mut temp=s.clone();temp.text=text.into();temp.source=format!("acoustic-preview:{}",digest("control.live-conditional-acoustic-candidate",&json!([s.source,text]))?);temp.id=digest("control.live-conditional-acoustic-objective",&json!([temp.source,s.id]))?;
 temp.acoustic_context_preview_project=meaning_context::project_identity(s);temp.acoustic_context_preview_roots=semantic_roots(s);if s.source.starts_with("acoustic-preview:")||!s.acoustic_context_preview_roots.is_empty(){temp.acoustic_context_preview_roots.retain(|r|s.acoustic_context_preview_roots.contains(r));}temp.acoustic_context_preview_roots.remove(&s.source);
 temp.meaning=Value::Null;temp.interpretations=Value::Null;temp.pending=None;temp.answers=Value::Null;temp.responses.clear();temp.phase="parse-native".into();temp.executive=None;temp.evidence=evidence::Evidence::default();temp.live_acoustic_source=Value::Null;temp.total_work=0;temp.source_text_origin_offset=0;temp.meaning_memory_grant=memory/2;
 let mut remaining=work;let mut meanings=BTreeSet::<String>::new();let mut complete=false;let mut contextual_complete=false;
 if !temp.acoustic_context_preview_roots.is_empty(){
  let contextual_grant=remaining/2;let grant=json!({"work":contextual_grant,"memoryBytes":memory/2});let read=dialogue::contextual_template_first(&mut temp,&grant,c);
  match read{Err(e) if e.starts_with("E_CANCELLED")=>return Err(e),Ok(true)=>{if temp.phase=="interpret"&&temp.meaning["actualCompleteCurrentSourceFragmentAndInheritedMeaningQualified"]==true{if let Some(v)=signature(&temp.meaning){meanings.insert(v.to_string());complete=true;contextual_complete=true;}}},_=>{}}
  if temp.total_work>contextual_grant{return Ok(json!({"actualWork":contextual_grant,"complete":false,"signatures":[]}));}remaining-=contextual_grant;
 }
 if !complete&&remaining>0{
  let q=json!({"model":s.model,"text":text,"language":s.language,"grant":{"work":remaining,"memoryBytes":memory/2},"compoundComprehension":false});
  match language::parse(&q,c){Ok(parsed)=>{let actual=parsed["progress"]["grantWork"].as_u64().unwrap_or(0);if actual>remaining{return Err("E_RESOURCE: acoustic alternative parse grant".into());}remaining-=actual;complete=parsed["completeSearch"]==true;for row in parsed["interpretations"].as_array().into_iter().flatten(){if row["surfaceReplayed"]==true{if let Some(v)=signature(&row["meaning"]){meanings.insert(v.to_string());}}}},Err(e) if e.starts_with("E_CANCELLED")=>return Err(e),Err(_)=>{}}
 }
 Ok(json!({"complete":complete&&!meanings.is_empty(),"signatures":meanings.into_iter().filter_map(|v|serde_json::from_str::<Value>(&v).ok()).collect::<Vec<_>>(),"actualWork":work-remaining,"actualCurrentContextRoots":temp.acoustic_context_preview_roots.len(),"actualContextRoleMeaningComplete":contextual_complete,"candidateTextRetained":false}))
}
fn semantic_roots(s:&Interaction)->BTreeSet<String>{
 meaning_context::retained(s).ok().flatten().map(|g|g.sources.values().map(|p|p.root.clone()).collect()).unwrap_or_default()
}
/// Host supplies the same current validated conversation context, not a
/// synthetic history reconstructed from the candidate. This never runs step().
pub(in crate::cognition) fn observe_candidate(q:&Value,text:&str,language:&str,model:&Value,work:u64,memory:u64,c:&AtomicBool)->Result<Value,String>{
 let ctx=&q["actualLiveContext"];if !ctx.is_object(){return Ok(Value::Null);}
 let source=format!("acoustic-preview:{}",digest("control.live-acoustic-preview",&json!([q["requestId"],q["conditionalPrefixObservation"]["actualOriginalAcceptedPcmPrefixSha256"]]))?);
 let mut request=json!({"text":text,"sourceId":source,"language":language,"model":model,"grant":{"memoryBytes":memory}});
 for key in ["knowledge","discourse"]{if let Some(v)=ctx.get(key).filter(|v|v.is_object()){request[key]=v.clone();}}
 let mut temp=open(&request,c)?;temp.acoustic_context_preview_project=ctx["actualProjectIdentity"].as_str().map(str::to_owned);temp.acoustic_context_preview_roots=ctx["sourceDependencies"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect();
 contextual(&temp,text,work,memory,c)
}
