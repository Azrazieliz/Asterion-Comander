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
  // The actual combined source is reopened above. Re-establish the exact
  // executable identity against every matching, original unconditional
  // production oracle, rather than replaying hundreds of equivalent probes.
  // No independent owner evaluation is skipped, and nonidentical programs
  // still undergo the existing full source contract competition.
  let mut identity_proofs=vec![];
  if scope.proposal.as_ref().is_some_and(|p|p["actualExactDirectOriginalContractConstruction"]["schema"]=="asterion.control.exact-direct-original-contract-construction/1"){
   for oracle in &scope.sources{if oracle.contract["actualReferenceDoesNotReachTarget"]!=true||!oracle.contract["actualOriginalAssertion"].is_string(){identity_proofs.clear();break;}
    match exact_direct_program_identity(&oracle.program,&linked["program"])?{Some(proof)=>identity_proofs.push(proof),None=>{identity_proofs.clear();break;}}
   }
  }
  let exact_identity=!identity_proofs.is_empty()&&identity_proofs.len()==scope.sources.len();
  let mut admitted=0usize;let mut rows=vec![];
  for probe in &scope.probes{let x=&probe["input"];let Some((want,evidence))=expected(&scope.sources,x,b,c)?else{continue;};let got=match b.run(&linked["program"],x,c){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")||e.starts_with("E_CANCELLED")=>return Err(e),_=>return Ok(None)};if got["output"]!=want{return Ok(None);}admitted+=1;rows.push(json!({"input":x,"partition":probe["partition"],"actualOriginalSourceContract":evidence,"actualJointCandidateOutput":got["output"],"actualJointCandidateExecutionReceipt":got["receipt"],"matched":true}));if exact_identity{break;}}
  if admitted==0{return Ok(None);}replay.push(json!({"entry":scope.entry,"actualJointCandidateReopenedProgramDigest":linked["programDigest"],"actualJointSourceContractObservations":rows,"actualReopenedExactSourceComputationIdentities":identity_proofs,"actualSourceIdentityReplacesRedundantProspectiveExecutions":exact_identity,"actualUnexecutedSourceInputsNotCountedAsPassed":true,"originallyLinked":scope.original_scope_linked,"sourceEditRequired":scope.proposal.is_some()}));
 }
 Ok(Some(json!({"sourceProposal":proposal,"candidateSnapshot":revised,"actualJointReopenedOriginalContractScopes":replay,"actualJointSourceTransactionCoveredPorts":replay.len(),"actualIndependentWholeObjectiveFulfillmentEstablished":false,"actualOriginalRepositoryModified":false})))
}

/// Deliver the same exact native transaction to ordinary Work and the
/// reviewed host gate. The original source and replacement bytes remain in
/// the canonical snapshot/proposal only once; the editable artifact carries
/// exact pre/post pins and requires a separately authorized host operation.
pub(super) fn retain_candidate(result:&mut Value,snapshot:&Value,objective:&str,mut joint:Value)->R<()>{
 let proposal=std::mem::take(&mut joint["sourceProposal"]);let candidate=std::mem::take(&mut joint["candidateSnapshot"]);
 let rows=proposal["sourceEdits"].as_array().filter(|v|!v.is_empty()).ok_or("E_INTEGRITY: exact joint original source edits missing")?;
 let candidate_pin=proposal["candidateDigest"].as_str().ok_or("E_INTEGRITY: frozen joint source candidate identity")?.to_owned();
 if digest("control.original-production-documentary-joint-source-transaction",&json!(rows))?!=candidate_pin{return Err("E_INTEGRITY: frozen joint source transaction identity changed".into());}
 let mut manifest=BTreeMap::<String,String>::new();
 for file in snapshot["files"].as_array().ok_or("E_SCOPE: original source inventory")?{
  let path=file["path"].as_str().ok_or("E_SCOPE: exact source file path")?;let source=file["source"].as_str().ok_or("E_SCOPE: exact original source bytes")?;let pin=sha(source);
  if file.get("sha256").is_some()&&file["sha256"]!=pin||manifest.insert(path.into(),pin).is_some(){return Err("E_INTEGRITY: original source manifest changed".into());}
 }
 let mut edit_pins=Vec::new();let mut seen=BTreeSet::new();
 for r in rows{
  let path=r["path"].as_str().ok_or("E_SCOPE: joint candidate edit path")?;let replacement=r["replacementSource"].as_str().ok_or("E_SCOPE: joint original replacement bytes")?;
  if !seen.insert(path)||manifest.get(path).map(String::as_str)!=r["beforeSha256"].as_str()||r["afterSha256"]!=sha(replacement)||r["beforeSha256"]==r["afterSha256"]{return Err("E_INTEGRITY: original candidate edit changed".into());}
  edit_pins.push(json!({"path":path,"beforeSha256":r["beforeSha256"],"afterSha256":r["afterSha256"],"actualReplacementBytesRetainedInSourceProposal":true}));
 }
 let replay=&joint["actualJointReopenedOriginalContractScopes"];let scopes=replay.as_array().filter(|v|!v.is_empty()).ok_or("E_INTEGRITY: missing reopened joint source proof")?;
 if !scopes.iter().all(|scope|scope["actualJointSourceContractObservations"].as_array().is_some_and(|v|!v.is_empty()&&v.iter().all(|row|row["matched"]==true&&row["actualJointCandidateExecutionReceipt"].is_object())))||!scopes.iter().any(|scope|scope["sourceEditRequired"]==true){return Err("E_INTEGRITY: joint source replay incomplete".into());}
 let proof_pin=digest("control.original-joint-native-source-contract-replay",replay)?;
 joint["actualJointSourceContractReplayDigest"]=json!(proof_pin);joint["actualCanonicalSourceProposalDigest"]=json!(candidate_pin);joint["actualCanonicalCandidateSnapshotDigest"]=json!(digest("control.exact-isolated-joint-candidate-snapshot",&candidate)?);
 if let Some(fields)=joint.as_object_mut(){fields.remove("sourceProposal");fields.remove("candidateSnapshot");}
 result["editableCandidateArtifact"]=json!({"schema":"asterion.control.editable-repository-source-candidate/1","originalObjective":objective,"candidateDigest":candidate_pin,"sourceEdits":edit_pins,"originalSourceManifest":manifest,"actualSourceCandidateEvidenceKind":"joint-original-source-contract-replay","actualJointSourceContractReplayDigest":proof_pin,"actualReplacementBytesRetainedInCanonicalSourceProposal":true,"independentOriginalAuthoredQualificationEstablished":false,"objectiveMeaningUnresolved":true,"externalHostExecutionAuthorized":false,"publicationAuthorized":false,"originalSnapshotModified":false});
 result["frozenSourceCandidateDigest"]=json!(candidate_pin);result["sourceProposal"]=proposal;result["candidateSnapshot"]=candidate;result["actualJointSourceContractRequalification"]=joint;result["originalSnapshotModified"]=json!(false);result["actualUnresolvedContradictedSourcePort"]=json!(false);Ok(())
}
