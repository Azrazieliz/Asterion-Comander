//! Learn an executable anonymous operator from the *behavior* of
//! independently qualified, heterogeneous original source procedures.
//! Structural typing proposes correspondences; cross-family native
//! execution establishes their observed semantic overlap; pooled original
//! construction behavior constrains new symbolic program invention. No
//! historical or current held outcome enters the learner.
use super::{sha,esc,st,R,engineering,native_skill,inverse_lift,program_abstraction};
use crate::cognition::continuation;
use serde_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet};
use std::sync::atomic::{AtomicBool,Ordering};
#[path="goal_behavioral_structural_roles.rs"] mod structural_roles;
#[path="goal_behavioral_output_projection.rs"] mod output_projection;
#[path="goal_behavioral_dependency_slice.rs"] mod dependency_slice;
fn stop(c:&AtomicBool)->R<()>{if c.load(Ordering::Acquire){Err("E_CANCELLED: cross-family behavioral abstraction".into())}else{Ok(())}}
fn input(path:&str)->Value{json!({"op":"input","path":path})}
fn unesc(s:&str)->String{s.replace("~1","/").replace("~0","~")}
fn canon(s:&str)->String{s.chars().filter(|c|c.is_alphanumeric()).flat_map(char::to_lowercase).collect()}
fn possible(a:&Value,b:&Value)->bool{native_skill::compatible(a,b)||native_skill::compatible(b,a)}
fn assessment_pins(stage:&Value)->BTreeSet<String>{let mut out=BTreeSet::new();for r in stage["originalEvidenceSources"].as_array().into_iter().flatten().filter(|r|r["supportKind"]=="independent-assessment"){
 out.extend(r["sourceSha256"].as_str().map(str::to_owned));out.extend(r["originalIndependentWitnessSha256s"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));}out}
fn eligible(cap:&Value)->Option<(&Value,&str)>{
 let [stage]=cap["body"]["stages"].as_array()?.as_slice()else{return None;};
 if !inverse_lift::complete_forward_qualified(cap)||!stage["actualIndependentObservedInterfaceExpansion"].is_object()||assessment_pins(stage).is_empty()||stage["sourceExamples"].as_array()?.len()<2{return None;}
 let output=stage["outputShape"]["fields"].as_object()?;if output.len()!=1||stage["program"]["body"]["op"]!="record"{return None;}
 let (role,_)=output.iter().next()?;if stage["program"]["body"]["fields"].as_object()?.len()!=1||!stage["program"]["body"]["fields"].as_object()?.contains_key(role){return None;}Some((stage,role))
}
pub(super) fn available(q:&Value,mapping:&Value)->bool{let inputs=mapping["inputRoles"].as_array().map_or(0,Vec::len);inputs>0&&q["skills"].as_object().into_iter().flatten().filter(|(_,cap)|eligible(cap).is_some_and(|(stage,role)|possible(&stage["outputShape"]["fields"][role],&mapping["outputShape"]))||output_projection::qualified_stage(cap).is_some_and(|stage|output_projection::available(stage,&mapping["outputShape"]))).take(2).count()>=2}
fn role_assignments(stage:&Value,mapping:&Value,limit:u64,c:&AtomicBool)->R<Vec<(BTreeMap<String,String>,u64)>>{
 let Some(fields)=stage["inputShape"]["fields"].as_object().filter(|f|!f.is_empty()&&f.values().all(|v|v["optional"]!=true))else{return Ok(vec![]);};
 let mut choices=vec![];for(role,shape)in fields{
  let mut options=mapping["inputRoles"].as_array().into_iter().flatten().filter(|r|r["shape"]["optional"]!=true&&possible(&r["shape"],shape)).filter_map(|r|Some((r["role"].as_str()?.to_owned(),if canon(r["role"].as_str()?)==canon(role){20}else{0}))).collect::<Vec<_>>();
  options.sort_by_key(|r|(std::cmp::Reverse(r.1),r.0.clone()));if options.is_empty(){return Ok(vec![]);}choices.push((role.clone(),options));
 }choices.sort_by_key(|r|(r.1.len(),r.0.clone()));
 fn dfs(choices:&[(String,Vec<(String,u64)>)],at:usize,chosen:&mut BTreeMap<String,String>,score:u64,out:&mut Vec<(BTreeMap<String,String>,u64)>,bytes:&mut u64,limit:u64,c:&AtomicBool)->R<()>{
  stop(c)?;if at==choices.len(){let n=engineering::resident_bytes(&json!(chosen))?.saturating_mul(2);*bytes=bytes.saturating_add(n);if *bytes>limit{return Err(format!("E_RESOURCE: cross-family anonymous role correspondence needs at least {} physical bytes",bytes.saturating_mul(4)));}out.push((chosen.clone(),score));return Ok(());}
  let(role,options)=&choices[at];for (current,rank)in options{if chosen.contains_key(current){continue;}chosen.insert(current.clone(),role.clone());dfs(choices,at+1,chosen,score.saturating_add(*rank),out,bytes,limit,c)?;chosen.remove(current);}Ok(())
 }
 let mut out=vec![];let mut bytes=0u64;dfs(&choices,0,&mut BTreeMap::new(),0,&mut out,&mut bytes,limit,c)?;Ok(out)
}
#[derive(Clone)]struct Donor{basis:Value,slots:BTreeMap<String,String>,score:u64,pins:BTreeSet<String>,family:String,program:String}
fn inventory(q:&Value,mapping:&Value,corpus:&Value,c:&AtomicBool)->R<Vec<Value>>{
 let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(64<<20);let mut bytes=0u64;let mut groups=BTreeMap::<String,Vec<Donor>>::new();
 for(name,cap)in q["skills"].as_object().into_iter().flatten(){
  stop(c)?;if !name.starts_with("project:")&&!name.starts_with("transient-study:"){continue;}let Some((stage,output))=eligible(cap)else{continue;};
  if !possible(&stage["outputShape"]["fields"][output],&mapping["outputShape"]){continue;}
  let source=format!("acquired-skill:{name}:{}:{}",cap["digest"],stage["id"]);let Some(admitted)=corpus.as_array().into_iter().flatten().find(|r|r["sourceRoot"]==source&&r["program"]==stage["program"])else{continue;};
  native_skill::validate_capsule(cap)?;let pins=assessment_pins(stage);let family=sha(&stage["sourceObjective"].to_string());let program=stage["programDigest"].as_str().unwrap_or("").to_owned();
  let basis=json!({"capabilityId":name,"capsuleDigest":cap["digest"],"stageProgramDigest":program,"actualSourceInventoryDigest":sha(&admitted.to_string()),"originalSourceExampleDigest":sha(&stage["sourceExamples"].to_string()),"originalOutputRole":output,"actualIndependentOutcomeContentPins":pins,"actualOriginalSourceFamily":family});
  for(slots,score)in role_assignments(stage,mapping,memory/4,c)?{
   let key=json!(slots.keys().collect::<Vec<_>>()).to_string();let row=Donor{basis:basis.clone(),slots,score,pins:pins.clone(),family:family.clone(),program:program.clone()};
   bytes=bytes.saturating_add(engineering::resident_bytes(&json!([row.basis,row.slots]))?.saturating_mul(2));if bytes>memory/3{return Err(format!("E_RESOURCE: cross-family anonymous source inventory needs at least {} physical bytes",bytes.saturating_mul(3)));}groups.entry(key).or_default().push(row);
  }
 }
 let mut plans=vec![];for group in groups.into_values(){for i in 0..group.len(){for j in i+1..group.len(){
  stop(c)?;let a=&group[i];let b=&group[j];if a.program==b.program||a.family==b.family||!a.pins.is_disjoint(&b.pins){continue;}
  let body=json!({"first":a.basis,"second":b.basis,"firstOriginalRolesByCurrentRole":a.slots,"secondOriginalRolesByCurrentRole":b.slots,"literalRolePreference":a.score+b.score});
  bytes=bytes.saturating_add(engineering::resident_bytes(&body)?.saturating_mul(2));if bytes>memory/2{return Err(format!("E_RESOURCE: cross-family paired role inventory needs at least {} physical bytes",bytes.saturating_mul(2)));}
  let digest=sha(&body.to_string());plans.push(json!({"body":body,"digest":digest}));
 }}}
 plans.sort_by_key(|p|(std::cmp::Reverse(p["body"]["literalRolePreference"].as_u64().unwrap_or(0)),p["digest"].as_str().unwrap_or("").to_owned()));Ok(plans)
}

