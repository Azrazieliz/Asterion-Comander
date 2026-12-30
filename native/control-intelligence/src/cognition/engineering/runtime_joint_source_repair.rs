//! Compose exact original source repair transactions from independently
//! derived runtime, documentary, static architecture and native development
//! routes. Atomic groups survive as groups, incompatible original spans/cause
//! proposals branch, and independently reviewed original behavior is never
//! qualified from the hypothetical joint source.
use super::*;
use serde::{Deserialize,Serialize};
use std::cmp::Reverse;

#[derive(Clone,Debug,Eq,PartialEq,Ord,PartialOrd,Serialize,Deserialize)]
pub(super) struct Hunk{path:String,start:usize,end:usize,before:String,after:String}
fn row(h:&Hunk)->Value{json!({"path":h.path,"startByte":h.start,"endByte":h.end,"exactBefore":h.before,"replacement":h.after,"basis":"exact-original-reviewed-runtime-source-transaction"})}
pub(super) fn rows(hunks:&[Hunk])->Vec<Value>{hunks.iter().map(row).collect()}
fn production(path:&str)->bool{
 !path.split('/').any(|p|matches!(p,"test"|"tests"|"fixtures"|"acceptance"|"assessment"))&&
 !path.rsplit('/').next().is_some_and(|p|p.starts_with("test_")||p.contains("_test.")||matches!(p,"self_assessment.py"|"conftest.py"))
}
fn stop(c:&AtomicBool)->Result<(),String>{if c.load(std::sync::atomic::Ordering::Acquire){Err("E_CANCELLED: joint original runtime repair".into())}else{Ok(())}}
fn hunk(path:&str,source:&str,a:usize,z:usize,after:&str)->Option<Hunk>{let before=source.get(a..z)?;if before==after{return None;}Some(Hunk{path:path.into(),start:a,end:z,before:before.into(),after:after.into()})}
fn conflict(a:&Hunk,z:&Hunk)->bool{
 if a.path!=z.path||a==z{return false;}
 if a.start==a.end{return z.start<=a.start&&a.start<=z.end;}
 if z.start==z.end{return a.start<=z.start&&z.start<=a.end;}
 a.start<z.end&&z.start<a.end
}
fn replay(before:&str,hunks:&[Hunk])->Result<String,String>{
 let mut order=hunks.iter().collect::<Vec<_>>();order.sort_by_key(|h|Reverse((h.start,h.end)));
 let mut out=before.to_owned();let mut edge=before.len();
 for h in order{if h.end>edge||before.get(h.start..h.end)!=Some(h.before.as_str()){
    return Err("E_INTEGRITY: exact runtime source hunk collision or preimage changed".into());
 }out.replace_range(h.start..h.end,&h.after);edge=h.start;}
 Ok(out)
}
fn trimmed(path:&str,before:&str,after:&str,aa:usize,az:usize,za:usize,zz:usize)->Option<Hunk>{
 let a=before.get(aa..az)?;let z=after.get(za..zz)?;
 let pre=a.chars().zip(z.chars()).take_while(|(x,y)|x==y).map(|(x,_)|x.len_utf8()).sum::<usize>();
 let suf=a[pre..].chars().rev().zip(z[pre..].chars().rev()).take_while(|(x,y)|x==y).map(|(x,_)|x.len_utf8()).sum::<usize>();
 hunk(path,before,aa+pre,az-suf,&z[pre..z.len()-suf])
}
/// Exact immutable line anchors let a generic source transaction separate
/// multiple source regions without guessed language-specific syntax. A
/// repeated line is not a unique alignment anchor. Longest monotone common
/// anchor subsequence is O(n log n); every derived byte edit is replayed.
fn unique_lines(source:&str)->BTreeMap<&str,Option<(usize,usize)>>{
 let mut out=BTreeMap::new();let mut start=0;
 for line in source.split_inclusive('\n'){let end=start+line.len();if let Some(row)=out.get_mut(line){*row=None;}else{out.insert(line,Some((start,end)));}start=end;}
 out
}
fn anchor_hunks(path:&str,before:&str,after:&str)->Result<Vec<Hunk>,String>{
 let a=unique_lines(before);let z=unique_lines(after);
 let mut common=a.iter().filter_map(|(line,first)|{let (aa,az)=(*first)?;let(za,zz)=z.get(line).copied().flatten()?;Some((aa,az,za,zz))}).collect::<Vec<_>>();
 common.sort_by_key(|r|r.0);
 let mut tails=Vec::<usize>::new();let mut previous=vec![None;common.len()];
 for(i,r)in common.iter().enumerate(){let pos=tails.partition_point(|j|common[*j].2<r.2);if pos>0{previous[i]=Some(tails[pos-1]);}if pos==tails.len(){tails.push(i);}else{tails[pos]=i;}}
 let mut anchors=vec![];let mut pos=tails.last().copied();while let Some(i)=pos{anchors.push(common[i]);pos=previous[i];}anchors.reverse();
 let mut out=vec![];let (mut aa,mut za)=(0,0);
 for(a,z,x,y)in anchors{if let Some(h)=trimmed(path,before,after,aa,a,za,x){out.push(h);}aa=z;za=y;}
 if let Some(h)=trimmed(path,before,after,aa,before.len(),za,after.len()){out.push(h);}
 if replay(before,&out)?!=after{return Err("E_INTEGRITY: derived original line-anchor transaction changed source bytes".into());}
 Ok(out)
}
fn explicit_span(v:&Value)->Option<(usize,usize,&str,&str)>{
 let (a,z)=v["startByte"].as_u64().zip(v["endByte"].as_u64())
   .or_else(||v["actualOriginalStaticSourceBodySpan"][0].as_u64().zip(v["actualOriginalStaticSourceBodySpan"][1].as_u64()))?;
 let before=v["before"].as_str().or_else(||v["exactBefore"].as_str()).or_else(||v["actualOriginalSourceBodyBefore"].as_str())?;
 let after=v["after"].as_str().or_else(||v["replacement"].as_str()).or_else(||v["actualOriginalSourceBodyReplacement"].as_str())?;
 Some((usize::try_from(a).ok()?,usize::try_from(z).ok()?,before,after))
}
fn explicit_patch(path:&str,source:&str,v:&Value,out:&mut Vec<Hunk>)->Result<(),String>{
 if let Some((a,z,before,after))=explicit_span(v){
    if source.get(a..z)!=Some(before){return Err("E_INTEGRITY: source mechanism patch preimage differs from frozen reviewed bytes".into());}
    if let Some(h)=hunk(path,source,a,z,after){out.push(h);}
 }Ok(())
}
fn static_proof(path:&str,source:&str,v:&Value,out:&mut Vec<Hunk>)->Result<(),String>{
 if let Some((at,text))=v["actualExactSourceInsertionByte"].as_u64().zip(v["actualSourceInsertion"].as_str()){
    let at=usize::try_from(at).map_err(|_|"E_SCOPE: original runtime insertion extent")?;
    if !source.is_char_boundary(at){return Err("E_INTEGRITY: original runtime insertion boundary changed".into());}
    if let Some(h)=hunk(path,source,at,at,text){out.push(h);}
 }
 if let Some((a,z,at))=v["actualOriginalAssignmentByteMove"]["from"][0].as_u64().zip(v["actualOriginalAssignmentByteMove"]["from"][1].as_u64()).and_then(|(a,z)|Some((a,z,v["actualOriginalAssignmentByteMove"]["to"].as_u64()?))){
    let (a,z,at)=(usize::try_from(a).ok(),usize::try_from(z).ok(),usize::try_from(at).ok());
    let (Some(a),Some(z),Some(at))=(a,z,at)else{return Err("E_SCOPE: original runtime move extent".into());};
    let mut assignment=source.get(a..z).ok_or("E_INTEGRITY: original runtime move source bytes")?.to_owned();
    if !source.is_char_boundary(at)||at>=a{return Err("E_INTEGRITY: original runtime move insertion boundary changed".into());}
    if !assignment.ends_with('\n'){assignment.push('\n');}
    if let Some(h)=hunk(path,source,a,z,""){out.push(h);}
    if let Some(h)=hunk(path,source,at,at,&assignment){out.push(h);}
 }Ok(())
}
fn mechanism_hunks(path:&str,source:&str,after:&str,candidate:&Value)->Result<Option<Vec<Hunk>>,String>{
 let mut edits=vec![];
 if let Some(recorded)=candidate["actualExactOriginalSourceEdits"].as_array(){
    for h in recorded.iter().filter(|h|h["path"]==path){explicit_patch(path,source,h,&mut edits)?;}
    edits.sort();edits.dedup();
    if edits.is_empty()||edits.iter().enumerate().any(|(i,a)|edits.iter().skip(i+1).any(|z|conflict(a,z)))||replay(source,&edits)?!=after{
       return Err("E_INTEGRITY: retained exact original runtime source hunks no longer reproduce candidate".into());
    }
    return Ok(Some(edits));
 }
 if candidate["actualOriginalRuntimeSourceFrame"]["path"]==path{static_proof(path,source,&candidate["actualIndependentlyJustifiedSourceRepairProof"],&mut edits)?;}
 for r in candidate["actualDistinctOriginalRuntimeDiagnosticComponents"].as_array().into_iter().flatten().filter(|r|r["actualOriginalRuntimeSourceFrame"]["path"]==path){static_proof(path,source,&r["actualIndependentlyJustifiedSourceRepairProof"],&mut edits)?;}
 for r in candidate["actualOriginalSourceOwnedBodyDrafts"].as_array().into_iter().flatten().filter(|r|r["path"]==path){explicit_patch(path,source,r,&mut edits)?;}
 let architecture=&candidate["actualIndependentlyDerivedOriginalArchitectureCandidate"];
 for proposal in [architecture,&candidate["sourceMaterialization"]]{let tx=proposal["sourceProposal"]["sourceEdits"].as_array().into_iter().flatten().chain(proposal["actualSourceTransaction"]["sourceEdits"].as_array().into_iter().flatten());
    for r in tx.filter(|r|r["path"]==path){for key in ["primitiveOriginalPatches","exactOriginalArchitectureEdits","actualOriginalSourceBodyPatches","actualOriginalSourceReturnBoundaryDrafts"]{for patch in r[key].as_array().into_iter().flatten(){explicit_patch(path,source,patch,&mut edits)?;}}}
    if proposal["sourceProposal"]["sourcePath"]==path{explicit_patch(path,source,&proposal["sourceProposal"]["patch"],&mut edits)?;}
 }
 edits.sort();edits.dedup();
 if edits.is_empty()||edits.iter().enumerate().any(|(i,a)|edits.iter().skip(i+1).any(|z|conflict(a,z))){return Ok(None);}
 // A partial mechanism proof can coexist with other original source
 // adjustments; only a complete exact replay receives primitive fidelity.
 Ok((replay(source,&edits)?==after).then_some(edits))
}
/// Source-only preimages and all unchanged files are checked against the
/// same reviewed source manifest. Unknown patch representation is handled
/// by a verified original byte diff, never by assuming matching behavior.
pub(super) fn exact_candidate_hunks(candidate:&Value,current:&BTreeMap<String,String>,next:&BTreeMap<String,String>)->Result<Option<Vec<Hunk>>,String>{
 if current.keys().ne(next.keys())||candidate["candidateSourceManifest"]!=json!(adapter::manifest(next)){return Err("E_INTEGRITY: exact original runtime candidate source manifest changed".into());}
 let tx=candidate["actualOriginalSourceTransaction"].as_array().or_else(||candidate["actualSourceTransaction"].as_array()).ok_or("E_SCOPE: original runtime repair transaction absent")?;
 let mut source_rows=BTreeMap::new();
 for r in tx{let path=nonempty(r,"path")?;if source_rows.insert(path,r).is_some(){return Err("E_INTEGRITY: duplicate original runtime source transaction row".into());}}
 let mut all=vec![];
 for(path,before)in current{let after=&next[path];if before==after{if source_rows.contains_key(path){return Err("E_INTEGRITY: unchanged original source listed as changed".into());}continue;}
    if !production(path){return Ok(None);}
    let r=source_rows.remove(path).ok_or("E_INTEGRITY: changed source absent from original runtime proof transaction")?;
    if r["beforeSource"]!=*before||r["afterSource"]!=*after||r["beforeSha256"]!=adapter::sha(before)||r["afterSha256"]!=adapter::sha(after){
        return Err("E_INTEGRITY: exact runtime source transaction preimage or replacement changed".into());
    }
    let edits=match mechanism_hunks(path,before,after,candidate)?{Some(v)=>v,None=>anchor_hunks(path,before,after)?};
    all.extend(edits);
 }
 if !source_rows.is_empty(){return Err("E_INTEGRITY: runtime patch proof references absent original source".into());}
 all.sort();all.dedup();
 if all.is_empty(){return Ok(None);}Ok(Some(all))
}
#[derive(Clone,Serialize,Deserialize)]struct Group{hunks:Vec<Hunk>,id:String,evidence:Value,evidence_pin:String,exclusive:BTreeSet<String>,failed:BTreeSet<String>,passing:BTreeSet<String>,interpreter:bool}
fn cause_keys(candidate:&Value)->Result<BTreeSet<String>,String>{
 let mut out=BTreeSet::new();
 for r in std::iter::once(candidate).chain(candidate["actualDistinctOriginalRuntimeDiagnosticComponents"].as_array().into_iter().flatten()){
    let frame=&r["actualOriginalRuntimeSourceFrame"];let err=&r["actualOriginalRuntimeDiagnosticError"];
    if frame.is_object()&&!err.is_null(){out.insert(digest("control.exact-original-runtime-repair-target",&json!([frame["path"],frame["originalSourceLine"],frame["reportedSourceSymbol"],err]))?);}
 }Ok(out)
}
fn source_roles(hunks:&[Hunk],diagnosis:&Value)->(BTreeSet<String>,BTreeSet<String>){
 let mut failed=BTreeSet::new();let mut passing=BTreeSet::new();
 for r in diagnosis["sourceFailureChainHypotheses"].as_array().into_iter().flatten(){
    let Some(id)=r["sourceSymbolId"].as_str()else{continue;};let s=&r["sourceDeclaration"];
    let Some((a,z))=s["start"].as_u64().zip(s["end"].as_u64())else{continue;};let Some(path)=s["path"].as_str()else{continue;};
    if hunks.iter().any(|h|h.path==path&&if h.start==h.end{a<=h.start as u64&&(h.start as u64)<=z}else{(h.start as u64)<z&&a<(h.end as u64)}){
       if r["failedEvidenceCones"].as_u64().unwrap_or(0)>0{failed.insert(id.into());}
       if r["passingEvidenceCones"].as_u64().unwrap_or(0)>0{passing.insert(id.into());}
    }
 }(failed,passing)
}
fn group_signature(g:&Group)->Value{json!({"candidate":g.id,"actualOriginalCandidateEvidenceDigest":g.evidence_pin,"hunks":rows(&g.hunks),"exclusive":g.exclusive,"failedRoles":g.failed,"passingRoles":g.passing,"interpreter":g.interpreter})}
fn group_conflict(a:&Group,z:&Group)->bool{
 if a.hunks.iter().any(|h|z.hunks.iter().any(|other|conflict(h,other))){return true;}
 if a.exclusive.is_disjoint(&z.exclusive){return false;}
 // An already-composed candidate can include an identical mechanism
 // as a constituent. Competing distinct fixes of the same original
 // diagnostic target remain separate alternatives.
 !a.hunks.iter().all(|h|z.hunks.contains(h))&&!z.hunks.iter().all(|h|a.hunks.contains(h))
}
#[derive(Serialize,Deserialize,Clone)]struct Node{at:usize,chosen:Vec<usize>}
#[derive(Serialize,Deserialize)]struct Cursor{schema:String,source_scope:String,binding:String,groups:Vec<Group>,frontier:Vec<Node>,emitted:BTreeSet<String>,visited:u64}
fn valid_cursor(cursor:&Cursor,n:usize,conflicts:&[BTreeSet<usize>])->bool{
 cursor.frontier.iter().all(|row|row.at<=n&&row.chosen.windows(2).all(|p|p[0]<p[1])&&row.chosen.iter().all(|i|*i<row.at)&&!row.chosen.iter().enumerate().any(|(i,a)|row.chosen.iter().skip(i+1).any(|z|conflicts[*a].contains(z))))
}
fn lexical_balance(path:&str,old:&str,new:&str,c:&AtomicBool)->Result<Option<Value>,String>{
    let conventional=[".java",".kt",".kts",".go",".js",".jsx",".mjs",".cjs",".ts",".tsx",".mts",".c",".h",".cpp",".hpp",".cc",".cxx"];
    if !conventional.iter().any(|e|path.ends_with(*e)){return Ok(None);}
    fn scan(text:&str,c:&AtomicBool)->Result<Option<bool>,String>{
       let tokens=match super::super::typescript_repository::lex(text,c){Ok(v)=>v,Err(e)if e.starts_with("E_CANCELLED")=>return Err(e),Err(_)=>return Ok(None)};
       let mut stack=vec![];for token in tokens{
          if c.load(std::sync::atomic::Ordering::Acquire){return Err("E_CANCELLED: joint original runtime lexical source admission".into());}
          match token.text.as_str(){"("=>stack.push(")"),"["=>stack.push("]"),"{"=>stack.push("}"),")"|"]"|"}"=>{if stack.pop()!=Some(token.text.as_str()){return Ok(Some(false));}},_=>{}}
       }Ok(Some(stack.is_empty()))
    }
    let before=scan(old,c)?;let after=scan(new,c)?;
    if before==Some(true)&&after==Some(false){return Err("E_SOURCE: combined source introduces unmatched original lexical delimiters".into());}
    Ok(Some(json!({"path":path,"actualOriginalLexicalDelimiterBalance":before,"actualCandidateLexicalDelimiterBalance":after,
        "actualLanguageCompilerOrTypeCheckingEstablished":false})))
}
fn compose(current:&BTreeMap<String,String>,groups:&[Group],chosen:&[usize],binding:&Value,b:&mut Budget,c:&AtomicBool)->Result<Option<Value>,String>{
 let mut hunks=chosen.iter().flat_map(|i|groups[*i].hunks.iter().cloned()).collect::<Vec<_>>();hunks.sort();hunks.dedup();
 if hunks.is_empty()||chosen.iter().any(|i|groups[*i].hunks==hunks){return Ok(None);}
 stop(c)?;b.spend(1,hunks.iter().map(|h|h.before.len().saturating_add(h.after.len())as u64).fold(0u64,u64::saturating_add).saturating_div(16).saturating_add(1))?;
 let edit_rows=rows(&hunks);
 let (next,tx)=match compiler_source_repair::apply_exact_source_transaction(current,&edit_rows){Ok(v)=>v,Err(e)if e.starts_with("E_SOURCE")=>return Ok(None),Err(e)=>return Err(e)};
 let manifest=adapter::manifest(&next);if manifest==adapter::manifest(current){return Ok(None);}
 let mut lexical=vec![];
 for(path,old)in current{let new=&next[path];if old==new{continue;}stop(c)?;b.spend(1,(old.len().saturating_add(new.len())/16+1)as u64)?;
   match lexical_balance(path,old,new,c){Ok(Some(row))=>lexical.push(row),Ok(None)=>{},Err(e)if e.starts_with("E_SOURCE")=>return Ok(None),Err(e)=>return Err(e)}
 }
 let failed=chosen.iter().flat_map(|i|groups[*i].failed.iter().cloned()).collect::<BTreeSet<_>>();
 let passing=chosen.iter().flat_map(|i|groups[*i].passing.iter().cloned()).collect::<BTreeSet<_>>();
 let interpreter=chosen.iter().any(|i|groups[*i].interpreter);
 let id=digest("control.reviewed-original-joint-runtime-source-candidate",&json!([binding,adapter::manifest(current),manifest]))?;
 let artifact=json!({"schema":"asterion.control.reviewed-original-joint-runtime-source-repair/1","frozenCandidateDigest":id,
    "originalSourceManifest":adapter::manifest(current),"candidateSourceManifest":manifest,"candidateSourceFiles":adapter::pack(&next),
    "actualOriginalSourceTransaction":tx,"actualExactOriginalSourceEdits":edit_rows,
    "actualComposedOriginalRepairMechanisms":chosen.iter().map(|i|&groups[*i].evidence).collect::<Vec<_>>(),
    "actualSelectedSourceRolesInOriginalFailedEvidenceCones":failed,"actualPreviouslyPassingAffectedSourceRoles":passing,
    "actualSourceByteTransactionsAreDisjointNotSemanticIndependence":true,"actualOriginalIntermechanismBehaviorRequiresReviewedAssessment":true,
    "actualContainsInterpreterBasedDevelopmentCandidate":interpreter,"actualNativeInterpreterExecutionRequired":false,"actualJointLexicalSourceChecks":lexical,
    "candidateNotYetCompiledOrExecuted":true,"freshIndependentOriginalBehaviorAssessmentRequired":true,
    "actualIndependentOriginalBehaviorEstablished":false,"actualWholeOriginalObjectiveFulfillmentEstablished":false,
    "requiresSeparateExistingOwnerWorkerReview":true,"productionActivationAuthorized":false,"externalEffectsAuthorized":false,"publicationAuthorized":false});
 b.memory(&artifact)?;Ok(Some(artifact))
}
/// The exact reviewed source/receipt and atomic candidate inventory bind a
/// renewable compatible-group branch search. Prior byte-identical source
/// candidates are preserved; alternative hypotheses are never auto-selected.
pub(super) fn frontier(current:&BTreeMap<String,String>,candidates:&BTreeMap<String,Value>,validated_hunks:&BTreeMap<String,Vec<Hunk>>,diagnosis:&Value,binding:&Value,checkpoint:&Value,grant:&Value,b:&mut Budget,c:&AtomicBool)->Result<Value,String>{
 let mut groups=vec![];let mut rejected=vec![];
 for (manifest,candidate) in candidates{stop(c)?;b.spend(1,1)?;
    let Some(hunks)=validated_hunks.get(manifest).cloned()else{rejected.push(json!({"actualOriginalCandidate":candidate["frozenCandidateDigest"],"actualExactProductionSourceTransactionUnavailable":true}));continue;};
    let id=nonempty(candidate,"frozenCandidateDigest")?;let (failed,passing)=source_roles(&hunks,diagnosis);
    let interpreter=candidate["actualNativeInterpreterExecutionRequired"]==true||candidate["actualContainsInterpreterBasedDevelopmentCandidate"]==true;
    let evidence_pin=digest("control.original-runtime-mechanism-evidence",candidate)?;
    // The complete original candidate remains in its source-specific
    // diagnosis. Retain the identity and primitive exact source evidence
    // here rather than repeat a full source snapshot for every joint branch.
    let tx=candidate["actualOriginalSourceTransaction"].as_array().or_else(||candidate["actualSourceTransaction"].as_array()).ok_or("E_INTEGRITY: admitted original repair proof transaction lost")?;
    let evidence=json!({"actualOriginalMechanismCandidateDigest":id,"actualOriginalMechanismEvidenceDigest":evidence_pin,
        "actualOriginalMechanismSchema":candidate["schema"],"actualOriginalCandidateSourceManifest":candidate["candidateSourceManifest"],"actualEquivalentOriginalSourceMechanismEvidence":candidate["actualEquivalentOriginalSourceMechanismEvidence"],
        "actualOriginalMechanismTransactionDigests":tx.iter().map(|r|json!({"path":r["path"],"beforeSha256":r["beforeSha256"],"afterSha256":r["afterSha256"]})).collect::<Vec<_>>(),
        "actualOriginalMechanismExactSourceEdits":rows(&hunks),"actualOriginalMechanismSourceCausalConsequences":super::causal_review::consequences(&Value::Array(rows(&hunks)),diagnosis),"actualOriginalWorkerDiagnosticSourceFrame":candidate["actualOriginalRuntimeSourceFrame"],
        "actualOriginalOwnedSourceArchitectureMechanism":candidate["actualOriginalSourceArchitectureMechanism"],"actualOriginalCandidateFullEvidenceRetainedInSourceDiagnosis":true,
        "actualIndependentOriginalBehaviorEstablished":false});
    groups.push(Group{hunks,id,evidence,evidence_pin,exclusive:cause_keys(candidate)?,failed,passing,interpreter});
 }
 // Prefer hypotheses touching more observed failing source roles, retaining
 // all compatible alternatives and explicitly protecting passing roles.
 groups.sort_by_key(|g|(Reverse(g.failed.len()),g.passing.len(),Reverse(g.hunks.len()),g.id.clone()));
 let scope=digest("control.original-runtime-source-composition-scope",&json!([binding,adapter::manifest(current)]))?;
 let pin=digest("control.original-runtime-source-composition-binding",&json!([scope,groups.iter().map(group_signature).collect::<Vec<_>>()]))?;
 let mut reset=false;
 let mut cursor=if checkpoint.is_null(){new_cursor(scope.clone(),pin.clone(),groups)}
 else{
    let mut restored=open_cursor(checkpoint,&scope)?;
    if restored.binding!=pin{reset=true;new_cursor(scope.clone(),pin.clone(),groups)}
    else{restored.groups=groups;restored}
 };
 advance_cursor(current,binding,&mut cursor,rejected,reset,false,grant,b,c)
}
fn new_cursor(scope:String,pin:String,groups:Vec<Group>)->Cursor{Cursor{
 schema:"asterion.control.original-runtime-joint-source-repair-cursor/1".into(),source_scope:scope,binding:pin,groups,
 frontier:vec![Node{at:0,chosen:vec![]}],emitted:BTreeSet::new(),visited:0}}
