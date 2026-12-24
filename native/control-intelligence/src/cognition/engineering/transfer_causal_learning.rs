//! Learn multiple reusable mechanisms from jointly corrected source by
//! intervening on individual expression changes. Whole-program correctness
//! does not imply attribution. The engine executes isolated application and
//! leave-one-out reversion for every case; interactions remain explicit.
use super::{analysis,digest,nonempty,transfer_learning::{self,Budget}};
use serde_json::{json,Value};use std::{collections::{BTreeMap,BTreeSet},sync::atomic::{AtomicBool,Ordering}};
const DOMAIN:&str="control.engineering.causal-acquired-rule-bundle";
fn diff(a:&Value,b:&Value,path:&str,out:&mut Vec<String>){if a==b{return;}match(a,b){
 (Value::Object(a),Value::Object(b)) if a.keys().eq(b.keys())=>for(k,v)in a{diff(v,&b[k],&format!("{path}/{}",analysis::escape(k)),out);},
 (Value::Array(a),Value::Array(b)) if a.len()==b.len()=>for(i,(a,b))in a.iter().zip(b).enumerate(){diff(a,b,&format!("{path}/{i}"),out);},_=>out.push(path.into())}}
pub(super) fn change_groups(before:&Value,after:&Value,minimum:usize)->Result<BTreeMap<String,Value>,String>{
 analysis::pure_closed(before)?;analysis::pure_closed(after)?;let mut changes=vec![];diff(before,after,"",&mut changes);let (nodes,_)=analysis::inspect_nodes(before,None)?;let mut paths=BTreeSet::<String>::new();
 for change in changes{let path=nodes.iter().filter(|n|transfer_learning::prefix(&n.path,&change)&&after.pointer(&n.path).is_some_and(|v|v.get("op").and_then(Value::as_str).is_some())).max_by_key(|n|n.path.len()).ok_or("E_UNSUPPORTED: changed declaration has no original expression correspondence")?.path.clone();paths.insert(path);}
 let paths=paths.iter().filter(|p|!paths.iter().any(|q|q!=*p&&transfer_learning::prefix(q,p))).cloned().collect::<Vec<_>>();let mut groups=BTreeMap::new();
 for path in paths{let a=before.pointer(&path).ok_or("E_INVARIANT: original changed expression")?;let b=after.pointer(&path).ok_or("E_INVARIANT: corrected changed expression")?;
  // Initial cross-project grouping uses only operator structure, not names,
  // coordinates, outputs, or manually supplied causal group definitions.
  let shape=|v:&Value|json!({"op":v["op"],"operator":v["operator"],"kind":v["kind"],"comparison":v["comparison"],"function":v["function"],"callee":v["callee"]});
  let key=digest("control.engineering.independent-causal-edit-shape",&json!({"before":shape(a),"after":shape(b)}))?;
  if groups.insert(key,json!({"path":path,"before":a,"after":b})).is_some(){return Err("E_UNSUPPORTED: indistinguishable multiple structural changes require richer causal correspondence".into());}
 }if groups.len()<minimum||groups.len()>8{return Err("E_SCOPE: original corrected expression group extent outside supported scope".into());}Ok(groups)
}
pub(super) fn edit_groups(before:&Value,after:&Value)->Result<BTreeMap<String,Value>,String>{change_groups(before,after,2)}
fn changed(program:&Value,path:&str,replacement:&Value)->Result<Value,String>{let mut p=program.clone();*p.pointer_mut(path).ok_or("E_EVIDENCE: original causal intervention path")?=replacement.clone();analysis::pure_closed(&p)?;Ok(p)}
pub(super) fn learn(q:&Value,cancel:&AtomicBool)->Result<Value,String>{
 let mut budget=Budget::new(q)?;budget.memory(q)?;let examples=q["examples"].as_array().filter(|v|v.len()>=2&&v.len()<=16).ok_or("E_EVIDENCE: distinct independently corrected original programs required")?;
 let mut roots=BTreeSet::new();let mut program_digests=BTreeSet::new();let mut source_rows=vec![];let mut groups=BTreeMap::<String,Vec<Value>>::new();let mut interaction_rows=vec![];
 for example in examples{if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: native causal learning".into());}let root=nonempty(example,"sourceRoot")?;if !roots.insert(root.clone()){return Err("E_PROVENANCE: duplicate corrected original source".into());}
  let before=&example["beforeProgram"];let after=&example["afterProgram"];for p in [before,after]{if !program_digests.insert(digest("control.engineering.source",p)?){return Err("E_PROVENANCE: duplicate original or corrected source program".into());}}
  let edits=edit_groups(before,after)?;let cases=transfer_learning::cases(&example["cases"],&mut roots,&mut BTreeSet::new())?;let mut actual=vec![];let(mut disagreement,mut preservation)=(false,false);
  for case in &cases{let base=budget.run(before,&case["input"],cancel)?;let corrected=budget.run(after,&case["input"],cancel)?;if corrected["output"]!=case["expected"]{return Ok(json!({"state":"causal-acquisition-full-repair-rejected","sourceRoot":root,"case":case,"correctedObservation":corrected,"receipt":budget.receipt(),"activationAuthorized":false}));}
   disagreement|=base["output"]!=case["expected"];preservation|=base["output"]==case["expected"];actual.push((base,corrected));}
  if !disagreement||!preservation{return Err("E_EVIDENCE: original full repair needs a counterexample and preservation".into());}
  let mut group_rows=vec![];let mut coverage=vec![0usize;cases.len()];
  for (key,edit) in edits{let path=nonempty(&edit,"path")?;let isolated=changed(before,&path,&edit["after"])?;let omitted=changed(after,&path,&edit["before"])?;let mut causal=vec![];let mut evidence=vec![];let mut supported=true;let mut defect=0usize;
   for (index,case) in cases.iter().enumerate(){let applied=budget.run(&isolated,&case["input"],cancel)?;let reverted=budget.run(&omitted,&case["input"],cancel)?;let expected=&case["expected"];let base_ok=actual[index].0["output"]==*expected;let alone=applied["output"]==*expected;let without=reverted["output"]==*expected;
    let classification=if base_ok{if alone&&without{causal.push(case.clone());"preserved"}else{supported=false;"preservation-interaction"}}else if alone&&!without{causal.push(case.clone());defect+=1;coverage[index]+=1;"necessary-and-sufficient"}else if !alone&&without{"different-mechanism"}else if !alone&&!without{"joint-dependence"}else{"redundant-or-alternative"};
    if matches!(classification,"joint-dependence"|"preservation-interaction"|"redundant-or-alternative"){supported=false;interaction_rows.push(json!({"sourceRoot":root,"group":key,"caseRoot":case["sourceRoot"],"classification":classification}));}
    evidence.push(json!({"case":case,"classification":classification,"original":actual[index].0,"fullCorrection":actual[index].1,"isolatedApplication":applied,"leaveOneOut":reverted}));
   }
   if defect==0||causal.len()==defect{supported=false;}
   let record=json!({"sourceRoot":root,"path":path,"group":key,"supported":supported,"isolatedProgramDigest":digest("control.engineering.source",&isolated)?,"omittedProgramDigest":digest("control.engineering.source",&omitted)?,"necessaryAndSufficientDefects":defect,"allInterventionEvidence":evidence});
   group_rows.push(record.clone());if supported{groups.entry(key).or_default().push(json!({"sourceRoot":root,"beforeProgram":before,"afterProgram":isolated,"cases":causal}));}
  }
  for (i,c) in cases.iter().enumerate(){if actual[i].0["output"]!=c["expected"]&&coverage[i]!=1{interaction_rows.push(json!({"sourceRoot":root,"caseRoot":c["sourceRoot"],"classification":"full-repair-effect-not-uniquely-attributed","qualifyingGroups":coverage[i]}));}}
  source_rows.push(json!({"sourceRoot":root,"originalProgramDigest":digest("control.engineering.source",before)?,"correctedProgramDigest":digest("control.engineering.source",after)?,"interventions":group_rows}));
 }
 if !interaction_rows.is_empty()||groups.len()<2||groups.values().any(|g|g.len()!=examples.len()) {return Ok(json!({"state":"causal-acquisition-interaction-unresolved","originalExperiences":source_rows,"unresolvedInteractions":interaction_rows,"candidateRulesConstructed":false,"receipt":budget.receipt(),"activationAuthorized":false,"publicationAuthorized":false}));}
 let total_steps=q["grant"]["steps"].as_u64().unwrap_or(100000);let total_work=q["grant"]["primitiveWork"].as_u64().unwrap_or(10000000);let mut rules=vec![];
 for (key,examples) in groups{let used=budget.receipt();let steps=total_steps.checked_sub(used["nativeSteps"].as_u64().unwrap_or(total_steps)).filter(|n|*n>0).ok_or("E_RESOURCE: causal acquisition step grant")?;let work=total_work.checked_sub(used["nativePrimitiveWork"].as_u64().unwrap_or(total_work)).filter(|n|*n>0).ok_or("E_RESOURCE: causal acquisition work grant")?;
  let acquired=transfer_learning::learn(&json!({"examples":examples,"grant":{"steps":steps,"primitiveWork":work,"memoryBytes":q["grant"]["memoryBytes"].as_u64().unwrap_or(64<<20)}}),cancel)?;
  budget.spend(acquired["receipt"]["nativeSteps"].as_u64().ok_or("E_EVIDENCE: generalized causal mechanism native steps")?,acquired["receipt"]["nativePrimitiveWork"].as_u64().ok_or("E_EVIDENCE: generalized causal mechanism work")?)?;
  if acquired["state"]!="candidate-transfer-rule-acquired"{return Ok(json!({"state":"causal-acquisition-generalization-unresolved","originalExperiences":source_rows,"failedGroup":key,"acquired":acquired,"receipt":budget.receipt(),"activationAuthorized":false,"publicationAuthorized":false}));}rules.push(json!({"group":key,"rule":acquired["rule"]}));
 }
 let body=json!({"schema":"asterion.control.causally-decomposed-learned-rules/1","rules":rules,"sourceRoots":roots,"programDigests":program_digests,"originalExperiences":source_rows,"unresolvedInteractions":[],"allObservedDefectsUniquelyAttributed":true});budget.memory(&body)?;let pin=digest(DOMAIN,&body)?;
 Ok(json!({"state":"candidate-causal-rule-bundle-acquired","bundle":{"body":body,"digest":pin},"receipt":budget.receipt(),"activationAuthorized":false,"publicationAuthorized":false,"externalEffectsAuthorized":false,"sourceIdentityAuthenticated":false}))
}
pub(super) fn acquired_rules(sealed:&Value)->Result<Value,String>{let body=&sealed["body"];if body["schema"]!="asterion.control.causally-decomposed-learned-rules/1"||body["allObservedDefectsUniquelyAttributed"]!=true||!body["unresolvedInteractions"].as_array().is_some_and(Vec::is_empty)||sealed["digest"]!=digest(DOMAIN,body)?{return Err("E_INTEGRITY: causally decomposed acquired mechanism bundle".into())}
 let rows=body["rules"].as_array().filter(|v|v.len()>=2&&v.len()<=8).ok_or("E_EVIDENCE: distinct acquired causal groups")?;let experiences=body["originalExperiences"].as_array().filter(|v|v.len()>=2).ok_or("E_EVIDENCE: cross-project causal experiences")?;let mut ids=BTreeSet::new();let mut groups=BTreeSet::new();
 for row in rows{let group=nonempty(row,"group")?;if !groups.insert(group.clone())||!ids.insert(nonempty(&row["rule"],"digest")?){return Err("E_PROVENANCE: duplicate generalized causal group".into());}for example in experiences{let evidence=example["interventions"].as_array().into_iter().flatten().find(|r|r["group"]==group).ok_or("E_EVIDENCE: missing original causal intervention")?;if evidence["supported"]!=true||evidence["necessaryAndSufficientDefects"].as_u64().unwrap_or(0)==0{return Err("E_EVIDENCE: causal group lacks actual isolated attribution".into());}}}
 Ok(json!({"rules":rows.iter().map(|r|&r["rule"]).collect::<Vec<_>>(),"sourceRoots":body["sourceRoots"],"programDigests":body["programDigests"]}))}

