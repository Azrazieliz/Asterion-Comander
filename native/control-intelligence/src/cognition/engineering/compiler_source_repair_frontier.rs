//! Renewable exact-source alternative search over independently reviewed
//! compiler diagnostics. A branch is an atomic compatible set of primitive
//! source edits, never a choice of new compiler/evaluation authority.
use super::*;
use serde::{Deserialize,Serialize};
#[derive(Clone)]struct Group{edits:Vec<Edit>,exclusive:BTreeSet<String>,witness:Vec<Value>}
#[derive(Clone,Debug,Serialize,Deserialize)]struct Node{at:usize,chosen:Vec<usize>}
#[derive(Clone,Debug,Serialize,Deserialize)]struct Cursor{schema:String,binding:String,frontier:Vec<Node>,emitted:BTreeSet<String>,visited:u64}
fn edit_equal(a:&Edit,z:&Edit)->bool{a.path==z.path&&a.start==z.start&&a.end==z.end&&a.before==z.before&&a.after==z.after}
fn import(e:&Edit)->bool{e.start==e.end&&e.before.is_empty()&&(e.basis.contains("source-declaration-import-alternative")||e.basis.contains("module-declaration-import-alternative")||e.basis.contains("export-import-alternative")||e.basis.contains("module-import-alternative")||e.basis.contains("header-declaration-alternative"))}
fn conflict(e:&Edit,z:&Edit)->bool{overlaps(e,z)&&!edit_equal(e,z)&&!(import(e)&&import(z)&&e.start==z.start&&e.path==z.path)}
fn groups_conflict(a:&Group,z:&Group)->bool{!a.exclusive.is_disjoint(&z.exclusive)||a.edits.iter().any(|e|z.edits.iter().any(|x|conflict(e,x)))}
fn canonical(g:&Group)->Value{json!({"edits":g.edits.iter().map(edit_json).collect::<Vec<_>>(),"exclusiveOriginalDiagnostic":g.exclusive,"originalCauseWitness":g.witness})}
fn group_signature(g:&Group)->String{json!(g.edits.iter().map(|e|json!([e.path,e.start,e.end,e.before,e.after])).collect::<Vec<_>>()).to_string()}
fn permitted(g:&[Edit])->bool{!g.is_empty()&&g.iter().all(|e|production_source(&e.path))&&!g.iter().enumerate().any(|(i,a)|g.iter().skip(i+1).any(|z|conflict(a,z)))}
fn collect(normalized:&Value,f:&BTreeMap<String,String>,owned_source_only:bool,b:&mut Budget,c:&AtomicBool)->Result<(Vec<Group>,Vec<Value>),String>{
 let mut out=vec![];let mut import_cache=BTreeMap::<(String,String),Vec<Edit>>::new();let mut unresolved=normalized["unresolvedDiagnostics"].as_array().cloned().unwrap_or_default();
 for r in normalized["atomicMachineApplicableSuggestionGroups"].as_array().into_iter().flatten(){let mut edits=machine_group(r,f)?;edits.sort();edits.dedup();if permitted(&edits){out.push(Group{edits,exclusive:BTreeSet::new(),witness:vec![r.clone()]});}else{unresolved.push(json!({"actualOriginalCompilerMachineSuggestionNotAdmitted":r}));}}
 for r in normalized["atomicExactHumanReadableCompilerCandidateGroups"].as_array().into_iter().flatten(){let mut edits=human_group(r,f)?;edits.sort();edits.dedup();if permitted(&edits){out.push(Group{edits,exclusive:BTreeSet::new(),witness:vec![r.clone()]});}else{unresolved.push(json!({"actualOriginalExactHumanSourceSuggestionNotAdmitted":r}));}}
 for d in normalized["diagnostics"].as_array().into_iter().flatten(){if c.load(Ordering::Acquire){return Err("E_CANCELLED: original compiler candidate cause discovery".into());}b.spend(1,1)?;let path=nonempty(d,"path")?;let source=f.get(&path).ok_or("E_INTEGRITY: original compiler diagnostic path absent")?;let(a,z)=d["startByte"].as_u64().zip(d["endByte"].as_u64()).ok_or("E_SCOPE: original diagnostic byte extent")?;let name=d["exactToken"].as_str().ok_or("E_SCOPE: original diagnostic token")?;
  if d["sourceSha256"]!=adapter::sha(source)||source.get(a as usize..z as usize)!=Some(name){return Err("E_INTEGRITY: original compiler diagnostic bytes changed".into());}
  if !production_source(&path){unresolved.push(json!({"actualFrozenNonproductionDiagnosticPreserved":d}));continue;}
  // Exact compiler hints and static alternatives may conflict, but the
  // same affected span already has stronger original compiler evidence.
  if out.iter().any(|g|g.exclusive.is_empty()&&g.edits.iter().any(|e|e.path==path&&e.start<=z as usize&&e.end>=a as usize)){continue;}
  let mut edits=static_symbol::candidates(f,d,c)?;edits.extend(struct_contract::candidates(f,d,c)?);match callable_contract::bounded_candidates(f,d,b,c){Ok(found)=>edits.extend(found),Err(e)if e.starts_with("E_RESOURCE")=>unresolved.push(json!({"actualOriginalCallableContractRepairPending":e,"diagnostic":d})),Err(e)=>return Err(e)};if d["kind"]=="unresolved-symbol"{let key=(path.clone(),name.to_owned());if !import_cache.contains_key(&key){let acquired=owned_import_candidates(f,&path,name,c)?;import_cache.insert(key.clone(),acquired);}edits.extend(import_cache[&key].iter().cloned());}
  edits.sort();edits.dedup_by(|a,z|edit_equal(a,z));let cause=digest("control.exact-compiler-diagnostic-cause",&json!({"path":path,"sourceSha256":d["sourceSha256"],"startByte":a,"endByte":z,"exactToken":name}))?;
  if edits.is_empty(){unresolved.push(d.clone());continue;}
  for edit in edits{let mut exclusive=BTreeSet::from([cause.clone()]);if import(&edit){exclusive.insert(digest("control.exact-source-module-binding-cause",&json!([path,name]))?);}out.push(Group{edits:vec![edit],exclusive,witness:vec![d.clone()]});}
 }
 // Preserve different source causes even when compiler wording or source
 // span overlaps. Exact identical edit sets need only one actual branch.
 let mut unique=BTreeMap::<String,Group>::new();for group in out{if owned_source_only{let changes=match apply_changes(f,&group.edits){Ok(v)=>v,Err(e)if e.starts_with("E_SOURCE")=>{unresolved.push(json!({"actualAtomicCompilerCauseSourceSyntaxUnresolved":canonical(&group)}));continue;},Err(e)=>return Err(e)};if !owned_source_transaction_authority_preserved(&changes){unresolved.push(json!({"actualOriginalAtomicCompilerCauseRequiresSeparateSourceAuthority":canonical(&group)}));continue;}}let key=group_signature(&group);if let Some(prior)=unique.get_mut(&key){prior.exclusive.extend(group.exclusive);for witness in group.witness{if !prior.witness.contains(&witness){prior.witness.push(witness);}}}else{unique.insert(key,group);}}
 Ok((unique.into_values().collect(),unresolved))
}
fn merged_edits(groups:&[Group],chosen:&[usize])->Vec<Edit>{
 let mut selected=chosen.iter().flat_map(|i|groups[*i].edits.iter().cloned()).collect::<Vec<_>>();selected.sort();selected.dedup_by(|a,z|edit_equal(a,z));
 let mut imports=BTreeMap::<(String,usize),Vec<Edit>>::new();let mut other=vec![];for e in selected{if import(&e){imports.entry((e.path.clone(),e.start)).or_default().push(e);}else{other.push(e);}}
 for((path,at),mut edits)in imports{edits.sort_by_key(|e|e.after.clone());edits.dedup_by(|a,z|a.after==z.after);let text=edits.iter().map(|e|e.after.as_str()).collect::<String>();other.push(Edit{path,start:at,end:at,before:String::new(),after:text,basis:"joint-original-source-proven-import-cause-set".into()});}
 other.sort();other
}
/// Rebind a retained compact source proposal to the freshly rederived
/// exact native cause group inventory. A cursor hash by itself does not
/// prove these edits were produced by the actual compiler cause search.
pub(super) fn exact_retained_branch(rows:&Value,proposal:&Value)->Result<bool,String>{
 let mut groups=Vec::new();for row in rows.as_array().ok_or("E_INTEGRITY: exact compiler cause groups absent")?{
  let mut edits=vec![];for r in row["edits"].as_array().ok_or("E_INTEGRITY: exact original compiler cause edits absent")?{let a=usize::try_from(r["startByte"].as_u64().ok_or("E_INTEGRITY: exact retained compiler edit start")?).map_err(|_|"E_INTEGRITY: original compiler edit start extent")?;let z=usize::try_from(r["endByte"].as_u64().ok_or("E_INTEGRITY: exact retained compiler edit end")?).map_err(|_|"E_INTEGRITY: original compiler edit end extent")?;
   edits.push(Edit{path:nonempty(r,"path")?,start:a,end:z,before:r["exactBefore"].as_str().ok_or("E_INTEGRITY: exact retained edit preimage")?.into(),after:r["replacement"].as_str().ok_or("E_INTEGRITY: exact retained edit replacement")?.into(),basis:nonempty(r,"basis")?});}
  let exclusive:BTreeSet<String>=serde_json::from_value(row["exclusiveOriginalDiagnostic"].clone()).map_err(|e|e.to_string())?;let witness=row["originalCauseWitness"].as_array().ok_or("E_INTEGRITY: original compiler cause evidence absent")?.clone();let group=Group{edits,exclusive,witness};if canonical(&group)!=*row||!permitted(&group.edits){return Ok(false);}groups.push(group);
 }
 let mut chosen=BTreeSet::new();for selected in proposal["actualOriginalCompilerCauseAlternativesSelected"].as_array().ok_or("E_INTEGRITY: exact selected compiler cause evidence absent")?{let mut choices=groups.iter().enumerate().filter(|(_,r)|canonical(r)==*selected).map(|(i,_)|i);let Some(i)=choices.next()else{return Ok(false);};if choices.next().is_some()||!chosen.insert(i){return Ok(false);}}
 if chosen.is_empty()||chosen.iter().enumerate().any(|(i,a)|chosen.iter().skip(i+1).any(|z|groups_conflict(&groups[*a],&groups[*z])))||(0..groups.len()).any(|i|!chosen.contains(&i)&&!chosen.iter().any(|z|groups_conflict(&groups[i],&groups[*z]))){return Ok(false);}
 let selected=chosen.into_iter().collect::<Vec<_>>();Ok(proposal["exactSourceExpressionEdits"]==json!(merged_edits(&groups,&selected).iter().map(edit_json).collect::<Vec<_>>()))
}
fn validate_cursor(s:&Cursor,n:usize,conflicts:&[BTreeSet<usize>])->bool{
 s.frontier.iter().all(|node|node.at<=n&&node.chosen.windows(2).all(|p|p[0]<p[1])&&node.chosen.iter().all(|i|*i<node.at)&&!node.chosen.iter().enumerate().any(|(i,a)|node.chosen.iter().skip(i+1).any(|z|conflicts[*a].contains(z))))
}
fn candidate(f:&BTreeMap<String,String>,groups:&[Group],node:&Node,normal:&Value,compact:bool)->Result<Option<Value>,String>{
 let edits=merged_edits(groups,&node.chosen);if edits.is_empty(){return Ok(None);}
 let transaction=match apply_changes(f,&edits){Ok(v)=>v,Err(e)if e.starts_with("E_SOURCE")=>return Ok(None),Err(e)=>return Err(e)};
 let before=adapter::manifest(f);let mut after=before.clone();for row in &transaction{let path=nonempty(row,"path")?;let hash=nonempty(row,"afterSha256")?;if after.insert(path,hash).is_none(){return Err("E_INTEGRITY: compiler alternative changed an unknown original source".into());}}
 if before==after{return Ok(None);}let pin=digest("control.compiler-derived-source-repair-branch",&json!({"before":before,"after":after,"diagnostics":normal["normalizationDigest"]}))?;
 let mut artifact=json!({"schema":"asterion.control.compiler-derived-source-repair/1","originalSourceManifest":before,"candidateSourceManifest":after,"actualSourceTransaction":transaction,"exactSourceExpressionEdits":edits.iter().map(edit_json).collect::<Vec<_>>(),"actualOriginalCompilerCauseAlternativesSelected":node.chosen.iter().map(|i|canonical(&groups[*i])).collect::<Vec<_>>(),"frozenCandidateDigest":pin,"actualCandidateCompilerExecutionEstablished":false,"actualIndependentBehaviorPreservationEstablished":false,"productionActivationAuthorized":false,"externalEffectsAuthorized":false});
 if !compact{let mut revised=f.clone();for row in &transaction{revised.insert(nonempty(row,"path")?,row["afterSource"].as_str().ok_or("E_INTEGRITY: exact compiler proposed source bytes")?.to_owned());}artifact["candidateSourceFiles"]=adapter::pack(&revised);}else{artifact["actualExactCompilerSourceTransactionOnly"]=json!(true);}
 Ok(Some(artifact))
}
pub(super) fn run(normalized:&Value,f:&BTreeMap<String,String>,binding:&Value,checkpoint:&Value,grant:&Value,b:&mut Budget,c:&AtomicBool)->Result<Value,String>{
 if normalized["exactSourceManifest"]!=json!(adapter::manifest(f))||normalized["compilerExitCode"].as_i64().is_none_or(|n|n==0){return Err("E_INTEGRITY: original failed compiler source manifest required".into());}
 let(groups,unresolved)=collect(normalized,f,binding["actualOwnedSourceTransactionOnly"]==true,b,c)?;let n=groups.len();let mut conflicts=vec![BTreeSet::new();n];for a in 0..n{for z in a+1..n{if groups_conflict(&groups[a],&groups[z]){conflicts[a].insert(z);conflicts[z].insert(a);}}}
 let group_rows=groups.iter().map(canonical).collect::<Vec<_>>();let pin=digest("control.compiler-static-cause-frontier-binding",&json!({"actualOriginalReviewedCompilerReceipt":binding,"actualOriginalDiagnostics":normalized["normalizationDigest"],"actualOriginalSource":adapter::manifest(f),"actualExactCompilerCauseGroups":group_rows}))?;
 let mut s=if checkpoint.is_null(){Cursor{schema:"asterion.control.compiler-static-cause-repair-cursor/1".into(),binding:pin.clone(),frontier:vec![Node{at:0,chosen:vec![]}],emitted:BTreeSet::new(),visited:0}}else{let body=&checkpoint["body"];if checkpoint["digest"]!=digest("control.compiler-static-cause-frontier-cursor",body)?{return Err("E_INTEGRITY: compiler alternative search cursor changed".into());}let st:Cursor=serde_json::from_value(body.clone()).map_err(|_|"E_SCOPE: original compiler cause search cursor")?;if st.schema!="asterion.control.compiler-static-cause-repair-cursor/1"||st.binding!=pin||!validate_cursor(&st,n,&conflicts){return Err("E_INTEGRITY: compiler alternative source/diagnostic/branch identity changed".into());}st};
 let work=grant["work"].as_u64().unwrap_or(256).max(1);let max_out=grant["compilerAlternativesPerGrant"].as_u64().unwrap_or(2).max(1);let mut candidates=vec![];let mut blocker=Value::Null;let mut used=0u64;
 while used<work&&(candidates.len()as u64)<max_out{let Some(node)=s.frontier.pop()else{break;};if c.load(Ordering::Acquire){s.frontier.push(node);blocker=json!({"kind":"interrupted"});break;}if b.spend(1,1).is_err(){s.frontier.push(node);blocker=json!({"kind":"work","actualUnexploredCompilerCauseBranchesPreserved":true});break;}used+=1;s.visited=s.visited.saturating_add(1);
  if node.at==n{
   // Keep maximal compatible source-cause sets. An excluded independent
   // edit can never silently disappear from the chosen branch.
   if (0..n).any(|i|!node.chosen.contains(&i)&&!node.chosen.iter().any(|z|conflicts[i].contains(z))){continue;}
   let Some(artifact)=candidate(f,&groups,&node,normalized,binding["actualOwnedSourceTransactionOnly"]==true)?else{continue;};let id=nonempty(&artifact,"frozenCandidateDigest")?;if s.emitted.contains(&id){continue;}
   let evidence=json!({"cursor":s,"candidates":candidates,"new":artifact});if b.memory(&evidence).is_err(){s.frontier.push(node);blocker=json!({"kind":"memory","actualUnexploredCompilerCauseBranchesPreserved":true});break;}
   s.emitted.insert(id);candidates.push(artifact);continue;
  }
  let i=node.at;let compatible=!node.chosen.iter().any(|z|conflicts[i].contains(z));
  let can_exclude=!compatible||conflicts[i].iter().any(|z|*z>i);
  if can_exclude{s.frontier.push(Node{at:i+1,chosen:node.chosen.clone()});}
  if compatible{let mut chosen=node.chosen.clone();chosen.push(i);s.frontier.push(Node{at:i+1,chosen});}
 }
 let complete=s.frontier.is_empty();let cp=if complete{Value::Null}else{let body=json!(s);json!({"body":body,"digest":digest("control.compiler-static-cause-frontier-cursor",&body)?})};
 Ok(json!({"schema":"asterion.control.renewable-compiler-source-repair-alternatives/1","complete":complete,"compilerRepairSearchCheckpoint":cp,"actualFrozenCandidateAlternatives":candidates,"actualOriginalCompilerCauseGroups":group_rows,"unresolvedDiagnostics":unresolved,"actualDistinctCandidateAlternativesEmitted":s.emitted.len(),"actualCompilerCauseBranchesVisited":s.visited,"actualUnexploredBranchCount":s.frontier.len(),"blocker":blocker,"actualCompilerOrRuntimeExecuted":false,"actualGlobalSourceCorrectnessEstablished":false,"productionActivationAuthorized":false,"externalEffectsAuthorized":false,"publicationAuthorized":false}))
}
