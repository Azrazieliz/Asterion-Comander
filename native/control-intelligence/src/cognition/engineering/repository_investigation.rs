//! Repository-wide impact reasoning over the existing exact structural source
//! index. An original objective anchors a source role; typed import/call and
//! build/resource candidate links propagate impact in both directions. No
//! unverified link is promoted to runtime authority or a fabricated repair.
use super::{digest,nonempty,repository,resident_bytes,repository_autodiscovery::words};
#[path="repository_effect_graph.rs"] mod repository_effect_graph;
#[path="repository_owned_object_protocol.rs"] mod owned_object_protocol;
#[path="repository_static_semantic_invariants.rs"] mod static_semantic_invariants;
#[path="repository_static_goal_architecture.rs"] mod static_goal_architecture;
pub(super) fn static_goal(snapshot:&Value,index:&Value,objective:&str,grant:&Value,permit_draft:bool,b:&mut super::transfer_learning::Budget,c:&AtomicBool)->Result<Value,String>{static_goal_architecture::analyze(snapshot,index,objective,grant,permit_draft,b,c)}
pub(super) fn static_diagnosis(snapshot:&Value,index:&Value,objective:&str,grant:&Value,c:&AtomicBool)->Result<Value,String>{static_semantic_invariants::analyze(snapshot,index,objective,grant,c)}
pub(super) fn static_diagnosis_budget(snapshot:&Value,index:&Value,objective:&str,memory:u64,b:&mut super::transfer_learning::Budget,c:&AtomicBool)->Result<Value,String>{static_semantic_invariants::analyze_with_budget(snapshot,index,objective,memory,b,c)}
pub(super) fn object_protocol(q:&Value,objective:&str,discovery:&Value,c:&AtomicBool)->Result<Option<Value>,String>{owned_object_protocol::investigate(q,objective,discovery,c)}
pub(super) fn effect_graph(snapshot:&Value,objective:&str,memory:u64,c:&AtomicBool)->Result<Value,String>{repository_effect_graph::analyze(snapshot,objective,memory,c)}
pub(super) fn acquire_source_observer(evidence:&Value,b:&mut super::transfer_learning::Budget,c:&AtomicBool)->Result<Option<Value>,String>{repository_effect_graph::acquire_source_observer(evidence,b,c)}
pub(super) fn can_acquire_source_counterexample(snapshot:&Value,objective:&str)->bool{repository_effect_graph::supports_original_counterexample_acquisition(snapshot,objective)}
/// Reuse original source diagnosis from the common route portfolio instead
/// of rerunning graph acquisition on unchanged material. The result is a
/// diagnostic frontier, not a repaired project or a permission to execute.
pub(super) fn retained_source_counterexample_evidence(v:&Value,objective:&str)->Option<Value>{
 let expected=asterion_store::persistence::hash(objective.as_bytes());let mut pending=vec![v];
 while let Some(row)=pending.pop(){match row{
  Value::Object(o)=>{if row["schema"]=="asterion.control.original-cross-representation-admission-evidence/1"&&row["actualOriginalObjectiveSha256"]==expected&&row["externalEffectsAuthorized"]==false&&row["actualObservedStructuralAdmissionExclusions"].as_array().is_some_and(|v|!v.is_empty()){return Some(row.clone());}pending.extend(o.values());}
  Value::Array(a)=>pending.extend(a),_=>{}
 }}None
}