/// Acquire independent mechanisms from native's own exact prior multi-source
/// repair receipts using the shared original-byte and caller-relink checks.
pub(super) fn learn_repository(q:&Value,cancel:&AtomicBool)->Result<Value,String>{
 let (examples,source_evidence)=super::transfer_repair_learning::source_examples(q,cancel)?;
 let result=learn(&json!({"examples":examples,"grant":q["grant"]}),cancel)?;
 Ok(json!({"schema":"asterion.control.native-causal-repair-experience/1","state":result["state"],"sourceRepairs":source_evidence,"actualCausalAcquisition":result,"bundle":result["bundle"],"activationAuthorized":false,"publicationAuthorized":false,"originalSnapshotModified":false}))
}
/// Learn from distinct original source revisions, retaining the native
/// compiler's exact reached-declaration correspondence. The reference source
/// generates observations independently of the supplied corrected revision.
pub(super) fn source_pair_examples(q:&Value,cancel:&AtomicBool)->Result<(Vec<Value>,Vec<Value>,Value),String>{
 let rows=q["examples"].as_array().filter(|v|v.len()>=2&&v.len()<=16).ok_or("E_EVIDENCE: distinct source revision pairs")?;let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(128<<20);let mut grant=q["grant"].as_object().cloned().map(Value::Object).unwrap_or(json!({}));let mut steps=grant["steps"].as_u64().unwrap_or(100000);let mut work=grant["primitiveWork"].as_u64().unwrap_or(10000000);let mut examples=vec![];let mut provenance=vec![];let mut repos=BTreeSet::new();
 for row in rows{if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: causal original source revision learning".into());}let before=&row["originalSnapshot"];let after=&row["correctedSnapshot"];let entry=&row["entry"];let repo=nonempty(before,"repositoryId")?;if !repos.insert(repo.clone())||after["repositoryId"]!=repo||before["revision"]==after["revision"]{return Err("E_PROVENANCE: distinct original repository and separate corrected revision required".into());}
  for snapshot in [before,after]{if snapshot["files"].as_array().ok_or("E_SCOPE: original revision bytes required")?.iter().any(|f|f.get("syntax").is_some()){return Err("E_SCOPE: causal learning requires exact native original source bytes".into());}}
  let original=super::repository::import(&json!({"snapshot":before,"entry":entry,"grant":{"memoryBytes":memory/2}}),cancel)?;let corrected=super::repository::import(&json!({"snapshot":after,"entry":entry,"grant":{"memoryBytes":memory/2}}),cancel)?;if original["state"]!="linked"||corrected["state"]!="linked"{return Err("E_EVIDENCE: original and corrected revision independent source linkage".into())};
  let Some((aligned,_))=super::repository_objective_repair::alpha_relinked_program(&original,&corrected)?else{return Err("E_UNSUPPORTED: original corrected source revision declaration correspondence".into());};
  grant["steps"]=json!(steps);grant["primitiveWork"]=json!(work);let expected=super::transfer_reference::derive(&json!({"targetSnapshot":before,"targetEntry":entry,"referenceSnapshot":row["referenceSnapshot"],"referenceEntry":row["referenceEntry"],"targetSourceRoot":row["sourceRoot"],"referenceSourceRoot":row["referenceSourceRoot"],"grant":grant}),cancel)?;
  if expected["state"]!="native-generated-source-disjoint-reference-evidence"||expected["identity"]["targetProgramDigest"]!=original["programDigest"]{return Err("E_EVIDENCE: independent reference did not establish exact original behavior".into());}
  steps=steps.checked_sub(expected["receipt"]["nativeSteps"].as_u64().ok_or("E_EVIDENCE: original source comparator steps")?).filter(|v|*v>0).ok_or("E_RESOURCE: causal comparator exhausted native steps")?;work=work.checked_sub(expected["receipt"]["nativePrimitiveWork"].as_u64().ok_or("E_EVIDENCE: original source comparator work")?).filter(|v|*v>0).ok_or("E_RESOURCE: causal comparator exhausted native work")?;
  let mut cases=expected["selectionCases"].as_array().unwrap().clone();cases.extend(expected["evaluationCases"].as_array().unwrap().clone());examples.push(json!({"sourceRoot":row["sourceRoot"],"beforeProgram":original["program"],"afterProgram":aligned,"cases":cases}));provenance.push(json!({"repositoryId":repo,"originalSnapshotDigest":original["snapshotDigest"],"correctedSnapshotDigest":corrected["snapshotDigest"],"originalProgramDigest":original["programDigest"],"correctedRelinkedProgramDigest":corrected["programDigest"],"actualIndependentReferenceEvidence":expected}));
 }
 grant["steps"]=json!(steps);grant["primitiveWork"]=json!(work);Ok((examples,provenance,grant))
}
pub(super) fn learn_source_pairs(q:&Value,cancel:&AtomicBool)->Result<Value,String>{
 let (examples,provenance,grant)=source_pair_examples(q,cancel)?;let result=learn(&json!({"examples":examples,"grant":grant}),cancel)?;
 Ok(json!({"schema":"asterion.control.causal-source-revision-acquisition/1","state":result["state"],"sourceRevisionEvidence":provenance,"actualCausalAcquisition":result,"bundle":result["bundle"],"externallySuppliedCorrectedSource":true,"originalSnapshotModified":false,"activationAuthorized":false,"publicationAuthorized":false}))
}
