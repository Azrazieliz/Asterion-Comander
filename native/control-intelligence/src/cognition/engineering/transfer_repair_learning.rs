//! Learn a reusable transformation directly from prior actual own-source
//! repair proposals instead of demanding manually prepared WP09 programs.
//! Every previous replacement is recreated only inside an isolated exact
//! snapshot, re-linked against its unchanged public interface, and subjected
//! to native observed before/after evidence during acquisition.
use super::{digest,nonempty,repository,resident_bytes,transfer_learning};
use serde_json::{json,Value};use std::{collections::BTreeSet,sync::atomic::{AtomicBool,Ordering}};
fn sha(source:&str)->String{asterion_store::persistence::hash(source.as_bytes())}
pub(super) fn materialize(snapshot:&Value,receipt:&Value,cancel:&AtomicBool)->Result<(Value,Vec<Value>),String>{
 let objective=receipt["schema"]=="asterion.control.objective-source-repair/1"&&receipt["state"]=="objective-derived-isolated-repair-proposed"&&receipt["complete"]==true;
 let retained=receipt["schema"]=="asterion.control.retained-repertoire-source-solution/1"&&receipt["state"]=="retained-source-competence-proposed";
 let invented=receipt["schema"]=="asterion.control.invented-source-callable/1"&&receipt["state"]=="learned-invented-callable-source-proposed";
 if !(objective||retained||invented)||receipt["originalSnapshotModified"]!=false||receipt["publicationAuthorized"]!=false{return Err("E_SCOPE: original independently constructed isolated source repair receipt required".into());}
 let candidate=&receipt["candidate"];if candidate["publicationAuthorized"]!=false||candidate["nativeAuthoredSource"]!=true&&candidate["nativeAuthoredReplacement"]!=true{return Err("E_EVIDENCE: actual native authored source repair candidate required".into());}
 if retained||invented{if receipt["candidateFrozenBeforeHeldout"]!=true||receipt["sourceLinkage"]["sourceProposal"]!=*candidate||receipt["sourceLinkage"]["originalSnapshotModified"]!=false||!receipt["actualSourceReproduction"].as_array().is_some_and(|a|!a.is_empty()&&a.iter().all(|r|r["passed"]==true&&r["actual"]==r["expected"])){return Err("E_EVIDENCE: previous learned/invented source proposal lack exact independent source replay".into());}}
 let edits:Vec<Value>=if let Some(rows)=candidate["sourceEdits"].as_array(){if candidate["schema"]!="asterion.control.interprocedural-source-set/1"||candidate["actualCallerRelinkAlphaEquivalent"]!=true&&candidate["actualCallerRelinkLexicalAliasEquivalent"]!=true&&receipt["sourceLinkage"]["exactCandidateRelinked"]!=true&&receipt["sourceLinkage"]["lexicalAliasEquivalent"]!=true{return Err("E_EVIDENCE: coordinated original source repair receipt invalid".into());}rows.clone()}else{vec![json!({"path":candidate["sourcePath"],"beforeSha256":candidate["beforeSha256"],"afterSha256":candidate["afterSha256"],"replacementSource":candidate["replacementSource"]})]};
 if edits.is_empty(){return Err("E_EVIDENCE: exact original source changes missing".into());}
 let mut revised=snapshot.clone();let mut paths=BTreeSet::new();let mut identities=vec![];
 for edit in edits{if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: native repair experience materialization".into());}let path=nonempty(&edit,"path")?;if !paths.insert(path.clone()){return Err("E_EVIDENCE: overlapping original source replacement".into());}
  let files=revised["files"].as_array_mut().ok_or("E_SCOPE: original source repository snapshot")?;
  let mut matches=files.iter_mut().filter(|row|row["path"]==path);let file=matches.next().ok_or("E_EVIDENCE: repaired source path absent from exact original repository")?;if matches.next().is_some(){return Err("E_EVIDENCE: ambiguous original repaired source path".into());}
  let before=file["source"].as_str().ok_or("E_EVIDENCE: original repaired source bytes absent")?;let after=edit["replacementSource"].as_str().ok_or("E_EVIDENCE: exact repaired source bytes absent")?;
  let before_pin=sha(before);let after_pin=sha(after);if edit["beforeSha256"]!=before_pin||edit["afterSha256"]!=after_pin||before_pin==after_pin{return Err("E_INTEGRITY: original or repaired source bytes changed since repair receipt".into());}
  file["source"]=json!(after);if file.get("sha256").is_some(){file["sha256"]=json!(after_pin);}identities.push(json!({"path":path,"beforeSha256":before_pin,"afterSha256":after_pin}));
 }
 revised["revision"]=json!(format!("isolated-learning:{}",digest("control.engineering.original-repair-learning-source",&json!({"originalRevision":snapshot["revision"],"replacements":identities}))?));
 Ok((revised,identities))
}
/// Preserve exact original callable identities through the same shared
/// declaration-signature alpha map used to verify source emission. A source
/// change that adds/removes declarations stays explicitly unsupported.
fn normalize_after(before:&Value,after:&Value)->Result<Value,String>{
 let Some((program,_))=super::repository_objective_repair::alpha_relinked_program(before,after)?else{return Err("E_UNSUPPORTED: acquired repair did not retain an exact correspondence of original reached callable declarations".into());};
 super::analysis::pure_closed(&program)?;Ok(program)
}
pub(super) fn source_examples(q:&Value,cancel:&AtomicBool)->Result<(Vec<Value>,Vec<Value>),String>{
 let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(128<<20);if resident_bytes(q)?.saturating_mul(2)>memory{return Err("E_RESOURCE: native repair learning input exceeds memory grant".into());}
 let examples=q["examples"].as_array().filter(|v|!v.is_empty()&&v.len()<=32).ok_or("E_EVIDENCE: original native repair experiences required")?;
 let mut source_evidence=vec![];let mut acquisition=vec![];let mut repository_roots=BTreeSet::new();
 for row in examples{if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: native source repair learning".into());}let snapshot=&row["snapshot"];let entry=&row["entry"];let root=nonempty(row,"sourceRoot")?;if !repository_roots.insert(nonempty(snapshot,"repositoryId")?){return Err("E_PROVENANCE: distinct original repaired repositories required".into());}
  if snapshot["files"].as_array().ok_or("E_SCOPE: original source units")?.iter().any(|f|f.get("syntax").is_some()){return Err("E_SCOPE: repair experience acquisition requires native linkage from exact original source bytes".into());}
  let (updated,patches)=materialize(snapshot,&row["repairReceipt"],cancel)?;
  let before=repository::import(&json!({"snapshot":snapshot,"entry":entry,"grant":{"memoryBytes":memory/2}}),cancel)?;let after=repository::import(&json!({"snapshot":updated,"entry":entry,"grant":{"memoryBytes":memory/2}}),cancel)?;
  if before["state"]!="linked"||after["state"]!="linked"||before["programDigest"]==after["programDigest"]{return Err("E_EVIDENCE: actual original repair did not alter independently linked public behavior".into());}
  let receipt=&row["repairReceipt"];if !receipt["originalProgramDigest"].is_null()&&receipt["originalProgramDigest"]!=before["programDigest"]||!receipt["originalSnapshotDigest"].is_null()&&receipt["originalSnapshotDigest"]!=before["snapshotDigest"]{return Err("E_INTEGRITY: previous native source proposal original identity changed".into());}
  let recorded=if receipt["sourceLinkage"]["actualRelinkedProgramDigest"].is_string(){&receipt["sourceLinkage"]["actualRelinkedProgramDigest"]}else{&receipt["candidate"]["actualCallerRelinkedProgramDigest"]};if !recorded.is_null()&&*recorded!=after["programDigest"]{return Err("E_INTEGRITY: recreated original patch does not reproduce the recorded caller linkage".into());}
  let mut normalization=Value::Null;
  let mut aligned=if receipt["inventedDeclaration"].is_object(){let declaration=&receipt["candidate"]["helperInsertion"]["newDeclaration"];let native=nonempty(declaration,"nativeName")?;if receipt["inventedDeclaration"]["nativeName"]!=native{return Err("E_INTEGRITY: prior native invention source signature changed".into());}
   let linked=super::transfer_callable::relink_with_new(&before,&after,declaration)?;let intended=&receipt["candidateProgram"];let source_proof=super::source_alias_proof::prove(intended,&linked,memory,cancel)?;if source_proof["state"]!="lexical-source-equivalent"{return Err("E_EVIDENCE: previous newly invented source declaration no longer reproduces frozen candidate".into());}
   let (actual_inline,actual_proof)=super::transfer_callable::inline_invented_for_learning(&linked,&native,cancel)?;let (intended_inline,intended_proof)=super::transfer_callable::inline_invented_for_learning(intended,&native,cancel)?;let equivalence=super::source_alias_proof::prove(&intended_inline,&actual_inline,memory,cancel)?;if equivalence["state"]!="lexical-source-equivalent"{return Err("E_EVIDENCE: actual source invention underlying expression differs from frozen native callable".into());}
   normalization=json!({"actualNewSourceDeclarationProof":source_proof,"actualInventedCallableAbstraction":actual_proof,"intendedInventedCallableAbstraction":intended_proof,"underlyingExpressionLexicalProof":equivalence});actual_inline
  }else{normalize_after(&before,&after)?};
  if !normalization.is_null()||receipt["candidate"]["actualCallerRelinkLexicalAliasEquivalent"]==true||receipt["sourceLinkage"]["lexicalAliasEquivalent"]==true{
   if let Some((original_normalized,_))=super::source_alias_proof::normalize_for_acquisition(&before["program"],&before["program"],memory,cancel)?{if original_normalized==before["program"]{if let Some((clean,proof))=super::source_alias_proof::normalize_for_acquisition(&aligned,&before["program"],memory,cancel)?{aligned=clean;if normalization.is_null(){normalization=json!({});}normalization["restoredOriginalLexicalVocabularyProof"]=proof;}}}
  }
  let evidence=if row["referenceEvidence"].is_object(){if row.get("cases").is_some(){return Err("E_SCOPE: only one explicit acquisition evidence source".into());}let r=&row["referenceEvidence"];
   if r["state"]!="native-generated-source-disjoint-reference-evidence"||r["identity"]["targetSourceRoot"]!=root||r["identity"]["targetProgramDigest"]!=before["programDigest"]||r["identity"]["targetSnapshotDigest"]!=before["snapshotDigest"]||r["expectedFromActualOriginalReferenceExecution"]!=true||r["partitionDigest"]!=digest("control.engineering.reference-partitions",&json!({"selection":r["selectionCases"],"evaluation":r["evaluationCases"]}))?{return Err("E_EVIDENCE: differential reference evidence is not bound to this exact original repository entry".into());}
   for (cases,observed) in [("selectionCases","actualSelectionEvidence"),("evaluationCases","actualHeldoutEvidence")]{let c=r[cases].as_array().ok_or("E_EVIDENCE: generated reference partition")?;let o=r[observed].as_array().ok_or("E_EVIDENCE: actual comparator evidence partition")?;if c.len()!=o.len()||c.iter().zip(o).any(|(a,b)|a["sourceRoot"]!=b["sourceRoot"]||a["input"]!=b["input"]||a["expected"]!=b["expected"]||b["referenceReceipt"].is_null()){return Err("E_INTEGRITY: generated case differs from actual original reference observation".into());}}
   let mut cases=r["selectionCases"].as_array().ok_or("E_EVIDENCE: generated reference selection evidence")?.clone();cases.extend(r["evaluationCases"].as_array().ok_or("E_EVIDENCE: generated reference heldout evidence")?.clone());json!(cases)
  }else{row["cases"].clone()};
  acquisition.push(json!({"sourceRoot":root,"beforeProgram":before["program"],"afterProgram":aligned,"cases":evidence}));
  source_evidence.push(json!({"sourceRoot":root,"originalRepositoryId":snapshot["repositoryId"],"originalSnapshotDigest":before["snapshotDigest"],"correctedSnapshotDigest":after["snapshotDigest"],"originalProgramDigest":before["programDigest"],"actualRelinkedCorrectedDigest":after["programDigest"],"normalizedCorrectedProgramDigest":digest("control.engineering.source",&aligned)?,"exactNativeRepairReceiptDigest":digest("control.engineering.repair-experience",&row["repairReceipt"])?,"sourceReplacements":patches,"actualSourceNormalizationProof":normalization,"nativeAuthoredSourceProposal":true,"originalSnapshotModified":false}));
 }
 Ok((acquisition,source_evidence))
}
pub(super) fn learn(q:&Value,cancel:&AtomicBool)->Result<Value,String>{
 let (acquisition,source_evidence)=source_examples(q,cancel)?;
 let result=transfer_learning::learn(&json!({"examples":acquisition,"grant":q["grant"]}),cancel)?;
 Ok(json!({"schema":"asterion.control.native-repair-experience-learning/1","state":result["state"],"sourceRepairs":source_evidence,"actualTransferAcquisition":result,"rule":result["rule"],"repairAcquisitionDigest":digest("control.engineering.native-repair-acquisition",&json!({"sourceRepairs":source_evidence,"rule":result["rule"]}))?,"originalSnapshotModified":false,"activationAuthorized":false,"publicationAuthorized":false,"externalEffectsAuthorized":false,"sourceIdentityAuthenticated":false}))
}