use serde_json::{json,Value};use std::{cmp::Reverse,collections::{BTreeMap,BTreeSet,BinaryHeap},sync::atomic::{AtomicBool,Ordering}};
pub(super) fn impact(index:&Value,objective:&str,c:&AtomicBool)->Result<Value,String>{
 let units=index["units"].as_array().ok_or("E_INVESTIGATION: exact completed source units")?;
 let links=index["links"].as_array().ok_or("E_INVESTIGATION: exact structural links")?;
 let tokens=words(objective);if tokens.is_empty(){return Err("E_INVESTIGATION: original objective terms".into());}
 let mut vocabulary=BTreeMap::<String,BTreeSet<String>>::new();let mut declarations=BTreeMap::<String,BTreeSet<String>>::new();let mut file_roles=BTreeMap::<String,BTreeSet<String>>::new();let mut definitions=BTreeMap::<String,Vec<Value>>::new();
 let mut languages=BTreeSet::new();
 for unit in units{
  if c.load(Ordering::Acquire){return Err("E_CANCELLED: source impact investigation".into());}
  let path=unit["path"].as_str().ok_or("E_INVESTIGATION: source path")?.to_owned();
  // Package prefixes and callers are structural context, not evidence that
  // the file defines the requested behavior. Keep the defining file stem
  // and declarations distinct from incoming/outgoing source references.
  let stem=path.rsplit('/').next().unwrap_or(&path).rsplit_once('.').map(|(stem,_)|stem).unwrap_or(&path);
  let file=words(stem);let mut declared=BTreeSet::new();let mut symbols=vec![];
  if let Some(lang)=unit["language"].as_str(){languages.insert(lang.to_owned());}
  for symbol in unit["file"]["symbols"].as_array().into_iter().flatten(){
   let name=symbol["name"].as_str().unwrap_or("");let terms=words(name);declared.extend(terms.clone());
   let matched=terms.intersection(&tokens).cloned().collect::<Vec<_>>();
   if !matched.is_empty(){symbols.push(json!({"name":name,"declaration":symbol["id"],"sourceSpan":[symbol["byte_start"],symbol["byte_end"]],"kind":symbol["kind"],"matchedObjectiveTerms":matched}));}
  }
  let mut roles=file.clone();roles.extend(declared.clone());
  vocabulary.insert(path.clone(),roles);file_roles.insert(path.clone(),file);declarations.insert(path.clone(),declared);definitions.insert(path,symbols);
 }
 let mut frequency=BTreeMap::<String,u64>::new();
 for roles in vocabulary.values(){for word in roles.intersection(&tokens){*frequency.entry(word.clone()).or_default()+=1;}}
 // Specificity is derived from the exact source corpus. A term in every
 // defining unit provides zero discrimination. Short fragments retain lower
 // weight because a single lexical token often shares incidental substrings
 // with an identifier. A declared file role is stronger than an incidental
 // declaration name, without treating either as proof of the actual defect.
 let mut direct=BTreeMap::<String,u64>::new();let mut matched=BTreeMap::<String,Vec<String>>::new();let mut anchor_evidence=BTreeMap::<String,Value>::new();
 let population=units.len() as u64;
 for (path,roles) in &vocabulary{
  let common=roles.intersection(&tokens).cloned().collect::<Vec<_>>();
  let mut evidence=vec![];let mut score=0u64;
  for word in &common{
   let count=frequency[word];let in_file=file_roles[path].contains(word);let in_decl=declarations[path].contains(word);
   let specificity=1_000_000u64.saturating_mul(population.saturating_sub(count))/(population.max(1).saturating_mul(1+count));
   let lexical_extent=(word.chars().count() as u64).min(4);let weight=specificity.saturating_mul(lexical_extent)/4;
   let contribution=weight.saturating_mul(if in_file{4}else{1});score=score.saturating_add(contribution);
   evidence.push(json!({"term":word,"definingUnitFrequency":count,"fileRole":in_file,"declarationRole":in_decl,"directContribution":contribution}));
  }
  if score>0{direct.insert(path.clone(),score);matched.insert(path.clone(),common);anchor_evidence.insert(path.clone(),json!(evidence));}
 }
 let mut edges=BTreeMap::<String,Vec<(String,Value)>>::new();let mut ambiguous=vec![];let mut unique=0u64;let mut unresolved=0u64;
 for link in links{
  if c.load(Ordering::Acquire){return Err("E_CANCELLED: source impact linkage".into());}
  let Some(from)=link["path"].as_str().filter(|p|vocabulary.contains_key(*p))else{continue;};
  let mut candidates=BTreeSet::new();
  for v in link["candidateSourcePaths"].as_array().into_iter().flatten(){if let Some(p)=v.as_str().filter(|p|vocabulary.contains_key(*p)){candidates.insert(p.to_owned());}}
  for v in link["candidateSymbols"].as_array().into_iter().flatten(){if let Some(p)=v["path"].as_str().filter(|p|vocabulary.contains_key(*p)){candidates.insert(p.to_owned());}}
  if candidates.is_empty(){unresolved+=1;continue;}
  let evidence=json!({"kind":link["kind"],"sourcePath":from,"line":link["line"],"caller":link["caller"],"target":link["target"],"resolution":link["resolution"],"runtimeBindingEstablished":false});
  if candidates.len()!=1||link["resolution"]=="ambiguous"{
   ambiguous.push(json!({"evidence":evidence,"candidateSourcePaths":candidates}));continue;
  }
  let to=candidates.into_iter().next().unwrap();if from==to{continue;}
  unique+=1;edges.entry(from.into()).or_default().push((to.clone(),json!({"direction":"dependency","evidence":evidence})));
  edges.entry(to).or_default().push((from.into(),json!({"direction":"dependent","evidence":evidence})));
 }
 let mut score=direct.clone();let mut predecessor=BTreeMap::<String,Value>::new();let mut queue=BinaryHeap::<(u64,Reverse<String>)>::new();
 for(path,&weight)in &score{queue.push((weight,Reverse(path.clone())));}
 // Monotone attenuation bounds propagation even for cycles. A stronger
 // independent anchor replaces a weaker explanation; no hard hop cutoff.
 while let Some((weight,Reverse(path)))=queue.pop(){
  if c.load(Ordering::Acquire){return Err("E_CANCELLED: source impact graph propagation".into());}
  if score.get(&path)!=Some(&weight){continue;}
  let derived=weight.saturating_mul(3)/4;if derived==0{continue;}
  for (neighbor,evidence) in edges.get(&path).into_iter().flatten(){
   if derived>score.get(neighbor).copied().unwrap_or(0){
    score.insert(neighbor.clone(),derived);predecessor.insert(neighbor.clone(),json!({"prior":path,"edge":evidence}));
    queue.push((derived,Reverse(neighbor.clone())));
   }
  }
 }
 let mut rows=score.into_iter().collect::<Vec<_>>();rows.sort_by(|(p,a),(q,b)|b.cmp(a).then_with(||p.cmp(q)));
 let mut ranked=vec![];
 for (path,score) in rows{
  let mut chain=vec![];let mut cursor=path.clone();let mut visited=BTreeSet::new();
  while let Some(step)=predecessor.get(&cursor){
   if !visited.insert(cursor.clone()){return Err("E_INVESTIGATION: cyclic impact explanation".into());}
   chain.push(step.clone());cursor=step["prior"].as_str().unwrap().to_owned();
  }
  let unit=units.iter().find(|r|r["path"]==path).ok_or("E_INVESTIGATION: original unit missing")?;
  ranked.push(json!({"path":path,"originalSha256":unit["sourceSha256"],"language":unit["language"],
   "priority":score,"directPriority":direct.get(&path).copied().unwrap_or(0),"matchedOriginalObjectiveTerms":matched.get(&path),
   "matchingDeclarations":definitions.get(&path),"directAnchorEvidence":anchor_evidence.get(&path),"impactPathToOriginalAnchor":chain,"anchor":cursor,"runtimeDefectEstablished":false}));
 }
 let ranked_paths=ranked.iter().filter_map(|r|r["path"].as_str()).collect::<BTreeSet<_>>();
 let relevant_ambiguity=ambiguous.into_iter().filter(|row|row["evidence"]["sourcePath"].as_str().is_some_and(|p|ranked_paths.contains(p))||
  row["candidateSourcePaths"].as_array().into_iter().flatten().filter_map(Value::as_str).any(|p|ranked_paths.contains(p))).collect::<Vec<_>>();
 Ok(json!({"schema":"asterion.control.repository-impact-graph/1","state":"source-impact-graph-derived","objective":objective,
  "originalSnapshotDigest":index["snapshotDigest"],"originalSourceUnits":units.len(),"sourceLanguages":languages,"structuralLinks":links.len(),
  "anchorMethod":"defining source roles, exact corpus specificity and separately propagated source references","uniqueCrossFileSourceCandidates":unique,"unresolvedStructuralLinks":unresolved,"directSourceAnchors":direct.len(),"impactedSourceFiles":ranked.len(),
  "rankedSourceSlice":ranked,"ambiguousRelevantLinks":relevant_ambiguity,"runtimeBindingEstablished":false,"defectEstablished":false,
  "ownerSuppliedEntryPoints":false,"generalRepositoryComprehensionEstablished":false,"externalEffectsAuthorized":false,"publicationAuthorized":false}))
}
fn finish_impact(q:&Value,snapshot:&Value,index:&Value,objective:&str,c:&AtomicBool)->Result<Value,String>{
 let mut result=impact(index,objective,c)?;let mut budget=super::transfer_learning::Budget::new(q)?;
 result["originalSourceEffectControlFlow"]=match effect_graph(snapshot,objective,q["grant"]["memoryBytes"].as_u64().unwrap_or(192<<20),c){Ok(v)=>v,Err(e)if e.starts_with("E_CANCELLED")||e.starts_with("E_INTEGRITY")=>return Err(e),Err(e)=>json!({"actualOriginalEffectControlFlowUnresolved":e})};
 result["actualOriginalStaticSemanticArchitecture"]=match budget.investigation_slice(3){Ok(mut child)=>{let actual=static_diagnosis_budget(snapshot,index,objective,q["grant"]["memoryBytes"].as_u64().unwrap_or(192<<20),&mut child,c);budget.settle_investigation(&child)?;match actual{Ok(v)=>v,Err(e)if e.starts_with("E_CANCELLED")||e.starts_with("E_INTEGRITY")=>return Err(e),Err(e)=>json!({"actualOriginalStaticSemanticAnalysisUnresolved":e})}},Err(e)=>json!({"actualOriginalStaticSemanticAnalysisUnresolved":e})};
 result["actualOriginalGoalStaticArchitecture"]=match static_goal(snapshot,index,objective,&q["grant"],false,&mut budget,c){Ok(v)=>v,Err(e)if e.starts_with("E_CANCELLED")||e.starts_with("E_INTEGRITY")=>return Err(e),Err(e)=>json!({"actualOriginalStaticGoalArchitectureUnresolved":e})};
 result["actualOriginalCompilerDiagnosticAlternativeAvailable"]=json!(true);result["complete"]=json!(true);result["receipt"]=budget.receipt();Ok(result)
}
pub(super) fn run(q:&Value,c:&AtomicBool)->Result<Value,String>{
 let objective=nonempty(q,"objective")?;let snapshot=&q["snapshot"];
 if let Some(index)=q.get("index").filter(|v|v.is_object()){
  repository::validate_completed_index(snapshot,index,c)?;return finish_impact(q,snapshot,index,&objective,c);
 }
 let mut request=json!({"snapshot":snapshot,"grant":q["grant"]});
 if let Some(cp)=q.get("checkpoint"){request["checkpoint"]=cp.clone();}
 let index=repository::index(&request,c)?;
 if index["complete"]!=true{return Ok(json!({"state":"suspended","complete":false,"checkpoint":index["checkpoint"],"blocker":index["blocker"],"indexProgress":index["progress"],"publicationAuthorized":false}));}
 // Preserve the reusable original index in the result. Subsequent repair
 // can reuse these exact byte pins rather than repeating repository intake.
 let mut result=finish_impact(q,snapshot,&index,&objective,c)?;result["sourceIndex"]=index;Ok(result)
}