struct StructuralSource<'a>{stage:&'a Value,basis:Value,content:BTreeSet<String>,roots:BTreeSet<String>,family:String,program:String}
impl StructuralSource<'_>{fn role_shape(&self)->&Value{let reduced=&self.basis["actualOriginalSourceResultDependencyClosure"]["body"]["actualReducedOriginalInputShape"];if reduced.is_object(){reduced}else{&self.stage["inputShape"]}}}
fn structural_sources<'a>(q:&'a Value,mapping:&Value,corpus:&Value,c:&AtomicBool,mode:u8)->R<Vec<StructuralSource<'a>>>{
 let current_tables=super::mapping_tables(mapping,false);let current_content=current_tables.iter().flat_map(|r|super::witness_pins(r)).collect::<BTreeSet<_>>();let current_roots=current_tables.iter().filter_map(|r|r["sourceId"].as_str()).collect::<BTreeSet<_>>();let mut result=Vec::new();
 if current_content.is_empty(){return Ok(result);}
 for(name,cap)in q["skills"].as_object().into_iter().flatten(){stop(c)?;if !name.starts_with("project:")&&!name.starts_with("transient-study:"){continue;}
  let legacy=eligible(cap).filter(|(stage,output)|possible(&stage["outputShape"]["fields"][*output],&mapping["outputShape"]));
  let projected=if mode>0{output_projection::qualified_stage(cap).filter(|stage|output_projection::available(stage,&mapping["outputShape"])||mode==2&&legacy.is_some())}else{None};
  let Some(stage)=legacy.map(|(stage,_)|stage).or(projected)else{continue;};
  let source=format!("acquired-skill:{name}:{}:{}",cap["digest"],stage["id"]);let Some(admitted)=corpus.as_array().into_iter().flatten().find(|r|r["sourceRoot"]==source&&r["program"]==stage["program"])else{continue;};native_skill::validate_capsule(cap)?;
  let pins=assessment_pins(stage);let family=sha(&stage["sourceObjective"].to_string());let program=stage["programDigest"].as_str().unwrap_or("").to_owned();let content=admitted["sourceContentLineage"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect::<BTreeSet<_>>();let roots=admitted["sourceLineage"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect::<BTreeSet<_>>();
  if content.is_empty()||roots.is_empty()||!pins.is_subset(&content)||!content.is_disjoint(&current_content)||roots.iter().any(|r|current_roots.contains(r.as_str())){continue;}
  let common=json!({"capabilityId":name,"capsuleDigest":cap["digest"],"stageProgramDigest":program,"actualSourceInventoryDigest":sha(&admitted.to_string()),"originalSourceExampleDigest":sha(&stage["sourceExamples"].to_string()),"actualIndependentOutcomeContentPins":pins,"actualOriginalSourceFamily":family,"actualCompleteOriginalSourceContentPins":content,"actualCompleteOriginalSourceRoots":roots});
  if let Some((_,output))=legacy{let mut basis=common.clone();basis["originalOutputRole"]=json!(output);result.push(StructuralSource{stage,basis,content:content.clone(),roots:roots.clone(),family:family.clone(),program:program.clone()});}
  if projected.is_some(){let projections=if mode==2{output_projection::candidates_for_slice(stage,&mapping["outputShape"],c)?}else{output_projection::candidates(stage,&mapping["outputShape"],c)?};for proof in projections{
   let Some(top)=output_projection::top_role(&proof)else{continue;};let mut basis=common.clone();basis["originalOutputRole"]=json!(top);basis["actualOriginalQualifiedOutputRoleProjection"]=proof;output_projection::validate_basis(&basis["actualOriginalQualifiedOutputRoleProjection"],&basis)?;
   let path=basis["actualOriginalQualifiedOutputRoleProjection"]["body"]["actualOriginalOutputRolePath"].as_str().unwrap_or("");
   let legacy_whole=legacy.is_some_and(|(_,role)|path==format!("/{}",esc(role)));
   if !legacy_whole{result.push(StructuralSource{stage,basis:basis.clone(),content:content.clone(),roots:roots.clone(),family:family.clone(),program:program.clone()});}
   if mode==2{basis["actualPendingSourceDependencyClosureProjection"]=json!(true);result.push(StructuralSource{stage,basis,content:content.clone(),roots:roots.clone(),family:family.clone(),program:program.clone()});}
  }}
 }Ok(result)
}
/// Reopen the exact frozen source-slice inventory without repeating
/// static analysis of every unrelated program on each small search grant.
fn cached_structural_sources<'a>(q:&'a Value,corpus:&Value,rows:&Value)->R<Vec<StructuralSource<'a>>>{
 let mut result=Vec::new();for basis in rows.as_array().ok_or("E_INTEGRITY: frozen native dependency source inventory")?{
  let id=st(basis,"capabilityId")?;let cap=&q["skills"][id];let [stage]=cap["body"]["stages"].as_array().ok_or("E_SCOPE: original frozen dependency carrier unavailable")?.as_slice()else{return Err("E_SCOPE: frozen source carrier stage changed".into());};
  let root=format!("acquired-skill:{id}:{}:{}",cap["digest"],stage["id"]);let admitted=corpus.as_array().into_iter().flatten().find(|r|r["sourceRoot"]==root&&r["program"]==stage["program"]).ok_or("E_SCOPE: original dependency carrier no longer admitted")?;
  if basis["capsuleDigest"]!=cap["digest"]||basis["stageProgramDigest"]!=stage["programDigest"]||basis["actualSourceInventoryDigest"]!=sha(&admitted.to_string()){return Err("E_INTEGRITY: original frozen dependency carrier source changed".into());}
  let content=admitted["sourceContentLineage"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect::<BTreeSet<_>>();let roots=admitted["sourceLineage"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect::<BTreeSet<_>>();
  if basis["actualCompleteOriginalSourceContentPins"]!=json!(content)||basis["actualCompleteOriginalSourceRoots"]!=json!(roots){return Err("E_INTEGRITY: frozen dependency source exact lineage changed".into());}
  if basis["actualOriginalQualifiedOutputRoleProjection"].is_object(){output_projection::validate_basis(&basis["actualOriginalQualifiedOutputRoleProjection"],basis)?;}
  if basis["actualOriginalSourceResultDependencyClosure"].is_object(){dependency_slice::validate_basis(&basis["actualOriginalSourceResultDependencyClosure"],basis)?;}
  result.push(StructuralSource{stage,basis:basis.clone(),content,roots,family:st(basis,"actualOriginalSourceFamily")?.to_owned(),program:st(basis,"stageProgramDigest")?.to_owned()});
 }Ok(result)
}
struct StructuralPlanBatch{plan:Option<Value>,frontier:Value,complete:bool,blocker:Value}
/// Enumerate two independently admitted source procedures at a time; the
/// first actual role cut constrains the second cut's current slot set.
/// Preserve both live assignment frontiers across Work grants instead of
/// allocating or re-enumerating the Cartesian product of every donor map.
/// Actual dependency slicing work proceeds source by source under a
/// renewable physical grant. Completed source analyses survive a later
/// expensive carrier instead of repeatedly rebuilding the entire catalog.
fn build_dependency_inventory(q:&Value,mapping:&Value,corpus:&Value,prior:&Value,grant:&Value,scope:&Value,c:&AtomicBool)->R<StructuralPlanBatch>{
 let mut draft=if prior.is_null(){
  let candidates=structural_sources(q,mapping,corpus,c,2)?;let mut pending=Vec::new();let mut accepted=Vec::new();for row in candidates{if row.basis["actualPendingSourceDependencyClosureProjection"]==true{pending.push(row.basis);}else{accepted.push(row.basis);}}
  json!({"actualFrozenDependencySourceInventoryScope":scope,"actualPendingSourceDependencyCandidates":pending,"actualAcceptedSourceDependencyCandidates":accepted,"actualDependencyCandidateAt":0})
 }else{prior.clone()};
 if draft["actualFrozenDependencySourceInventoryScope"]!=*scope{return Err("E_SCOPE: original pending dependency carrier inventory changed".into());}
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let mut work=grant["steps"].as_u64().unwrap_or(4096);
 let mut blocker=Value::Null;
 while work>0{
  stop(c)?;let at=draft["actualDependencyCandidateAt"].as_u64().unwrap_or(u64::MAX)as usize;let pending=draft["actualPendingSourceDependencyCandidates"].as_array().ok_or("E_INTEGRITY: pending dependency source inventory")?;
  if at>pending.len(){return Err("E_INTEGRITY: dependency source inventory frontier".into());}if at==pending.len(){break;}
  let extent=engineering::resident_bytes(&draft)?.saturating_mul(2);if extent>=memory{blocker=json!({"kind":"memory","minimumMemoryBytes":extent.saturating_add(1)});break;}
  let mut basis=pending[at].clone();let one=json!([basis]);let reopened=cached_structural_sources(q,corpus,&one)?;let [source]=reopened.as_slice()else{return Err("E_INTEGRITY: exact pending dependency source carrier missing".into());};
  // This scan only reads actual acquired source code. No independent
  // outcomes or candidate execution occur during source inventory fitting.
  let found=dependency_slice::discover(source.stage,&basis["actualOriginalQualifiedOutputRoleProjection"],work,c);
  let (slice,used)=match found{Ok(result)=>result,Err(e)if e.starts_with("E_RESOURCE")=>{blocker=json!({"kind":"work-grant","actualSourceDependencyInventoryAllocationDeferred":true,"minimumSteps":grant["steps"].as_u64().unwrap_or(4096).saturating_mul(2),"detail":e});break;},Err(e)=>return Err(e)};
  work=work.saturating_sub(used.max(1));draft["actualDependencyCandidateAt"]=json!(at+1);
  if let Some(slice)=slice{basis.as_object_mut().unwrap().remove("actualPendingSourceDependencyClosureProjection");basis["actualOriginalSourceResultDependencyClosure"]=slice;dependency_slice::validate_basis(&basis["actualOriginalSourceResultDependencyClosure"],&basis)?;draft["actualAcceptedSourceDependencyCandidates"].as_array_mut().ok_or("E_INTEGRITY: completed dependency sources")?.push(basis);}
 }
 let done=draft["actualDependencyCandidateAt"].as_u64().unwrap_or(0)as usize==draft["actualPendingSourceDependencyCandidates"].as_array().map_or(0,Vec::len);
 if done{let rows=draft["actualAcceptedSourceDependencyCandidates"].take();let basis=sha(&json!([mapping["mappingDigest"],rows]).to_string());let state=json!({"basis":basis,"first":0,"second":1,"firstCursor":null,"firstCut":null,"firstCutDone":false,"secondCursor":null,"secondCutDone":false,"complete":false,"actualFrozenDependencySourceInventory":rows,"actualFrozenDependencySourceInventoryScope":scope});return Ok(StructuralPlanBatch{plan:None,frontier:state,complete:false,blocker:Value::Null});}
 if blocker.is_null(){blocker=json!({"kind":"work-grant","actualRenewableDependencySourceInventoryProgress":true});}
 Ok(StructuralPlanBatch{plan:None,frontier:draft,complete:false,blocker})
}
fn structural_next_plan(q:&Value,mapping:&Value,corpus:&Value,prior:&Value,grant:&Value,c:&AtomicBool,mode:u8)->R<StructuralPlanBatch>{
 let work_limit=grant["steps"].as_u64().unwrap_or(4096).max(1);
 let inventory_scope=if mode==2{json!(sha(&json!([mapping["mappingDigest"],q["skills"].as_object().into_iter().flatten().map(|(n,cap)|json!([n,cap["digest"]])).collect::<Vec<_>>(),corpus]).to_string()))}else{Value::Null};
 if mode==2&&!prior["actualFrozenDependencySourceInventory"].is_array(){return build_dependency_inventory(q,mapping,corpus,prior,grant,&inventory_scope,c);}
 let sources=if mode==2{if prior["actualFrozenDependencySourceInventoryScope"]!=inventory_scope{return Err("E_SCOPE: original source dependency inventory changed".into());}cached_structural_sources(q,corpus,&prior["actualFrozenDependencySourceInventory"])?}else{structural_sources(q,mapping,corpus,c,mode)?};let basis=sha(&json!([mapping["mappingDigest"],sources.iter().map(|s|&s.basis).collect::<Vec<_>>()]).to_string());
 let mut s=if prior.is_null(){json!({"basis":basis,"first":0,"second":1,"firstCursor":null,"firstCut":null,"firstCutDone":false,"secondCursor":null,"secondCutDone":false,"complete":false})}else{prior.clone()};if s["basis"]!=basis{return Err("E_INTEGRITY: original structural behavioral source inventory changed".into());}if mode==2&&s["actualFrozenDependencySourceInventory"].is_null(){s["actualFrozenDependencySourceInventory"]=json!(sources.iter().map(|row|&row.basis).collect::<Vec<_>>());s["actualFrozenDependencySourceInventoryScope"]=inventory_scope;}
 let mut work=work_limit;let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let source_resident=sources.iter().map(|row|engineering::resident_bytes(&row.basis).map(|n|n.saturating_mul(2))).collect::<R<Vec<_>>>()?.into_iter().fold(0u64,u64::saturating_add);let mut plan=None;let mut blocker=Value::Null;
 let next_pair=|s:&mut Value|{s["second"]=json!(s["second"].as_u64().unwrap_or(1)+1);s["firstCursor"]=Value::Null;s["firstCut"]=Value::Null;s["firstCutDone"]=json!(false);s["secondCursor"]=Value::Null;s["secondCutDone"]=json!(false);};
 while s["complete"]!=true&&work>0{stop(c)?;let i=s["first"].as_u64().unwrap_or(u64::MAX)as usize;let j=s["second"].as_u64().unwrap_or(u64::MAX)as usize;
  if i>=sources.len(){s["complete"]=json!(true);break;}if j>=sources.len(){s["first"]=json!(i+1);s["second"]=json!(i+1);next_pair(&mut s);work-=1;continue;}if j<=i{return Err("E_INTEGRITY: structural source pair frontier".into());}
  let a=&sources[i];let b=&sources[j];let result_projection=a.basis["actualOriginalQualifiedOutputRoleProjection"].is_object()||b.basis["actualOriginalQualifiedOutputRoleProjection"].is_object();let dependency_projection=a.basis["actualOriginalSourceResultDependencyClosure"].is_object()||b.basis["actualOriginalSourceResultDependencyClosure"].is_object();if mode==1&&!result_projection||mode==2&&!dependency_projection||a.program==b.program||a.family==b.family||!a.content.is_disjoint(&b.content)||!a.roots.is_disjoint(&b.roots){next_pair(&mut s);work-=1;continue;}
  let overhead=engineering::resident_bytes(&s)?.saturating_mul(2).saturating_add(source_resident);if overhead>=memory{blocker=json!({"kind":"memory","minimumMemoryBytes":overhead.saturating_add(1)});break;}let child_memory=(memory-overhead)/3;
  if s["firstCut"].is_null(){if s["firstCutDone"]==true{next_pair(&mut s);work-=1;continue;}let found=structural_roles::next_assignment(a.role_shape(),mapping,None,&s["firstCursor"],work,child_memory,c)?;work=work.saturating_sub(found.used.max(1));s["firstCursor"]=found.cursor;s["firstCutDone"]=json!(found.complete);
    if let Some((slots,score))=found.assignment{ s["firstCut"]=json!({"slots":slots,"score":score});s["secondCursor"]=Value::Null;s["secondCutDone"]=json!(false);}
    else{if !found.complete{blocker=found.blocker;if let Some(bytes)=blocker["minimumMemoryBytes"].as_u64(){blocker["minimumMemoryBytes"]=json!(overhead.saturating_add(bytes.saturating_mul(3)));}break;}continue;}
  }
  if work==0{break;}if s["secondCutDone"]==true{s["firstCut"]=Value::Null;s["secondCursor"]=Value::Null;s["secondCutDone"]=json!(false);work-=1;continue;}
  let first:BTreeMap<String,String>=serde_json::from_value(s["firstCut"]["slots"].clone()).map_err(|_|"E_INTEGRITY: first current structural role cut".to_owned())?;let restrict=first.keys().cloned().collect::<BTreeSet<_>>();let found=structural_roles::next_assignment(b.role_shape(),mapping,Some(&restrict),&s["secondCursor"],work,child_memory,c)?;work=work.saturating_sub(found.used.max(1));s["secondCursor"]=found.cursor;s["secondCutDone"]=json!(found.complete);
  if let Some((second,score))=found.assignment{let nested=|slots:&BTreeMap<String,String>|slots.iter().any(|(a,b)|a.bytes().filter(|x|*x==b'/').count()>1||b.bytes().filter(|x|*x==b'/').count()>1);if !result_projection&&!nested(&first)&&!nested(&second){continue;}
    let mut body=json!({"first":a.basis,"second":b.basis,"firstOriginalRolesByCurrentRole":first,"secondOriginalRolesByCurrentRole":second,"literalRolePreference":s["firstCut"]["score"].as_u64().unwrap_or(0).saturating_add(score),"actualStructuralRoleProjectionVersion":1});if result_projection{body["actualNestedOutputRoleProjectionVersion"]=json!(1);}if dependency_projection{body["actualSourceDependencySliceVersion"]=json!(1);}plan=Some(json!({"digest":sha(&body.to_string()),"body":body}));break;
  }else if !found.complete{blocker=found.blocker;if let Some(bytes)=blocker["minimumMemoryBytes"].as_u64(){blocker["minimumMemoryBytes"]=json!(overhead.saturating_add(bytes.saturating_mul(3)));}break;}
 }
 if plan.is_none()&&s["complete"]!=true&&blocker.is_null(){blocker=json!({"kind":"work-grant"});}Ok(StructuralPlanBatch{plan,frontier:s.clone(),complete:s["complete"]==true,blocker})
}
fn rename_inputs(program:&Value,slots:&BTreeMap<String,String>,output:&str)->R<Value>{
 let mut program=program.clone();let body=program["body"]["fields"].get(output).cloned().ok_or("E_INTEGRITY: exact original behavioral operator output")?;program["body"]=body;
 let semantics=engineering::analyze_program(&program,None)?;
 let donor_to_slot=slots.iter().enumerate().map(|(i,(_,donor))|(donor.clone(),format!("/p{i}"))).collect::<BTreeMap<_,_>>();
 for n in semantics["nodes"].as_array().into_iter().flatten().filter(|n|n["operation"]=="input"){
  let ptr=st(n,"path")?;let expr=program.pointer_mut(ptr).ok_or("E_INTEGRITY: original native source operand span")?;let value=expr["path"].as_str().unwrap_or("");
  if value.is_empty(){*expr=json!({"op":"record","fields":donor_to_slot.iter().map(|(name,path)|(name.clone(),input(path))).collect::<BTreeMap<_,_>>()});}
  else{let tail=value.strip_prefix('/').ok_or("E_TYPE: original native input pointer")?;let(head,rest)=tail.split_once('/').unwrap_or((tail,""));let target=donor_to_slot.get(&unesc(head)).ok_or("E_SCOPE: original behavioral program reads an unbound external role")?;let new=if rest.is_empty(){target.clone()}else{format!("{target}/{rest}")};*expr=input(&new);}
 }
 engineering::validate_owned_execution(&program)?;Ok(program)
}
fn projected_input(v:&Value,slots:&BTreeMap<String,String>,historical:bool)->Option<Value>{
 let mut record=BTreeMap::new();for(i,(current,donor))in slots.iter().enumerate(){record.insert(format!("p{i}"),v.get(if historical{donor}else{current})?.clone());}Some(json!(record))
}
fn donor(q:&Value,basis:&Value,slots:&BTreeMap<String,String>,corpus:&Value,projected:bool,cache:&mut Value,work:u64,c:&AtomicBool)->R<(Value,Vec<Value>,Value,Value)>{
 let cap=&q["skills"][st(basis,"capabilityId")?];let projection=&basis["actualOriginalQualifiedOutputRoleProjection"];
 let(stage,role,path)=if projection.is_object(){
  if !projected{return Err("E_INTEGRITY: whole-result projection requires the reversible structural role route".into());}
  let stage=output_projection::qualified_stage(cap).ok_or("E_SCOPE: original independently qualified whole result unavailable")?;let path=output_projection::reopen(stage,projection,basis)?;(stage,st(basis,"originalOutputRole")?,Some(path))
 }else{let(stage,role)=eligible(cap).ok_or("E_SCOPE: original independently qualified behavioral carrier unavailable")?;(stage,role,None)};
 if cap["digest"]!=basis["capsuleDigest"]||stage["programDigest"]!=basis["stageProgramDigest"]||basis["originalOutputRole"]!=role||basis["originalSourceExampleDigest"]!=sha(&stage["sourceExamples"].to_string())||json!(assessment_pins(stage))!=basis["actualIndependentOutcomeContentPins"]{return Err("E_INTEGRITY: original independently qualified behavioral source changed".into());}
 let source=corpus.as_array().into_iter().flatten().find(|r|basis["actualSourceInventoryDigest"]==sha(&r.to_string())).ok_or("E_INTEGRITY: original admitted behavioral carrier source changed")?;
 if projected{let set=|r:&Value|r.as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect::<BTreeSet<_>>();if set(&basis["actualCompleteOriginalSourceContentPins"])!=set(&source["sourceContentLineage"])||set(&basis["actualCompleteOriginalSourceRoots"])!=set(&source["sourceLineage"]){return Err("E_INTEGRITY: original structural behavioral source lineage changed".into());}}
 let closure=&basis["actualOriginalSourceResultDependencyClosure"];
 let mut full_replay=Value::Null;let mut whole_cases=Vec::new();
 let program=if projected{if !structural_roles::valid_map(slots){return Err("E_SCOPE: original structural behavioral role map is not a disjoint tree cut".into());}if let Some(path)=path{
  let whole_projection=output_projection::project_program(&stage["program"],path)?;
  if closure.is_object(){
   let sliced=dependency_slice::reopen(stage,basis,cache,work,c)?;
   if !structural_roles::cut_covers(&closure["body"]["actualReducedOriginalInputShape"],&slots.values().cloned().collect::<BTreeSet<_>>()){return Err("E_SCOPE: original static source dependency cut incomplete".into());}
   full_replay=json!({"actualOriginalFullResultProgram":whole_projection,"actualOriginalWholeInputRequiredForSourceReplay":true,"actualOriginalDependencyClosureDigest":closure["digest"]});
   structural_roles::bind_original(&sliced,slots)?
  }else{structural_roles::bind_original(&whole_projection,slots)?}
 }else{if closure.is_object(){return Err("E_INTEGRITY: source dependency closure missing exact original output projection".into());}structural_roles::donor_program(&stage["program"],slots,role)?}}else{rename_inputs(&stage["program"],slots,role)?};let mut cases=Vec::new();let root=st(stage,"sourceRoot")?;
 for row in stage["sourceExamples"].as_array().into_iter().flatten(){
  stop(c)?;let reduced=if closure.is_object(){Some(dependency_slice::reduce_input(&row["input"],closure).ok_or("E_EVIDENCE: original exact dependency role not present in donor construction record")?)}else{None};
  let source_input=reduced.as_ref().unwrap_or(&row["input"]);
  let value=if projected{structural_roles::projected_input(source_input,slots,true)}else{projected_input(source_input,slots,true)};
  let Some(value)=value else{return Err("E_EVIDENCE: original mandatory behavioral role absent or structural reconstruction not exact".into());};
  let Some(output)=(if let Some(path)=path{row["output"].pointer(path)}else{row["output"].get(role)})else{return Err("E_EVIDENCE: exact original behavioral carrier output absent".into());};
  if path.is_some(){native_skill::validate_observed_value(output,&projection["body"]["actualProjectedOutputShape"],"original independently qualified carrier result role")?;}
  let id=if let Some(path)=path{if closure.is_object(){sha(&json!([basis["capsuleDigest"],row["sourceRowDigest"],slots,path,projection["digest"],closure["digest"]]).to_string())}else{sha(&json!([basis["capsuleDigest"],row["sourceRowDigest"],slots,path,projection["digest"]]).to_string())}}else{sha(&json!([basis["capsuleDigest"],row["sourceRowDigest"],slots]).to_string())};
  if closure.is_object(){whole_cases.push(json!({"id":sha(&json!([id,"whole-original-input-replay-only"]).to_string()),"sourceRoot":root,"partition":"fit","input":row["input"],"output":output,"actualCorrespondingReducedOriginalCaseId":id,"actualOriginalDonorFullInputDigest":sha(&row["input"].to_string()),"actualOriginalReducedInputDigest":sha(&value.to_string())}));}
  cases.push(json!({"id":id,"sourceRoot":root,"partition":"fit","input":value,"output":output}));
 }
 if cases.iter().map(|r|r["input"].to_string()).collect::<BTreeSet<_>>().len()<2||cases.iter().map(|r|r["output"].to_string()).collect::<BTreeSet<_>>().len()<2{return Err("E_EVIDENCE: original behavioral carrier lacks distinct observed input and output variation".into());}
 if full_replay.is_object(){full_replay["actualOriginalWholeSourceReplayCases"]=json!(whole_cases);}Ok((program,cases,source.clone(),full_replay))
}
fn consistent(rows:&[Value])->bool{
 let mut known=BTreeMap::new();for r in rows{let key=sha(&r["input"].to_string());if known.insert(key,&r["output"]).is_some_and(|v|v!=&r["output"]){return false;}}true
}
fn prepare(q:&Value,plan:&Value,mapping:&Value,corpus:&Value,fit:&[Value],cache:&mut Value,work:u64,c:&AtomicBool)->R<Option<Value>>{
 let b=&plan["body"];let projected=b["actualStructuralRoleProjectionVersion"]==1;let slots=|v:&Value|->R<BTreeMap<String,String>>{serde_json::from_value(v.clone()).map_err(|_|"E_INTEGRITY: original typed anonymous role selection".into())};
 let a=slots(&b["firstOriginalRolesByCurrentRole"])?;let z=slots(&b["secondOriginalRolesByCurrentRole"])?;
 if a.keys().ne(z.keys()){return Err("E_INTEGRITY: behavior abstraction current slot identities changed".into());}
 let (first,first_cases,first_source,first_full)=match donor(q,&b["first"],&a,corpus,projected,cache,work,c){Ok(r)=>r,Err(e)if !e.starts_with("E_INTEGRITY")&&!e.starts_with("E_CANCELLED")&&!e.starts_with("E_RESOURCE")=>return Ok(None),Err(e)=>return Err(e)};
 let (second,second_cases,second_source,second_full)=match donor(q,&b["second"],&z,corpus,projected,cache,work,c){Ok(r)=>r,Err(e)if !e.starts_with("E_INTEGRITY")&&!e.starts_with("E_CANCELLED")&&!e.starts_with("E_RESOURCE")=>return Ok(None),Err(e)=>return Err(e)};
 let mut current=vec![];for r in fit{let observed=if projected{structural_roles::projected_input(&r["input"],&a,false)}else{projected_input(&r["input"],&a,false)};let Some(value)=observed else{return Ok(None);};current.push(json!({"id":r["id"],"sourceRoot":r["sourceRoot"],"partition":"fit","input":value,"output":r["output"]}));}
 let all=first_cases.iter().chain(&second_cases).chain(&current).cloned().collect::<Vec<_>>();if !consistent(&all){return Ok(None);}
 let canonical_roles=a.keys().enumerate().map(|(i,name)|{
  let shape=native_skill::shape(&all.iter().filter_map(|r|r["input"].get(&format!("p{i}"))).collect::<Vec<_>>())?;
  Ok(json!({"role":format!("p{i}"),"shape":shape,"type":super::grammar_type(&shape).ok_or("E_TYPE: anonymous operator role type")?,"actualCurrentRole":name}))
 }).collect::<R<Vec<_>>>()?;
 let mut canonical=mapping.clone();canonical["inputRoles"]=json!(canonical_roles);
 let mut source_rows=vec![];for (program,source)in [(&first,&first_source),(&second,&second_source)]{
  let root=format!("anonymous-original-carrier:{}",sha(&json!([source["sourceRoot"],program]).to_string()));let mut source=json!({"sourceRoot":root,"sourceLineage":source["sourceLineage"],"sourceContentLineage":source["sourceContentLineage"],"retainedSourceEvidence":source["retainedSourceEvidence"],"program":program});let shapes=json!({"kind":"record","fields":canonical_roles.iter().map(|r|(r["role"].as_str().unwrap_or("").to_owned(),r["shape"].clone())).collect::<BTreeMap<_,_>>()});source["inputTypes"]=program_abstraction::input_types(&shapes);source_rows.push(source);
 }
 // Anonymous operand projections are dataflow declarations, not sample
 // values or an algorithm template.
 for r in &canonical_roles{let path=format!("/{}",st(r,"role")?);let root=format!("source-behavioral-abstraction-slot:{}",sha(&json!([plan["digest"],path,r["shape"]]).to_string()));source_rows.push(json!({"sourceRoot":root,"program":engineering::program(input(&path),&BTreeMap::new()),"inputTypes":{(path):r["type"]}}));}
 let mut prepared=json!({"firstProgram":first,"secondProgram":second,"firstCases":first_cases,"secondCases":second_cases,"currentCases":current,"pooledFit":all,"canonicalMapping":canonical,"canonicalRoleMap":a.keys().enumerate().map(|(i,name)|(format!("p{i}"),name.clone())).collect::<BTreeMap<_,_>>(),"sourceCorpus":source_rows});
 if first_full.is_object(){prepared["firstOriginalWholeResultReplay"]=first_full;}if second_full.is_object(){prepared["secondOriginalWholeResultReplay"]=second_full;}
 Ok(Some(prepared))
}
fn literal_set(program:&Value)->BTreeSet<String>{
 fn pattern(v:&Value,out:&mut BTreeSet<String>){match v{Value::Array(a)=>for x in a{pattern(x,out)},Value::Object(o)=>{if !o.contains_key("$var"){for x in o.values(){pattern(x,out)}}},_=>{out.insert(v.to_string());}}}
 fn walk(v:&Value,out:&mut BTreeSet<String>){if v["op"]=="const"{out.insert(v["value"].to_string());return;}match v{Value::Array(a)=>for x in a{walk(x,out)},Value::Object(o)=>for(k,x)in o{if v["op"]=="match"&&k=="pattern"{pattern(x,out)}else{walk(x,out)}},_=>{}}}let mut out=BTreeSet::new();walk(program,&mut out);out
}
fn restricted_grammar(grammar:&Value,prepared:&Value)->R<Value>{
 let a=literal_set(&prepared["firstProgram"]);let z=literal_set(&prepared["secondProgram"]);let mut allowed=a.intersection(&z).cloned().collect::<BTreeSet<_>>();
 for v in [json!(0),json!(1),json!(-1),json!(true),json!(false),Value::Null,json!([]),json!({})]{allowed.insert(v.to_string());}
 let mut out=grammar.clone();let good=|p:&Value|literal_set(p).is_subset(&allowed);
 fn calls(v:&Value,out:&mut BTreeSet<String>){if v["op"]=="const"{return;}if v["op"]=="call"{if let Some(n)=v["name"].as_str(){out.insert(n.into());}}
  match v{Value::Array(a)=>for x in a{calls(x,out)},Value::Object(o)=>for(k,x)in o{if v["op"]!="match"||k!="pattern"{calls(x,out)}},_=>{}}}
 let functions=out["functions"].as_object_mut().ok_or("E_INTEGRITY: anonymous source grammar functions")?;functions.retain(|_,f|good(f));
 loop{let names=functions.keys().cloned().collect::<BTreeSet<_>>();let old=functions.len();functions.retain(|_,f|{let mut deps=BTreeSet::new();calls(f,&mut deps);deps.is_subset(&names)});if old==functions.len(){break;}}
 let names=functions.keys().cloned().collect::<BTreeSet<_>>();let productions=out["productions"].as_array_mut().ok_or("E_INTEGRITY: anonymous source grammar productions")?;
 productions.retain(|p|{let mut deps=BTreeSet::new();calls(&p["template"],&mut deps);good(&p["template"])&&deps.is_subset(&names)});
 let out=super::augment_structural_grammar(&out,&prepared["canonicalMapping"])?;super::super::intrinsic_grammar::augment(&out,&prepared["canonicalMapping"])
}
fn adapted(anonymous:&Value,plan:&str,role_map:&Value,projected:bool)->R<Value>{
 let (functions,entry)=engineering::link_pure_mechanism(anonymous,&format!("new-cross-family-behavior-principle:{plan}"))?;
 let args=role_map.as_object().ok_or("E_INTEGRITY: anonymous current source operand map")?.iter().map(|(slot,role)|{let role=role.as_str().ok_or("E_INTEGRITY: concrete current role")?;let path=if projected{role.to_owned()}else{format!("/{}",esc(role))};Ok((slot.clone(),input(&path)))}).collect::<R<BTreeMap<_,_>>>()?;
 let program=engineering::program(json!({"op":"call","name":entry,"args":[{"op":"record","fields":args}]}),&functions);engineering::validate_owned_execution(&program)?;Ok(program)
}
/// Reconstruct a compact, value-free pairing of actual full-source and
/// dependency-reduced source executions before retaining a candidate. The
/// two outputs must independently match the same original projected value.
fn dual_source_replay(prepared:&Value,witnesses:&Value,plan:&Value)->R<Value>{
 let mut carriers=Vec::new();for (source,whole,direction,cut_direction) in [("first","firstOriginalWholeResultReplay","first-unsliced-carrier-on-exact-whole-original-source-fit","first-sliced-carrier-on-exact-reduced-original-source-fit"),("second","secondOriginalWholeResultReplay","second-unsliced-carrier-on-exact-whole-original-source-fit","second-sliced-carrier-on-exact-reduced-original-source-fit")]{
  let basis=&plan[source];let closure=&basis["actualOriginalSourceResultDependencyClosure"];if !closure.is_object(){continue;}
  let full=&prepared[whole];if full["actualOriginalDependencyClosureDigest"]!=closure["digest"]{return Err("E_INTEGRITY: original full-source dependency replay identity changed".into());}
  let mut pairs=Vec::new();for row in full["actualOriginalWholeSourceReplayCases"].as_array().ok_or("E_INTEGRITY: exact full-source fit replay rows")?{
   let find=|id:&Value,dir:&str|witnesses.as_array().into_iter().flatten().find(|r|r["actualOriginalCaseId"]==*id&&r["actualDirection"]==dir);
   let before=find(&row["id"],direction).ok_or("E_EVIDENCE: original full-source projected result not replayed")?;
   let after=find(&row["actualCorrespondingReducedOriginalCaseId"],cut_direction).ok_or("E_EVIDENCE: exact dependency-reduced source result not replayed")?;
   if before["actualObservedCrossFamilyBehaviorMatched"]!=true||after["actualObservedCrossFamilyBehaviorMatched"]!=true||before["actualAbstractInputDigest"]!=row["actualOriginalDonorFullInputDigest"]||after["actualAbstractInputDigest"]!=row["actualOriginalReducedInputDigest"]||
      before["actualExpectedAbstractOutputDigest"]!=after["actualExpectedAbstractOutputDigest"]||before["actualAbstractOutputDigest"]!=after["actualAbstractOutputDigest"]||before["actualAbstractOutputDigest"]!=before["actualExpectedAbstractOutputDigest"]{
    return Err("E_EVIDENCE: original full/sliced source result comparison did not establish exact retained behavior".into());
   }
   pairs.push(json!({"actualOriginalFullSourceCaseId":before["actualOriginalCaseId"],"actualOriginalReducedSourceCaseId":after["actualOriginalCaseId"],"actualFullSourceNativeReceiptDigest":before["actualNativeReceiptDigest"],"actualReducedSourceNativeReceiptDigest":after["actualNativeReceiptDigest"],"actualSameProjectedOriginalOutcomeDigest":before["actualExpectedAbstractOutputDigest"],"actualFullInputDigest":before["actualAbstractInputDigest"],"actualReducedInputDigest":after["actualAbstractInputDigest"]}));
  }
  carriers.push(json!({"actualOriginalCarrierPosition":source,"actualOriginalDependencyClosureDigest":closure["digest"],"actualOriginalPairedSourceResultWitnesses":pairs,"actualWholeAndReducedOriginalConstructionBehaviorMatched":true}));
 }
 if carriers.is_empty(){return Ok(Value::Null);}
 let body=json!({"schema":"asterion.control.original-whole-and-dependency-reduced-source-replay/1","actualOriginalSelectedPlanDigest":sha(&plan.to_string()),"actualPairedCarrierWitnesses":carriers,"actualIndependentOutcomeLabelsUsed":false,"actualHistoricalValuesRetained":false,"externalEffectsAuthorized":false});
 Ok(json!({"digest":sha(&body.to_string()),"body":body}))
}
fn validate_dual_source_replay(proof:&Value,plan:&Value)->R<()>{
 let b=&proof["body"];if proof["digest"]!=sha(&b.to_string())||b["schema"]!="asterion.control.original-whole-and-dependency-reduced-source-replay/1"||b["actualOriginalSelectedPlanDigest"]!=sha(&plan.to_string())||b["actualIndependentOutcomeLabelsUsed"]!=false||b["actualHistoricalValuesRetained"]!=false||b["externalEffectsAuthorized"]!=false{return Err("E_INTEGRITY: exact source result slice dual replay receipt changed".into());}
 let rows=b["actualPairedCarrierWitnesses"].as_array().ok_or("E_EVIDENCE: original whole and reduced source carrier replay witnesses")?;let mut positions=BTreeSet::new();
 for row in rows{let position=st(row,"actualOriginalCarrierPosition")?;if !matches!(position,"first"|"second")||!positions.insert(position){return Err("E_INTEGRITY: duplicate source dependency replay carrier".into());}
  let closure=&plan[position]["actualOriginalSourceResultDependencyClosure"];if !closure.is_object()||row["actualOriginalDependencyClosureDigest"]!=closure["digest"]||row["actualWholeAndReducedOriginalConstructionBehaviorMatched"]!=true{return Err("E_SCOPE: unrelated source dependency replay receipt".into());}
  let pairs=row["actualOriginalPairedSourceResultWitnesses"].as_array().ok_or("E_EVIDENCE: original paired replay cases")?;if pairs.len()as u64!=closure["body"]["actualOriginalSourceExampleCount"].as_u64().unwrap_or(0){return Err("E_EVIDENCE: not every original source example was replayed on full and reduced carrier".into());}let mut full=BTreeSet::new();let mut reduced=BTreeSet::new();
  for p in pairs{if ["actualOriginalFullSourceCaseId","actualOriginalReducedSourceCaseId","actualFullSourceNativeReceiptDigest","actualReducedSourceNativeReceiptDigest","actualSameProjectedOriginalOutcomeDigest","actualFullInputDigest","actualReducedInputDigest"].iter().any(|k|p[*k].as_str().is_none_or(|v|v.len()!=64||!v.bytes().all(|b|b.is_ascii_hexdigit())))||!full.insert(st(p,"actualOriginalFullSourceCaseId")?)||!reduced.insert(st(p,"actualOriginalReducedSourceCaseId")?){return Err("E_INTEGRITY: original paired source result observation identity changed".into());}}
 }
 if positions!=["first","second"].into_iter().filter(|p|plan[*p]["actualOriginalSourceResultDependencyClosure"].is_object()).collect::<BTreeSet<_>>(){return Err("E_EVIDENCE: source dependency dual replay has missing carrier".into());}Ok(())
}
fn report(s:&Value,plans:usize)->Value{json!({"actualCrossFamilyBehavioralAbstractionPlanCount":plans,"actualStructuralRoleProjectionInventory":s["actualStructuralRoleProjectionInventory"]==true,"actualNestedOutputRoleProjectionInventory":s["actualNestedOutputRoleProjectionInventory"]==true,"actualDependencyClosureProjectionInventory":s["actualDependencyClosureProjectionInventory"]==true,"actualPriorFlatRolePlanCount":s["actualPriorFlatRolePlanCount"],"actualCompletedProjectedRolePlanCount":s["actualCompletedProjectedRolePlanCount"],"actualCompletedPlanCount":s["at"],"actualSourceFamilyExecutableContradictions":s["crossFailed"],"actualOriginalCrossFamilyCounterexampleWitnesses":s["negative"],"actualOriginalCrossFamilyCounterexampleWitnessTransportComplete":s["crossFailed"].as_u64().unwrap_or(0)==s["negative"].as_array().map_or(0,Vec::len)as u64,"actualCrossFamilyBehavioralCorrespondencesVerified":s["crossPassed"],"actualPooledSymbolicConstructionFailures":s["searchFailed"],"actualIndependentOutcomeLabelsConsulted":false,"actualHistoricalHeldExampleValuesReused":false,"externalEffectsAuthorized":false})}
fn advance(s:&mut Value){let next=s["at"].as_u64().unwrap_or(0)+1;let failed=s["crossFailed"].clone();let passed=s["crossPassed"].clone();let search=s["searchFailed"].clone();let basis=s["basis"].clone();let negative=s["negative"].take();let structural=s["actualStructuralRoleProjectionInventory"].clone();let prior=s["actualPriorFlatRolePlanCount"].clone();let frontier=s["actualProjectedRoleFrontier"].take();let nested_output_inventory=s["actualNestedOutputRoleProjectionInventory"]==true;let dependency_inventory=s["actualDependencyClosureProjectionInventory"]==true;let completed=s["actualCompletedProjectedRolePlanCount"].as_u64().unwrap_or(0);
 *s=json!({"schema":"asterion.control.cross-family-behavioral-abstraction-cursor/1","basis":basis,"at":next,"phase":"prepare","crossAt":0,"crossVm":null,"crossWitnesses":[],"crossFailed":failed,"crossPassed":passed,"searchFailed":search,"negative":negative,"child":null,"pooledCandidate":null,"wholeReplay":null});if structural==true{s["actualStructuralRoleProjectionInventory"]=structural;s["actualPriorFlatRolePlanCount"]=prior;s["actualProjectedRoleFrontier"]=frontier;s["actualCompletedProjectedRolePlanCount"]=json!(completed+1);if nested_output_inventory{s["actualNestedOutputRoleProjectionInventory"]=json!(true);}if dependency_inventory{s["actualDependencyClosureProjectionInventory"]=json!(true);}s["basis"]=Value::Null;s["at"]=json!(0);}}
fn suspend(s:&Value,plans:usize,blocker:Value)->Value{json!({"state":"suspended","checkpoint":s,"reason":blocker,"receipt":report(s,plans)})}
/// First establish cross-family behavior, then synthesize a fresh program
/// to satisfy *all* source-family cases plus fresh current fit. The actual
/// protected current assessment remains in the existing parent evaluator.
pub(super) fn resume(q:&Value,mapping:&Value,corpus:&Value,fit:&Value,checkpoint:&Value,grant:&Value,c:&AtomicBool)->R<Value>{
 let rows=fit.as_array().filter(|r|r.len()>=2&&r.iter().all(|x|x["partition"]=="fit")).ok_or("E_SCOPE: behavioral abstraction current fit partition")?;
 let projected=checkpoint["actualStructuralRoleProjectionInventory"]==true;
 let mut initial=checkpoint.clone();
 let plans=if projected{
  if initial["actualCurrentProjectedPlan"].is_null(){let result_projection=initial["actualNestedOutputRoleProjectionInventory"]==true;let dependency_projection=initial["actualDependencyClosureProjectionInventory"]==true;let mode=if dependency_projection{2}else if result_projection{1}else{0};
   let batch=match structural_next_plan(q,mapping,corpus,&initial["actualProjectedRoleFrontier"],grant,c,mode){Ok(batch)=>batch,Err(e)if mode==2&&e.starts_with("E_RESOURCE")=>return Ok(suspend(&initial,0,json!({"kind":"work-grant","actualSourceDependencyInventoryAllocationDeferred":true,"minimumSteps":grant["steps"].as_u64().unwrap_or(4096).saturating_mul(2),"detail":e}))),Err(e)=>return Err(e)};initial["actualProjectedRoleFrontier"]=batch.frontier;if batch.complete{if !result_projection{
    // Complete the established input-cut inventory before entering the
    // new result-projection agenda. Existing paused studies reopen their
    // exact historical cursor and never silently lose completed work.
    initial["actualNestedOutputRoleProjectionInventory"]=json!(true);initial["actualProjectedRoleFrontier"]=Value::Null;initial["basis"]=Value::Null;return Ok(suspend(&initial,0,Value::Null));
   }if !dependency_projection{initial["actualDependencyClosureProjectionInventory"]=json!(true);initial["actualProjectedRoleFrontier"]=Value::Null;initial["basis"]=Value::Null;return Ok(suspend(&initial,0,Value::Null));}return Ok(json!({"state":"exhausted","receipt":report(&initial,0)}));}
   let Some(plan)=batch.plan else{return Ok(suspend(&initial,0,batch.blocker));};initial["actualCurrentProjectedPlan"]=plan;return Ok(suspend(&initial,1,Value::Null));}
  vec![initial["actualCurrentProjectedPlan"].clone()]
 }else{match inventory(q,mapping,corpus,c){Ok(p)=>p,Err(e)if e.starts_with("E_RESOURCE")=>{let minimum=e.split_whitespace().find_map(|x|x.parse::<u64>().ok()).unwrap_or_else(||grant["memoryBytes"].as_u64().unwrap_or(64<<20).saturating_mul(2));return Ok(json!({"state":"suspended","checkpoint":checkpoint,"reason":{"kind":"memory","minimumMemoryBytes":minimum,"actualSourceFamilyRoleInventoryResourceFrontier":e}}));},Err(e)=>return Err(e)}};
 let basis=if projected{sha(&json!([plans,fit,"structural-role-projection-v1"]).to_string())}else{sha(&json!([plans,fit]).to_string())};let mut s=if initial.is_null(){json!({"schema":"asterion.control.cross-family-behavioral-abstraction-cursor/1","basis":basis,"at":0,"phase":"prepare","crossAt":0,"crossVm":null,"crossWitnesses":[],"crossFailed":0,"crossPassed":0,"searchFailed":0,"negative":[],"child":null,"pooledCandidate":null,"wholeReplay":null})}else{initial};
 if projected&&s["basis"].is_null()&&s["at"]==0&&s["phase"]=="prepare"{s["basis"]=json!(basis);}
 if s["schema"]!="asterion.control.cross-family-behavioral-abstraction-cursor/1"||s["basis"]!=basis{return Err("E_INTEGRITY: original cross-family behavioral source extent changed".into());}
 let mut skipped=0u64;let work_limit=grant["steps"].as_u64().unwrap_or(4096);
 let (at,prepared)=loop{
  let at=s["at"].as_u64().unwrap_or(u64::MAX)as usize;if at>plans.len(){return Err("E_INTEGRITY: behavioral abstraction plan frontier".into());}
  if at==plans.len(){if !projected{advance(&mut s);s["at"]=json!(0);s["basis"]=Value::Null;s["actualStructuralRoleProjectionInventory"]=json!(true);s["actualPriorFlatRolePlanCount"]=json!(plans.len());return Ok(suspend(&s,plans.len(),Value::Null));}return Ok(json!({"state":"exhausted","receipt":report(&s,plans.len())}));}
  stop(c)?;let prepared=match prepare(q,&plans[at],mapping,corpus,rows,&mut s["actualOriginalReopenedDependencyCodeCache"],work_limit,c){Ok(prepared)=>prepared,Err(e)if e.starts_with("E_RESOURCE")=>return Ok(suspend(&s,plans.len(),json!({"kind":"work-grant","actualOriginalDependencyClosureReopenDeferred":true,"minimumSteps":work_limit.saturating_mul(2),"detail":e}))),Err(e)=>return Err(e)};if let Some(prepared)=prepared{break (at,prepared);}
  if s["phase"]!="prepare"{return Err("E_INTEGRITY: previously prepared original behavioral alignment unavailable".into());}
  advance(&mut s);skipped=skipped.saturating_add(1);if projected||skipped>=work_limit{return Ok(suspend(&s,plans.len(),json!({"kind":"work-grant"})));}
 };
 let pin=sha(&prepared.to_string());let additional=engineering::resident_bytes(&json!([plans,prepared]))?.saturating_mul(2);let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);
 if additional>=memory{return Ok(suspend(&s,plans.len(),json!({"kind":"memory","minimumMemoryBytes":additional.saturating_add(1)})));}
 let mut local_grant=grant.clone();local_grant["memoryBytes"]=json!(memory-additional);local_grant["steps"]=json!(work_limit.saturating_sub(skipped));
 if s["phase"]=="prepare"{s["preparedDigest"]=json!(pin);s["phase"]=json!("cross-check");}
 if s["preparedDigest"]!=pin{return Err("E_INTEGRITY: exact original pooled behavioral construction changed".into());}
 // Cross-check each prior original construction row against the other
 // independently qualified executable. Source qualification is distinct
 // from this observed shared conditional behavior.
 let result_projection=plans[at]["body"]["actualNestedOutputRoleProjectionVersion"]==1;
 let first_full=&prepared["firstOriginalWholeResultReplay"];let second_full=&prepared["secondOriginalWholeResultReplay"];let first_direction=if first_full.is_object(){"first-sliced-carrier-on-exact-reduced-original-source-fit"}else{"first-full-carrier-on-original-projected-source-fit"};let second_direction=if second_full.is_object(){"second-sliced-carrier-on-exact-reduced-original-source-fit"}else{"second-full-carrier-on-original-projected-source-fit"};
 let comparisons=first_full["actualOriginalWholeSourceReplayCases"].as_array().into_iter().flatten().map(|r|(&first_full["actualOriginalFullResultProgram"],r,"first-unsliced-carrier-on-exact-whole-original-source-fit",true))
 .chain(second_full["actualOriginalWholeSourceReplayCases"].as_array().into_iter().flatten().map(|r|(&second_full["actualOriginalFullResultProgram"],r,"second-unsliced-carrier-on-exact-whole-original-source-fit",true)))
 .chain(prepared["firstCases"].as_array().unwrap().iter().filter(|_|result_projection).map(|r|(&prepared["firstProgram"],r,first_direction,true)))
 .chain(prepared["secondCases"].as_array().unwrap().iter().filter(|_|result_projection).map(|r|(&prepared["secondProgram"],r,second_direction,true)))
 .chain(prepared["firstCases"].as_array().unwrap().iter().map(|r|(&prepared["secondProgram"],r,"second-program-on-first-source-family",true)))
 .chain(prepared["secondCases"].as_array().unwrap().iter().map(|r|(&prepared["firstProgram"],r,"first-program-on-second-source-family",true)))
 .chain(prepared["currentCases"].as_array().unwrap().iter().map(|r|(&prepared["firstProgram"],r,"first-program-on-fresh-current-construction",false)))
 .chain(prepared["currentCases"].as_array().unwrap().iter().map(|r|(&prepared["secondProgram"],r,"second-program-on-fresh-current-construction",false))).collect::<Vec<_>>();
 match s["phase"].as_str(){
 Some("cross-check")=>{
  let mut work=local_grant["steps"].as_u64().unwrap_or(4096);
  while work>0{
   stop(c)?;let i=s["crossAt"].as_u64().unwrap_or(u64::MAX)as usize;
   if i>comparisons.len()||s["crossWitnesses"].as_array().is_none_or(|a|a.len()!=i||a.iter().zip(&comparisons).any(|(w,(_,r,direction,strict))|w["actualOriginalCaseId"]!=r["id"]||w["actualDirection"]!=*direction||w["actualOriginalSourceRoot"]!=r["sourceRoot"]||w["actualAbstractInputDigest"]!=sha(&r["input"].to_string())||w["actualExpectedAbstractOutputDigest"]!=sha(&r["output"].to_string())||w["actualSourceFamilyComparisonRequired"]!=*strict||!w["actualObservedCrossFamilyBehaviorMatched"].is_boolean()||*strict&&w["actualObservedCrossFamilyBehaviorMatched"]!=true||w["actualNativeReceiptDigest"].as_str().is_none_or(|d|d.len()!=64))){return Err("E_INTEGRITY: behavioral cross-family comparison frontier".into());}
   if i==comparisons.len(){
    // Historical agreement alone is insufficient relevance to a new
    // objective. Require observed current fit support, but allow a new
    // generalized law to correct other current source counterexamples.
    if !s["crossWitnesses"].as_array().unwrap().iter().any(|r|r["actualSourceFamilyComparisonRequired"]==false&&r["actualObservedCrossFamilyBehaviorMatched"]==true){s["searchFailed"]=json!(s["searchFailed"].as_u64().unwrap_or(0)+1);advance(&mut s);return Ok(suspend(&s,plans.len(),Value::Null));}
    s["crossPassed"]=json!(s["crossPassed"].as_u64().unwrap_or(0)+1);s["phase"]=json!("acquire-grammar");return Ok(suspend(&s,plans.len(),Value::Null));}
   let (program,case,family,strict)=comparisons[i];
   if s["crossVm"].is_null(){s["crossVm"]=continuation::start(program,&case["input"])?;}else if s["crossVm"]["state"]["program"]!=*program||s["crossVm"]["state"]["input"]!=case["input"]{return Err("E_INTEGRITY: original cross-family execution continuation changed".into());}
   let held=engineering::resident_bytes(&s)?.saturating_mul(2);let memory=local_grant["memoryBytes"].as_u64().unwrap_or(64<<20);
   if held>=memory{return Ok(suspend(&s,plans.len(),json!({"kind":"memory","minimumMemoryBytes":held.saturating_add(additional).saturating_add(1)})));}
   let actual=continuation::resume(&s["crossVm"],&json!({"steps":work,"memoryBytes":memory-held}),c)?;
   let used=actual["receipt"]["stepsThisGrant"].as_u64().ok_or("E_EVIDENCE: actual source behavior comparison work")?;if used>work{return Err("E_RESOURCE: cross-family behavior exceeded work grant".into());}work-=used.max(1);
   if actual["state"]=="suspended"{s["crossVm"]=actual["checkpoint"].clone();return Ok(suspend(&s,plans.len(),actual["blocker"].clone()));}
   let matched=actual["state"]=="completed"&&actual["result"]==case["output"];
   if strict&&!matched{
    let counter=json!({"actualOriginalTypedRoleMappingDigest":plans[at]["digest"],"actualOriginalSourceFamilyBasis":plans[at]["body"],"actualOriginalCaseId":case["id"],"actualSourceRoot":case["sourceRoot"],"actualDirection":family,"actualFrozenAnonymousCarrierProgramDigest":engineering::digest("control.engineering.source",program)?,"actualInputDigest":sha(&case["input"].to_string()),"actualExpectedOutputDigest":sha(&case["output"].to_string()),"actualObservedOutputDigest":if actual["state"]=="completed"{json!(sha(&actual["result"].to_string()))}else{Value::Null},"actualNativeReceiptDigest":sha(&actual["receipt"].to_string()),"actualCrossFamilyBehaviorContradicted":true,"globalSemanticEquivalenceDisproved":false,"historicalValuesRetained":false});
    if s["negative"].to_string().len().saturating_add(counter.to_string().len())as u64<=memory/8{if let Some(a)=s["negative"].as_array_mut(){a.push(counter);}}
    s["crossFailed"]=json!(s["crossFailed"].as_u64().unwrap_or(0)+1);advance(&mut s);return Ok(suspend(&s,plans.len(),Value::Null));}
   s["crossWitnesses"].as_array_mut().unwrap().push(json!({"actualOriginalCaseId":case["id"],"actualDirection":family,"actualOriginalSourceRoot":case["sourceRoot"],"actualAbstractInputDigest":sha(&case["input"].to_string()),"actualExpectedAbstractOutputDigest":sha(&case["output"].to_string()),"actualAbstractOutputDigest":if actual["state"]=="completed"{json!(sha(&actual["result"].to_string()))}else{Value::Null},"actualNativeReceiptDigest":sha(&actual["receipt"].to_string()),"actualSourceFamilyComparisonRequired":strict,"actualObservedCrossFamilyBehaviorMatched":matched}));
   s["crossAt"]=json!(i+1);s["crossVm"]=Value::Null;
  }Ok(suspend(&s,plans.len(),json!({"kind":"work-grant"})))
 },
 Some("acquire-grammar")=>{
  let mut req=json!({"corpus":prepared["sourceCorpus"],"start":mapping["outputType"],"retainWholePrograms":false,"retainClosedSubplans":false,"grant":local_grant});
  if s["child"].is_object(){req["checkpoint"]=s["child"].clone();}
  let acquired=engineering::acquire_grammar(&req,c)?;
  if acquired["state"]=="suspended"{s["child"]=acquired["checkpoint"].clone();return Ok(suspend(&s,plans.len(),acquired["blocker"].clone()));}
  if acquired["state"]!="acquired"{s["searchFailed"]=json!(s["searchFailed"].as_u64().unwrap_or(0)+1);advance(&mut s);return Ok(suspend(&s,plans.len(),Value::Null));}
  let grammar=restricted_grammar(&acquired["grammar"],&prepared)?;s["child"]=engineering::start_search(&json!({"grammar":grammar,"observations":prepared["pooledFit"]}),false)?;s["constructionGrammar"]=grammar;super::reset_acquired_fit_priority(&mut s);s["phase"]=json!("synthesize");Ok(suspend(&s,plans.len(),Value::Null))
 },
 Some("synthesize")=>{
  let grammar=s["constructionGrammar"].clone();let result=super::resume_acquired_fit_search(&mut s,&grammar,&prepared["pooledFit"],&local_grant,c)?;
  if result["state"]=="suspended"{s["child"]=result["checkpoint"].clone();return Ok(suspend(&s,plans.len(),result["reason"].clone()));}
  if result["state"]!="candidate"{s["searchFailed"]=json!(s["searchFailed"].as_u64().unwrap_or(0)+1);advance(&mut s);return Ok(suspend(&s,plans.len(),Value::Null));}
  let anonymous=&result["candidate"];if anonymous["fit"]["allObservedCasesMatched"]!=true||anonymous["programDigest"]!=engineering::digest("control.engineering.source",&anonymous["program"])?{return Err("E_INTEGRITY: original anonymous pooled construction candidate changed".into());}let uses=engineering::analyze_program(&anonymous["program"],None)?;if uses["inputPaths"].as_array().is_none_or(Vec::is_empty){s["searchFailed"]=json!(s["searchFailed"].as_u64().unwrap_or(0)+1);advance(&mut s);return Ok(suspend(&s,plans.len(),Value::Null));}
  let program=adapted(&anonymous["program"],st(&plans[at],"digest")?,&prepared["canonicalRoleMap"],projected)?;
  s["pooledCandidate"]=json!({"anonymous":anonymous,"adaptedProgram":program});s["phase"]=json!("replay-current-fit");s["child"]=Value::Null;Ok(suspend(&s,plans.len(),Value::Null))
 },
 Some("replay-current-fit")=>{
  let program=s["pooledCandidate"]["adaptedProgram"].clone();let replay=super::resume_whole_fit_replay(&mut s["wholeReplay"],&program,rows,&local_grant,c,&BTreeSet::new())?;
  if replay["state"]=="suspended"{return Ok(suspend(&s,plans.len(),replay["blocker"].clone()));}
  if replay["state"]!="replayed"{s["searchFailed"]=json!(s["searchFailed"].as_u64().unwrap_or(0)+1);advance(&mut s);return Ok(suspend(&s,plans.len(),Value::Null));}
  let anonymous=&s["pooledCandidate"]["anonymous"];let mut roots=rows.iter().filter_map(|r|r["sourceRoot"].as_str()).map(str::to_owned).collect::<BTreeSet<_>>();
  for source in corpus.as_array().into_iter().flatten(){roots.extend(source["sourceRoot"].as_str().map(str::to_owned));roots.extend(source["sourceLineage"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));}
  let new_law=anonymous["program"]!=prepared["firstProgram"]&&anonymous["program"]!=prepared["secondProgram"];
  roots.extend(anonymous["trainingRoots"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));
  let mut receipt=json!({"schema":"asterion.control.cross-family-behavior-induced-native-operator/1","actualOriginalDistinctQualifiedSourceFamilies":plans[at]["body"],"actualAnonymousPlanDigest":plans[at]["digest"],"actualAnonymousCurrentRoleMap":prepared["canonicalRoleMap"],"actualAnonymousTypedRoleContract":prepared["canonicalMapping"]["inputRoles"],"actualCrossFamilyExecutableBehaviorComparisons":s["crossWitnesses"],
   "actualPooledOriginalConstructionSourceBehaviorDigest":sha(&prepared["pooledFit"].to_string()),"actualPooledSourceBehaviorCaseCount":prepared["pooledFit"].as_array().unwrap().len(),"actualAnonymousSourceProgramDigest":anonymous["programDigest"],"actualAnonymousProgramDiffersFromBothAdaptedSourceImplementations":new_law,"actualNewWholeCurrentFitReplay":replay,
   "actualPriorConstructionBehaviorNotIndependentHeldTruth":true,"actualNoHistoricalHeldOutcomesFedIntoSynthesis":true,"actualAlgorithmLiteralAdmission":"shared original executable literals and generic native/typed interface primitives","historicalValuesRetained":false,"actualIndependentCurrentTerminalQualificationStillRequired":true,"externalEffectsAuthorized":false});
  if plans[at]["body"]["actualSourceDependencySliceVersion"]==1{let dual=dual_source_replay(&prepared,&s["crossWitnesses"],&plans[at]["body"])?;validate_dual_source_replay(&dual,&plans[at]["body"])?;receipt["actualExactDualSourceResultReplay"]=dual;}
  let candidate=json!({"schema":"asterion.control.constructed-procedure/1","program":program,"programDigest":engineering::digest("control.engineering.source",&program)?,"constructedBy":"cross-family-behavior-induced-anonymous-native-operator","trainingRoots":roots,"fit":{"allObservedCasesMatched":true,"actualCurrentWholeFitReplay":replay},"actualFrozenBehavioralAbstraction":receipt,"actualAnonymousBehavioralProgram":anonymous["program"],"independentOutcomeLabelsConsulted":false,"activationAuthorized":false});
  Ok(json!({"state":"candidate","candidate":candidate,"receipt":report(&s,plans.len())}))
 },
 _=>Err("E_INTEGRITY: cross-family behavioral abstraction phase changed".into())
 }
}

