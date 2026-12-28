//! Combine independently contradicted original source ports into one exact
//! source transaction. No partial portfolio is promoted as complete when
//! another observed contract has an unresolved contradiction. Reopen every
//! covered port against the combined source, including unchanged ports with
//! independent original contracts.
use super::*;
#[derive(Clone,Debug,Eq,PartialEq,Ord,PartialOrd)]struct Edit{a:usize,z:usize,before:String,after:String}
pub(super) struct Scope{pub entry:Value,pub sources:Vec<Oracle>,pub probes:Vec<Value>,pub proposal:Option<Value>,pub original_scope_linked:bool}
fn changed_span(old:&str,new:&str)->Edit{let a=old.char_indices().zip(new.chars()).take_while(|((_,a),b)|a==b).last().map_or(0,|((i,c),_)|i+c.len_utf8());let tail_old=&old[a..];let tail_new=&new[a..];let suffix=tail_old.chars().rev().zip(tail_new.chars().rev()).take_while(|(a,b)|a==b).map(|(c,_)|c.len_utf8()).sum::<usize>();let z=old.len()-suffix;let end=new.len()-suffix;Edit{a,z,before:old[a..z].into(),after:new[a..end].into()}}
fn collect(snapshot:&Value,p:&Value,edits:&mut BTreeMap<String,BTreeSet<Edit>>)->R<()>{
 let files=snapshot["files"].as_array().ok_or("E_SCOPE: original joint source inventory")?;let rows=if let Some(a)=p["sourceEdits"].as_array(){a.clone()}else{vec![p.clone()]};
 for row in rows{let path=row["path"].as_str().or_else(||row["sourcePath"].as_str()).ok_or("E_SCOPE: joint original source proposal path")?;let original=files.iter().find(|f|f["path"]==path).and_then(|f|f["source"].as_str()).ok_or("E_INTEGRITY: original joint source unit absent")?;let updated=row["replacementSource"].as_str().ok_or("E_SCOPE: joint replacement source bytes")?;
  if row["beforeSha256"]!=sha(original)||row["afterSha256"]!=sha(updated)||original==updated{return Err("E_INTEGRITY: joint source proposal preimage or replacement digest changed".into());}
  let edit=changed_span(original,updated);if edit.before==edit.after{return Err("E_INTEGRITY: unchanged joint primitive source proposal".into());}edits.entry(path.into()).or_default().insert(edit);
 }Ok(())
}
fn candidate(snapshot:&Value,scopes:&[Scope])->R<(Value,Value)>{let mut changes=BTreeMap::<String,BTreeSet<Edit>>::new();for scope in scopes{if let Some(p)=&scope.proposal{collect(snapshot,p,&mut changes)?;}}let mut revised=snapshot.clone();let mut file_edits=vec![];
 for(path,edits)in changes{let row=revised["files"].as_array_mut().ok_or("E_SCOPE: joint source file list")?.iter_mut().find(|r|r["path"]==path).ok_or("E_INTEGRITY: joint source file disappeared")?;let original=row["source"].as_str().ok_or("E_SCOPE: joint exact source bytes")?.to_owned();let mut replacement=original.clone();let mut edge=original.len();let mut patches=vec![];let mut last_start=None;
  for e in edits.iter().rev(){if e.z>edge||last_start==Some(e.a)||original.get(e.a..e.z)!=Some(e.before.as_str()){return Err("E_EVIDENCE: original independently derived source repairs overlap or disagree".into());}replacement.replace_range(e.a..e.z,&e.after);edge=e.a;last_start=Some(e.a);patches.push(json!({"startByte":e.a,"endByte":e.z,"before":e.before,"after":e.after}));}
  row["source"]=json!(replacement);row["sha256"]=json!(sha(&replacement));if let Some(o)=row.as_object_mut(){o.remove("syntax");o.remove("ast");}
  file_edits.push(json!({"path":path,"beforeSha256":sha(&original),"afterSha256":sha(&replacement),"replacementSource":replacement,"primitiveOriginalPatches":patches}));
 }
 if file_edits.is_empty(){return Err("E_EVIDENCE: empty joint source transaction".into());}
 let pin=digest("control.original-production-documentary-joint-source-transaction",&json!(file_edits))?;revised["revision"]=json!(format!("isolated-joint-original-source-repair:{pin}"));let proposal=json!({"state":"source-proposed","schema":"asterion.control.interprocedural-source-set/1","candidateDigest":pin,"sourceEdits":file_edits,"individualDeclarationProposals":scopes.iter().filter_map(|s|s.proposal.as_ref()).collect::<Vec<_>>(),"nativeAuthoredSource":true,"publicationAuthorized":false,"originalSnapshotModified":false});Ok((revised,proposal))}
pub(super) fn qualify(snapshot:&Value,scopes:&[Scope],memory:u64,b:&mut Budget,c:&AtomicBool)->R<Option<Value>>{
 let count=scopes.iter().filter(|s|s.proposal.is_some()).count();if count==0{return Ok(None);}let(revised,proposal)=candidate(snapshot,scopes)?;let mut replay=vec![];
 for scope in scopes{if c.load(Ordering::Acquire){return Err("E_CANCELLED: joint production source repair".into());}
  // Untouched originally unlinked declarations do not establish original
  // runtime behavior; report that scope instead of claiming its validity.
  if !scope.original_scope_linked&&scope.proposal.is_none(){return Ok(None);}
  let linked=match repository::import(&json!({"snapshot":revised,"entry":scope.entry,"grant":{"memoryBytes":memory}}),c){Ok(v)if v["state"]=="linked"=>v,Err(e)if e.starts_with("E_RESOURCE")||e.starts_with("E_CANCELLED")=>return Err(e),_=>return Ok(None)};if analysis::pure_closed(&linked["program"]).is_err(){return Ok(None);}
  let mut admitted=0usize;let mut rows=vec![];
  for probe in &scope.probes{let x=&probe["input"];let Some((want,evidence))=expected(&scope.sources,x,b,c)?else{continue;};let got=match b.run(&linked["program"],x,c){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")||e.starts_with("E_CANCELLED")=>return Err(e),_=>return Ok(None)};if got["output"]!=want{return Ok(None);}admitted+=1;rows.push(json!({"input":x,"partition":probe["partition"],"actualOriginalSourceContract":evidence,"actualJointCandidateOutput":got["output"],"actualJointCandidateExecutionReceipt":got["receipt"],"matched":true}));}
  if admitted==0{return Ok(None);}replay.push(json!({"entry":scope.entry,"actualJointCandidateReopenedProgramDigest":linked["programDigest"],"actualJointSourceContractObservations":rows,"originallyLinked":scope.original_scope_linked,"sourceEditRequired":scope.proposal.is_some()}));
 }
 Ok(Some(json!({"sourceProposal":proposal,"candidateSnapshot":revised,"actualJointReopenedOriginalContractScopes":replay,"actualJointSourceTransactionCoveredPorts":replay.len(),"actualIndependentWholeObjectiveFulfillmentEstablished":false,"actualOriginalRepositoryModified":false})))
}
