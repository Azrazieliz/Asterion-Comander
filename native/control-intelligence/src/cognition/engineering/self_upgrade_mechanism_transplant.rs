//! Reconstruct a coordinated native source mechanism from an actual
//! independent source-version contrast. Earlier code is a proposal donor,
//! never a new qualification. Restore only affected exact declaration bodies
//! into the latest candidate, preserving intervening unrelated source edits;
//! unresolved signature or dependency migrations stay outside the proposal.
use super::{hash,pin,states,images,delta,R};
use serde_json::{json,Value};
use quote::ToTokens;
use std::{collections::{BTreeMap,BTreeSet},sync::atomic::{AtomicBool,Ordering}};
use syn::{spanned::Spanned,visit::{self,Visit},Item,ImplItem};

#[derive(Clone)]
struct Declaration{signature:String,body:String,start:usize,end:usize,calls:BTreeSet<String>}
#[derive(Default)]
struct Calls(BTreeSet<String>);
impl<'ast> Visit<'ast> for Calls{
 fn visit_expr_call(&mut self,row:&'ast syn::ExprCall){if let syn::Expr::Path(p)=row.func.as_ref(){if p.qself.is_none(){self.0.insert(p.path.segments.iter().map(|s|s.ident.to_string()).collect::<Vec<_>>().join("::"));}}visit::visit_expr_call(self,row);}
 fn visit_expr_method_call(&mut self,row:&'ast syn::ExprMethodCall){self.0.insert(format!("method:{}",row.method));visit::visit_expr_method_call(self,row);}
}
fn cancelled(c:&AtomicBool)->R<()>{if c.load(Ordering::Acquire){Err("E_CANCELLED: native historical mechanism transplantation".into())}else{Ok(())}}
fn decls(source:&str,c:&AtomicBool)->R<BTreeMap<String,Declaration>>{
 fn insert(source:&str,out:&mut BTreeMap<String,Declaration>,key:String,sig:&syn::Signature,block:&syn::Block,attributes:&[syn::Attribute])->R<()>{
  let span=block.span().byte_range();let body=source.get(span.clone()).ok_or("E_SCOPE: exact historical declaration source span")?.to_owned();
  let signature=format!("{} {}",attributes.iter().map(|a|a.to_token_stream().to_string()).collect::<Vec<_>>().join(" "),sig.to_token_stream());
  let mut calls=Calls::default();calls.visit_block(block);
  if out.insert(key,Declaration{signature,body,start:span.start,end:span.end,calls:calls.0}).is_some(){return Err("E_SCOPE: ambiguous historical source declaration identity".into());}Ok(())
 }
 fn walk(items:&[Item],source:&str,prefix:&str,out:&mut BTreeMap<String,Declaration>,c:&AtomicBool)->R<()>{
  for item in items{cancelled(c)?;match item{
   Item::Fn(f)=>insert(source,out,format!("{prefix}::{}",f.sig.ident),&f.sig,&f.block,&f.attrs)?,
   Item::Mod(m)=>if let Some((_,body))=&m.content{walk(body,source,&format!("{prefix}::{}",m.ident),out,c)?;},
   Item::Impl(i)=>{let tp=i.self_ty.to_token_stream().to_string();let t=i.trait_.as_ref().map(|(_,p,_)|p.to_token_stream().to_string()).unwrap_or_default();let owner=format!("{prefix}::impl<{tp}:{t}>");for item in &i.items{if let ImplItem::Fn(f)=item{insert(source,out,format!("{owner}::{}",f.sig.ident),&f.sig,&f.block,&f.attrs)?;}}},
   _=>{}
  }}Ok(())
 }
 let file=syn::parse_file(source).map_err(|e|format!("E_SOURCE: isolated historical declaration syntax: {e}"))?;let mut out=BTreeMap::new();walk(&file.items,source,"",&mut out,c)?;Ok(out)
}
fn allowed(path:&str)->bool{
 path.starts_with("native/control-")&&path.contains("/src/")&&path.ends_with(".rs")&&!path.split('/').any(|p|matches!(p,""|"."|".."|"test"|"tests"|"androidTest"))&&
 !path.contains("independent_")&&!path.contains("approval")&&!path.contains("authorization")&&!path.contains("activation")&&!path.contains("source_successor")&&!path.contains("self_source_upgrade")&&!path.contains("self_upgrade")
}
fn authority_sensitive(body:&str)->bool{
 let lower=body.to_ascii_lowercase();["authoriz","permission","ownerreview","owner_review","allowlist","denylist","activation","privilege","authentication","credential","secret","securityexception","e_scope","e_provenance"].iter().any(|a|lower.contains(a))
}
fn apply(source:&str,mut patches:Vec<(usize,usize,String)>)->R<String>{
 patches.sort_by_key(|r|std::cmp::Reverse(r.0));let mut end=source.len();let mut result=source.to_owned();
 for(a,z,replacement)in patches{if a>z||z>end||source.get(a..z).is_none(){return Err("E_INTEGRITY: overlapping historical mechanism source spans".into());}result.replace_range(a..z,&replacement);end=a;}Ok(result)
}
fn source_module(path:&str,symbol:&str)->Option<String>{
 let (_,relative)=path.split_once("/src/")?;let mut parts=relative.strip_suffix(".rs")?.split('/').filter(|v|!matches!(*v,"lib"|"main"|"mod")).collect::<Vec<_>>();
 let mut name=symbol.trim_start_matches("::").split("::").collect::<Vec<_>>();if name.iter().any(|x|x.starts_with("impl<")){return None;}parts.append(&mut name);Some(format!("crate::{}",parts.join("::")))
}
fn failure_identity(key:&str)->bool{
 serde_json::from_str::<Value>(key).ok().is_some_and(|v|matches!(v[0].as_str(),Some("case"|"continuity")))
}
pub(super) fn propose(q:&Value,c:&AtomicBool)->R<Option<Value>>{
 let h=&q["actualOwnedSourceConstructionHistory"];if h["actualPersistentComparableFailureObserved"]!=true||h["allLinkedActualRecordsRevalidated"]!=true{return Ok(None);}
 let Some(rows)=h["latestToEarliest"].as_array().filter(|r|r.len()>=3)else{return Ok(None);};let Some(edges)=h["actualJointDifferentialSourceImages"].as_array()else{return Ok(None);};
 let current=images(&rows[0])?;let historical=rows.iter().map(images).collect::<R<Vec<_>>>()?;let outcomes=rows.iter().map(states).collect::<R<Vec<_>>>()?;
 let snapshot=&q["snapshot"];let files=snapshot["files"].as_array().ok_or("E_SCOPE: original isolated source snapshot")?;
 let mut work=q["grant"]["work"].as_u64().unwrap_or(1_000_000);let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(64<<20);let mut proposals=Vec::new();
 for edge in edges{
  cancelled(c)?;let Some(i)=edge["edgeIndex"].as_u64().map(|v|v as usize).filter(|i|*i+1<rows.len())else{return Err("E_INTEGRITY: exact historical mechanism source edge".into());};
  let newer=&historical[i];let older=&historical[i+1];let changed=delta(newer,older)?.into_iter().collect::<BTreeSet<_>>();
  let declared=edge["actualCompleteChangedSourcePaths"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect::<BTreeSet<_>>();
  if changed!=declared||changed.is_empty(){return Err("E_INTEGRITY: exact joint historical source image extent changed".into());}
  if changed.iter().any(|p|!allowed(p)){continue;}
  let after=&outcomes[i];let before=&outcomes[i+1];if before.keys().ne(after.keys())||before.is_empty(){continue;}
  let mut regression=BTreeSet::<String>::new();let mut controls=BTreeSet::<String>::new();let mut mixed=false;
  for(k,&pass)in before{let next=after[k];let Some(&live)=outcomes[0].get(k)else{mixed=true;break;};
   if !pass&&next{mixed=true;break;}
   if pass&&!next&&failure_identity(k)&&!live&&outcomes.iter().filter(|r|r.get(k)==Some(&false)).count()>=2{regression.insert(hash(k));}
   if pass&&next&&live{controls.insert(hash(k));}
  }
  if mixed||regression.is_empty()||controls.is_empty()||rows[i+1]["addedSourceCoverageFailures"]!=rows[i]["addedSourceCoverageFailures"]{continue;}
  let Some(source_images)=edge["actualExactDifferentialSourceImages"].as_array().filter(|a|a.len()==changed.len())else{continue;};
  let mut edited=Vec::new();let mut migrations=Vec::<Value>::new();let mut affected=BTreeMap::<String,Vec<(String,String)>>::new();let mut unresolved=false;let mut seen_images=BTreeSet::new();let mut resident=0u64;
  for image in source_images{
   cancelled(c)?;let path=image["path"].as_str().ok_or("E_SCOPE: historical mechanism source path")?;
   if !changed.contains(path)||!seen_images.insert(path.to_owned()){return Err("E_INTEGRITY: unexpected or duplicate joint source image".into());}
   let new=image["newerSource"].as_str().ok_or("E_SCOPE: exact later source bytes")?;let old=image["olderSource"].as_str().ok_or("E_SCOPE: exact earlier source bytes")?;
   let next_pin=pin(&image["newerSha256"])?;let old_pin=pin(&image["olderSha256"])?;
   let actual_pin=|s:&super::SourcePins,other:&super::SourcePins|s.get(path).map(|p|p.1.clone()).or_else(||other.get(path).and_then(|p|p.0.clone()));
   if hash(new)!=next_pin||hash(old)!=old_pin||actual_pin(newer,older)!=Some(next_pin.clone())||actual_pin(older,newer)!=Some(old_pin.clone()){return Err("E_INTEGRITY: exact historical mechanism source images changed".into());}
   let Some(file)=files.iter().find(|f|f["path"]==path)else{unresolved=true;break;};let live=file["source"].as_str().ok_or("E_SCOPE: exact current mechanism source bytes")?;let live_pin=hash(live);if file["sha256"]!=live_pin||actual_pin(&current,newer).or_else(||actual_pin(&current,older)).is_some_and(|p|p!=live_pin){return Err("E_INTEGRITY: current source preimage changed".into());}
   let cost=(new.len()as u64).saturating_add(old.len()as u64).saturating_add(live.len()as u64).saturating_mul(4);
   if cost>work||cost>memory/3{unresolved=true;break;}work-=cost;
   let a=match decls(old,c){Ok(x)=>x,Err(e)if e.starts_with("E_CANCELLED")=>return Err(e),Err(_)=>{unresolved=true;break;}};
   let z=match decls(new,c){Ok(x)=>x,Err(e)if e.starts_with("E_CANCELLED")=>return Err(e),Err(_)=>{unresolved=true;break;}};
   let l=match decls(live,c){Ok(x)=>x,Err(e)if e.starts_with("E_CANCELLED")=>return Err(e),Err(_)=>{unresolved=true;break;}};
   if a.keys().ne(z.keys()){unresolved=true;break;}
   let mut reverse=Vec::new();let mut live_patches=Vec::new();
   for(symbol,prior)in &a{let later=&z[symbol];if prior.body==later.body{continue;}
    let Some(now)=l.get(symbol)else{unresolved=true;break;};
    if prior.signature!=later.signature||now.signature!=later.signature||now.body!=later.body||authority_sensitive(&prior.body)||authority_sensitive(&later.body){unresolved=true;break;}
    reverse.push((later.start,later.end,prior.body.clone()));live_patches.push((now.start,now.end,prior.body.clone()));
    let name=symbol.rsplit("::").next().unwrap_or(symbol);affected.entry(name.into()).or_default().push((path.into(),symbol.clone()));
    migrations.push(json!({"sourcePath":path,"originalDeclaration":symbol,"actualOriginalTypedSignatureDigest":hash(&prior.signature),"actualFailedCurrentDeclarationBodyDigest":hash(&now.body),"actualReintroducedSourceAlgorithmDigest":hash(&prior.body),
      "actualOriginalCallPaths":prior.calls,"actualCurrentFailedCallPaths":later.calls,"actualNewlyReintroducedDependencyPaths":prior.calls.difference(&later.calls).cloned().collect::<Vec<_>>(),"actualOriginalExternalSignaturePreserved":true}));
   }
   if unresolved||reverse.is_empty()||apply(new,reverse)?!=old{unresolved=true;break;}
   let replacement=apply(live,live_patches)?;
   if replacement==live{unresolved=true;break;}let replacement_pin=hash(&replacement);
   resident=resident.saturating_add((replacement.len()as u64).saturating_add(live.len()as u64).saturating_mul(4));if resident>memory/3{unresolved=true;break;}
   edited.push(json!({"path":path,"beforeSource":live,"beforeSha256":live_pin,"afterSource":replacement,"afterSha256":replacement_pin,"replacementSource":replacement}));
  }
  if unresolved||edited.len()!=changed.len(){continue;}
  // Every newly restored callable dependency must be an unambiguous exact
  // selected original declaration or already present in the failed caller.
  // Restoring unknown method resolution or missing helper APIs is deferred.
  let mut dependency_edges=Vec::new();
  for row in &migrations{for call in row["actualNewlyReintroducedDependencyPaths"].as_array().into_iter().flatten().filter_map(Value::as_str){
   let leaf=call.rsplit("::").next().unwrap_or(call);
   let owner_path=row["sourcePath"].as_str().unwrap_or("");let owner_symbol=row["originalDeclaration"].as_str().unwrap_or("");
   let owner_prefix=owner_symbol.rsplit_once("::").map(|(p,_)|p).unwrap_or("");
   let candidates=affected.get(leaf).into_iter().flatten().filter(|(path,symbol)|{
    if !call.contains("::"){path==owner_path&&symbol.rsplit_once("::").map(|(p,_)|p).unwrap_or("")==owner_prefix}
    else if call.starts_with("crate::"){source_module(path,symbol).as_deref()==Some(call)}
    else{false}
   }).collect::<Vec<_>>();
   let [target]=candidates.as_slice()else{unresolved=true;break;};
   dependency_edges.push(json!({"fromSource":row["sourcePath"],"fromDeclaration":row["originalDeclaration"],"actualReintroducedCallPath":call,"actualRestoredTargetDeclaration":target,"actualExactSameModuleOrExplicitCrateRoute":true,"actualTypedOriginalSignaturePreserved":true}));
  }if unresolved{break;}}
  if unresolved{continue;}
  let mut proposal_pins=current.clone();for row in &edited{let path=row["path"].as_str().unwrap();let next=row["afterSha256"].as_str().unwrap();let base=current.get(path).map(|r|r.0.clone()).or_else(||newer.get(path).map(|r|r.0.clone())).or_else(||older.get(path).map(|r|r.0.clone())).unwrap_or_else(||row["beforeSha256"].as_str().map(str::to_owned));if base.as_deref()==Some(next){proposal_pins.remove(path);}else{proposal_pins.insert(path.into(),(base,next.into()));}}
  if historical.iter().any(|previous|delta(&proposal_pins,previous).is_ok_and(|r|r.is_empty())){continue;}
  let proposal_identity=hash(&json!([snapshot["revision"],snapshot["priorCandidateTransport"],edited.iter().map(|r|json!([r["path"],r["beforeSha256"],r["afterSha256"]])).collect::<Vec<_>>()]).to_string());
  let evidence=json!({"actualEarlierCandidateTransport":rows[i+1]["candidateTransport"],"actualLaterCandidateTransport":rows[i]["candidateTransport"],"actualEarlierIndependentWorkerReceipt":rows[i+1]["workerReceiptSha256"],"actualLaterIndependentWorkerReceipt":rows[i]["workerReceiptSha256"],"actualPersistentIndependentlyObservedRegressedObjectives":regression,"actualStillPassingIndependentControlObjectives":controls,"actualHistoricalAssociationNotCausalProof":true});
  let candidate=json!({"schema":"asterion.control.actual-source-mechanism-migration-candidate/1","state":"native-isolated-source-mechanism-migration-candidate","actualOwnedSourceConstructionRoute":"joint-historical-source-mechanism-transplantation","isolatedSourceTransaction":{"sourceEdits":edited,"independentAcceptanceSourcesModified":false},"actualSourceMechanismMigration":{"candidateBranchArtifactDigest":proposal_identity,"actualOriginalDeclarationMigrations":migrations,"actualExactResolvedRestoredInternalDependencyEdges":dependency_edges,"actualExistingExternalSignaturesPreserved":true,"actualUnrelatedCurrentSourceDeclarationsPreserved":true,"actualFreshCompilerAndIndependentConnectionQualificationRequired":true},"actualHistoricalSourceBehaviorEvidence":evidence,"actualIndependentEvaluationPlan":{"actualRecheckPersistentOriginalObjectiveIdentityPins":regression,"actualRecheckStillPassingControlIdentityPins":controls,"actualSeparatelyAuthoredFreshObjectiveCasesRequired":true,"actualNoHistoricalOracleValuesExposedToSynthesis":true,"actualWholeCandidateExecutionAndInterfaceValidationRequired":true,"actualIndependentlyObservedMechanismReplacementStillUnqualified":true},"actualExactRecoverablePredecessor":{"actualBuiltSourceIdentity":snapshot["revision"],"actualPriorCandidateTransport":snapshot["priorCandidateTransport"],"actualPriorIndependentWorkerReceipt":rows[0]["workerReceiptSha256"]},"originalInstalledSourceIdentity":snapshot["revision"],"actualCandidateCompilerExecutionEstablished":false,"independentOriginalBehaviorPreservationEstablished":false,"productionActivationAuthorized":false,"publicationAuthorized":false,"externalEffectsAuthorized":false,"complete":true,"objectiveComplete":false});
  proposals.push((regression.len(),controls.len(),candidate));
 }
 proposals.sort_by(|a,b|b.0.cmp(&a.0).then(b.1.cmp(&a.1)));
 if proposals.len()>1&&proposals[0].0==proposals[1].0&&proposals[0].1==proposals[1].1&&proposals[0].2["isolatedSourceTransaction"]!=proposals[1].2["isolatedSourceTransaction"]{return Ok(None);}
 Ok(proposals.into_iter().next().map(|r|r.2))
}