fn open_cursor(checkpoint:&Value,scope:&str)->Result<Cursor,String>{
 let body=&checkpoint["body"];
 if checkpoint["digest"]!=digest("control.original-runtime-joint-source-repair-cursor",body)?{return Err("E_INTEGRITY: original runtime joint source search checkpoint changed".into());}
 let restored:Cursor=serde_json::from_value(body.clone()).map_err(|_|"E_INTEGRITY: original runtime source group cursor")?;
 if restored.schema!="asterion.control.original-runtime-joint-source-repair-cursor/1"||restored.source_scope!=scope{return Err("E_INTEGRITY: original reviewed runtime source and receipt scope changed".into());}
 let pin=digest("control.original-runtime-source-composition-binding",&json!([scope,restored.groups.iter().map(group_signature).collect::<Vec<_>>()]))?;
 if restored.binding!=pin{return Err("E_INTEGRITY: exact retained original repair group inventory changed".into());}
 Ok(restored)
}
/// Resume previously derived source hypotheses by re-opening their exact
/// immutable preimages and candidate manifests. This is a source-only
/// replay, not new runtime evidence or a claim that the earlier diagnosis
/// was semantically correct. No repeated interpreter trajectories are needed.
pub(super) fn resume_frontier(current:&BTreeMap<String,String>,binding:&Value,checkpoint:&Value,grant:&Value,b:&mut Budget,c:&AtomicBool)->Result<Value,String>{
 let scope=digest("control.original-runtime-source-composition-scope",&json!([binding,adapter::manifest(current)]))?;
 let mut cursor=open_cursor(checkpoint,&scope)?;
 let original_manifest=adapter::manifest(current);
 for g in &cursor.groups{
    stop(c)?;b.spend(1,g.hunks.iter().map(|h|h.before.len().saturating_add(h.after.len())as u64).fold(0u64,u64::saturating_add)/16+1)?;
    if g.id!=g.evidence["actualOriginalMechanismCandidateDigest"].as_str().unwrap_or("")||g.evidence_pin!=g.evidence["actualOriginalMechanismEvidenceDigest"].as_str().unwrap_or("")||g.evidence["actualOriginalMechanismExactSourceEdits"]!=json!(rows(&g.hunks)){
       return Err("E_INTEGRITY: exact retained runtime source mechanism evidence changed".into());
    }
    let mut revised_manifest=original_manifest.clone();let mut file_hunks=BTreeMap::<String,Vec<Hunk>>::new();
    for h in &g.hunks{if !production(&h.path)||!current.contains_key(&h.path){return Err("E_SCOPE: retained original repair changed outside source production scope".into());}file_hunks.entry(h.path.clone()).or_default().push(h.clone());}
    for(path,edits)in file_hunks{let before=&current[&path];let after=replay(before,&edits)?;revised_manifest.insert(path,adapter::sha(&after));}
    if g.evidence["actualOriginalCandidateSourceManifest"]!=json!(revised_manifest){return Err("E_INTEGRITY: retained original runtime source candidate manifest changed".into());}
 }
 advance_cursor(current,binding,&mut cursor,vec![],false,true,grant,b,c)
}
fn advance_cursor(current:&BTreeMap<String,String>,binding:&Value,cursor:&mut Cursor,rejected:Vec<Value>,reset:bool,resumed:bool,grant:&Value,b:&mut Budget,c:&AtomicBool)->Result<Value,String>{
 let groups=&cursor.groups;
 let n=groups.len();let mut conflicts=vec![BTreeSet::new();n];
 for a in 0..n{for z in a+1..n{stop(c)?;b.spend(1,1)?;if group_conflict(&groups[a],&groups[z]){conflicts[a].insert(z);conflicts[z].insert(a);}}}
 if !valid_cursor(cursor,n,&conflicts){return Err("E_INTEGRITY: original runtime compatible source group cursor changed".into());}
 let existing_manifests=groups.iter().map(|g|g.evidence["actualOriginalCandidateSourceManifest"].to_string()).collect::<BTreeSet<_>>();
 let work=grant["runtimeJointRepairCompositionWork"].as_u64().unwrap_or_else(||b.remaining_steps()).max(1);
 let max=grant["runtimeJointRepairAlternativesPerGrant"].as_u64().unwrap_or_else(||(b.memory_limit()/(16<<20)).max(1)).max(1);
 let mut emitted=vec![];let mut used=0;let mut blocker=Value::Null;
 while used<work&&(emitted.len()as u64)<max{
    let Some(node)=cursor.frontier.pop()else{break;};
    if c.load(std::sync::atomic::Ordering::Acquire){cursor.frontier.push(node);blocker=json!({"kind":"interrupted"});break;}
    if b.spend(1,1).is_err(){cursor.frontier.push(node);blocker=json!({"kind":"native-work-renewal"});break;}
    used+=1;cursor.visited+=1;
    if node.at==n{
        if node.chosen.len()<2||(0..n).any(|i|!node.chosen.contains(&i)&&!node.chosen.iter().any(|z|conflicts[i].contains(z))){continue;}
        let artifact=match compose(current,groups,&node.chosen,binding,b,c){Ok(Some(v))=>v,Ok(None)=>continue,Err(e)if e.starts_with("E_RESOURCE")=>{cursor.frontier.push(node);blocker=json!({"kind":"source-transaction-resource-renewal","detail":e});break;},Err(e)=>return Err(e)};
        let id=nonempty(&artifact,"frozenCandidateDigest")?;
        if cursor.emitted.contains(&id)||existing_manifests.contains(&artifact["candidateSourceManifest"].to_string()){continue;}
        if b.memory(&json!([&*cursor,emitted,artifact])).is_err(){cursor.frontier.push(node);blocker=json!({"kind":"memory-renewal"});break;}
        cursor.emitted.insert(id);emitted.push(artifact);continue;
    }
    let i=node.at;let compatible=!node.chosen.iter().any(|z|conflicts[i].contains(z));
    let can_exclude=!compatible||conflicts[i].iter().any(|z|*z>i);
    if can_exclude{cursor.frontier.push(Node{at:i+1,chosen:node.chosen.clone()});}
    if compatible{let mut chosen=node.chosen.clone();chosen.push(i);cursor.frontier.push(Node{at:i+1,chosen});}
 }
 let complete=cursor.frontier.is_empty();let pending=if complete{Value::Null}else{let body=json!(&*cursor);json!({"digest":digest("control.original-runtime-joint-source-repair-cursor",&body)?,"body":body})};
 Ok(json!({"schema":"asterion.control.original-runtime-joint-source-repair-frontier/1","complete":complete,
    "runtimeJointRepairSearchCheckpoint":pending,"actualOriginalJointRepairSourceGroups":groups.iter().map(group_signature).collect::<Vec<_>>(),
    "actualOriginalCompatibleBranchCountVisited":cursor.visited,"actualDistinctJointCandidateAlternativesEmitted":cursor.emitted.len(),
    "actualCurrentFrozenJointRuntimeSourceAlternatives":emitted,"actualUnresolvedOriginalCandidateTransactions":rejected,
    "actualUnexploredOriginalSourceCompositionBlocker":blocker,"actualOriginalCandidateInventoryChangedAndRebound":reset,"actualOriginalRuntimeSourcePortfolioReopenedWithoutReexecutingOriginalTrajectories":resumed,
    "actualOriginalSourceGroupConflicts":conflicts,"actualIndependentOriginalBehaviorEstablished":false,
    "requiresSeparateExistingOwnerWorkerReview":true,"externalEffectsAuthorized":false}))
}
