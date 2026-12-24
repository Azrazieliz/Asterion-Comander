//! Coordinated native self-improvement: compose multiple acquired structural
//! repair mechanisms on previously unseen source, not a bespoke target patch.
//! Every compatible disjoint edit combination is synthesized before target
//! labels are inspected, selected on a separate partition, and frozen before
//! held-out validation. Existing exact repository reification can then patch
//! the original declarations that actually require change.
use super::{analysis,digest,nonempty,transfer_learning::{self,Budget},transfer_portfolio,transfer_causal_learning};
use serde_json::{json,Value};use std::{collections::{BTreeMap,BTreeSet},sync::atomic::{AtomicBool,Ordering}};
struct Frontier<'a>{program:&'a Value,edits:&'a [Value],maximum_edits:usize,maximum_candidates:usize,candidates:BTreeMap<String,(Vec<Value>,Value)>}
impl Frontier<'_>{
 fn expand(&mut self,start:usize,chosen:&mut Vec<usize>,budget:&mut Budget,cancel:&AtomicBool)->Result<(),String>{
  if chosen.len()>=self.maximum_edits{return Ok(());}
  for index in start..self.edits.len(){if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: coordinated learned source construction".into());}let path=self.edits[index]["path"].as_str().ok_or("E_EVIDENCE: original structural edit location")?;
   if chosen.iter().any(|i|self.edits[*i]["path"].as_str().is_some_and(|p|transfer_learning::prefix(p,path)||transfer_learning::prefix(path,p))){continue;}
   chosen.push(index);budget.spend(1,0)?;
   let mut program=self.program.clone();let edits=chosen.iter().map(|i|self.edits[*i].clone()).collect::<Vec<_>>();
   for e in &edits{let node=program.pointer_mut(e["path"].as_str().ok_or("E_EVIDENCE: acquired edit path")?).ok_or("E_EVIDENCE: source expression changed during composition")?;if *node!=e["before"]{return Err("E_INTEGRITY: original nonoverlapping structural edit changed".into());}*node=e["after"].clone();}
   if analysis::pure_closed(&program).is_ok(){let pin=digest("control.engineering.source",&program)?;if !self.candidates.contains_key(&pin){if self.candidates.len()>=self.maximum_candidates{return Err("E_RESOURCE: coordinated learned candidate extent exceeded; no incomplete set will be qualified".into());}
    self.candidates.insert(pin,(edits,program));budget.memory(&json!(self.candidates))?;}}
   self.expand(index+1,chosen,budget,cancel)?;chosen.pop();
  }Ok(())
 }
}
fn collect_set(rows:&Value)->Result<BTreeSet<String>,String>{rows.as_array().ok_or("E_PROVENANCE: acquired source identities")?.iter().map(|v|v.as_str().filter(|s|!s.is_empty()).map(str::to_owned).ok_or("E_PROVENANCE: acquired source identity".into())).collect()}
pub(super) fn propose(q:&Value,cancel:&AtomicBool)->Result<Value,String>{
 let mut budget=Budget::new(q)?;budget.memory(q)?;let program=&q["targetProgram"];analysis::pure_closed(program)?;let root=nonempty(q,"targetSourceRoot")?;let original_digest=digest("control.engineering.source",program)?;
 let use_portfolio=q["portfolio"].is_object();let use_causal=q["causalBundle"].is_object();
 if usize::from(use_portfolio)+usize::from(use_causal)+usize::from(q["rules"].is_array())!=1{return Err("E_SCOPE: compose one portfolio, one causally decomposed acquired bundle, or distinct explicit acquired rules".into());}
 let repertoire=if use_portfolio{transfer_portfolio::acquired_rules(&q["portfolio"])?}else if use_causal{transfer_causal_learning::acquired_rules(&q["causalBundle"])?}else{json!({"rules":q["rules"],"sourceRoots":[],"programDigests":[]})};
 let rules=repertoire["rules"].as_array().filter(|v|!v.is_empty()&&v.len()<=64).ok_or("E_EVIDENCE: distinct acquired source mechanisms required")?;
 let mut roots=collect_set(&repertoire["sourceRoots"])?;let mut programs=collect_set(&repertoire["programDigests"])?;let(mut acquired_roots,mut acquired_programs,mut ids)=(BTreeSet::new(),BTreeSet::new(),BTreeSet::new());
 let mut edits=BTreeMap::<(String,String),Value>::new();
 for rule in rules{if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: native coordinated learning transfer".into());}let id=nonempty(rule,"digest")?;if !ids.insert(id.clone()){return Err("E_PROVENANCE: duplicate acquired transfer rule".into());}
  for source in collect_set(&rule["body"]["sourceRoots"])?{if !acquired_roots.insert(source.clone())&&!use_causal{return Err("E_PROVENANCE: acquired rules share source evidence".into());}roots.insert(source);}
  for source in collect_set(&rule["body"]["programDigests"])?{if !acquired_programs.insert(source.clone())&&!use_causal{return Err("E_PROVENANCE: acquired rules share original program evidence".into());}programs.insert(source);}
  for mut edit in transfer_learning::structural_edits(rule,program,&mut budget,cancel)?{let key=(nonempty(&edit,"path")?,digest("control.engineering.composed-replacement",&edit["after"])?);
   if let Some(prior)=edits.get_mut(&key){prior["ruleDigests"].as_array_mut().ok_or("E_INVARIANT: coordinated edit rule provenance")?.push(json!(id));}else{edit["ruleDigests"]=json!([id]);edits.insert(key,edit);}}
 }
 if !roots.insert(root.clone())||programs.contains(&original_digest){return Err("E_PROVENANCE: coordinated transfer target source not disjoint from acquired experience".into());}
 let edits=edits.into_values().collect::<Vec<_>>();let max_edits=q["grant"]["maxTransferEdits"].as_u64().unwrap_or(3);let max_candidates=q["grant"]["maxTransferCandidates"].as_u64().unwrap_or(256);
 if !(1..=8).contains(&max_edits)||!(1..=1024).contains(&max_candidates){return Err("E_RESOURCE: coordinated learned transfer grant outside supported extent".into());}
 budget.memory(&json!({"edits":edits,"target":program}))?;
 let mut frontier=Frontier{program,edits:&edits,maximum_edits:max_edits as usize,maximum_candidates:max_candidates as usize,candidates:BTreeMap::new()};frontier.expand(0,&mut vec![],&mut budget,cancel)?;
 let set=frontier.candidates.iter().map(|(pin,(edits,_))|json!({"candidateDigest":pin,"edits":edits})).collect::<Vec<_>>();let set_digest=digest("control.engineering.composed-transfer-candidate-set",&json!(set))?;
 // Target labels first become accessible here. Baseline executions are
 // cached as actual observations, avoiding repetitive identical work for
 // each candidate. A failing candidate needs no further fitting cases.
 let mut inputs=BTreeSet::new();let selection=transfer_learning::cases(&q["selectionCases"],&mut roots,&mut inputs)?;let evaluation=transfer_learning::cases(&q["evaluationCases"],&mut roots,&mut inputs)?;
 let mut baseline=vec![];let(mut disagree,mut preserve)=(false,false);
 for row in &selection{let actual=budget.run(program,&row["input"],cancel)?;let matched=actual["output"]==row["expected"];disagree|=!matched;preserve|=matched;baseline.push(actual);}
 let mut inspected=vec![];let mut admitted=vec![];
 if disagree&&preserve{for (pin,(edits,candidate)) in frontier.candidates{let mut evidence=vec![];let mut passed=true;let mut blocker=None;
  for (row,before) in selection.iter().zip(&baseline){let after=match budget.run(&candidate,&row["input"],cancel){Ok(v)=>v,Err(error)if error.starts_with("E_EXECUTION:")=>{passed=false;blocker=Some(error);break;},Err(error)=>return Err(error)};
   let matched=after["output"]==row["expected"];evidence.push(json!({"sourceRoot":row["sourceRoot"],"inputDigest":digest("control.engineering.transfer.input",&row["input"])?,"baselineOutput":before["output"],"candidateOutput":after["output"],"expected":row["expected"],"baselineMatched":before["output"]==row["expected"],"candidateMatched":matched,"baselineReceipt":before["receipt"],"candidateReceipt":after["receipt"]}));
   if !matched{passed=false;break;}}
  inspected.push(json!({"candidateDigest":pin,"edits":edits,"passedSelection":passed,"allSelectionCasesExecuted":evidence.len()==selection.len(),"actualSelection":evidence,"candidateExecutionBlocker":blocker}));
  if passed{admitted.push((pin,edits,candidate));}
 }}
 if admitted.len()!=1{return Ok(json!({"schema":"asterion.control.coordinated-source-transfer/1","state":if admitted.is_empty(){"no-transfer-candidate-qualified"}else{"ambiguous-transfer-sites"},"targetSourceRoot":root,"originalProgramDigest":original_digest,"composedKnowledge":true,"causalAcquisitionBundleUsed":use_causal,"structuralMatches":edits.len(),"candidateSetDigest":set_digest,"candidateSetFrozenBeforeSelection":true,"candidateCount":set.len(),"selection":inspected,"heldoutInspected":false,"receipt":budget.receipt(),"activationAuthorized":false,"publicationAuthorized":false,"externalEffectsAuthorized":false}));}
 let (pin,selected,candidate)=admitted.pop().unwrap();let (heldout,passed)=transfer_learning::evaluate_pair(program,&candidate,&evaluation,&mut budget,cancel)?;
 let selected_rules=selected.iter().flat_map(|r|r["ruleDigests"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned)).collect::<BTreeSet<_>>();let combined=digest("control.engineering.composed-acquired-rules",&json!(selected_rules))?;
 Ok(json!({"schema":"asterion.control.coordinated-source-transfer/1","state":if passed{"source-transfer-candidate-heldout-verified"}else{"heldout-transfer-rejected"},"targetSourceRoot":root,"originalProgramDigest":original_digest,"candidateProgramDigest":pin,"candidateProgram":candidate,"composedKnowledge":true,"causalAcquisitionBundleUsed":use_causal,"structuralMatches":edits.len(),"candidateCount":set.len(),"candidateSetDigest":set_digest,"candidateSetFrozenBeforeSelection":true,"candidateFrozenBeforeHeldout":true,"ruleDigest":combined,"selectedRuleDigests":selected_rules,"selectedEdits":selected,"selection":inspected,"actualHeldout":heldout,"heldoutPassed":passed,"receipt":budget.receipt(),"sourceIdentityAuthenticated":false,"independentGeneralizationQualified":false,"activationAuthorized":false,"publicationAuthorized":false,"externalEffectsAuthorized":false,"originalSnapshotModified":false}))
}