/// Bind the new executable anonymous operator to the exact independently
/// assessed current carrier. Prior source-family replay is not a new held
/// success; the current independently observed whole objective qualifies
/// this carrier. No original historical case values are retained.
pub(super) fn manifest(stage:&Value,candidate:&Value,assessment:&Value)->R<Value>{
 let proof=&candidate["actualFrozenBehavioralAbstraction"];if !proof.is_object(){return Ok(Value::Null);}
 let operator=&candidate["actualAnonymousBehavioralProgram"];let digest=engineering::digest("control.engineering.source",operator)?;
 if assessment["state"]!="evaluated"||assessment["passed"]!=true||assessment["programDigest"]!=candidate["programDigest"]||proof["actualAnonymousSourceProgramDigest"]!=digest||proof["actualNoHistoricalHeldOutcomesFedIntoSynthesis"]!=true||proof["historicalValuesRetained"]!=false{return Err("E_INTEGRITY: actual independently qualified anonymous behavioral operator changed".into());}
 let prior=&proof["actualOriginalDistinctQualifiedSourceFamilies"];
 let mut body=json!({"schema":"asterion.control.independently-qualified-anonymous-behavioral-native-operator/1","operatorProgram":operator,"actualAnonymousOperatorProgramDigest":digest,"actualCanonicalRoleContract":proof["actualAnonymousTypedRoleContract"],"actualCurrentRoleMap":proof["actualAnonymousCurrentRoleMap"],"actualOriginalAnonymousPlanDigest":proof["actualAnonymousPlanDigest"],"actualOriginalBehavioralAbstractionStudyDigest":sha(&proof.to_string()),"actualOriginalSourceFamilyBasis":prior,"actualQualifiedCarrierStageProgramDigest":stage["programDigest"],
   "actualQualifiedUnwrappedCarrierProgramDigest":candidate["programDigest"],"actualIndependentWholeOutcomeResultDigest":assessment["resultDigest"],"actualIndependentWholeOutcomeEvidenceDigest":assessment["evidenceDigest"],"actualIndependentWholeCarrierOutcomePassed":true,"standaloneUniversalOperatorQualificationEstablished":false,"historicalValuesRetained":false,"externalEffectsAuthorized":false});
 if prior["actualSourceDependencySliceVersion"]==1{validate_dual_source_replay(&proof["actualExactDualSourceResultReplay"],prior)?;body["actualExactDualSourceResultReplay"]=proof["actualExactDualSourceResultReplay"].clone();}
 let manifest=json!({"digest":sha(&body.to_string()),"body":body});validate_manifest(stage,&manifest)?;Ok(manifest)
}
pub(super) fn validate_manifest(stage:&Value,m:&Value)->R<()>{
 let b=&m["body"];let frozen_interface=&stage["actualIndependentObservedInterfaceExpansion"];let interface=&frozen_interface["body"];
 if frozen_interface["digest"]!=asterion_store::operative::digest("control.native-skill.goal-evaluator-observed-interface",interface).map_err(|e|e.to_string())?{return Err("E_INTEGRITY: original qualified behavioral carrier interface seal changed".into());}
 if m["digest"]!=sha(&b.to_string())||b["schema"]!="asterion.control.independently-qualified-anonymous-behavioral-native-operator/1"||b["actualQualifiedCarrierStageProgramDigest"]!=stage["programDigest"]||b["actualIndependentWholeCarrierOutcomePassed"]!=true||b["standaloneUniversalOperatorQualificationEstablished"]!=false||b["historicalValuesRetained"]!=false||b["externalEffectsAuthorized"]!=false||
  interface["schema"]!="asterion.control.independently-observed-goal-skill-interface/1"||b["actualQualifiedUnwrappedCarrierProgramDigest"]!=interface["actualEvaluatedOriginalProgramDigest"]||b["actualIndependentWholeOutcomeResultDigest"]!=interface["actualIndependentAssessmentResultDigest"]||b["actualIndependentWholeOutcomeEvidenceDigest"]!=interface["actualIndependentEvidenceDigest"]{return Err("E_INTEGRITY: exact behavior-induced native carrier qualification changed".into());}
 let operator=&b["operatorProgram"];engineering::validate_owned_execution(operator)?;
 if engineering::digest("control.engineering.source",operator)?!=b["actualAnonymousOperatorProgramDigest"]||b["actualOriginalAnonymousPlanDigest"]!=sha(&b["actualOriginalSourceFamilyBasis"].to_string()){return Err("E_INTEGRITY: original anonymous behavioral mechanism or source-family map changed".into());}
 let role_map=b["actualCurrentRoleMap"].as_object().ok_or("E_INTEGRITY: anonymous current role mapping")?;
 let rows=b["actualCanonicalRoleContract"].as_array().ok_or("E_INTEGRITY: anonymous typed operand roles")?;
 let mut seen=BTreeSet::new();for row in rows{let slot=st(row,"role")?;let native=st(row,"actualCurrentRole")?;
  if !seen.insert(slot)||role_map.get(slot).and_then(Value::as_str)!=Some(native)||super::grammar_type(&row["shape"])!=row["type"].as_str(){return Err("E_INTEGRITY: canonical anonymous operand contract changed".into());}}
 if seen.len()!=role_map.len(){return Err("E_INTEGRITY: original anonymous role mapping incomplete".into());}
 let projected=b["actualOriginalSourceFamilyBasis"]["actualStructuralRoleProjectionVersion"]==1;
 if projected{let map=|name:&str|->R<BTreeMap<String,String>>{serde_json::from_value(b["actualOriginalSourceFamilyBasis"][name].clone()).map_err(|_|"E_INTEGRITY: exact original structural role cut".into())};let a=map("firstOriginalRolesByCurrentRole")?;let z=map("secondOriginalRolesByCurrentRole")?;let actual=role_map.values().filter_map(Value::as_str).collect::<BTreeSet<_>>();if !structural_roles::valid_map(&a)||!structural_roles::valid_map(&z)||a.keys().ne(z.keys())||actual!=a.keys().map(String::as_str).collect::<BTreeSet<_>>(){return Err("E_INTEGRITY: original structural role projection is not a complete shared cut".into());}}
 let fit_input=&interface["originalFitInputShape"];for row in rows{let native=st(row,"actualCurrentRole")?;let actual=if projected{structural_roles::observed_shape(fit_input,native)}else{fit_input["fields"].get(native).cloned()}.ok_or("E_INTEGRITY: original native fit role absent from behavioral abstraction")?;
  if !native_skill::compatible(&actual,&row["shape"]){return Err("E_INTEGRITY: canonical behavioral type fails original carrier role".into());}}
 let support=stage["originalEvidenceSources"].as_array().into_iter().flatten().filter(|r|r["supportKind"]!="independent-assessment").flat_map(|r|r["sourceSha256"].as_str().into_iter().chain(r["originalIndependentWitnessSha256s"].as_array().into_iter().flatten().filter_map(Value::as_str))).collect::<BTreeSet<_>>();
 let prior=b["actualOriginalSourceFamilyBasis"].as_object().ok_or("E_INTEGRITY: original behavioral source family basis")?;
 let pins=|key:&str|prior.get(key).into_iter().flat_map(|r|r["actualIndependentOutcomeContentPins"].as_array().into_iter().flatten()).filter_map(Value::as_str).map(str::to_owned).collect::<BTreeSet<_>>();
 let a=pins("first");let z=pins("second");
 let held=interface["originalIndependentSourcePins"].as_array().into_iter().flatten().flat_map(|r|r["sourceSha256"].as_str().into_iter().chain(r["originalIndependentWitnessSha256s"].as_array().into_iter().flatten().filter_map(Value::as_str))).collect::<BTreeSet<_>>();
 let first=prior.get("first").ok_or("E_INTEGRITY: original first behavioral family")?;let second=prior.get("second").ok_or("E_INTEGRITY: original second behavioral family")?;
 let result_projection=prior.get("actualNestedOutputRoleProjectionVersion").is_some_and(|v|v==1);
 let any_projected_output=first["actualOriginalQualifiedOutputRoleProjection"].is_object()||second["actualOriginalQualifiedOutputRoleProjection"].is_object();
 if any_projected_output!=result_projection||result_projection&&!projected{return Err("E_INTEGRITY: exact original whole result projection mechanism changed".into());}
 if result_projection{for basis in [first,second]{let proof=&basis["actualOriginalQualifiedOutputRoleProjection"];if proof.is_object(){output_projection::validate_basis(proof,basis)?;}}}
 let sliced=prior.get("actualSourceDependencySliceVersion").is_some_and(|v|v==1);
 let any_sliced=first["actualOriginalSourceResultDependencyClosure"].is_object()||second["actualOriginalSourceResultDependencyClosure"].is_object();
 if any_sliced!=sliced||sliced&&!result_projection{return Err("E_INTEGRITY: original native source dependency projection version changed".into());}
 if sliced{validate_dual_source_replay(&b["actualExactDualSourceResultReplay"],&b["actualOriginalSourceFamilyBasis"])?;for (basis,key) in [(first,"firstOriginalRolesByCurrentRole"),(second,"secondOriginalRolesByCurrentRole")]{let proof=&basis["actualOriginalSourceResultDependencyClosure"];if proof.is_object(){
  dependency_slice::validate_basis(proof,basis)?;let map:BTreeMap<String,String>=serde_json::from_value(prior.get(key).cloned().unwrap_or(Value::Null)).map_err(|_|"E_INTEGRITY: original source dependency role cut".to_owned())?;
  if !structural_roles::cut_covers(&proof["body"]["actualReducedOriginalInputShape"],&map.values().cloned().collect::<BTreeSet<_>>()){return Err("E_INTEGRITY: original exact source dependency role cut incomplete".into());}
 }}}


 if first["stageProgramDigest"]==second["stageProgramDigest"]||first["actualOriginalSourceFamily"]==second["actualOriginalSourceFamily"]||a.is_empty()||z.is_empty()||held.is_empty()||!a.is_disjoint(&z)||a.iter().chain(&z).any(|p|!support.contains(p.as_str())||held.contains(p.as_str())){return Err("E_INTEGRITY: original independent source-family evidence outside current carrier".into());}
 if projected{let content=|r:&Value,key:&str|r[key].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect::<BTreeSet<_>>();let f=content(first,"actualCompleteOriginalSourceContentPins");let s=content(second,"actualCompleteOriginalSourceContentPins");let fr=content(first,"actualCompleteOriginalSourceRoots");let sr=content(second,"actualCompleteOriginalSourceRoots");if f.is_empty()||s.is_empty()||fr.is_empty()||sr.is_empty()||!f.is_disjoint(&s)||!fr.is_disjoint(&sr)||!a.is_subset(&f)||!z.is_subset(&s)||f.iter().chain(&s).any(|p|held.contains(p.as_str())){return Err("E_INTEGRITY: source-disjoint structural behavioral witness scope changed".into());}}
 let mut wrapped=adapted(operator,st(b,"actualOriginalAnonymousPlanDigest")?,&b["actualCurrentRoleMap"],projected)?;
 if engineering::digest("control.engineering.source",&wrapped)?!=b["actualQualifiedUnwrappedCarrierProgramDigest"]{return Err("E_INTEGRITY: anonymous native operator adaptation changed".into());}
 let role=st(interface,"actualOutputRecordRole")?;let body=wrapped["body"].take();wrapped["body"]=json!({"op":"record","fields":{(role):body}});
 if wrapped!=stage["program"]{return Err("E_INTEGRITY: exact original behavioral abstraction wrapper changed".into());}Ok(())
}
fn evidence_content(rows:&Value)->BTreeSet<String>{rows.as_array().into_iter().flatten().flat_map(|r|r["sourceSha256"].as_str().into_iter().chain(r["originalIndependentWitnessSha256s"].as_array().into_iter().flatten().filter_map(Value::as_str))).map(str::to_owned).collect()}
fn inherited_pins(v:&Value)->BTreeSet<String>{v.as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect()}
/// Reopen an exact originally qualified anonymous operator after a portable
/// cross-project transfer. The prior independent interface is historical
/// evidence only; the destination still needs its own real assessment.
pub(super) fn rebase_manifest(stage:&Value,origin:&Value,lease:&str,authorized:&Value)->R<Value>{
 let (manifest,interface,sources,first_origin)=if let Some(m)=stage.get("actualQualifiedBehavioralOperatorManifest"){
  validate_manifest(stage,m)?;(m,&stage["actualIndependentObservedInterfaceExpansion"],&stage["originalEvidenceSources"],origin["digest"].clone())
 }else if let Some(h)=stage.get("actualHistoricalQualifiedBehavioralOperatorManifest"){
  validate_historical_manifest(stage,&origin["body"],h)?;let b=&h["body"];(&b["originalQualifiedOperatorManifest"],&b["originalQualifiedCarrierInterface"],&b["originalQualifiedCarrierSourceEvidence"],b["actualFirstQualifiedCarrierCapsuleDigest"].clone())
 }else{return Ok(Value::Null);};
 let content=evidence_content(sources);if content.is_empty()||!content.is_subset(&inherited_pins(authorized)){return Ok(Value::Null);}
 let body=json!({"schema":"asterion.control.historical-qualified-native-behavioral-operator/1","originalQualifiedOperatorManifest":manifest,"originalQualifiedCarrierInterface":interface,"originalQualifiedCarrierSourceEvidence":sources,"actualFirstQualifiedCarrierCapsuleDigest":first_origin,"actualImmediateAuthorizedOriginCapsuleDigest":origin["digest"],"actualImmediateAuthorizedOriginLeaseDigest":lease,"actualUnchangedCarrierProgramDigest":stage["programDigest"],"actualOriginalHistoricalSourceContentPins":content,"actualHistoricalQualificationOnly":true,"actualFreshDestinationQualificationEstablished":false,"historicalValuesRetained":false,"externalEffectsAuthorized":false});
 Ok(json!({"digest":sha(&body.to_string()),"body":body}))
}
pub(super) fn validate_historical_manifest(stage:&Value,capsule:&Value,h:&Value)->R<()>{
 let b=&h["body"];let pins=evidence_content(&b["originalQualifiedCarrierSourceEvidence"]);
 if h["digest"]!=sha(&b.to_string())||b["schema"]!="asterion.control.historical-qualified-native-behavioral-operator/1"||b["actualUnchangedCarrierProgramDigest"]!=stage["programDigest"]||b["actualHistoricalQualificationOnly"]!=true||b["actualFreshDestinationQualificationEstablished"]!=false||b["historicalValuesRetained"]!=false||b["externalEffectsAuthorized"]!=false||pins.is_empty()||pins!=inherited_pins(&b["actualOriginalHistoricalSourceContentPins"])||!pins.is_subset(&inherited_pins(&capsule["originalSourceContentPins"]))||
  ["actualFirstQualifiedCarrierCapsuleDigest","actualImmediateAuthorizedOriginCapsuleDigest","actualImmediateAuthorizedOriginLeaseDigest"].iter().any(|k|b[*k].as_str().is_none_or(|p|p.len()!=64||!p.bytes().all(|x|x.is_ascii_hexdigit()))){return Err("E_INTEGRITY: historical qualified native behavioral operator origin changed".into());}
 let mut original=stage.clone();original["actualIndependentObservedInterfaceExpansion"]=b["originalQualifiedCarrierInterface"].clone();original["originalEvidenceSources"]=b["originalQualifiedCarrierSourceEvidence"].clone();validate_manifest(&original,&b["originalQualifiedOperatorManifest"])
}
/// Ordinary acquisition receives a real typed production. New problems can
/// fill its operands with arbitrary synthesized source expressions, not
/// old field names, example values or a recorded answer.
pub(super) fn augment(grammar:&Value,corpus:&Value)->R<(Value,Value)>{
 let mut out=grammar.clone();let mut study=BTreeMap::<String,Value>::new();
 for row in corpus.as_array().into_iter().flatten(){
  let m=&row["actualRetainedBehavioralOperatorManifest"];if !m.is_object(){continue;}let b=&m["body"];
  if m["digest"]!=sha(&b.to_string())||b["actualIndependentWholeCarrierOutcomePassed"]!=true||b["historicalValuesRetained"]!=false||b["externalEffectsAuthorized"]!=false{continue;}
  let basis=&b["actualOriginalSourceFamilyBasis"];if basis["actualStructuralRoleProjectionVersion"]==1{let lineage=row["sourceContentLineage"].as_array().into_iter().flatten().filter_map(Value::as_str).collect::<BTreeSet<_>>();if ["first","second"].iter().any(|k|basis[*k]["actualCompleteOriginalSourceContentPins"].as_array().is_none_or(|a|a.is_empty()||a.iter().any(|p|!p.as_str().is_some_and(|s|lineage.contains(s))))){continue;}}
  let operator=&b["operatorProgram"];let (functions,entry)=engineering::link_pure_mechanism(operator,&format!("historically-qualified-behavioral-operator:{}",b["actualAnonymousOperatorProgramDigest"]))?;
  let mut args=BTreeMap::new();for r in b["actualCanonicalRoleContract"].as_array().into_iter().flatten(){let slot=st(r,"role")?;let kind=st(r,"type")?;args.insert(slot.to_owned(),json!({"$hole":slot,"type":kind,"bind":{}}));}
  if args.is_empty(){continue;}
  let Some(result)=row["actualRetainedBehavioralOperatorResultType"].as_str()else{continue;};
  let template=json!({"op":"call","name":entry,"args":[{"op":"record","fields":args}]});let id=engineering::digest("control.engineering.production",&json!({"type":result,"template":template,"requires":{}}))?;
  let mut roots=row["sourceLineage"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect::<BTreeSet<_>>();roots.extend(row["sourceRoot"].as_str().map(str::to_owned));if roots.is_empty(){continue;}
  let available=out["functions"].as_object_mut().ok_or("E_INTEGRITY: retained behavioral operator grammar functions")?;
  for(k,v)in functions{if available.get(&k).is_some_and(|p|p!=&v){return Err("E_INTEGRITY: retained behavioral callable namespace collision".into());}available.insert(k,v);}
  let productions=out["productions"].as_array_mut().ok_or("E_INTEGRITY: retained behavioral operator grammar productions")?;
  if let Some(old)=productions.iter_mut().find(|r|r["id"]==id){if old["template"]!=template||old["resultType"]!=result{return Err("E_INTEGRITY: retained behavioral production identity changed".into());}roots.extend(old["sourceRoots"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));old["sourceRoots"]=json!(roots);}
  else{let production=json!({"id":id,"resultType":result,"template":template,"requires":{},"sourceRoots":roots});if result==grammar["start"].as_str().unwrap_or(""){productions.insert(0,production);}else{productions.push(production);}}
  study.insert(id.clone(),json!({"actualReusableBehavioralProductionDigest":id,"actualOriginalIndependentlyQualifiedManifestDigest":m["digest"],"actualReusableAnonymousProgramDigest":b["actualAnonymousOperatorProgramDigest"],"actualNewWholeCarrierQualificationRequired":true,"historicalValuesRetained":false}));
 }
 Ok((out,json!({"actualRetainedAnonymousExecutableProductions":study.into_values().collect::<Vec<_>>(),"actualNewTaskCompetenceEstablished":false,"externalEffectsAuthorized":false})))
}
