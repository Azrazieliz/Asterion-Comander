//! Renewable direct transfer search over already acquired native program
//! graphs. Freeze role/target alternatives from the actual current fit
//! interface and live original source-supported capabilities. Execute actual
//! fit values one case at a time; no independent labels are passed here.
//! A match avoids re-inventing an existing computation. A failed fit only
//! advances the frozen role frontier; protected independent assessment remains
//! the responsibility of the ordinary goal acquisition lifecycle.
use super::*;
use std::sync::atomic::{AtomicBool,Ordering};
use crate::cognition::continuation;
const SCHEMA:&str="asterion.control.actual-native-graph-fit-frontier/1";
const STRUCTURAL_SCHEMA:&str="asterion.control.actual-native-graph-fit-frontier/2";
const PROCEDURE_SCHEMA:&str="asterion.control.actual-native-graph-fit-frontier/3";
const OPTIONAL_SCHEMA:&str="asterion.control.actual-native-graph-fit-frontier/4";
const PARTIAL_SCHEMA:&str="asterion.control.actual-native-graph-fit-frontier/5";
fn stop(c:&AtomicBool)->R<()>{if c.load(Ordering::Acquire){Err("E_CANCELLED: native graph fit transfer".into())}else{Ok(())}}
fn current_ports(s:&Value,p:&str,out:&mut Vec<Port>,depth:usize)->R<()>{
 if depth>64{return Err("E_RESOURCE: native graph original role nesting".into());}if s["optional"]==true||s["kind"]=="supplied-by-upstream"{return Ok(());}
 if !p.is_empty()&&grammar_type(s).is_some(){out.push(Port{path:p.into(),shape:s.clone()});}
 if s["nullable"]==true{return Ok(());}
 for key in native_skill::common_record_keys(s){if let Some(role)=native_skill::total_port_shape(s,&[key.clone()]){current_ports(&role,&format!("{p}/{}",esc(&key)),out,depth+1)?;}}
 Ok(())
}
/// Plans are source-inventory witnesses only. The existing base corpus
/// already excluded any retained source or source-content overlap with the
/// independent assessment. Require every original graph stage in that exact
/// revalidated inventory, rather than taking an unrelated current skill.
pub(in super::super) fn prepare(q:&Value,mapping:&Value,corpus:&Value,structural:bool,include_single:bool,include_optional:bool,scope_order:bool,all_output_roles:bool,c:&AtomicBool)->R<Vec<Value>>{
 let mut current=vec![];for role in mapping["inputRoles"].as_array().into_iter().flatten(){let path=format!("/{}",esc(st(role,"role")?));if include_optional{optional_binding::ports(&role["shape"],&path,&mut current,0)?;}else{current_ports(&role["shape"],&path,&mut current,0)?;}}
 let desired=st(mapping,"fieldRole")?;let types=current.iter().filter_map(|p|Some((p.path.clone(),grammar_type(&p.shape)?))).collect::<BTreeMap<_,_>>();
 let base=corpus.as_array().ok_or("E_INTEGRITY: exact current original native operator inventory")?;
 let held_roots=q["evaluationSourceIds"].as_array().into_iter().flatten().filter_map(Value::as_str).collect::<BTreeSet<_>>();
 let held_pins=q["sourceObservations"].as_array().into_iter().flatten().filter(|r|r["sourceId"].as_str().is_some_and(|id|held_roots.contains(id))).flat_map(witness_pins).collect::<BTreeSet<_>>();
 let mut plans=vec![];
 for(name,cap)in q["skills"].as_object().into_iter().flatten(){
  stop(c)?;if !name.starts_with("project:")&&!name.starts_with("transient-study:"){continue;}
  let b=&cap["body"];let Some(stages)=b["stages"].as_array()else{continue;};let Some(links)=b["links"].as_array()else{continue;};if stages.is_empty()||stages.len()==1&&!include_single||stages.len()>1&&links.is_empty()||stages.len()==1&&!links.is_empty(){continue;}
  let mut exact_inventory=vec![];let mut inventory_order=usize::MAX;let mut dependency=BTreeSet::new();let mut pins=BTreeSet::new();let mut support=vec![];
  for stage in stages{
   let expected=format!("acquired-skill:{name}:{}:{}",cap["digest"],stage["id"]);
   let Some((position,row))=base.iter().enumerate().find(|(_,r)|r["sourceRoot"]==expected&&r["program"]==stage["program"])else{exact_inventory.clear();break;};
   inventory_order=inventory_order.min(position);exact_inventory.push(sha(&row.to_string()));dependency.extend(row["sourceLineage"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));
   pins.extend(row["sourceContentLineage"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));support.extend(row["retainedSourceEvidence"].as_array().into_iter().flatten().cloned());
  }
  if exact_inventory.len()!=stages.len(){continue;}native_skill::validate_capsule(cap)?;let id=st(cap,"digest")?;
  if b["wholeGraphIndependentAssessmentSource"].is_object(){let source=&b["wholeGraphIndependentAssessmentSource"];if source["sourceId"].as_str().is_some_and(|r|held_roots.contains(r))||!witness_pins(source).is_disjoint(&held_pins){continue;}dependency.extend(source["sourceId"].as_str().map(str::to_owned));pins.extend(witness_pins(source));support.push(source.clone());}
  if !support.iter().any(|r|r["supportKind"]=="independent-assessment"){continue;}
  let mut original=BTreeSet::new();support.retain(|r|original.insert(r.to_string()));
  let mut required=vec![];let mut roots=vec![];let mut available=true;
  for stage in stages{let id=st(stage,"id")?;let external=b["externalInputShape"]["fields"].get(id).ok_or("E_INTEGRITY: original native graph external role interface")?;
   if structural{
    if let Some(tree)=role_decomposition::tree(external,&format!("/{id}"),&current,0)?{roots.push(tree);}else{available=false;break;}
   }else if external_stage_roles(external,"",id,&current,&mut required,0).is_none(){available=false;break;}}
  if !available{continue;}
  roots.sort_by_key(|r|(r["choices"].as_array().map_or(usize::MAX,Vec::len),r["path"].as_str().unwrap_or("").to_owned()));
  let mut roles=vec![];for role in required{
   let mut choices=current.iter().filter(|p|native_skill::compatible(&p.shape,&role.shape)).map(|p|json!({"path":p.path,"literalRoleScore":exact_rank(&role.path,&p.path)})).collect::<Vec<_>>();
   choices.sort_by_key(|r|(std::cmp::Reverse(r["literalRoleScore"].as_u64().unwrap_or(0)),r["path"].as_str().unwrap_or("").to_owned()));
   if choices.is_empty(){available=false;break;}roles.push(json!({"path":role.path,"shape":role.shape,"choices":choices}));
  }
  if !available{continue;}roles.sort_by_key(|r|(r["choices"].as_array().map_or(usize::MAX,Vec::len),r["path"].as_str().unwrap_or("").to_owned()));
  let mut outputs=vec![];current_ports(&b["outputShape"],"",&mut outputs,0)?;
  let mut targets=outputs.into_iter().filter(|p|all_output_roles||native_skill::compatible(&p.shape,&mapping["outputShape"])||native_skill::compatible(&mapping["outputShape"],&p.shape)).map(|p|json!({"path":p.path,"literalRoleScore":usize::from(canon(&leaf(&p.path))==canon(desired))*1000,"outputShape":p.shape})).collect::<Vec<_>>();
  targets.sort_by_key(|r|(std::cmp::Reverse(r["literalRoleScore"].as_u64().unwrap_or(0)),r["path"].as_str().unwrap_or("").to_owned()));if targets.is_empty(){continue;}
  let upper=(if structural{roots.iter().map(role_decomposition::upper).fold(0u64,u64::saturating_add)}else{roles.iter().map(|r|r["choices"].as_array().and_then(|a|a.first()).and_then(|r|r["literalRoleScore"].as_u64()).unwrap_or(0)).sum::<u64>()}).saturating_add(targets[0]["literalRoleScore"].as_u64().unwrap_or(0));
  let mut plan=json!({"alias":name,"capsuleDigest":id,"originalInventoryWitnessPins":exact_inventory,"originalStageProgramDigests":stages.iter().map(|s|&s["programDigest"]).collect::<Vec<_>>(),
   "originalTypedLinkDigest":sha(&json!(links).to_string()),"roles":roles,"targets":targets,"sourceLineage":dependency,"sourceContentLineage":pins,"retainedSourceEvidence":support,"inputTypes":types,"literalRoleScoreUpperBound":upper});
  if structural{plan["structuralRoleRoots"]=json!(roots);}if include_single{plan["actualOriginalProcedureStageCount"]=json!(stages.len());}if scope_order{plan["actualSourceQualifiedInventoryOrder"]=json!(inventory_order);}plans.push(plan);
 }
 plans.sort_by_key(|p|(std::cmp::Reverse(p["literalRoleScoreUpperBound"].as_u64().unwrap_or(0)),p["actualSourceQualifiedInventoryOrder"].as_u64().unwrap_or(0),p["actualOriginalProcedureStageCount"].as_u64().unwrap_or(0),p["capsuleDigest"].as_str().unwrap_or("").to_owned(),p["alias"].as_str().unwrap_or("").to_owned()));Ok(plans)
}
pub(in super::super) fn empty_assignment()->Value{json!({"selected":[],"next":[0],"done":false})}
/// Exact finite constraint frontier, most constrained original role first.
/// Unlike a beam, inferior lexical hypotheses remain pending until visited.
/// Repeated and nested readings of current input are legitimate competing
/// hypotheses: original dataflow can fan out to multiple distinct roles. Fit
/// observations, not name equality, determine whether they work.
/// Resource grant exhaustion keeps the precise search indices.
pub(in super::super) fn next_assignment(plan:&Value,cursor:&mut Value,work:&mut u64)->R<Option<Value>>{
 if let Some(roots)=plan["structuralRoleRoots"].as_array(){return role_decomposition::next(roots,cursor,work);}
 let roles=plan["roles"].as_array().ok_or("E_INTEGRITY: original graph required role alternatives")?;
 let mut selected=cursor["selected"].as_array().ok_or("E_INTEGRITY: graph role selection cursor")?.iter().map(|v|v.as_u64().map(|n|n as usize).ok_or("E_INTEGRITY: graph role choice index".to_owned())).collect::<R<Vec<_>>>()?;
 let mut next=cursor["next"].as_array().ok_or("E_INTEGRITY: graph role pending cursor")?.iter().map(|v|v.as_u64().map(|n|n as usize).ok_or("E_INTEGRITY: graph role pending index".to_owned())).collect::<R<Vec<_>>>()?;
 let mut done=cursor["done"]==true;let mut answer=None;
 if selected.len()>roles.len()||!done&&next.len()!=selected.len()+1||selected.iter().enumerate().any(|(i,j)|roles[i]["choices"].as_array().is_none_or(|a|*j>=a.len())){return Err("E_INTEGRITY: original graph role frontier position changed".into());}
 while !done&&*work>0{
  *work-=1;let at=selected.len();
  if at==roles.len(){let mut bindings=BTreeMap::new();let mut score=0u64;for(i,j)in selected.iter().enumerate(){let choice=&roles[i]["choices"][*j];score=score.saturating_add(choice["literalRoleScore"].as_u64().unwrap_or(0));bindings.insert(st(&roles[i],"path")?.to_owned(),st(choice,"path")?.to_owned());}
   answer=Some(json!({"bindings":bindings,"literalRoleScore":score}));next.pop();if selected.pop().is_none(){done=true;}break;}
  let choices=roles[at]["choices"].as_array().ok_or("E_INTEGRITY: original graph compatible role candidates")?;let j=next[at];
  if j>=choices.len(){next.pop();if selected.pop().is_none(){done=true;}continue;}
  next[at]+=1;selected.push(j);next.push(0);
 }
 *cursor=json!({"selected":selected,"next":next,"done":done});Ok(answer)
}
pub(in super::super) fn candidate(q:&Value,plan:&Value,assignment:&Value,target:&Value,mapping:&Value)->R<Value>{
 let alias=st(plan,"alias")?;let cap=q["skills"].get(alias).ok_or("E_PROVENANCE: frozen original graph capability unavailable")?;
 if cap["digest"]!=plan["capsuleDigest"]{return Err("E_PROVENANCE: original graph capability revision changed".into());}
 let bindings=assignment["bindings"].as_object().ok_or("E_INTEGRITY: frozen original graph role assignment")?.iter().map(|(k,v)|Ok((k.clone(),v.as_str().ok_or("E_INTEGRITY: original role binding path")?.to_owned()))).collect::<R<BTreeMap<_,_>>>()?;
 let path=st(target,"path")?;
 let (identity,program)=if let Some(roots)=plan["structuralRoleRoots"].as_array(){
  role_decomposition::validate(roots,assignment)?;
  let assembled=assignment["assembled"].as_object().ok_or("E_INTEGRITY: exact original graph record assembly modes")?.iter().map(|(k,v)|(k.clone(),v.clone())).collect::<BTreeMap<_,_>>();
  let optional=assignment["actualOptionalCurrentRoleBindings"].as_array().into_iter().flatten().map(|v|v.as_str().map(str::to_owned).ok_or_else(||"E_INTEGRITY: original optional graph role binding identity".to_owned())).collect::<R<BTreeSet<_>>>()?;
  let identity=if optional.is_empty(){sha(&json!([cap["digest"],bindings,assembled,path,"renewable-structural-graph-fit"]).to_string())}else{sha(&json!([cap["digest"],bindings,assembled,optional,path,"renewable-optional-structural-graph-fit"]).to_string())};
  let program=build_external_with_optional_modes(cap,path,&bindings,&assembled,&optional,&identity)?;(identity,program)
 }else{
  let roles=plan["roles"].as_array().ok_or("E_INTEGRITY: frozen original graph required roles")?;
  if bindings.len()!=roles.len(){return Err("E_INTEGRITY: original native graph role assignment incomplete".into());}
  let mut score=0u64;for role in roles{let path=bindings.get(st(role,"path")?).ok_or("E_INTEGRITY: required original graph role missing")?;
   let choice=role["choices"].as_array().and_then(|a|a.iter().find(|row|row["path"]==path.as_str())).ok_or("E_PROVENANCE: frozen original graph assignment is not an observed compatible role")?;
   score=score.saturating_add(choice["literalRoleScore"].as_u64().unwrap_or(0));}
  if assignment["literalRoleScore"].as_u64()!=Some(score){return Err("E_INTEGRITY: original graph role evidence ranking changed".into());}
  let identity=sha(&json!([cap["digest"],bindings,path,"renewable-direct-graph-fit"]).to_string());let program=build_external(cap,path,&bindings,&identity)?;(identity,program)
 };
 let mut donor=json!({"sourceRoot":format!("qualified-graph-operator:{identity}"),"sourceLineage":plan["sourceLineage"],"sourceContentLineage":plan["sourceContentLineage"],"retainedSourceEvidence":plan["retainedSourceEvidence"],"program":program,"inputTypes":plan["inputTypes"],
  "actualFrozenWholeGraphDonor":{"originalCapsuleDigest":cap["digest"],"exactStageProgramDigests":plan["originalStageProgramDigests"],"originalTypedLinkDigest":plan["originalTypedLinkDigest"],"currentInputRoleCorrespondence":bindings,"originalTargetOutputPath":path,"currentOutputType":mapping["outputType"],"literalRoleScore":assignment["literalRoleScore"],"originalExternalRoleContractUsed":true,"exactOriginalNestedLinksPreserved":true,"completeOriginalStageContractsGuarded":true,"historicalValuesReused":false,"freshIndependentQualificationEstablished":false}});
 if plan["structuralRoleRoots"].is_array(){let receipt=&mut donor["actualFrozenWholeGraphDonor"];receipt["actualOriginalStructuralRoleDecomposition"]=json!({"originalRoleTreeDigest":sha(&plan["structuralRoleRoots"].to_string()),"selectedRecordAssemblyVariants":assignment["assembled"],"selectedOptionalOmissions":assignment["omitted"],"exactStructuralDecisionIndices":assignment["actualRoleDecompositionDecisions"],"noIndependentOutcomeUsed":true});}
 if assignment["actualOptionalCurrentRoleBindings"].is_array(){donor["actualFrozenWholeGraphDonor"]["actualOriginalStructuralRoleDecomposition"]["actualOptionalCurrentRoleBindings"]=assignment["actualOptionalCurrentRoleBindings"].clone();}
 if plan["actualOriginalProcedureStageCount"].is_number(){donor["actualFrozenWholeGraphDonor"]["actualOriginalProcedureStageCount"]=plan["actualOriginalProcedureStageCount"].clone();donor["actualFrozenWholeGraphDonor"]["actualCompleteSingleStageNativeProcedureCandidate"]=json!(plan["actualOriginalProcedureStageCount"]==1);}
 Ok(donor)
}
fn report(cursor:&Value,plans:usize)->Value{json!({"actualOriginalGraphPlanCount":plans,"actualOriginalSingleStageAndLinkedGraphProceduresAdmitted":cursor["schema"]==PROCEDURE_SCHEMA||cursor["schema"]==OPTIONAL_SCHEMA||cursor["schema"]==PARTIAL_SCHEMA,"actualOptionalSourceRolePresenceTransferAdmitted":cursor["schema"]==OPTIONAL_SCHEMA||cursor["schema"]==PARTIAL_SCHEMA,"actualCompletedGraphPlanCount":cursor["planAt"],"actualGraphFitCandidatesAttempted":cursor["attempted"],"actualGraphFitCounterexamples":cursor["contradicted"],"actualGraphConstructionBlockers":cursor["constructionBlocked"],"actualPartialProcedureCount":cursor["partialDonors"].as_array().map_or(0,Vec::len),"actualCurrentGraphRoleFrontierRemaining":cursor["planAt"].as_u64().unwrap_or(0)<plans as u64,"independentOutcomeLabelsConsulted":false,"externalEffectsAuthorized":false})}
fn advance_target(cursor:&mut Value){cursor["targetAt"]=json!(cursor["targetAt"].as_u64().unwrap_or(0).saturating_add(1));cursor["candidate"]=Value::Null;cursor["caseAt"]=json!(0);cursor["vm"]=Value::Null;cursor["fitWitnesses"]=json!([]);}
pub(in super::super) fn resume(q:&Value,mapping:&Value,corpus:&Value,fit:&Value,checkpoint:&Value,grant:&Value,c:&AtomicBool)->R<Value>{
 stop(c)?;let partial=checkpoint.is_null()||checkpoint["schema"]==PARTIAL_SCHEMA;let include_optional=partial||checkpoint["schema"]==OPTIONAL_SCHEMA;let include_single=include_optional||checkpoint["schema"]==PROCEDURE_SCHEMA;let structural=include_single||checkpoint["schema"]==STRUCTURAL_SCHEMA;let schema=if partial{PARTIAL_SCHEMA}else if include_optional{OPTIONAL_SCHEMA}else if include_single{PROCEDURE_SCHEMA}else if structural{STRUCTURAL_SCHEMA}else{SCHEMA};let plans=prepare(q,mapping,corpus,structural,include_single,include_optional,partial,false,c)?;let rows=fit.as_array().filter(|r|r.len()>=2).ok_or("E_EVIDENCE: current original graph construction observations")?;
 if rows.iter().any(|r|r["partition"]!="fit"){return Err("E_SCOPE: graph fit frontier received nonconstruction observation".into());}
 let inventory=sha(&json!(plans).to_string());let fit_digest=sha(&fit.to_string());
 let mut cursor=if checkpoint.is_null(){json!({"schema":schema,"originalInventoryDigest":inventory,"originalFitDigest":fit_digest,"planAt":0,"assignmentCursor":empty_assignment(),"activeAssignment":null,"targetAt":0,"candidate":null,"caseAt":0,"vm":null,"fitWitnesses":[],"attempted":0,"contradicted":0,"constructionBlocked":0,"partialDonors":[]})}else{checkpoint.clone()};
 if cursor["schema"]!=schema||cursor["originalInventoryDigest"]!=inventory||cursor["originalFitDigest"]!=fit_digest{return Err("E_REVISION: original graph fit search source scope changed".into());}
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let held=engineering::resident_bytes(&json!({"plans":plans,"cursor":cursor}))?.saturating_mul(2);
 if held>=memory{return Ok(json!({"state":"suspended","checkpoint":cursor,"reason":{"kind":"memory","minimumMemoryBytes":held.saturating_add(1)},"receipt":report(&cursor,plans.len())}));}
 let mut fuel=grant["steps"].as_u64().unwrap_or(4096);
 while fuel>0{
  stop(c)?;let ix=cursor["planAt"].as_u64().unwrap_or(u64::MAX)as usize;if ix>plans.len(){return Err("E_INTEGRITY: graph fit frontier plan position".into());}
  if ix==plans.len(){return Ok(json!({"state":"exhausted","actualPartialGraphDonors":cursor["partialDonors"],"receipt":report(&cursor,plans.len())}));}
  let plan=&plans[ix];let targets=plan["targets"].as_array().unwrap();
  if cursor["activeAssignment"].is_null(){
   if let Some(assignment)=next_assignment(plan,&mut cursor["assignmentCursor"],&mut fuel)?{cursor["activeAssignment"]=assignment;cursor["targetAt"]=json!(0);}
   else if cursor["assignmentCursor"]["done"]==true{cursor["planAt"]=json!(ix+1);cursor["assignmentCursor"]=empty_assignment();continue;}
   else{break;}
  }
  let target_at=cursor["targetAt"].as_u64().unwrap_or(u64::MAX)as usize;
  if target_at>targets.len(){return Err("E_INTEGRITY: graph fit target position".into());}
  if target_at==targets.len(){cursor["activeAssignment"]=Value::Null;cursor["targetAt"]=json!(0);continue;}
  if cursor["candidate"].is_null(){
   if fuel==0{break;}fuel-=1;
   match candidate(q,plan,&cursor["activeAssignment"],&targets[target_at],mapping){Ok(donor)=>{cursor["candidate"]=donor;cursor["attempted"]=json!(cursor["attempted"].as_u64().unwrap_or(0).saturating_add(1));},Err(e)if e.starts_with("E_CANCELLED")||e.starts_with("E_INTEGRITY")||e.starts_with("E_PROVENANCE")=>return Err(e),Err(e)=>{cursor["constructionBlocked"]=json!(cursor["constructionBlocked"].as_u64().unwrap_or(0).saturating_add(1));cursor["lastConstructionBlocker"]=json!(e);advance_target(&mut cursor);continue;}}
  }
  let donor=&cursor["candidate"];let expected=candidate(q,plan,&cursor["activeAssignment"],&targets[target_at],mapping)?;
  if donor!=&expected{return Err("E_INTEGRITY: frozen native graph fit candidate changed".into());}
  let case_at=cursor["caseAt"].as_u64().unwrap_or(u64::MAX)as usize;
  if case_at>=rows.len()||cursor["fitWitnesses"].as_array().is_none_or(|r|r.len()!=case_at){return Err("E_INTEGRITY: native graph fit execution position changed".into());}
  for(i,witness)in cursor["fitWitnesses"].as_array().unwrap().iter().enumerate(){if witness["originalFitObservation"]!=rows[i]["id"]||witness["originalSourceRoot"]!=rows[i]["sourceRoot"]||(!partial&&witness["actualCompleteOriginalFitOutcomeMatched"]!=true)||!witness["actualCompleteOriginalFitOutcomeMatched"].is_boolean()||witness["actualCompleteOriginalFitOutcomeMatched"]==true&&witness["actualResultContentSha256"]!=sha(&rows[i]["output"].to_string())||witness["actualNativeReceipt"].is_null(){return Err("E_INTEGRITY: prior actual original graph fit witness changed".into());}}
  if fuel==0{break;}
  let program=donor["program"].clone();
  if cursor["vm"].is_null(){cursor["vm"]=continuation::start(&program,&rows[case_at]["input"])?;}
  else if cursor["vm"]["state"]["program"]!=program||cursor["vm"]["state"]["input"]!=rows[case_at]["input"]{return Err("E_INTEGRITY: native graph fit continuation program or input changed".into());}
  let retained=engineering::resident_bytes(&json!({"plans":plans,"cursor":cursor}))?.saturating_mul(2);
  if retained>=memory{return Ok(json!({"state":"suspended","checkpoint":cursor,"reason":{"kind":"memory","minimumMemoryBytes":retained.saturating_add(1)},"receipt":report(&cursor,plans.len())}));}
  let actual=continuation::resume(&cursor["vm"],&json!({"steps":fuel,"memoryBytes":memory-retained}),c)?;
  let steps=actual["receipt"]["stepsThisGrant"].as_u64().ok_or("E_EVIDENCE: actual graph construction native receipt")?;
  if steps>fuel{return Err("E_RESOURCE: native graph fit consumed more than granted work".into());}fuel=fuel.saturating_sub(steps.max(1));
  if actual["state"]=="suspended"{cursor["vm"]=actual["checkpoint"].clone();return Ok(json!({"state":"suspended","checkpoint":cursor,"reason":actual["blocker"],"receipt":report(&cursor,plans.len())}));}
  let matched=actual["state"]=="completed"&&actual["result"]==rows[case_at]["output"];
  if !matched{cursor["contradicted"]=json!(cursor["contradicted"].as_u64().unwrap_or(0).saturating_add(1));cursor["lastFitCounterexample"]=json!({"graphCandidateProgramDigest":engineering::digest("control.engineering.source",&cursor["candidate"]["program"])?,"originalFitObservation":rows[case_at]["id"],"actualNativeReceipt":actual["receipt"],"independentOutcomeLabelsConsulted":false});if !partial{advance_target(&mut cursor);continue;}}
  cursor["fitWitnesses"].as_array_mut().unwrap().push(json!({"originalFitObservation":rows[case_at]["id"],"originalSourceRoot":rows[case_at]["sourceRoot"],"actualNativeReceipt":actual["receipt"],"actualResultContentSha256":if actual["state"]=="completed"{json!(sha(&actual["result"].to_string()))}else{Value::Null},"actualCompleteOriginalFitOutcomeMatched":matched}));
  cursor["caseAt"]=json!(case_at+1);cursor["vm"]=Value::Null;
  if case_at+1==rows.len(){
   let witnesses=cursor["fitWitnesses"].as_array().unwrap();let successes=witnesses.iter().filter(|r|r["actualCompleteOriginalFitOutcomeMatched"]==true).count();
   if partial&&successes<rows.len(){
    if successes>0{let mut donor=cursor["candidate"].clone();let cases=witnesses.iter().zip(rows).map(|(r,source)|json!({"originalFitObservation":r["originalFitObservation"],"originalSourceRoot":r["originalSourceRoot"],"actualOriginalFitInputDigest":sha(&source["input"].to_string()),"actualCompleteOriginalFitOutcomeMatched":r["actualCompleteOriginalFitOutcomeMatched"],"actualNativeFitReceiptDigest":sha(&r["actualNativeReceipt"].to_string())})).collect::<Vec<_>>();
     donor["abstractCandidateOnly"]=json!(true);donor["actualPartialOriginalFitCoverage"]=json!({"actualOriginalFitDigest":fit_digest,"actualCompleteComparedFitCases":cases,"actualMatchedFitCaseCount":successes,"actualCompleteNativeProcedureFitEstablished":false,"independentOutcomeLabelsConsulted":false});
     let corpus=cursor["partialDonors"].as_array_mut().unwrap();if !corpus.iter().any(|r|r["program"]==donor["program"]){corpus.push(donor);}
    }
    advance_target(&mut cursor);
    if cursor["actualPartialCompositionOfferEmitted"]!=true&&super::partial_composition_plan(&cursor["partialDonors"],fit)?.is_some(){cursor["actualPartialCompositionOfferEmitted"]=json!(true);return Ok(json!({"state":"partial-composition-ready","actualPartialGraphDonors":cursor["partialDonors"],"checkpoint":cursor,"receipt":report(&cursor,plans.len())}));}
    continue;
   }
   let donor=cursor["candidate"].clone();let mut roots=rows.iter().filter_map(|r|r["sourceRoot"].as_str()).map(str::to_owned).collect::<BTreeSet<_>>();
   roots.extend(donor["sourceLineage"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));
   let selected=json!({"program":donor["program"],"programDigest":engineering::digest("control.engineering.source",&donor["program"])?,"trainingRoots":roots,"fit":{"allObservedCasesMatched":true,"actualOriginalFitObservationCount":rows.len(),"actualOriginalFitReceipts":cursor["fitWitnesses"],"actualOriginalGraphDirectFitEstablished":true},"actualFrozenWholeGraphDonor":donor["actualFrozenWholeGraphDonor"],"independentOutcomeLabelsConsulted":false});
   return Ok(json!({"state":"candidate","candidate":selected,"actualGraphDonor":donor,"receipt":report(&cursor,plans.len()),"checkpoint":cursor}));
  }
 }
 Ok(json!({"state":"suspended","checkpoint":cursor,"reason":{"kind":"work-grant","actualGraphRoleFrontierPending":true},"receipt":report(&cursor,plans.len())}))
}
