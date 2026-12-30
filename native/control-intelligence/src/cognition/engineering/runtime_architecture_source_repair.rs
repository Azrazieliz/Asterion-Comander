//! Reuse independently source-derived whole-project architecture correction
//! after real reviewed runtime contradictions. A compiler/native interpreter
//! failure cannot prevent this source-only path. Exact original role cones
//! localize proposed patches; no observed expected label authors an algorithm.
use std::sync::atomic::Ordering;
use super::*;

fn production(path:&str)->bool{code_file(path)&&!path.split('/').any(|p|matches!(p,"test"|"tests"|"fixtures"|"acceptance"|"assessment"))&&!path.rsplit('/').next().is_some_and(|p|p.starts_with("test_")||p.contains("_test.")||matches!(p,"self_assessment.py"|"conftest.py"))}
fn inventory(snapshot:&Value)->Result<BTreeMap<String,String>,String>{
 let mut out=BTreeMap::new();for row in snapshot["files"].as_array().ok_or("E_SCOPE: original architecture candidate source inventory")?{
  let path=nonempty(row,"path")?;let source=row["source"].as_str().ok_or("E_SCOPE: exact original architecture candidate source bytes")?;
  if row["sha256"]!=adapter::sha(source)||out.insert(path,source.to_owned()).is_some(){return Err("E_INTEGRITY: original architecture candidate source identity changed".into());}
 }Ok(out)
}
fn extent(before:&str,after:&str)->(usize,usize){
 let a=before.chars().zip(after.chars()).take_while(|(x,z)|x==z).map(|(x,_)|x.len_utf8()).sum::<usize>();
 let suffix=before[a..].chars().rev().zip(after[a..].chars().rev()).take_while(|(x,z)|x==z).map(|(x,_)|x.len_utf8()).sum::<usize>();
 (a,before.len()-suffix)
}
fn role_hits(localization:&Value,path:&str,a:usize,z:usize)->Vec<Value>{
 let mut roles=Vec::new();for row in localization["sourceFailureChainHypotheses"].as_array().into_iter().flatten(){
  if row["failedEvidenceCones"].as_u64().unwrap_or(0)==0{continue;}
  let s=&row["sourceDeclaration"];if s["path"]!=path{continue;}let Some((start,end))=s["start"].as_u64().zip(s["end"].as_u64())else{continue;};
  let overlaps=if a==z{start<=a as u64&&(a as u64)<end}else{start<z as u64&&(a as u64)<end};
  if overlaps {roles.push(json!({"actualOriginalSourceRole":row["sourceSymbolId"],"actualOriginalDeclaration":s,"failedOriginalEvidenceCones":row["failedEvidenceCones"],"passingOriginalEvidenceCones":row["passingEvidenceCones"],"actualPreviouslyPassingDependentBehaviorRequiresIndependentProtection":row["passingEvidenceCones"].as_u64().unwrap_or(0)>0}));}
 }
 roles
}
fn exact_patches<'a>(proposal:&'a Value,path:&str)->Vec<&'a Value>{
 let mut out=vec![];
 let sources=proposal["sourceProposal"]["sourceEdits"].as_array().into_iter().flatten().chain(proposal["actualSourceTransaction"]["sourceEdits"].as_array().into_iter().flatten());
 for edit in sources{if edit["path"]!=path{continue;}for key in ["primitiveOriginalPatches","exactOriginalArchitectureEdits","actualOriginalSourceBodyPatches","actualOriginalSourceReturnBoundaryDrafts"]{for patch in edit[key].as_array().into_iter().flatten(){if !out.contains(&patch){out.push(patch);}}}}
 if proposal["sourceProposal"]["sourcePath"]==path&&proposal["sourceProposal"]["patch"].is_object()&&!out.contains(&&proposal["sourceProposal"]["patch"]){out.push(&proposal["sourceProposal"]["patch"]);}
 out
}
fn patch_span(row:&Value)->Option<(usize,usize,&str)>{
 let (a,z)=row["startByte"].as_u64().zip(row["endByte"].as_u64()).or_else(||row["actualOriginalStaticSourceBodySpan"][0].as_u64().zip(row["actualOriginalStaticSourceBodySpan"][1].as_u64()))?;
 let before=row["before"].as_str().or_else(||row["actualOriginalSourceBodyBefore"].as_str())?;
 Some((usize::try_from(a).ok()?,usize::try_from(z).ok()?,before))
}
/// Source-only independent caller-order repairs may cover several unrelated
/// original clients. A reviewed failure cone can authorize considering its
/// own exact patch without importing unrelated original-client changes. First
/// replay every immutable source patch to prove the full original candidate
/// pre/postimage; then materialize only the intersecting disjoint patches.
fn independent_localized_patches(proposal:&Value,path:&str,before:&str,after:&str,localization:&Value)->Result<Option<(String,Vec<Value>,Vec<Value>,Vec<Value>)>,String>{
 if proposal["schema"]!="asterion.control.original-static-object-lifecycle-order-repair/1"||proposal["actualSourceTransaction"]["actualIndependentOriginalPatchGroups"]!=true{return Ok(None);}
 let patches=exact_patches(proposal,path);if patches.is_empty(){return Err("E_INTEGRITY: independent original caller-order source patches missing".into());}
 let mut rows=Vec::new();for patch in patches{let(a,z,expected)=patch_span(patch).ok_or("E_INTEGRITY: exact independent original caller-order patch span")?;let replacement=patch["after"].as_str().ok_or("E_INTEGRITY: exact independent original caller-order replacement")?;if before.get(a..z)!=Some(expected){return Err("E_INTEGRITY: exact original caller-order preimage changed".into());}let hits=role_hits(localization,path,a,z);rows.push((a,z,replacement,hits,patch));}
 rows.sort_by_key(|r|std::cmp::Reverse(r.0));let mut full=before.to_owned();let mut edge=before.len();for(a,z,replacement,_,_)in &rows{if *z>edge||*a>*z{return Err("E_INTEGRITY: overlapping independent caller-order source patches".into());}full.replace_range(*a..*z,replacement);edge=*a;}if full!=after{return Err("E_INTEGRITY: exact original caller-order source patches do not reconstruct sealed candidate".into());}
 let mut localized=before.to_owned();let mut touches=Vec::new();let mut patch_rows=Vec::new();let mut omitted=Vec::new();for(a,z,replacement,hits,patch)in rows{let row=json!({"startByte":a,"endByte":z,"exactBeforeSha256":adapter::sha(&before[a..z]),"actualIntersectingReviewedFailureSourceRoles":hits,"actualOriginalIndependentLocalObjectOrderProof":patch["actualOriginalIndependentLocalObjectOrderProof"]});if hits.is_empty(){omitted.push(row);}else{localized.replace_range(a..z,replacement);touches.extend(hits);patch_rows.push(row);}}
 Ok(Some((localized,touches,patch_rows,omitted)))
}
pub(super) fn propose(body:&Value,checks:&[Value],original:&Value,index:&Value,localization:&Value,files:&BTreeMap<String,String>,b:&mut Budget,c:&AtomicBool)->Result<Value,String>{
 let has_failure=checks.iter().any(|r|r["actualWorkerObservationPresent"]==true&&r["matched"]!=true)||localization["actualRuntimeDiagnosticSourceCones"].as_array().is_some_and(|r|!r.is_empty());
 if !has_failure{return Ok(json!({"actualOriginalRuntimeArchitectureSourceRepairAlternatives":[],"actualOriginalNoReviewedFailureEvidence":true}));}
 let budget=192u64<<20;
 let original_source=inventory(original)?;
 if original_source.iter().any(|(path,source)|files.get(path)!=Some(source)){return Err("E_INTEGRITY: original source architecture and reviewed worker bytes differ".into());}
 let anchors=localization["sourceFailureChainHypotheses"].as_array().into_iter().flatten().filter(|r|r["failedEvidenceCones"].as_u64().unwrap_or(0)>0).filter_map(|r|r["sourceSymbolId"].as_str()).collect::<BTreeSet<_>>();let architecture=super::super::super::repository_investigation::static_goal(original,index,&nonempty(body,"originalObjective")?,&json!({"memoryBytes":budget,"actualReviewedOriginalSourceCausalAnchors":{"actualOriginalSourceIndexDigest":index["snapshotDigest"],"actualOriginalObjectiveSha256":body["originalObjectiveSha256"],"actualOriginalFailureSourceRoleHypotheses":anchors,"actualObservedSourceFailureRolesAreLocalizationHypotheses":true}}),true,b,c)?;
 let mut candidates=Vec::new();let mut unresolved=Vec::new();let mut known=BTreeSet::new();
 for kind in ["actualOriginalStaticDocumentaryConstructionAlternative","actualOriginalRequirementGraphConstructionAlternative","actualOriginalStaticContractCountermodelRepairAlternative","actualOriginalStaticReturnBoundaryRepairAlternative","actualOriginalStaticSemanticDependencyRepairAlternative","actualOriginalStaticAsyncContractRepairAlternative","actualOriginalRustTypedDependencyRepairAlternative","actualOriginalObjectLifecycleOrderRepairAlternative","actualOriginalStaticJointSourceConstructionAlternative"]{
  if c.load(Ordering::Acquire){return Err("E_CANCELLED: reviewed runtime original architecture repair".into());}
  let proposal=&architecture[kind];if !proposal["candidateSnapshot"].is_object(){continue;}b.spend(1,1)?;
  let candidate=inventory(&proposal["candidateSnapshot"])?;
  if candidate.keys().ne(original_source.keys()){unresolved.push(json!({"actualOriginalStaticArchitectureAlternative":kind,"actualOriginalSourceInventoryChangeRequiresSeparateReview":true}));continue;}
  let mut revised=files.clone();let mut transaction=vec![];let mut related=vec![];let mut unsupported=vec![];let mut omitted_independent=vec![];
  for(path,after) in &candidate{
   let before=&original_source[path];if before==after{continue;}if !production(path){unsupported.push(json!({"path":path,"actualOriginalNonproductionSourcePreserved":true}));continue;}
   if let Some((localized,hits,patch_rows,omitted))=independent_localized_patches(proposal,path,before,after,localization)?{omitted_independent.extend(omitted.into_iter().map(|r|json!({"path":path,"actualUnlocalizedSourcePatchPreserved":r})));if localized==*before{continue;}related.extend(hits);transaction.push(json!({"path":path,"beforeSource":before,"beforeSha256":adapter::sha(before),"afterSource":localized,"afterSha256":adapter::sha(&localized),"actualOriginalArchitecturePatchLocalization":patch_rows,"actualOnlyReviewedFailureConeIndependentSourcePatchesMaterialized":true}));revised.insert(path.clone(),localized);continue;}
   let exact=exact_patches(proposal,path);
   let mut touches=vec![];let mut patch_rows=vec![];
   if exact.is_empty(){let(a,z)=extent(before,after);touches.extend(role_hits(localization,path,a,z));patch_rows.push(json!({"startByte":a,"endByte":z,"actualExactChangedSourceEnvelope":true,"actualOriginalIndividualPatchExtentsUnavailable":true}));}
   else{for patch in exact{let Some((a,z,expected))=patch_span(patch)else{unsupported.push(json!({"path":path,"actualExactOriginalArchitecturePatchExtentUnresolved":patch}));continue;};if before.get(a..z)!=Some(expected){return Err("E_INTEGRITY: original architecture source patch preimage differs from reviewed worker source".into());}let hits=role_hits(localization,path,a,z);touches.extend(hits.iter().cloned());patch_rows.push(json!({"startByte":a,"endByte":z,"exactBeforeSha256":adapter::sha(expected),"actualIntersectingReviewedFailureSourceRoles":hits,"actualSourcePatchOutsideExactReviewedFailureRoleRequiresSeparateOriginalScopeReview":hits.is_empty()}));}}
   if touches.is_empty(){unsupported.push(json!({"path":path,"actualArchitectureChangeOutsideObservedFailureSourceCones":true,"actualSeparateOriginalObjectiveReviewRequired":true}));}
   related.extend(touches);transaction.push(json!({"path":path,"beforeSource":before,"beforeSha256":adapter::sha(before),"afterSource":after,"afterSha256":adapter::sha(after),"actualOriginalArchitecturePatchLocalization":patch_rows}));revised.insert(path.clone(),after.clone());
  }
  if transaction.is_empty()||related.is_empty()||!unsupported.is_empty(){unresolved.push(json!({"actualOriginalStaticArchitectureAlternative":kind,"actualOriginalArchitectureSourceRoleReviewUnresolved":unsupported,"actualOriginalRelatedFailureRoles":related}));continue;}
  let manifest=adapter::manifest(&revised);if !known.insert(json!(manifest).to_string()){continue;}
  let frozen=digest("control.reviewed-runtime-original-architecture-source-candidate",&json!({"originalManifest":adapter::manifest(files),"candidateManifest":manifest,"originalObjective":body["originalObjectiveSha256"],"mechanism":kind}))?;
  let mut proof=proposal.clone();if let Some(row)=proof.as_object_mut(){row.remove("candidateSnapshot");}
  candidates.push(json!({"schema":"asterion.control.reviewed-runtime-original-architecture-source-repair/1","candidateSourceManifest":manifest,"candidateSourceFiles":adapter::pack(&revised),"frozenCandidateDigest":frozen,"actualOriginalSourceTransaction":transaction,"actualOriginalSourceArchitectureMechanism":kind,"actualIndependentlyDerivedOriginalArchitectureCandidate":proof,"actualOriginalReviewedFailureRoleIntersection":related,"actualIndependentUnlocalizedSourcePatchesPreserved":omitted_independent,"actualObservedExpectedOutputsUsedToAuthorAlgorithm":false,"actualOriginalSourceManifestAndUnchangedFilesPreserved":true,"actualNativeInterpreterExecutionRequired":false,"candidateNotYetCompiledOrExecuted":true,"actualIndependentOriginalBehaviorEstablished":false,"freshIndependentOriginalBehaviorAssessmentRequired":true,"requiresSeparateExistingOwnerWorkerReview":true,"productionActivationAuthorized":false,"externalEffectsAuthorized":false,"publicationAuthorized":false}));
 }
 let result=json!({"actualOriginalRuntimeArchitectureSourceRepairAlternatives":candidates,"actualUnresolvedOriginalArchitectureSourceReviewAlternatives":unresolved,"actualOriginalArchitectureRequirementGraph":architecture["originalRequirementIntelligenceGraph"],"actualOriginalReviewedWorkerObservationsUsedForLocalizationOnly":true,"actualOriginalNativeInterpreterRequired":false,"actualIndependentOriginalBehaviorEstablished":false});b.memory(&result)?;Ok(result)
}
