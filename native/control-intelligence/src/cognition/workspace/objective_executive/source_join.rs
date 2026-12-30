//! Coherence of independently produced original-scope contributions.
//! Individual proof success is not a proof that shared owner reference
//! occurrences can be jointly interpreted. Only exact, independently
//! qualified source role assignments participate; no label equality or
//! physical identity is inferred.
use super::*;
const SCHEMA:&str="asterion.control.cross-contribution-source-role-join/1";
fn pin(v:&Value)->bool{v.as_str().is_some_and(|s|s.len()==64&&s.bytes().all(|b|b.is_ascii_hexdigit()))}
#[derive(Clone)]
struct Choice{tuple:String,bindings:BTreeMap<String,String>}
struct Domain{row:String,choices:Vec<Choice>}
fn qualified_tuple(t:&Value)->bool{
 t["actualSourceRoleJoinCanonicalKeyNotNewObservationOrPhysicalObject"]==true&&t["actualJointBindingNotMarginalReferentCrossProduct"]==true
}
fn bindings(t:&Value,text:&str,source:&str,origin:u64,live:&BTreeSet<&str>)->Option<Choice>{
 let tuple=t["actualOriginalCompatibleSourceBindingTupleId"].as_str()?.to_owned();
 if !pin(&t["actualOriginalCompatibleSourceBindingTupleId"])||t["actualOpposingOriginalSourceEvidenceRetained"]==true{return None;}
 use sha2::{Digest,Sha256};
 struct Sink(Sha256);
 impl std::io::Write for Sink{fn write(&mut self,bytes:&[u8])->std::io::Result<usize>{self.0.update(bytes);Ok(bytes.len())}fn flush(&mut self)->std::io::Result<()>{Ok(())}}
 let mut sink=Sink(Sha256::new());
 serde_json::to_writer(&mut sink,&(&t["constantSourceBindings"],&t["originalConstantSourceMentionBindings"],&t["variableSourceBindings"],&t["conditionalSceneInterpretationId"],&t["compatibleSourceReferenceInterpretationIds"])).ok()?;
 if format!("{:x}",sink.0.finalize())!=tuple{return None;}
 let actual=t.get("originalConstantSourceMentionBindings")?.as_array()?;
 let ids=t.get("canonicalSourceOccurrenceIdentities")?.as_array()?;
 let mut bindings=BTreeMap::new();
 for m in actual{
  let original=&m["actualOriginalNativeSourceMention"];
  if original["identity_qualified"]!=true{continue;}
  let [a,b]=bounds(text,&original["source_span"])?;
  let raw=text.get(a..b)?;let role=original["source_role"].as_str()?;
  let id=m["actualOriginalSourceOccurrenceId"].as_str()?;
  let mut matches=ids.iter().filter(|v|v["actualOriginalSourceOccurrenceId"]==id&&v["actualOriginalSourceRoot"].as_str().is_some_and(|r|live.contains(r))&&
      pin(&v["actualSourceOccurrenceDigest"])&&pin(&v["actualExactOriginalSourceFactReferenceDigest"])&&v["actualSourceObservationIdentityNotPhysicalObjectEquality"]==true);
  let identity=matches.next()?;if matches.next().is_some(){return None;}
  let key=digest("control.exact-cross-contribution-mention",&json!([source,origin.checked_add(a as u64)?,origin.checked_add(b as u64)?,sha(raw),role])).ok()?;
  // The identifier is tied to exact source witness bytes, not a physical
  // object or a spelling. A different observation is not automatically
  // equivalent solely because it occupies a similar coordinate.
  let value=digest("control.exact-cross-contribution-occurrence",&json!([identity["actualOriginalSourceRoot"],identity["actualOriginalSourceNode"],identity["actualOriginalSourceCoordinateScope"],identity["actualSourceOccurrenceDigest"],identity["actualExactOriginalSourceFactReferenceDigest"]])).ok()?;
  if bindings.insert(key,value.clone()).is_some_and(|old|old!=value){return None;}
 }
 Some(Choice{tuple,bindings})
}
fn domains<'a>(rows:&[(&'a str,&'a Value)],text:&str,source:&str,origin:u64,live:&BTreeSet<&str>,work:&mut u64,memory:&mut u64,c:&AtomicBool)->Result<Option<(Vec<Domain>,BTreeSet<String>)>,String>{
 let mut ds=Vec::new();let mut frequency=BTreeMap::<String,usize>::new();
 for (row_id,row) in rows{
  let Some(tuples)=row["compatibleBindingTuples"].as_array()else{continue;};
  if !tuples.iter().any(qualified_tuple){continue;}
  if row["state"]!="fulfilled"||row["actualOriginalSourceRoleBindingSearchResourceDeferred"]==true||row["originalClauseSha256"].as_str().is_none_or(|v|bounds(text,&row["originalSpan"]).is_none_or(|[a,b]|sha(&text[a..b])!=v)){return Ok(None);}
  let mut choices=Vec::new();let mut keys=BTreeSet::new();
  for t in tuples{
   if c.load(Ordering::Acquire){return Err("E_CANCELLED: original source contribution join".into());}
   let cost=1u64.saturating_add(t["originalConstantSourceMentionBindings"].as_array().map_or(0,|v|v.len()as u64));
   if *work<cost{return Ok(None);}*work-=cost;
   if !qualified_tuple(t){return Ok(None);}
   let Some(option)=bindings(t,text,source,origin,live)else{return Ok(None);};
   let bytes=option.bindings.iter().fold(256u64,|sum,(k,v)|sum.saturating_add((k.len()+v.len()) as u64+64));
   let bytes=bytes.saturating_mul(2);
   if bytes>*memory{return Ok(None);}*memory-=bytes;
   keys.extend(option.bindings.keys().cloned());choices.push(option);
  }
  if choices.is_empty(){return Ok(None);}
  for k in keys{*frequency.entry(k).or_default()+=1;}
  ds.push(Domain{row:(*row_id).to_owned(),choices});
 }
 let shared=frequency.into_iter().filter(|(_,count)|*count>1).map(|(key,_)|key).collect();
 Ok(Some((ds,shared)))
}
fn merge(current:&mut BTreeMap<String,String>,choice:&Choice,shared:&BTreeSet<String>)->Option<Vec<String>>{
 let mut inserted=Vec::new();
 for(k,v)in choice.bindings.iter().filter(|(k,_)|shared.contains(*k)){
  if let Some(old)=current.get(k){if old!=v{for key in inserted{current.remove(&key);}return None;}}
  else{current.insert(k.clone(),v.clone());inserted.push(k.clone());}
 }Some(inserted)
}
pub(super) fn find(rows:&[(&str,&Value)],text:&str,source:&str,origin:u64,live:&BTreeSet<&str>,grant:&Value,c:&AtomicBool)->Result<Value,String>{
 let initial_work=grant["work"].as_u64().unwrap_or(0)/8;let mut work=initial_work;
 let mut memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20)/12;
 let mut body=json!({"schema":SCHEMA,"originalSource":source,"originalObjectiveSha256":sha(text),"originalSourceOffset":origin,"actualSharedRoleAssignmentEstablished":false,"actualResourceDeferred":false,"actualPhysicalIdentityEstablished":false,"externalEffectsAuthorized":false});
 let Some((mut ds,shared))=domains(rows,text,source,origin,live,&mut work,&mut memory,c)?else{body["actualResourceDeferred"]=true.into();body["actualExactRoleInventoryUnavailable"]=true.into();body["actualSourceJoinWorkConsumed"]=json!(initial_work.saturating_sub(work));return Ok(body);};
 body["actualQualifiedContributionDomainCount"]=json!(ds.len());body["actualSharedSourceMentionCount"]=json!(shared.len());
 if shared.is_empty(){body["actualSharedRoleAssignmentEstablished"]=true.into();body["actualNoSharedOriginalMentionConstraints"]=true.into();body["actualSourceJoinWorkConsumed"]=json!(initial_work.saturating_sub(work));return Ok(body);}
 // Fail-first domain ordering plus bounded depth-first search avoids Cartesian
 // materialization of unrelated local bindings. One exact coherent assignment
 // suffices; no claim that unvisited interpretations were disproved.
 ds.sort_by_key(|r|(r.choices.len(),r.row.clone()));
 let mut current=BTreeMap::new();let mut next=vec![0usize;ds.len()];let mut path=Vec::<(usize,Vec<String>)>::new();let mut depth=0usize;
 loop{
  if c.load(Ordering::Acquire){return Err("E_CANCELLED: original source contribution join".into());}
  if depth==ds.len(){
   body["actualSharedRoleAssignmentEstablished"]=true.into();
   body["actualSelectedOriginalRoleTuples"]=json!(path.iter().enumerate().map(|(i,(j,_))|json!({"nativeProducerRowDigest":ds[i].row,"tupleId":ds[i].choices[*j].tuple})).collect::<Vec<_>>());
   body["actualSharedOriginalMentionBindings"]=json!(current);
   body["actualSourceJoinWorkConsumed"]=json!(initial_work.saturating_sub(work));return Ok(body);
  }
  if next[depth]>=ds[depth].choices.len(){
   next[depth]=0;
   if depth==0{body["actualCompleteNoCoherentRoleAssignment"]=true.into();body["actualSourceJoinWorkConsumed"]=json!(initial_work.saturating_sub(work));return Ok(body);}
   depth-=1;let Some((_,inserted))=path.pop()else{return Err("E_INTEGRITY: source join path disagrees with depth".into());};for key in inserted{current.remove(&key);}continue;
  }
  if work==0{body["actualResourceDeferred"]=true.into();body["actualSourceJoinWorkConsumed"]=json!(initial_work.saturating_sub(work));return Ok(body);}work-=1;
  let ordinal=next[depth];next[depth]+=1;
  if let Some(inserted)=merge(&mut current,&ds[depth].choices[ordinal],&shared){path.push((ordinal,inserted));depth+=1;}
 }
}
/// Reopen the selected exact tuple in each actual producer row. The terminal
/// consumer checks the joint witness instead of trusting a completeness flag.
pub(super) fn verify(record:&Value,rows:&[(&str,&Value)],text:&str,source:&str,origin:u64,live:&BTreeSet<&str>)->bool{
 let recognized=rows.iter().any(|(_,row)|row["compatibleBindingTuples"].as_array().is_some_and(|ts|ts.iter().any(qualified_tuple)));
 if record.is_null(){return !recognized;}
 if record["schema"]!=SCHEMA||record["originalSource"]!=source||record["originalObjectiveSha256"]!=sha(text)||record["originalSourceOffset"].as_u64()!=Some(origin)||record["actualSharedRoleAssignmentEstablished"]!=true||record["actualResourceDeferred"]!=false||record["actualPhysicalIdentityEstablished"]!=false||record["externalEffectsAuthorized"]!=false{return false;}
 // Only existing admitted row data is traversed. Stream one tuple
 // at a time; terminal validation never reconstructs the search frontier.
 let mut frequencies=BTreeMap::<String,usize>::new();let mut chosen=Vec::<Choice>::new();let mut count=0usize;
 let selected=record["actualSelectedOriginalRoleTuples"].as_array();
 for (row_id,row) in rows{
  let Some(tuples)=row["compatibleBindingTuples"].as_array()else{continue;};
  if !tuples.iter().any(qualified_tuple){continue;}
  if row["state"]!="fulfilled"||row["actualOriginalSourceRoleBindingSearchResourceDeferred"]==true||
    row["originalClauseSha256"].as_str().is_none_or(|v|bounds(text,&row["originalSpan"]).is_none_or(|[a,b]|sha(&text[a..b])!=v)){return false;}
  count+=1;let mut seen=BTreeSet::<String>::new();let mut choice=None;
  let wanted=selected.and_then(|rows|{let mut matches=rows.iter().filter(|r|r["nativeProducerRowDigest"]==*row_id);let v=matches.next()?;matches.next().is_none().then_some(v)});
  for t in tuples{
   if !qualified_tuple(t){return false;}let Some(option)=bindings(t,text,source,origin,live)else{return false;};
   seen.extend(option.bindings.keys().cloned());
   if wanted.is_some_and(|r|r["tupleId"]==option.tuple){if choice.is_some(){return false;}choice=Some(option);}
  }
  for key in seen{*frequencies.entry(key).or_default()+=1;}
  if let Some(v)=choice{chosen.push(v);}
 }
 let shared=frequencies.into_iter().filter(|(_,n)|*n>1).map(|(key,_)|key).collect::<BTreeSet<_>>();
 if record["actualQualifiedContributionDomainCount"].as_u64()!=Some(count as u64)||record["actualSharedSourceMentionCount"].as_u64()!=Some(shared.len()as u64){return false;}
 if shared.is_empty(){return record["actualNoSharedOriginalMentionConstraints"]==true;}
 if selected.is_none_or(|r|r.len()!=count)||chosen.len()!=count{return false;}
 let mut current=BTreeMap::new();
 for choice in chosen{if merge(&mut current,&choice,&shared).is_none(){return false;}}
 record["actualSharedOriginalMentionBindings"]==json!(current)
}
