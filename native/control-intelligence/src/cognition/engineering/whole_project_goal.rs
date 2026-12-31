//! Broad owner objective -> source-backed engineering work graph. Preserve the
//! original language graph, derive actual source roles and dependencies, select
//! an applicable source construction/repair mechanism, and independently
//! evaluate the frozen candidate. No invented user examples or implicit effects.
use super::{analysis,digest,mechanism_linker,nonempty,program,source_port_inventory,source_projection,transfer_learning::Budget};
#[path="requirement_intelligence.rs"] mod requirement_intelligence;
#[path="source_requirement_role_discovery.rs"] mod source_requirement_role_discovery;
#[path="whole_project_source_catalog.rs"] mod whole_project_source_catalog;
#[path="whole_project_route_portfolio.rs"] mod route_portfolio;
#[path="whole_project_portfolio_cursor.rs"] mod portfolio_cursor;
#[path="application_boundary_architecture.rs"] mod application_boundary_architecture;
#[path="application_runtime_ui.rs"] mod application_runtime_ui;
pub(super) fn derive_repository_application_ui(objective:&str,files:&mut Vec<Value>,language:&Value,input:&Value,output:&Value,graph:&Value,async_plan:&Value,effects:&Value)->Result<Option<Value>,String>{application_runtime_ui::derive(objective,files,language,input,output,graph,async_plan,effects)}
#[path="requirement_graph_construction.rs"] mod requirement_graph_construction;
#[path="requirement_original_data_model.rs"] mod requirement_original_data_model;
#[path="requirement_graph_intrinsic_project.rs"] mod requirement_graph_intrinsic_project;
#[path="source_relation_objective.rs"] mod source_relation_objective;
#[path="source_relation_objective_generalized.rs"] mod source_relation_objective_generalized;
#[path="requirement_graph_ordinary_intent.rs"] mod requirement_graph_ordinary_intent;
#[path="requirement_history_protocol_invention.rs"] mod requirement_history_protocol_invention;
#[path="project_original_verification.rs"] mod project_original_verification;
#[path="repository_semantic_architecture.rs"] mod repository_semantic_architecture;
#[path="repository_source_composition.rs"] mod repository_source_composition;
#[path="repository_graph_feature_attachment.rs"] mod repository_graph_feature_attachment;
#[path="source_generalized_continuation_application.rs"] mod source_generalized_continuation_application;
#[path="requirement_control_flow_invention.rs"] mod requirement_control_flow_invention;
#[path="requirement_constraint_search.rs"] mod requirement_constraint_search;
#[path="requirement_contract_constructive_synthesis.rs"] mod requirement_contract_constructive_synthesis;
pub(super) fn normalize_original_source(p:&Value,b:&mut Budget,c:&AtomicBool)->Result<Option<Value>,String>{requirement_contract_constructive_synthesis::normalize_original_source(p,b,c)}
#[path="requirement_durable_workflow_invention.rs"] mod requirement_durable_workflow_invention;
#[path="requirement_state_contract_project.rs"] mod requirement_state_contract_project;
#[path="requirement_relational_transition_invention.rs"] mod requirement_relational_transition_invention;
#[path="requirement_quantified_query_invention.rs"] mod requirement_quantified_query_invention;
#[path="requirement_quantified_project_invention.rs"] mod requirement_quantified_project_invention;
#[path="requirement_recursive_procedure_invention.rs"] mod requirement_recursive_procedure_invention;
#[path="application_computation_project.rs"] mod application_computation_project;
#[path="requirement_reachable_state_invention.rs"] mod requirement_reachable_state_invention;
#[path="requirement_component_system_invention.rs"] mod requirement_component_system_invention;
#[path="interaction_contract_discovery.rs"] mod interaction_contract_discovery;
#[path="executed_procedure_composition.rs"] mod executed_procedure_composition;
#[path="repository_feature_invention.rs"] mod repository_feature_invention;
#[path="repository_multilingual_authored_invention.rs"] mod repository_multilingual_authored_invention;
use serde_json::{json,Value};use std::{collections::{BTreeMap,BTreeSet},sync::atomic::{AtomicBool,Ordering}};
fn hash(s:&str)->String{asterion_store::persistence::hash(s.as_bytes())}
fn esc(s:&str)->String{s.replace('~',"~0").replace('/',"~1")}
fn words(s:&str)->BTreeSet<String>{super::repository_autodiscovery::words(s)}
fn span(v:&Value,text:&str)->Option<(usize,usize)>{let a=v[0].as_u64()? as usize;let z=v[1].as_u64()? as usize;if a<z&&text.get(a..z).is_some(){Some((a,z))}else{None}}
#[derive(Clone)]struct Owned{root:String,port:source_port_inventory::Port}
/// A binary failure correspondence is only a ranked source hypothesis. Verify
/// its exact current source identity; independently authored held labels are
/// never consumed by construction and the hypothesis supplies no authority.
fn binary_source_repair_roles(snapshot:&Value,q:&Value,c:&AtomicBool)->Result<BTreeSet<(String,String)>,String>{
 let sealed=&q["actualBinarySourceRepairBasis"];if sealed.is_null(){return Ok(BTreeSet::new());}
 let body=&sealed["body"];if body["schema"]!="asterion.control.source-binary-repair-planning-basis/1"||sealed["digest"]!=hash(&body.to_string())||body["originalObjectiveSha256"]!=hash(q["objective"].as_str().unwrap_or(""))||body["originalSourceRoot"]!=q["sourceRoot"]||body["externalEffectsAuthorized"]!=false||body["originalBinaryExecuted"]!=false{return Err("E_PROVENANCE: binary source repair hypothesis identity changed".into());}
 let(_,manifest,pin)=super::repository::snapshot_index_identity(snapshot,c)?;if body["originalSourceSnapshotDigest"]!=pin{return Ok(BTreeSet::new());}
 let mut roles=BTreeSet::new();for row in body["actualOriginalObservedFailureSourceRoles"].as_array().into_iter().flatten().chain(body["actualOriginalRelatedStateAndCallInvestigationRoles"].as_array().into_iter().flatten()){let source=&row["actualOriginalSourceCandidate"];if let(Some(path),Some(name))=(source["actualOriginalSourcePath"].as_str(),source["actualOriginalSourceName"].as_str()){if manifest.iter().any(|m|m["path"]==path&&m["sourceSha256"]==source["actualOriginalSourceSha256"]){roles.insert((path.to_owned(),name.to_owned()));}}}Ok(roles)
}
/// Repository-scale admission uses the actual source index and ranks exact
/// declared role evidence before linking, rather than trying to execute every
/// function in an unfamiliar repository. Omitted source stays visible.
fn ranked_declarations(snapshot:&Value,q:&Value,b:&mut Budget,c:&AtomicBool,checkpoint:Option<&Value>)->Result<(Vec<source_port_inventory::Declaration>,Value),String>{
 let binary_roles=binary_source_repair_roles(snapshot,q,c)?;let objective=nonempty(q,"objective")?;let mut terms=words(&objective);terms.extend(super::repository_system_invention::unified_deficiency_requirements(q)?.0);let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(192<<20);
 let count=snapshot["files"].as_array().map(Vec::len).unwrap_or(0);
 let reviewed_index=q["index"].is_object()&&snapshot["repositoryId"]==q["snapshot"]["repositoryId"]&&snapshot["revision"]==q["snapshot"]["revision"];let retained_index=q["nativeSourceRoleDiscoveryCompletedIndex"].is_object();
 // A small original Rust library retains its existing public surface names.
 // A partially available or unfamiliar-language inventory continues through
 // exact original structural indexing instead of repeatedly discarding it.
 if count<=24&&checkpoint.is_none()&&!reviewed_index&&!retained_index&&snapshot["files"].as_array().into_iter().flatten().all(|f|f["path"].as_str().is_some_and(|p|p.ends_with(".rs")||p.ends_with("Cargo.toml")||p.ends_with("Cargo.lock"))){
  if let Ok(mut child)=b.investigation_slice(2){let direct=source_port_inventory::declarations(snapshot,&q["grant"],&mut child,c);b.settle_investigation(&child)?;
   match direct{Ok(rows)=>{let limit=q["grant"]["maxRelevantSourceRoles"].as_u64().unwrap_or_else(||(memory/(2*1024*1024)).max(4)).max(1)as usize;return source_requirement_role_discovery::rank(q,&terms,rows,&Value::Null,&binary_roles,limit);},Err(e)if e.starts_with("E_CANCELLED")||e.starts_with("E_INTEGRITY")||e.starts_with("E_REVISION")||e.starts_with("E_PROVENANCE")=>return Err(e),Err(_)=>{}}
  }
 }
 let work=q["grant"]["maxSourceIndexWork"].as_u64().unwrap_or(4096).max(1).min(b.remaining_primitive());
 let index=if reviewed_index{super::repository::validate_completed_index(snapshot,&q["index"],c)?;q["index"].clone()}else if retained_index{let retained=&q["nativeSourceRoleDiscoveryCompletedIndex"];super::repository::validate_completed_index(snapshot,retained,c)?;retained.clone()}else{
  if work==0||b.remaining_steps()==0{return Err("E_RESOURCE: original source indexing requires further acquisition grant".into());}
  let mut request=json!({"snapshot":snapshot,"grant":{"memoryBytes":memory,"work":work}});if let Some(cursor)=checkpoint{request["checkpoint"]=cursor.clone();}
  let result=super::repository::index(&request,c)?;let spent=result["progress"]["workThisGrant"].as_u64().ok_or("E_EVIDENCE: original index work receipt missing")?;b.spend(1,spent)?;result
 };
 let complete=index["state"]=="indexed";if complete{super::repository::validate_completed_index(snapshot,&index,c)?;}
 // Suspended native index work generated in this very call still contains
 // exact original parsed units, even before complete linkage. Source ports
 // are only admitted after the original native importer reopens them.
 let partial_view=if !complete{json!({"state":"partial-original-source-index","snapshotDigest":index["checkpoint"]["state"]["snapshot_digest"],"units":index["checkpoint"]["state"]["units"],"links":index["checkpoint"]["state"]["links"]})}else{Value::Null};let view=if complete{&index}else{&partial_view};
 let mut declared=vec![];for unit in view["units"].as_array().into_iter().flatten().filter(|x|x["status"]=="indexed"){let(rows,_)=super::repository_autodiscovery::unit_candidates(unit);for row in rows{let e=&row["entry"];let lang=nonempty(e,"language")?;let path=nonempty(e,"path")?;let sym=nonempty(e,"symbol")?;let id=digest("control.whole-project.source-role-id",e)?;declared.push(source_port_inventory::Declaration{name:format!("{lang}:{path}::{sym}:{}",&id[..12]),language:lang,entry:e.clone(),indexed:row});}}
 let limit=q["grant"]["maxRelevantSourceRoles"].as_u64().unwrap_or_else(||(memory/(2*1024*1024)).max(4)).max(1)as usize;let (rows,mut report)=source_requirement_role_discovery::rank(q,&terms,declared,view,&binary_roles,limit)?;
 if complete&&super::resident_bytes(&index)?.saturating_mul(2)<=memory/8{report["retainedCompletedSourceIndex"]=index.clone();}if !complete{report["actualInventoryMode"]=json!("original-partial-requirement-typed-source-dependency-investigation");report["actualIndexState"]=index["state"].clone();report["indexCheckpoint"]=index["checkpoint"].clone();report["actualOriginalSourceIndexBlocker"]=index["blocker"].clone();report["unresolvedSourceInventory"]=json!(true);report["actualPartialSourceIndexDoesNotQualifyPrograms"]=json!(true);}
 Ok((rows,report))
}
fn source_catalog(q:&Value,b:&mut Budget,c:&AtomicBool)->Result<(Vec<Owned>,Vec<Value>,Value),String>{whole_project_source_catalog::acquire(q,b,c)}
pub(super) fn declared_architecture_input_cases(shape:&Value)->(Vec<Value>,Vec<Value>,bool){requirement_contract_constructive_synthesis::input_cases(shape)}
pub(super) fn derive_original_requirement_graph(objective:&str,memory:u64,c:&AtomicBool)->Result<(Value,Value),String>{
 use control_language_structure::{embedded,embedded_boundary,embedded_semantic,objective as language};let m=embedded::model(memory)?;let sem=embedded_semantic::model(m,memory)?;let bd=embedded_boundary::model(memory)?;let contract=language::source_contract(m,Some(sem),Some(bd),objective,memory,c)?;let graph=requirement_intelligence::derive(objective,&contract,m,memory,c)?;Ok((contract,graph))
}
pub(super) fn direct_original_source_architecture(q:&Value,objective:&str,obligations:&Value,b:&mut Budget,c:&AtomicBool)->Result<Option<Value>,String>{
 if !super::original_source_architecture_dag::requested(q,objective){return Ok(None);}
 let(catalog,_,_)=source_catalog(q,b,c)?;
 original_source_architecture_with_opaque(q,objective,obligations,&catalog,b,c)
}
fn original_source_architecture_with_opaque(q:&Value,objective:&str,obligations:&Value,catalog:&[Owned],b:&mut Budget,c:&AtomicBool)->Result<Option<Value>,String>{
 let opaque_resume=q["nativeOriginalSourceArchitectureSearchContinuation"]["body"]["mode"]=="opaque";
 let actual=if opaque_resume{None}else{super::original_source_architecture_dag::run(q,objective,obligations,&catalog.iter().map(|o|&o.port).collect::<Vec<_>>(),b,c)?};
 if actual.as_ref().is_some_and(|v|v["generatedFiles"].as_array().is_some_and(|f|!f.is_empty())||v["actualOriginalArchitectureSearchContinuation"].is_object()){return Ok(actual);}
 let mut opaque_query=q.clone();if !opaque_resume{opaque_query.as_object_mut().unwrap().remove("nativeOriginalSourceArchitectureSearchContinuation");}
 match super::original_source_architecture_dag::run_owned_source_opaque(&opaque_query,objective,obligations,b,c){Ok(Some(mut candidate))=>{candidate["actualPriorNativeSourceArchitectureInvestigation"]=json!(actual);Ok(Some(candidate))},Ok(None)=>Ok(actual),Err(e)if e.starts_with("E_CANCELLED")||e.starts_with("E_INTEGRITY")||e.starts_with("E_PROVENANCE")=>Err(e),Err(_)=>Ok(actual)}
}
pub(super) fn direct_background_source_project(q:&Value,objective:&str,obligations:&Value,b:&mut Budget,c:&AtomicBool)->Result<Option<Value>,String>{
 if !super::plain_source_task_project::requested(q,objective){return Ok(None);}
 let(catalog,_,_)=source_catalog(q,b,c)?;
 super::plain_source_task_project::run(q,objective,obligations,&catalog.iter().map(|o|&o.port).collect::<Vec<_>>(),b,c)
}
fn evidence_text(clause:&Value,objective:&str)->String{
 let mut ss=vec![];for v in clause["sourceSpans"].as_array().into_iter().flatten(){if let Some((a,z))=span(v,objective){ss.push(&objective[a..z]);}}
 if ss.is_empty(){if let Some((a,z))=span(&clause["predicateSpan"],objective){ss.push(&objective[a..z]);}}
 for row in clause["originalArgumentRoles"].as_array().into_iter().flatten(){if let Some((a,z))=span(&row["originalSpan"],objective){ss.push(&objective[a..z]);}}ss.join(" ")
}
fn role_match(clause:&Value,objective:&str,catalog:&[Owned],requirement_graph:&Value,semantic:&Value)->Vec<(usize,usize)>{
 let text=evidence_text(clause,objective);let mut want=words(&text);
 let body=&requirement_graph["body"];if let Some(row)=body["originalRequirementNodes"].as_array().into_iter().flatten().find(|r|r["sourceClauseId"]==clause["clauseId"]){for f in row["candidatePredicateForms"].as_array().into_iter().flatten().filter_map(Value::as_str){want.extend(words(f));}for role in row["directEntityRoleCandidates"].as_array().into_iter().flatten(){if let Some(entity)=body["entityRoleHypotheses"].as_array().into_iter().flatten().find(|e|e["roleId"]==*role){for f in entity["sourceHeadForms"].as_array().into_iter().flatten().filter_map(Value::as_str){want.extend(words(f));}}}}let mut ranked=vec![];
 let aligned=semantic["body"]["actualMeaningBoundRequirementSourceRoles"].as_array().into_iter().flatten().find(|r|r["actualOriginalRequirementClauseId"]==clause["clauseId"]).map(|r|&r["actualSourceRoleAlternatives"]);
 for(i,p)in catalog.iter().enumerate(){let symbol=p.port.declaration.entry["symbol"].as_str().unwrap_or("");let candidate=words(symbol);let evidence=aligned.into_iter().flat_map(|v|v.as_array().into_iter().flatten()).find(|r|r["actualSourceProgramDigest"]==p.port.program_digest&&r["actualOriginalSourceRoot"]==p.root);let grounded=evidence.is_some_and(|r|r["actualSourceRoleCandidateGroundedForConstruction"]==true);
 if evidence.is_some_and(|r|r["actualExplicitOriginalRequirementContradictedBySource"]==true)||candidate.is_empty()||!candidate.is_subset(&want)&&!grounded{continue;}
 let exact=text.split(|c:char|!c.is_alphanumeric()&&c!='_').any(|w|w.eq_ignore_ascii_case(symbol));let args=p.port.signature["inputProjection"]["shape"]["fields"].as_object().map(|o|o.keys().flat_map(|k|words(k)).collect::<BTreeSet<_>>()).unwrap_or_default();let semantic_score=evidence.and_then(|r|r["candidateRoleRankingScore"].as_u64()).unwrap_or(0)as usize;let score=candidate.intersection(&want).count()*100+usize::from(exact)*1000+args.intersection(&want).count()*10+semantic_score;
 ranked.push((score,i));}ranked.sort_by(|a,b|b.cmp(a));ranked
}
fn owned_row(o:&Owned)->Value{json!({"sourceRoot":o.root,"actualEntry":o.port.declaration.entry,"actualTypedSignature":o.port.signature,"actualSourceClosure":o.port.actual_source_binding["actualSourceClosure"],"actualResolvedSymbols":o.port.actual_source_binding["actualResolvedSymbols"],"programDigest":o.port.program_digest})}
fn graph(q:&Value,contract:&Value,objective:&str,catalog:&[Owned],semantic:&Value)->(Vec<Value>,Vec<(usize,usize)>,Vec<Value>){
 let mut rows=vec![];let mut stages=vec![];let mut missing=vec![];let mut selected=BTreeSet::new();
 for clause in contract["candidateObligations"].as_array().into_iter().flatten(){let options=role_match(clause,objective,catalog,&q["nativeOriginalRequirementGraph"],semantic);let unique=options.first().filter(|(score,_)|options.get(1).is_none_or(|x|x.0!=*score));let pos=span(&clause["predicateSpan"],objective).map(|x|x.0).unwrap_or(0);
 let original=clause["clauseId"].clone();let selected_role=if clause["negativeDirectiveSignal"]!=true{unique.map(|(_,i)|*i)}else{None};
 if let Some(i)=selected_role{if selected.insert(i){stages.push((pos,i));}}
 else{missing.push(json!({"originalClauseId":original,"originalPredicate":clause["originalPredicate"],"originalArguments":clause["originalArgumentRoles"],"originalModifierSignals":clause["attachedModifierHypotheses"],"state":if options.is_empty(){"no-source-bound-mechanism"}else{"ambiguous-or-constraint"},"requiresActualOriginalOutcomeEvidence":true}));}
 rows.push(json!({"originalClauseId":original,"originalPredicate":clause["originalPredicate"],"sourceArgumentRoles":clause["originalArgumentRoles"],"sourceModifierSignals":clause["attachedModifierHypotheses"],"candidateActualSourceRoles":options.iter().take(6).map(|(score,i)|json!({"score":score,"sourceRole":owned_row(&catalog[*i])})).collect::<Vec<_>>(),"selectedSourceRoleHypothesis":selected_role.map(|i|owned_row(&catalog[i])),"originalPredicateMeaningProven":false,"actualOriginalOutcomeEstablished":false}));}
 stages.sort_unstable();
 // The source-role sequence is an architectural hypothesis only unless the
 // original owner explicitly expressed sequencing between role spans.
 let edges=stages.windows(2).map(|pair|{let a=pair[0];let z=pair[1];let between=objective.get(a.0..z.0).unwrap_or("").to_ascii_lowercase();let tokens=words(&between);let stated=["then","after","before","using","next","subsequently"].iter().any(|w|tokens.contains(*w));
 json!({"fromSourceRole":catalog[a.1].port.declaration.name,"toSourceRole":catalog[z.1].port.declaration.name,"originalInterveningText":between,"explicitSequentialRelationSignal":stated,"semanticDependencyEstablished":false})}).collect::<Vec<_>>();
 let _=q;(rows,stages,edges.into_iter().chain(missing).collect())
}
/// Every possible original producer value must satisfy the exact consumer
/// contract. Reuse the shared source type implication instead of ignoring
/// fixed array extents, unsigned ranges and alternative/optional roles.
fn compatible(a:&Value,b:&Value)->bool{control_source_compiler::value_projection::implies(a,b).unwrap_or(false)}
/// Produce a concrete owned source value from its actual declared shape,
/// not a fixed scalar example inventory. Explicit bounded ranges get their
/// real endpoints and interior cases; nested records, arrays and unions
/// are built iteratively within a physical reservation. Existing unbounded
/// scalar seed order remains intact for established source comparisons.
fn boundary_value(shape:&Value,seed:usize,_depth:usize)->Option<Value>{boundary_value_with_memory(shape,seed,4<<20)}
pub(super) fn boundary_value_with_memory(shape:&Value,seed:usize,memory:u64)->Option<Value>{
 enum Task<'a>{Build(&'a Value,usize),Record(Vec<String>),Array(usize)}
 let mut tasks=vec![Task::Build(shape,seed)];let mut values=Vec::<Value>::new();let mut remaining=memory;
 let reserve=|left:&mut u64,n:u64|->Option<()>{*left=left.checked_sub(n)?;Some(())};
 while let Some(task)=tasks.pop(){match task{
  Task::Record(keys)=>{let at=values.len().checked_sub(keys.len())?;let children=values.split_off(at);values.push(Value::Object(keys.into_iter().zip(children).collect()));}
  Task::Array(n)=>{let at=values.len().checked_sub(n)?;let children=values.split_off(at);values.push(Value::Array(children));}
  Task::Build(shape,seed)=>{
   reserve(&mut remaining,128)?;
   match shape["kind"].as_str()?{
    "integer"=>{let minimum=shape["minimum"].as_i64();let maximum=shape["maximum"].as_i64();let lo=minimum.unwrap_or(i64::MIN);let hi=maximum.unwrap_or(i64::MAX);if lo>hi{return None;}
     let original=[0,1,-1,7,23][seed%5] as i64;let value=match(minimum,maximum){
      (None,None)=>original,
      (Some(_),Some(_))=>{let mid=((lo as i128+hi as i128)/2)as i64;match seed%7{0=>lo,1=>hi,2=>mid,3=>lo.saturating_add(1).min(hi),4=>hi.saturating_sub(1).max(lo),5=>original.clamp(lo,hi),_=>{let width=hi as i128-lo as i128;(lo as i128+width/3)as i64}}},
      (Some(_),None)=>match seed%5{0=>lo,1=>lo.saturating_add(1),2=>lo.saturating_add(7),_=>original.max(lo)},
      (None,Some(_))=>match seed%5{0=>hi,1=>hi.saturating_sub(1),2=>hi.saturating_sub(7),_=>original.min(hi)}
     };values.push(json!(value));
    },
    "unsignedInteger"=>{let lo=shape["minimum"].as_u64().unwrap_or(0);let hi=shape["maximum"].as_u64().unwrap_or(u64::MAX);if lo>hi{return None;}let value=if shape["maximum"].as_u64().is_some(){match seed%6{0=>lo,1=>hi,2=>lo+(hi-lo)/2,3=>lo.saturating_add(1).min(hi),4=>hi.saturating_sub(1).max(lo),_=>23u64.clamp(lo,hi)}}else{[0u64,1,7,23,255][seed%5].saturating_add(lo).min(hi)};values.push(json!(value));},
    "number"=>{let v=if seed<5{[0.,1.,-1.,7.,23.][seed]}else{[0.5,-0.5,1.25,1024.,-1024.][(seed-5)%5]};values.push(json!(v));},
    "boolean"=>values.push(json!(seed%2==0)),
    "string"=>{let text=match seed%4{0=>String::new(),1=>"source".to_owned(),2=>"Ω".to_owned(),_=>format!("role-{seed}")};reserve(&mut remaining,text.len()as u64)?;values.push(json!(text));},
    "null"=>values.push(Value::Null),"any"=>values.push(json!(seed)),
    "record"=>{let fields=shape["fields"].as_object()?;let selected=fields.iter().enumerate().filter(|(i,(key,_))|!source_projection::record_field_optional(shape,key)||seed.saturating_add(*i)%2==0).collect::<Vec<_>>();
     let keys=selected.iter().map(|(_, (key,_))|(*key).clone()).collect::<Vec<_>>();
     reserve(&mut remaining,keys.iter().map(|k|k.len()as u64+256).sum::<u64>())?;tasks.push(Task::Record(keys));
     for(i,(_,child))in selected.into_iter().rev(){tasks.push(Task::Build(child,seed.saturating_add(i)));}
    },
    "array"=>{let n=usize::try_from(shape["length"].as_u64().unwrap_or((seed%4)as u64)).ok()?;let child=shape.get("items")?;reserve(&mut remaining,(n as u64).checked_mul(64)?)?;if (n as u64).checked_mul(128)?>remaining{return None;}tasks.push(Task::Array(n));for i in(0..n).rev(){tasks.push(Task::Build(child,seed.saturating_add(i)));}},
    "union"=>{let options=shape["options"].as_array().filter(|r|!r.is_empty())?;tasks.push(Task::Build(&options[seed%options.len()],seed/options.len()));},
    _=>return None,
   }
  }
 }}
 if values.len()!=1{return None;}let value=values.pop()?;source_projection::matches_value_shape(shape,&value).ok().filter(|v|*v).map(|_|value)
}
/// Independent execution of the original owned source units establishes
/// reference dataflow outcomes, not original user intent. Neither the fused
/// candidate nor an invented oracle supplies these comparison targets.
fn separate_source_replay(stages:&[(usize,usize)],catalog:&[Owned],links:&[Value],input:&Value,p:&Value,output_record:bool,b:&mut Budget,c:&AtomicBool)->Result<Option<Value>,String>{
 let mut observed=vec![];for (n,(_,i))in stages.iter().enumerate(){let original=&catalog[*i].port;let fields=original.signature["inputProjection"]["shape"]["fields"].as_object().ok_or("E_SCOPE: original typed input fields")?;let mut data=serde_json::Map::new();
 for name in fields.keys(){let value=if let Some(link)=links.iter().find(|r|r["actualToStage"]==n&&r["exactSharedPortName"]==*name){let at=link["actualFromStage"].as_u64().ok_or("E_INTEGRITY: original dataflow stage")? as usize;observed.get(at).and_then(|v:&Value|v.get(name)).cloned().ok_or("E_INTEGRITY: original source dependency output missing")?}else{input.get(name).cloned().ok_or("E_SCOPE: original public source workflow input missing")?};data.insert(name.clone(),value);}
 let actual=match b.run(&original.program,&Value::Object(data),c){Ok(v)=>v["output"].clone(),Err(e)if e.starts_with("E_TYPE")||e.starts_with("E_EXECUTION")=>return Ok(None),Err(e)=>return Err(e)};observed.push(actual);}
 let value=observed.last().cloned().ok_or("E_INTEGRITY: source sequence output missing")?;let expected=if output_record{value}else{json!({"result":value})};
 let actual=b.run(p,input,c)?;Ok(Some(json!({"input":input,"separateOriginalSourceExecutions":observed,"expectedFromActualOriginalSourceRoles":expected,"actualFusedSourceProgram":actual["output"],"matched":actual["output"]==expected,"originalObjectiveIndependentlyAuthored":false,"actualOriginalSourceDataflowReferenceExecuted":true})))
}
/// Compose an explicitly sequenced actual source workflow directly from the
/// original requirement role names and exact typed source fields. No samples
/// select the wiring; independent original cases remain outside construction.
fn source_sequence(q:&Value,objective:&str,stages:&[(usize,usize)],catalog:&[Owned],b:&mut Budget,c:&AtomicBool)->Result<Option<Value>,String>{
 if stages.len()<2{return Ok(None);}b.memory(&json!(stages))?;
 for pair in stages.windows(2){let between=objective.get(pair[0].0..pair[1].0).unwrap_or("").to_ascii_lowercase();if !words(&between).iter().any(|x|matches!(x.as_str(),"then"|"next"|"subsequently")){return Ok(None);}}
 let mut public=BTreeMap::<String,Value>::new();let mut outputs=BTreeMap::<String,Vec<(usize,Value)>>::new();let mut functions=BTreeMap::new();let mut bindings=vec![];let mut links=vec![];let mut prior_out=Value::Null;
 for (n,(_,i))in stages.iter().enumerate(){let owned=&catalog[*i];let source=&owned.port;let(input_shape,output_shape)=(&source.signature["inputProjection"]["shape"],&source.signature["returnProjection"]["shape"]);let args=input_shape["fields"].as_object().ok_or("E_SCOPE: original typed callable input fields")?;
 let mut assigned=BTreeMap::new();for(key,shape)in args{let alternatives=outputs.get(key).into_iter().flatten().filter(|(_,t)|compatible(t,shape)).collect::<Vec<_>>();
 let expr=if alternatives.len()==1{let (stage,_)=alternatives[0];links.push(json!({"actualFromStage":stage,"actualToStage":n,"exactSharedPortName":key,"typedCompatibility":true}));json!({"op":"get","value":{"op":"var","name":format!("stage_{stage}")},"path":format!("/{}",esc(key))})}
 else if alternatives.len()>1{return Ok(None);}else{if let Some(old)=public.get(key){if old!=shape{return Ok(None);}}else{public.insert(key.clone(),shape.clone());}json!({"op":"input","path":format!("/{}",esc(key))})};assigned.insert(key.clone(),expr);}
 let(linked,entry)=mechanism_linker::link(&source.program,&format!("original-goal:{}:{}",owned.root,source.declaration.name))?;for(k,v)in linked{if functions.insert(k,v).is_some(){return Err("E_INTEGRITY: original goal source namespace collision".into());}}
 bindings.push(json!({"name":format!("stage_{n}"),"value":{"op":"call","name":entry,"args":[{"op":"record","fields":assigned}]}}));
 if let Some(fields)=output_shape["fields"].as_object(){for(key,shape)in fields{outputs.entry(key.clone()).or_default().push((n,shape.clone()));}}
 prior_out=output_shape.clone();}
 if links.is_empty(){return Ok(None);}
 let final_var=json!({"op":"var","name":format!("stage_{}",stages.len()-1)});let output_record=prior_out["kind"]=="record";let (body,output_shape)=if output_record{(final_var,prior_out)}else{(json!({"op":"record","fields":{"result":final_var}}),json!({"kind":"record","fields":{"result":prior_out},"additional":false}))};
 let input_shape=json!({"kind":"record","fields":public,"additional":false});let p=program(json!({"op":"let","bindings":bindings,"body":body}),&functions);analysis::pure_closed(&p)?;let pin=digest("control.target-source-program",&p)?;
 let mut result=json!({"schema":"asterion.control.original-goal-source-workflow/1","frozenProgramDigest":pin,"program":p,"inferredPublicInputInterface":input_shape,"inferredPublicOutputInterface":output_shape,"sourceRoleOrder":stages.iter().map(|(_,i)|owned_row(&catalog[*i])).collect::<Vec<_>>(),"actualTypedSourceRoleConnections":links,"originalNaturalLanguageMeaningProven":false,"actualHostExecutionEstablished":false,"productionActivationAuthorized":false,"externalEffectsAuthorized":false});
 let mut source_replays=vec![];let mut seen=BTreeSet::new();for seed in 0..6{if source_replays.len()>=4{break;}if let Some(value)=boundary_value(&input_shape,seed,0){if seen.insert(value.to_string())&&source_projection::matches_value_shape(&input_shape,&value)?{if let Some(row)=separate_source_replay(stages,catalog,&links,&value,&p,output_record,b,c)?{source_replays.push(row);}}}}
 let dataflow_qualified=source_replays.len()>=2&&source_replays.iter().all(|r|r["matched"]==true);result["independentActualOriginalSourceDataflowReplay"]=json!(source_replays);result["actualSourceRoleDataflowFidelityEstablished"]=json!(dataflow_qualified);
 if !dataflow_qualified{result["state"]=json!("native-source-role-dataflow-reference-unresolved");result["receipt"]=b.receipt();return Ok(Some(result));}
 let mut independent=vec![];let mut all=true;if let Some(doc)=q.get("independentEvaluationDocument").filter(|x|!x.is_null()){let text=nonempty(doc,"text")?;let sha=hash(&text);if doc["sha256"]!=sha||doc["sourceRoot"]==q["sourceRoot"]||sha==hash(objective)||catalog.iter().any(|o|doc["sourceRoot"]==o.root){return Err("E_PROVENANCE: independently authored original workflow acceptance required".into());}
 for row in super::repository_system_invention::examples(&text)?{if !source_projection::matches_value_shape(&input_shape,&row.input)?||!source_projection::matches_value_shape(&output_shape,&row.output)?{all=false;independent.push(json!({"input":row.input,"expected":row.output,"matched":false,"reason":"original independent case contradicts inferred public interfaces"}));continue;}
 let actual=b.run(&p,&row.input,c)?;let matched=actual["output"]==row.output;all&=matched;independent.push(json!({"input":row.input,"expected":row.output,"actual":actual["output"],"matched":matched,"sourceSpan":[row.span.0,row.span.1],"sourceSha256":sha}));}}
 result["independentFrozenOriginalWorkflowEvaluation"]=json!(independent);result["state"]=json!(if all&&independent.len()>=2{"native-source-role-workflow-independently-matched"}else{"native-source-role-workflow-needs-original-independent-evidence"});
 if !all{return Ok(Some(result));}
 let prose=objective.to_ascii_lowercase();let state=if prose.split(|c:char|!c.is_alphabetic()).any(|x|matches!(x,"persist"|"persistent"|"durable"|"restart"|"resume")){let fields=input_shape["fields"].as_object().unwrap();let candidates=fields.iter().filter(|(k,v)|output_shape["fields"].get(*k)==Some(*v)&&words(&prose).contains(k.as_str())).map(|(k,_)|k.as_str()).collect::<Vec<_>>();if candidates.len()==1{Some(candidates[0])}else{None}}else{None};
 let effects=if q["reviewedServiceContractDocument"].is_null(){None}else{super::source_effect_architecture::qualify(q,objective,&input_shape,state,&p,b,c)?};
 let (files,target,complete)=super::repository_system_invention::package_inferred_source_workflow(&p,state,&input_shape,&output_shape,objective,&independent,effects.as_ref())?;
 result["generatedFiles"]=json!(files);result["targetLanguageSelection"]=target;result["completeTargetSourcePackage"]=json!(complete);result["effectArchitecture"]=json!(effects);result["inferredDurableStateField"]=json!(state);result["actualCompilationEstablished"]=json!(false);result["receipt"]=b.receipt();Ok(Some(result))
}
/// A general original software objective can be offered to the project
/// engine even when the specialized construction mechanisms do not cover it.
/// This is scoped intent evidence only, not a generated application.
fn exact_owned_contract(contract:&Value,original:&str,revision:&str,memory:u64)->bool{
 contract["schema"]=="asterion.control.original-objective-obligation-graph/1"&&contract["originalObjective"]==original&&contract["originalSha256"]==hash(original)&&contract["sourceStructureRevision"]==revision&&contract["actualSourcePragmaticCompositionProfile"]=="native-source-pragmatic-composition/4"&&contract["externalEffectsAuthorized"]==false&&contract["generatedCandidateConsulted"]==false&&super::resident_bytes(contract).is_ok_and(|n|n.saturating_mul(2)<=memory/2)
}
pub(super) fn probe_ordinary_intent(original:&str,root:&str,memory:u64,c:&AtomicBool)->Result<Option<Value>,String>{probe_ordinary_intent_with_contract(original,root,memory,None,c)}
pub(super) fn probe_ordinary_intent_with_contract(original:&str,root:&str,memory:u64,owned:Option<&Value>,c:&AtomicBool)->Result<Option<Value>,String>{
 if (original.len()as u64).saturating_mul(64)>memory/2{return Ok(None);}
 let terms=original.split(|c:char|!c.is_alphanumeric()).filter(|w|!w.is_empty()).map(str::to_lowercase).collect::<Vec<_>>();
 let directive=terms.iter().take(7).any(|x|matches!(x.as_str(),"create"|"build"|"write"|"implement"|"develop"|"code"|"construct"|"design"|"make"|"créer"|"développer"|"concevoir"|"implémenter"|"programmer"));
 let software=terms.iter().any(|x|matches!(x.as_str(),"application"|"app"|"software"|"program"|"repository"|"project"|"system"|"tool"|"service"|"platform"|"client"|"server"|"website"|"extension"|"module"|"logiciel"|"programme"|"projet"|"système"|"outil"));
 if !directive||!software{return Ok(None);}
 if terms.first().is_some_and(|x|matches!(x.as_str(),"why"|"what"|"how"|"when"|"which"|"where"|"explain"|"describe"|"pourquoi"|"comment"|"quel"|"quand"|"explique"))&&!terms.iter().take(4).any(|x|x=="please"||x=="svp"){return Ok(None);}
 use control_language_structure::{embedded,embedded_boundary,embedded_semantic,objective as language};
 let contract=if let Some(contract)=owned.filter(|v|exact_owned_contract(v,original,embedded::MODEL_REVISION,memory)){contract.clone()}else if memory>=48<<20{
    match (||{let model=embedded::model(memory)?;let semantic=embedded_semantic::model(model,memory)?;let boundary=embedded_boundary::model(memory)?;
      language::source_contract(model,Some(semantic),Some(boundary),original,memory,c)})(){
      Ok(v)=>v,Err(e) if e.starts_with("E_CANCELLED")=>return Err(e),Err(_)=>Value::Null
    }
 }else{Value::Null};
 if contract.is_null()&&terms.iter().take(7).any(|x|matches!(x.as_str(),"not"|"never"|"avoid"|"dont"|"don"|"pas"|"jamais")){return Ok(None);}
 if contract["candidateObligations"].as_array().into_iter().flatten().any(|r|r["negativeDirectiveSignal"]==true&&r["predictedParent"]==0&&r["originalPredicate"].as_str().is_some_and(|x|matches!(x.to_lowercase().as_str(),"create"|"build"|"write"|"implement"|"develop"|"code"|"construct"|"design"))){return Ok(None);}
 Ok(Some(json!({"schema":"asterion.control.ordinary-whole-project-intent-proposal/1","originalObjective":original,"originalObjectiveSha256":hash(original),"sourceRoot":root,
    "originalObligationContract":contract,"sourceStructureInterpretationEstablished":contract.is_object(),"actualSoftwareProjectSignal":true,"directedConstructionSignal":true,
    "originalObjectiveFullyUnderstood":false,"actualSourceCandidateConstructed":false,"projectWorkerReviewRequired":true,
    "productionActivationAuthorized":false,"publicationAuthorized":false,"externalEffectsAuthorized":false})))
}
/// A frozen source candidate is not an admissible original-goal result if
/// an actual source-derived requirement counterexample contradicts it.
fn apply_original_requirement_verification(q:&Value,objective:&str,root:&str,requirements:&Value,catalog:&[Owned],routes:&mut Vec<Value>,result:&mut Value,b:&mut Budget,c:&AtomicBool)->Result<(),String>{result["actualSourceOnlyDeferredCandidateVerification"]=json!(routes.iter().filter(|r|r["actualIndependentEvaluationDeferred"]==true).map(|r|&r["route"]).collect::<Vec<_>>());let verification=match project_original_verification::assess(q,objective,root,requirements,catalog,routes,b,c){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")=>json!({"actualOriginalRequirementVerificationResourceRenewalRequired":e,"actualSourceDisjointIndependentProjectAcceptanceEstablished":false}),Err(e)=>return Err(e)};let failed=verification["actualNewlyContradictedCandidateDigests"].as_array().into_iter().flatten().filter_map(Value::as_str).collect::<BTreeSet<_>>();let conflicts=verification["actualOriginalRequirementConflicts"].as_array().is_some_and(|r|!r.is_empty());for route in routes.iter_mut(){if route.get("result").is_none(){continue;}let exact=digest("control.original-engineering-candidate-review",&route["result"])?;let id=verification["actualFrozenCandidatePublicInterfaces"].as_array().into_iter().flatten().find(|r|r["route"]==route["route"]&&r["actualExactSourceArtifactDigest"]==exact).and_then(|r|r["candidateDigest"].as_str());if conflicts||id.is_some_and(|id|failed.contains(id)){let source=route.as_object_mut().unwrap().remove("result").unwrap();route["unresolved"]=json!({"state":if conflicts{"original-project-requirements-contradict-each-other"}else{"native-frozen-source-candidate-contradicts-original-requirement"},"actualFrozenCandidateSource":source,"actualOriginalCandidateVerificationDigest":id,"actualSourcePublicationAuthorized":false,"actualIndependentOriginalMeaningStillRequired":true});}}result["actualOriginalVerificationRepairBasis"]=verification["actualOriginalVerificationRepairBasis"].clone();result["actualOriginalProjectRequirementVerification"]=verification;Ok(())}
pub(super) fn rederive_original_verification_fit(q:&Value,objective:&str,fit:&mut Vec<super::repository_system_invention::Example>)->Result<Value,String>{project_original_verification::verified_repair_fit(q,objective,fit)}
/// An explicitly reviewed ordinary model-originated source artifact can be
/// the actual next construction candidate. No generator must recreate it
/// and no internal source interpreter needs to support its language before
/// the existing independent compile-only or behavioral Work may inspect it.
fn reviewed_learned_source_candidate(q:&Value,objective:&str,root:&str,contract:&Value,graph:&Value,b:&mut Budget,c:&AtomicBool)->Result<Option<Value>,String>{
 let Some(candidate)=q.get("reviewedLearnedSourceArtifact").filter(|v|!v.is_null())else{return Ok(None);};b.memory(candidate)?;if candidate["schema"]!="asterion.control.isolated-original-project-source-preview/1"||candidate["originalObjective"]!=objective||candidate["originalObjectiveSha256"]!=hash(objective)||candidate["actualOriginalSourceOriginatedByNativeGeneration"]!=true||candidate["actualNativeProjectPreviewOnly"]!=true||candidate["complete"]!=false||candidate["actualIndependentWholeObjectiveFulfillmentEstablished"]!=false||candidate["externalEffectsAuthorized"]!=false||candidate["publicationAuthorized"]!=false||candidate["productionActivationAuthorized"]!=false{return Err("E_SCOPE: exact reviewed native model source artifact".into());}
 let files=candidate["generatedFiles"].as_array().filter(|v|!v.is_empty()).ok_or("E_SCOPE: original learned source files")?;let mut identities=BTreeMap::<String,String>::new();let sha=|v:&Value|v.as_str().is_some_and(|s|s.len()==64&&s.bytes().all(|b|b.is_ascii_hexdigit()));if !sha(&candidate["actualNativeModelCheckpointSha256"])||!sha(&candidate["actualNativeLearnedProposalSourceSha256"]){return Err("E_INTEGRITY: exact native source proposal identity".into());}
 for f in files{if c.load(Ordering::Acquire){return Err("E_CANCELLED: reviewed learned source artifact".into());}let path=nonempty(f,"path")?;let source=f["source"].as_str().ok_or("E_TYPE: actual original model source bytes")?;let pin=nonempty(f,"sha256")?;b.spend(1,source.len()as u64)?;if path.starts_with('/')||path.contains('\\')||path.split('/').any(|p|p.is_empty()||p=="."||p=="..")||path.chars().any(|c|c.is_control())||hash(source)!=pin||identities.insert(path.into(),pin.into()).is_some(){return Err("E_INTEGRITY: original reviewed learned source artifact bytes".into());}}
 let identity=digest("control.conversation.isolated-project-source-preview",&json!(identities))?;if candidate["actualSourceArtifactDigest"]!=identity{return Err("E_INTEGRITY: exact original learned artifact identity".into());}let selector=digest("control.original-engineering-candidate-review",candidate)?;
 Ok(Some(json!({"schema":"asterion.control.whole-project-original-goal/1","originalObjective":objective,"sourceRoot":root,"originalObligationContract":contract,"originalRequirementIntelligenceGraph":graph,"state":"reviewed-original-model-source-candidate-retained","nativeEngineeringRouteResults":[{"route":"reviewed-model-originated-source","result":candidate,"reviewableOriginalSourceCandidateDigest":selector,"actualSourceCandidatePreservedWithoutRegeneration":true,"actualIndependentOriginalWholeObjectiveEvidenceStillRequired":true}],"actualOriginalLearnedSourceArtifactDigest":identity,"actualOriginalLearnedSourceOrigin":candidate["sourceRoot"],"actualExternalCompilerOrBehaviorObservationRequired":true,"actualInternalSourceRepresentationNotQualificationPrerequisite":true,"actualIndependentOriginalWholeObjectiveFulfillmentEstablished":false,"complete":false,"objectiveComplete":false,"productionActivationAuthorized":false,"publicationAuthorized":false,"externalEffectsAuthorized":false,"receipt":b.receipt()})))
}
pub(super) fn run(q:&Value,c:&AtomicBool)->Result<Value,String>{run_with_owned_contract(q,None,c)}
pub(super) fn run_with_owned_contract(q:&Value,owned:Option<&Value>,c:&AtomicBool)->Result<Value,String>{
 let objective=nonempty(q,"objective")?;let root=nonempty(q,"sourceRoot")?;
 let mut resumed=None;let mut retained_portfolio=None;let mut original_portfolio_checkpoint=None;
 if let Some(cp)=q.get("checkpoint").filter(|v|!v.is_null()){
    let body=&cp["body"];let mut child=q.clone();
    if portfolio_cursor::is_cursor(cp){let retained=portfolio_cursor::reopen(q,cp,c)?;original_portfolio_checkpoint=Some(cp.clone());if whole_project_source_catalog::pending(&retained.source_catalog){child["nativeWholeProjectSourceCatalogContinuation"]=retained.source_catalog.clone();if retained.architecture.is_object(){child["architectureIndexCheckpoint"]=retained.architecture.clone();}}else if retained.application_roles.is_object()||retained.representation.is_object()||retained.source_architecture.is_object(){if retained.source_catalog.is_object(){child["nativeWholeProjectSourceCatalogContinuation"]=retained.source_catalog.clone();}child["nativeWholeProjectExactSourceRolePage"]=retained.exact_page.clone();if retained.application_roles.is_object(){child["nativeApplicationRoleAssignmentContinuation"]=retained.application_roles.clone();}else if retained.representation.is_object(){child["nativeApplicationRepresentationContinuation"]=retained.representation.clone();}if retained.source_architecture.is_object(){child["nativeOriginalSourceArchitectureSearchContinuation"]=retained.source_architecture.clone();}}retained_portfolio=Some(retained);}
    else if whole_project_source_catalog::is_cursor(cp){child["nativeWholeProjectSourceCatalogContinuation"]=cp.clone();}
    else{if body["schema"]!="asterion.control.whole-project-architecture-cursor/1"||cp["digest"]!=digest("control.whole-project-architecture.cursor",body)?||body["sourceRoot"]!=root||body["originalObjectiveSha256"]!=hash(&objective){return Err("E_INTEGRITY: exact original whole-project architecture continuation changed".into());}child["architectureIndexCheckpoint"]=body["indexCheckpoint"].clone();}
    child.as_object_mut().unwrap().remove("checkpoint");resumed=Some(child);
 }
 let q=resumed.as_ref().unwrap_or(q);let mut budget=Budget::new(q)?;budget.memory(q)?;let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(192<<20);
 use control_language_structure::{embedded,embedded_boundary,embedded_semantic,objective as language};let m=embedded::model(memory)?;let contract=if let Some(contract)=owned.filter(|v|exact_owned_contract(v,&objective,&m.revision,memory)){contract.clone()}else{let sem=embedded_semantic::model(m,memory)?;let bd=embedded_boundary::model(memory)?;language::source_contract(m,Some(sem),Some(bd),&objective,memory,c)?};
 let mut earlier_architecture=None;
 if q["reviewedLearnedSourceArtifact"].is_null()&&(retained_portfolio.is_none()||q["architectureIndexCheckpoint"].is_object())&&q["nativeWholeProjectExactSourceRolePage"].is_null()&&q["reviewedEffectProtocolContract"].is_null()&&!super::natural_source_project::admitted_original_declarations(&objective)&&q["reviewedExecutedSourceProcedures"].as_array().is_none_or(|rows|rows.is_empty())&&q["reviewedServiceContractDocuments"].is_null()&&!super::typed_program_source_lifting::requested(q,&objective){
   let original_architecture=match budget.investigation_slice(3){Ok(mut child)=>{let actual=super::repository_architecture_repair::run(q,&objective,&contract,&mut child,c);budget.settle_investigation(&child)?;match actual{Ok(v)=>v,Err(e)if e.starts_with("E_CANCELLED")||e.starts_with("E_INTEGRITY")||e.starts_with("E_PROVENANCE")||e.starts_with("E_REVISION")=>return Err(e),Err(e)=>Some(json!({"state":"native-original-static-source-architecture-diagnosis","actualOriginalArchitectureStrategyUnresolved":e,"actualOriginalStaticArchitectureInvestigationRequiresContinuation":true,"actualWholeOriginalObjectiveFulfillmentEstablished":false}))}},Err(e)=>Some(json!({"state":"native-original-static-source-architecture-diagnosis","actualOriginalArchitectureStrategyUnresolved":e}))};
   if let Some(project)=original_architecture{
      if project["state"]=="native-original-architecture-index-incomplete"{
          let index=&project["architectureIndexCheckpoint"];if index.is_null(){return Err("E_RESOURCE: original architecture index continuation absent".into());}
          let body=json!({"schema":"asterion.control.whole-project-architecture-cursor/1","sourceRoot":root,"originalObjectiveSha256":hash(&objective),"indexCheckpoint":index});
          // A pending index is useful continuation evidence, not the end of
          // the original goal. Preserve it for source intake and continue
          // independent source architectures and understood obligations.
          let mut pending=project;pending["nativeOriginalArchitectureContinuation"]=json!({"body":body,"digest":digest("control.whole-project-architecture.cursor",&body)?});earlier_architecture=Some(pending);
      }

      else{earlier_architecture=Some(project);}
   }
 }
 // The original structural graph is an actual prerequisite for the
 // shared project portfolio. Do not feed a diagnostic placeholder to
 // semantic architecture as if it were the complete pinned graph; this
 // used to replace the first concrete failure with a false identity error.
 let requirement_graph=requirement_intelligence::derive(&objective,&contract,m,memory,c)?;if let Some(candidate)=reviewed_learned_source_candidate(q,&objective,&root,&contract,&requirement_graph,&mut budget,c)?{return Ok(candidate);}
 if retained_portfolio.as_ref().is_some_and(|p|p.requirement_pin!=requirement_graph["digest"]){return Err("E_REVISION: original whole project portfolio requirement graph changed".into());}
 let mut requirement_query=q.clone();requirement_query["nativeOriginalRequirementGraph"]=requirement_graph.clone();if let Some(prior)=earlier_architecture.as_ref().and_then(|v|v.get("architectureIndexCheckpoint")).filter(|v|v.is_object()){requirement_query["architectureIndexCheckpoint"]=prior.clone();}let q=&requirement_query;
 let mut renewed_source_query=None;let(catalog,unsupported,source_catalog_continuation,catalog_blocker)=match source_catalog(q,&mut budget,c){Ok((catalog,unsupported,continuation))=>(catalog,unsupported,continuation,Value::Null),Err(e)if q["nativeWholeProjectExactSourceRolePage"].is_array()&&e.starts_with("E_RESOURCE")=>{let retained=retained_portfolio.as_ref().ok_or("E_INTEGRITY: exact original graph page renewal lost portfolio")?;return Ok(json!({"schema":"asterion.control.whole-project-original-goal/1","state":"suspended","phase":"exact-original-graph-source-page-reopen-needs-renewed-resource-grant","originalObjective":objective,"sourceRoot":root,"originalObligationContract":contract,"originalRequirementIntelligenceGraph":requirement_graph,"nativeEngineeringRouteResults":retained.routes,"checkpoint":original_portfolio_checkpoint,"actualExactPriorOriginalSourcePortfolioPreserved":true,"actualExactOriginalGraphPageReopenRequiresRenewedGrant":e,"complete":false,"objectiveComplete":false,"actualWholeOriginalObjectiveFulfillmentEstablished":false,"productionActivationAuthorized":false,"externalEffectsAuthorized":false,"publicationAuthorized":false,"receipt":budget.receipt()}));},Err(e)if q["nativeWholeProjectExactSourceRolePage"].is_array()&&e.starts_with("E_REVISION")=>{let mut fresh=q.clone();for key in ["nativeWholeProjectExactSourceRolePage","nativeApplicationRoleAssignmentContinuation","nativeApplicationRepresentationContinuation","nativeWholeProjectSourceCatalogContinuation","nativeOriginalSourceArchitectureSearchContinuation"]{fresh.as_object_mut().unwrap().remove(key);}let replacement=source_catalog(&fresh,&mut budget,c);renewed_source_query=Some(fresh);match replacement{Ok((catalog,unsupported,continuation))=>(catalog,unsupported,continuation,json!({"actualPreviousGraphSourceRepresentationChanged":e,"actualRetainedEarlierSourceArtifactsPreserved":true})),Err(z)if z.starts_with("E_CANCELLED")||z.starts_with("E_INTEGRITY")||z.starts_with("E_PROVENANCE")=>return Err(z),Err(z)=>(vec![],vec![json!({"actualOriginalSourceCatalogAcquisitionUnresolved":z})],Value::Null,json!({"actualPreviousGraphSourceRepresentationChanged":e,"actualFreshSourceCatalogRenewalRequired":z}))}},Err(e)if e.starts_with("E_CANCELLED")||e.starts_with("E_INTEGRITY")||e.starts_with("E_PROVENANCE")||e.starts_with("E_REVISION")=>return Err(e),Err(e)=>(vec![],vec![json!({"actualOriginalSourceCatalogAcquisitionUnresolved":e,"actualOriginalRepositorySourceRolesNotAssumed":true})],Value::Null,json!(e))};let q=renewed_source_query.as_ref().unwrap_or(q);
 let assessment=contract["candidateObligations"].as_array().into_iter().flatten().map(|clause|json!({"originalClauseId":clause["clauseId"],"exactOriginalPredicate":clause["originalPredicate"],"exactOriginalArguments":clause["originalArgumentRoles"],"originalScopeAndModifierSignals":clause["attachedModifierHypotheses"],"negativeDirective":clause["negativeDirectiveSignal"],"independentOutcomeEvidenceNeeded":true,"actualExpectedBehaviorUnknownUntilIndependentOriginalMeaningEstablished":true})).collect::<Vec<_>>();
 let mut result=json!({"schema":"asterion.control.whole-project-original-goal/1","originalObjective":objective,"sourceRoot":root,"originalObligationContract":contract,"actualSourceRoleInventory":catalog.iter().map(owned_row).collect::<Vec<_>>(),"actualNativeSourceCatalogAcquisitionUnresolved":catalog_blocker,"originalClauseSourceRoleHypotheses":[],"originalRequirementAssessmentPlan":assessment,"originalArchitecturalDependenciesAndUnresolvedObligations":[],"originalRequirementIntelligenceGraph":requirement_graph,"unqualifiedOriginalSourceDeclarations":unsupported,"nativeWholeProjectSourceCatalogContinuation":source_catalog_continuation,"actualOriginalSourceCatalogContainsOnlyActuallyLinkedPrograms":true,"actualOriginalCompilerDiagnosticAlternativeAvailable":q["snapshot"]["files"].as_array().is_some_and(|a|!a.is_empty()),"originalObjectiveFullyUnderstood":false,"actualWholeOriginalObjectiveFulfillmentEstablished":false,"productionActivationAuthorized":false,"externalEffectsAuthorized":false,"publicationAuthorized":false});if q["actualBinarySourceRepairBasis"].is_object(){let _=binary_source_repair_roles(&q["snapshot"],q,c)?;let basis=&q["actualBinarySourceRepairBasis"]["body"];let (_,_,current_pin)=super::repository::snapshot_index_identity(&q["snapshot"],c)?;if basis["originalSourceSnapshotDigest"]==current_pin&&basis["actualOriginalBinarySourcePartialBehaviorContract"].is_object(){result["actualOriginalBinarySourcePartialBehaviorContract"]=basis["actualOriginalBinarySourcePartialBehaviorContract"].clone();result["actualBinaryBehaviorPlanningEvidenceDoesNotAuthorizeSourceSubstitution"]=json!(true);}}let (_,deficiency)=super::repository_system_invention::unified_deficiency_requirements(q)?;if !deficiency.is_null(){result["actualOriginalTypedDeficiencyRequirementEvidence"]=deficiency;}let semantic_architecture=match repository_semantic_architecture::build(q,&objective,&root,&requirement_graph,&catalog,m,&mut budget,c){Ok(v)=>v,Err(e)if e.starts_with("E_CANCELLED")||e.starts_with("E_INTEGRITY")=>return Err(e),Err(e)=>{result["actualNativeRepositoryMeaningGraphUnresolved"]=json!(e);Value::Null}};result["actualSharedNativeRepositoryMeaningGraph"]=semantic_architecture.clone();let(roles,stages,dependencies)=graph(q,&contract,&objective,&catalog,&semantic_architecture);result["originalClauseSourceRoleHypotheses"]=json!(roles);result["originalArchitecturalDependenciesAndUnresolvedObligations"]=json!(dependencies);let application_architecture=application_boundary_architecture::derive(&objective,&requirement_graph,&semantic_architecture,q)?;result["actualSourceIndependentWholeApplicationArchitecture"]=application_architecture.clone();
 // Do not generate imaginary behavior for a freeform objective. Use an
 // independently admitted construction or original documentation repair where
 // actual source and requirements establish the input to that mechanism.
 let direct=super::natural_source_project::admitted_original_declarations(&objective);
 let discovered_interaction=if q["reviewedEffectProtocolContract"].is_null(){match interaction_contract_discovery::discover(q,&objective,&requirement_graph,&catalog,&mut budget,c){Ok(v)=>v,Err(e)if e.starts_with("E_CANCELLED")=>return Err(e),Err(e)=>{result["originalInteractionDiscoveryBlocker"]=json!(e);None}}}else{None};
 result["originalInteractionContractDiscovery"]=json!(discovered_interaction);
 result["earlierOriginalRepositoryArchitectureInvestigation"]=json!(earlier_architecture);let mut partial_boundary_routes=vec![];if let Some(original)=earlier_architecture.as_ref().filter(|v|!route_portfolio::failure(v)&&(v["candidateSnapshot"]["files"].as_array().is_some_and(|r|!r.is_empty())||v["generatedFiles"].as_array().is_some_and(|r|!r.is_empty()))){partial_boundary_routes.push(json!({"route":"original-source-multi-module-architecture-diagnosis-and-repair","result":original,"independentOriginalWholeObjectiveEvidenceStillRequired":true}));}
 if let Some(alternative)=earlier_architecture.as_ref().and_then(|v|v["actualOriginalGoalStaticArchitecture"].get("actualOriginalStaticJointSourceConstructionAlternative")).filter(|v|!route_portfolio::failure(v)&&v["candidateSnapshot"]["files"].as_array().is_some_and(|f|!f.is_empty())){partial_boundary_routes.push(json!({"route":"original-static-joint-source-construction","result":alternative,"independentOriginalWholeObjectiveEvidenceStillRequired":true,"actualStaticCandidateRequiresReviewedCompilerAndFreshIndependentBehavior":true}));}
 if let Some(alternative)=earlier_architecture.as_ref().and_then(|v|v["actualOriginalGoalStaticArchitecture"].get("actualOriginalRequirementGraphConstructionAlternative")).filter(|v|!route_portfolio::failure(v)&&v["candidateSnapshot"]["files"].as_array().is_some_and(|f|!f.is_empty())){if !partial_boundary_routes.iter().any(|r|r["result"]==*alternative){partial_boundary_routes.push(json!({"route":"original-requirement-graph-source-connection-recovery","result":alternative,"independentOriginalWholeObjectiveEvidenceStillRequired":true}));}}
 if let Some(alternative)=earlier_architecture.as_ref().and_then(|v|v["actualOriginalGoalStaticArchitecture"].get("actualOriginalStaticContractCountermodelRepairAlternative")).filter(|v|!route_portfolio::failure(v)&&v["candidateSnapshot"]["files"].as_array().is_some_and(|f|!f.is_empty())){if !partial_boundary_routes.iter().any(|r|r["result"]==*alternative){partial_boundary_routes.push(json!({"route":"original-source-static-contract-countermodel-repair","result":alternative,"independentOriginalWholeObjectiveEvidenceStillRequired":true}));}}
 if let Some(alternative)=earlier_architecture.as_ref().and_then(|v|v["actualOriginalGoalStaticArchitecture"].get("actualOriginalStaticSemanticDependencyRepairAlternative")).filter(|v|!route_portfolio::failure(v)&&v["candidateSnapshot"]["files"].as_array().is_some_and(|f|!f.is_empty())){if !partial_boundary_routes.iter().any(|r|r["result"]==*alternative){partial_boundary_routes.push(json!({"route":"original-source-static-interprocedural-semantic-dependency-repair","result":alternative,"actualOriginalIndependentCompilerDiagnosticContinuationAvailable":true,"independentOriginalWholeObjectiveEvidenceStillRequired":true}));}}
 if let Some(alternative)=earlier_architecture.as_ref().and_then(|v|v["actualOriginalGoalStaticArchitecture"].get("actualOriginalStaticAsyncContractRepairAlternative")).filter(|v|!route_portfolio::failure(v)&&v["candidateSnapshot"]["files"].as_array().is_some_and(|f|!f.is_empty())){if !partial_boundary_routes.iter().any(|r|r["result"]==*alternative){partial_boundary_routes.push(json!({"route":"original-source-async-completion-contract-repair","result":alternative,"actualOriginalIndependentCompilerDiagnosticContinuationAvailable":true,"independentOriginalWholeObjectiveEvidenceStillRequired":true}));}}
 if let Some(alternative)=earlier_architecture.as_ref().and_then(|v|v["actualOriginalGoalStaticArchitecture"].get("actualOriginalSingleEvaluationRepairAlternative")).filter(|v|!route_portfolio::failure(v)&&v["candidateSnapshot"]["files"].as_array().is_some_and(|f|!f.is_empty())){if !partial_boundary_routes.iter().any(|r|r["result"]==*alternative){partial_boundary_routes.push(json!({"route":"original-source-single-evaluation-compiler-repair","result":alternative,"independentOriginalWholeObjectiveEvidenceStillRequired":true}));}}
if let Some(alternative)=earlier_architecture.as_ref().and_then(|v|v["actualOriginalGoalStaticArchitecture"].get("actualOriginalRustTypedDependencyRepairAlternative")).filter(|v|!route_portfolio::failure(v)&&v["candidateSnapshot"]["files"].as_array().is_some_and(|f|!f.is_empty())){if !partial_boundary_routes.iter().any(|r|r["result"]==*alternative){partial_boundary_routes.push(json!({"route":"original-source-rust-typed-cross-module-dependency-repair","result":alternative,"independentOriginalWholeObjectiveEvidenceStillRequired":true}));}}
 if let Some(alternative)=earlier_architecture.as_ref().and_then(|v|v["actualOriginalGoalStaticArchitecture"].get("actualOriginalObjectLifecycleOrderRepairAlternative")).filter(|v|!route_portfolio::failure(v)&&v["candidateSnapshot"]["files"].as_array().is_some_and(|f|!f.is_empty())){if !partial_boundary_routes.iter().any(|r|r["result"]==*alternative){partial_boundary_routes.push(json!({"route":"original-source-cross-file-object-lifecycle-order-repair","result":alternative,"independentOriginalWholeObjectiveEvidenceStillRequired":true}));}}
 if let Some(alternative)=earlier_architecture.as_ref().and_then(|v|v["actualOriginalGoalStaticArchitecture"].get("actualOriginalStaticReturnBoundaryRepairAlternative")).filter(|v|!route_portfolio::failure(v)&&v["candidateSnapshot"]["files"].as_array().is_some_and(|f|!f.is_empty())){if !partial_boundary_routes.iter().any(|r|r["result"]==*alternative){partial_boundary_routes.push(json!({"route":"original-source-static-return-boundary-contract-repair","result":alternative,"actualOriginalIndependentCompilerDiagnosticContinuationAvailable":true,"independentOriginalWholeObjectiveEvidenceStillRequired":true}));}}
 // One original objective survives every specialist route. Source-backed
 // alternatives are admitted by common proposal/obligation scope, and any
 // incomplete interface can be addressed by the generic graph constructor.
 let mut route_results=partial_boundary_routes;let mut route_query=q.clone();
 if let Some(prior)=retained_portfolio.as_ref(){for field in &prior.consumed_assessment_fields{route_query.as_object_mut().unwrap().remove(field);}result["actualRetainedPriorSourceAssessmentCounterevidence"]=prior.prior_counterevidence.clone();result["actualPriorHeldSourceAssessmentUse"]=prior.prior_held_use.clone();if !prior.consumed_assessment_fields.is_empty(){result["actualFreshIndependentOriginalAssessmentRequiredAfterCompetingConstruction"]=json!(true);}result["actualExactPriorOriginalSourcePortfolioRoutesReopened"]=json!(prior.routes.len());route_results.extend(prior.routes.iter().cloned());}
 route_portfolio::deduplicate(&mut route_results)?;
 if let Some(prior)=earlier_architecture.as_ref().filter(|v|route_portfolio::failure(v)){let route="original-source-semantic-dependency-coordinated-repair";route_portfolio::hold_counterevidence(&mut route_query,&mut result,route,prior);route_results.push(json!({"route":route,"unresolved":prior,"actualIndependentCounterevidencePreserved":true}));}
 for row in &mut route_results{if let Some(candidate)=row.get("result"){let scope=route_portfolio::scope(candidate,&requirement_graph,&objective);let coverage=application_boundary_architecture::coverage(&application_architecture,candidate,q,&mut budget,c)?;row["actualOriginalRequirementSourceScope"]=scope;row["sourceCoverage"]=coverage;}}
 // This wrapper never treats a recognized but unresolved specialist as a
 // terminal answer. A complete source-boundary candidate stops unrelated
 // specialist attempts; the general requirement graph still addresses any
 // missing original clause scope. Candidate-independent verification follows.
 macro_rules! attempt {($route:expr,$run:expr)=>{{route_portfolio::attempt(&mut route_results,&mut route_query,&mut result,$route,&application_architecture,&requirement_graph,&objective,&mut budget,c,$run)?;}}}
 macro_rules! specialist {($condition:expr,$route:expr,$run:expr)=>{{if $condition&&budget.remaining_steps()>0&&budget.remaining_primitive()>0&&!route_portfolio::sufficient_specialist(&route_results){attempt!($route,$run);}}}}
 // Previous source discoveries become original typed operations in the
 // shared requirement graph; they are not another terminal specialist.
 macro_rules! graph_attempt {()=>{{let portfolio=requirement_graph_construction::portfolio_mechanisms::acquire(&route_query,&objective,&root,&requirement_graph,&application_architecture,&route_results,&mut budget,c)?;attempt!("original-requirement-graph-mechanism-construction",|query,child|requirement_graph_construction::run(query,&objective,&root,&requirement_graph,&semantic_architecture,&catalog,&portfolio,child,c));}}}
 let effects=!q["reviewedEffectProtocolContract"].is_null();let resume_graph=q["nativeApplicationRoleAssignmentContinuation"].is_object()||q["nativeApplicationRepresentationContinuation"].is_object();let resume_source_architecture=q["nativeOriginalSourceArchitectureSearchContinuation"].is_object();
 if effects{attempt!("original-effect-capability-and-transition-ir-invention",|query,child|super::effect_protocol_invention::run(query,&objective,&contract,child,c));}
 else if resume_graph{graph_attempt!();if resume_source_architecture{result["actualDormantOriginalSourceArchitectureSearchContinuation"]=q["nativeOriginalSourceArchitectureSearchContinuation"].clone();}}
 else if resume_source_architecture{attempt!("original-source-backward-architectural-project",|query,child|original_source_architecture_with_opaque(query,&objective,&contract,&catalog,child,c));if !route_portfolio::complete(&route_results)&&!route_results.iter().any(|r|r["route"]=="original-source-backward-architectural-project"&&(r["result"]["actualOriginalArchitectureSearchContinuation"].is_object()||r["unresolved"]["actualOriginalArchitectureSearchContinuation"].is_object())){graph_attempt!();}}
 else{
  specialist!(requirement_graph_intrinsic_project::requested(&objective),"original-new-data-model-and-computational-project-invention",|query,child|requirement_graph_intrinsic_project::run(query,&objective,&root,&requirement_graph,&catalog,child,c));
  specialist!(true,"original-observed-event-lifecycle-native-invention",|query,child|requirement_history_protocol_invention::run(query,&objective,&root,&catalog,child,c));
  specialist!(requirement_reachable_state_invention::requested(&objective),"original-implicit-source-reachable-state-invention",|query,child|requirement_reachable_state_invention::run(query,&objective,&root,&requirement_graph,&catalog,child,c));
  specialist!(requirement_recursive_procedure_invention::requested(&objective),"original-typed-recursive-procedure-continuation-invention",|query,child|requirement_recursive_procedure_invention::run(query,&objective,&root,&requirement_graph,&catalog,child,c));
  specialist!(requirement_quantified_project_invention::requested(&objective),"original-quantified-project-dependency-mechanism-invention",|query,child|requirement_quantified_project_invention::run(query,&objective,&root,&requirement_graph,&catalog,child,c));
  specialist!(requirement_quantified_query_invention::requested(&objective),"original-quantified-comprehension-mechanism-invention",|query,child|requirement_quantified_query_invention::run(query,&objective,&root,&requirement_graph,&catalog,child,c));
  specialist!(true,"original-relational-identity-equation-transaction-invention",|query,child|requirement_relational_transition_invention::run(query,&objective,&root,&requirement_graph,&catalog,child,c));
  specialist!(requirement_state_contract_project::requested(&objective),"original-source-contract-multi-state-transaction-project-invention",|query,child|requirement_state_contract_project::run(query,&objective,&root,&requirement_graph,&catalog,child,c));
  specialist!(requirement_durable_workflow_invention::requested(&objective)&&!requirement_component_system_invention::async_requested(&objective),"original-natural-durable-stateful-workflow-invention",|query,child|requirement_durable_workflow_invention::run(query,&objective,&root,&requirement_graph,&catalog,child,c));
  specialist!(requirement_component_system_invention::requested(&objective),"original-natural-invented-component-system",|query,child|requirement_component_system_invention::run(query,&objective,&root,&requirement_graph,&catalog,child,c));
  specialist!(true,"actual-repository-source-linked-multilingual-feature-invention",|query,child|repository_multilingual_authored_invention::run(query,&objective,&root,&contract,&catalog,child,c));
  specialist!(true,"actual-repository-source-linked-feature-mechanism-invention",|query,child|repository_feature_invention::run(query,&objective,&contract,&root,&catalog,child,c));
  specialist!(true,"original-requirement-native-control-flow-invention",|query,child|requirement_control_flow_invention::run(query,&objective,&root,&requirement_graph,&catalog,child,c));
  specialist!(requirement_contract_constructive_synthesis::requested(&objective),"original-source-derived-runtime-constraint-algorithm-and-project-invention",|query,child|requirement_contract_constructive_synthesis::source_search_project(query,&objective,&root,&requirement_graph,&catalog,child,c));
  specialist!(!requirement_component_system_invention::requested(&objective),"original-executable-contract-native-architecture-invention",|query,child|requirement_contract_constructive_synthesis::run(query,&objective,&root,&requirement_graph,&catalog,child,c));
  specialist!(true,"original-natural-source-constraint-search-invention",|query,child|requirement_constraint_search::run(query,&objective,&root,&requirement_graph,&catalog,child,c));
  specialist!(true,"original-effect-capability-and-transition-ir-invention",|query,child|super::effect_protocol_invention::run(query,&objective,&contract,child,c));
  specialist!(discovered_interaction.is_some(),"discovered-original-interaction-constraints-native-program-invention",|query,_|interaction_contract_discovery::synthesize(query,&objective,discovered_interaction.as_ref().unwrap(),c));
  specialist!(true,"source-carrying-executed-procedure-composition",|query,child|executed_procedure_composition::run(query,&objective,&root,&requirement_graph["body"],&catalog,child,c));
  specialist!(true,"actual-original-source-type-directed-language-transfer",|query,child|super::typed_program_source_lifting::run(query,&objective,&contract,&catalog.iter().map(|o|&o.port).collect::<Vec<_>>(),child,c));
  specialist!(true,"original-source-backward-architectural-project",|query,child|original_source_architecture_with_opaque(query,&objective,&contract,&catalog,child,c));
  specialist!(true,"original-source-background-task-project",|query,child|super::plain_source_task_project::run(query,&objective,&contract,&catalog.iter().map(|o|&o.port).collect::<Vec<_>>(),child,c));
  specialist!(true,"plain-original-goal-direct-multi-resource-source-project",|query,child|super::multi_resource_source_architecture::run(query,&objective,&contract,child,c));
  specialist!(direct,"direct-ordinary-source",|query,_|{let mut task=query.clone();task["operation"]=json!("cognition.engineering.project.construct_ordinary_source");super::natural_source_project::run(&task,c).map(Some)});
  specialist!(q["snapshot"]["files"].as_array().is_some_and(|x|!x.is_empty())&&super::repository_semantic_search::documented::eligible(q),"actual-original-documentary-repository-source-repair",|query,_|{let mut task=query.clone();task["probeObjective"]=json!(objective);task["operation"]=json!("cognition.engineering.repository.objective_repair");super::repository_semantic_search::documented::try_run(&task,c)});
  let original_examples=super::repository_system_invention::examples(&objective).is_ok_and(|r|r.len()>=3);
  specialist!(original_examples,"original-examples-source-system-invention",|query,_|super::repository_system_invention::run(query,c).map(Some));
  specialist!(true,"plain-original-goal-state-android-source-project",|query,_|super::plain_state_android_source::run(query,&objective,&contract,c));
  specialist!(true,"plain-original-goal-dataflow-android-source-project",|query,_|super::plain_dataflow_android_source::run(query,&objective,&contract,c));
  specialist!(true,"plain-original-goal-relational-rule-project",|query,child|super::original_relational_rule_project::run(query,&objective,&contract,child,c));
  specialist!(true,"plain-original-goal-constraint-assignment-project",|query,child|super::original_constraint_project::run(query,&objective,&contract,child,c));
  specialist!(true,"original-typed-relation-constraint-to-native-program-synthesis",|query,_|super::plain_goal_dataflow_source::synthesize_original_constraints(query,&objective,&contract,c));
  specialist!(true,"plain-original-goal-typed-dataflow-source-project",|query,child|super::plain_goal_dataflow_source::run(query,&objective,&contract,child,c));
  specialist!(true,"plain-original-goal-direct-state-architecture-source-project",|query,child|super::plain_goal_state_architecture::run(query,&objective,&contract,child,c));
  specialist!(true,"plain-original-goal-direct-lifecycle-source-project",|query,child|super::plain_goal_lifecycle_source::run(query,&objective,&contract,child,c));
  specialist!(true,"original-source-role-workflow",|query,child|source_sequence(query,&objective,&stages,&catalog,child,c));
  if !route_portfolio::sufficient_specialist(&route_results){let admission=super::probe_original_construction(&objective,&root,memory,c)?;result["otherNativeSourceConstructionAdmission"]=json!(admission);if let Some(admitted)=admission.filter(|v|v["contract"]["complete"]==true&&v["externalEffectsAuthorized"]==false){let op=nonempty(&admitted,"operation")?;attempt!("actual-native-original-contract-construction",|query,_|{let mut request=json!({"operation":op,"objective":objective,"sourceRoot":root,"grant":query["grant"]});if request["grant"]["executionSteps"].is_null(){request["grant"]["executionSteps"]=query["grant"]["steps"].clone();}super::execute_cancelable(&request,c).map(Some)});}}
  specialist!(!original_examples&&["reviewedSourceRepositories","reviewedInventedAlgorithms","reviewedCompositeAbstractions"].iter().any(|k|q[*k].as_array().is_some_and(|rows|!rows.is_empty())),"ordinary-original-source-goal-architecture-discovery",|query,_|super::repository_system_invention::run(query,c).map(Some));
  specialist!(q["snapshot"]["files"].as_array().is_some_and(|f|!f.is_empty()),"actual-original-effectful-temporal-source-repair",|query,_|{let mut child=query.clone();child["probeObjective"]=json!(objective);let evidence=json!({"actualUnqualifiedOriginalSourceDeclarations":unsupported,"originalRepositoryCatalogued":true,"pureTypedRolesDoNotExcludeEffectfulSourceDiagnosis":true});super::repository_autodiscovery::structural_temporal_candidate(&child,&evidence,c)});
  if !route_portfolio::complete(&route_results){graph_attempt!();}
 }
 if q["reviewedEffectProtocolContract"].is_null()&&q["snapshot"]["files"].as_array().is_some_and(|f|!f.is_empty()){
  match budget.investigation_slice(2){Ok(mut child)=>{let actual=repository_graph_feature_attachment::propose(q,&objective,&requirement_graph,&result["earlierOriginalRepositoryArchitectureInvestigation"],&route_results,&mut child,c);budget.settle_investigation(&child)?;match actual{Ok((candidates,report))=>{result["actualOriginalGraphRepositoryFeatureAttachment"]=report;for candidate in candidates{route_results.push(json!({"route":"actual-original-graph-native-feature-repository-attachment","result":candidate,"independentOriginalWholeObjectiveEvidenceStillRequired":true}));}},Err(e)if e.starts_with("E_RESOURCE")=>result["actualOriginalGraphRepositoryFeatureAttachmentNeedsResourceRenewal"]=json!(e),Err(e)=>return Err(e)}},Err(e)=>result["actualOriginalGraphRepositoryFeatureAttachmentNeedsResourceRenewal"]=json!(e)}
 }
 if q["reviewedEffectProtocolContract"].is_null(){
  match budget.investigation_slice(3){Ok(mut child)=>{let actual=source_generalized_continuation_application::propose(q,&objective,&root,&requirement_graph,&application_architecture,&route_results,&mut child,c);budget.settle_investigation(&child)?;match actual{Ok((candidates,report))=>{result["actualOriginalGeneralizedContinuationApplication"]=report;for candidate in candidates{route_results.push(json!({"route":"actual-original-generalized-source-computation-continuation-application","result":candidate,"independentOriginalWholeObjectiveEvidenceStillRequired":true}));}},Err(e)if e.starts_with("E_RESOURCE")=>result["actualOriginalGeneralizedContinuationApplicationResourceRenewal"]=json!(e),Err(e)=>return Err(e)}},Err(e)=>result["actualOriginalGeneralizedContinuationApplicationResourceRenewal"]=json!(e)}
 }
 route_portfolio::deduplicate(&mut route_results)?;if q["reviewedEffectProtocolContract"].is_null(){match repository_source_composition::compose(q,&route_results,&mut budget,c){Ok(candidates)=>{for candidate in candidates{route_results.push(json!({"route":"compatible-original-repository-source-composition","result":candidate,"independentOriginalWholeObjectiveEvidenceStillRequired":true}));}},Err(e)if e.starts_with("E_RESOURCE")=>result["actualOriginalSourceCompositionResourceRenewal"]=json!(e),Err(e)=>return Err(e)}}let mut boundary_alternatives=vec![];for row in &mut route_results{if let Some(candidate)=row.get("result"){let coverage=if row["sourceCoverage"].is_object(){row["sourceCoverage"].clone()}else{application_boundary_architecture::coverage(&application_architecture,candidate,q,&mut budget,c)?};let scope=if row["actualOriginalRequirementSourceScope"].is_object(){row["actualOriginalRequirementSourceScope"].clone()}else{route_portfolio::scope(candidate,&requirement_graph,&objective)};boundary_alternatives.push(json!({"route":row["route"],"coverage":coverage,"actualOriginalRequirementSourceScope":scope}));row["sourceCoverage"]=coverage;row["actualOriginalRequirementSourceScope"]=scope;}}if q["reviewedEffectProtocolContract"].is_null(){match application_boundary_architecture::compose_compatible(&application_architecture,&route_results,q,&mut budget,c){Ok(candidates)=>{for(candidate,coverage)in candidates{if candidate["actualComplementarySourceArchitectureSearch"]["actualSearchComplete"]==false{result["actualComplementaryApplicationConstructionResourceRenewal"]=json!("Connected application source assembly frontier remains unresolved; exact generated proposals retained");}let deferred=route_results.iter().any(|r|r["actualIndependentEvaluationDeferred"]==true&&candidate["actualOriginalCandidateSourceDigests"].as_array().is_some_and(|ids|ids.contains(&r["sourceCoverage"]["actualCandidateSourceContentDigest"])));let scope=route_portfolio::complementary_scope(&candidate,&route_results,&requirement_graph,&objective);boundary_alternatives.push(json!({"route":"exact-complementary-native-application-source-construction","coverage":coverage,"actualOriginalRequirementSourceScope":scope}));route_results.push(json!({"route":"exact-complementary-native-application-source-construction","result":candidate,"sourceCoverage":coverage,"actualOriginalRequirementSourceScope":scope,"actualIndependentEvaluationDeferred":deferred,"independentOriginalWholeObjectiveEvidenceStillRequired":true}));}},Err(e)if e.starts_with("E_RESOURCE")=>result["actualComplementaryApplicationConstructionResourceRenewal"]=json!(e),Err(e)=>return Err(e)}}result["actualApplicationRouteBoundaryAlternatives"]=json!(boundary_alternatives);let complete_routes=route_results.iter().filter(|r|r["sourceCoverage"]["actualAllRequiredBoundarySourceProposalsPresent"]==true&&r["actualOriginalRequirementSourceScope"]["actualEveryOriginalRequirementHasScopedSourceProposal"]==true).collect::<Vec<_>>();if complete_routes.len()==1{result["actualSelectedApplicationBoundaryCoverage"]=complete_routes[0]["sourceCoverage"].clone();}else if complete_routes.len()>1{result["actualCompetingCompleteBoundarySourceArchitectures"]=json!(complete_routes.iter().map(|r|&r["route"]).collect::<Vec<_>>());}apply_original_requirement_verification(q,&objective,&root,&requirement_graph,&catalog,&mut route_results,&mut result,&mut budget,c)?;for row in &mut route_results{if let Some(candidate)=row.get("result"){let identity=digest("control.original-engineering-candidate-review",candidate)?;row["reviewableOriginalSourceCandidateDigest"]=json!(identity);}}result["actualOriginalWholeObjectiveSourcePortfolio"]=json!({"actualOriginalRequirementSourceScopeAlternatives":route_results.iter().filter(|r|r.get("result").is_some()).map(|r|json!({"route":r["route"],"scope":r["actualOriginalRequirementSourceScope"]})).collect::<Vec<_>>(),"actualAtLeastOneCompleteSourceScopeAndBoundaryProposal":route_portfolio::complete(&route_results),"actualUnresolvedSpecialistNeverDischargesOriginalObjective":true,"actualOriginalWholeObjectiveFulfillmentEstablished":false});result["nativeEngineeringRouteResults"]=json!(route_results);result["state"]=json!(if route_results.iter().any(|r|r.get("result").is_some()){"native-original-goal-source-candidate-or-assessment-produced"}else{"native-original-goal-architecture-needs-unresolved-requirement-meaning"});if portfolio_cursor::pending(&result)&&result["actualOriginalWholeObjectiveSourcePortfolio"]["actualAtLeastOneCompleteSourceScopeAndBoundaryProposal"]!=true{result["actualEarlierPartialSourceCandidateProposalsRetainedWhileAcquisitionContinues"]=json!(result["nativeEngineeringRouteResults"].as_array().is_some_and(|rows|rows.iter().any(|r|r.get("result").is_some())));match portfolio_cursor::seal(q,&result,&requirement_graph,&mut budget,c){Ok(cursor)=>{result["checkpoint"]=cursor;result["actualOriginalSourceAcquisitionContinuationAvailable"]=json!(true);result["state"]=json!("suspended");result["phase"]=json!("original-whole-objective-source-portfolio-continuation");result["complete"]=json!(false);result["objectiveComplete"]=json!(false);},Err(e)if e.starts_with("E_RESOURCE")=>{result["actualRetainingWholeOriginalPortfolioRequiresRenewedMemory"]=json!(e);result["actualEarlierSourceArtifactsPreservedWithoutAutomaticLossyContinuation"]=json!(true);},Err(e)=>return Err(e)}}if result["objectiveComplete"]!=true&&result["state"]!="suspended"&&result["nativeEngineeringRouteResults"].as_array().is_none_or(|rows|!rows.iter().any(|r|r["result"]["candidateSnapshot"]["files"].as_array().is_some_and(|v|!v.is_empty())||r["result"]["generatedFiles"].as_array().is_some_and(|v|!v.is_empty())))&&q["reviewedEffectProtocolContract"].is_null()&&super::repository_investigation::can_acquire_source_counterexample(&q["snapshot"],&objective){
 let already=super::repository_investigation::retained_source_counterexample_evidence(&result,&objective);
 let diagnostics=if already.is_some(){already}else{match budget.investigation_slice(3){
  Ok(mut child)=>{let actual=super::repository_investigation::effect_graph(&q["snapshot"],&objective,memory,c);
   match actual{Ok(v)=>{let work=v["actualControlFlowNodeCount"].as_u64().unwrap_or(1).max(1);let found=super::repository_investigation::retained_source_counterexample_evidence(&v,&objective);if let Err(e)=child.spend(work,work){result["actualSourceDiagnosticResourceRenewal"]=json!(e);}budget.settle_investigation(&child)?;found},
    Err(e)if e.starts_with("E_CANCELLED")||e.starts_with("E_INTEGRITY")=>return Err(e),Err(e)=>{budget.settle_investigation(&child)?;result["actualSourceDiagnosticResourceRenewal"]=json!(e);None}}}
  Err(e)=>{result["actualSourceDiagnosticResourceRenewal"]=json!(e);None}
 }};
 if let Some(evidence)=diagnostics{
  let local_acquisition=match budget.investigation_slice(2){Ok(mut child)=>{let actual=super::repository_investigation::acquire_source_observer(&evidence,&mut child,c);budget.settle_investigation(&child)?;match actual{Ok(v)=>v.unwrap_or(Value::Null),Err(e)if e.starts_with("E_CANCELLED")||e.starts_with("E_INTEGRITY")=>return Err(e),Err(e)=>json!({"actualLocalSourceObserverAcquisitionUnresolved":e})}},Err(e)=>json!({"actualLocalSourceObserverAcquisitionUnresolved":e})};
  // If the newly acquired pure observer actually ran but violated its
  // separately reconstructed original role behavior, pass the witnessed
  // lowered program and native execution receipt to the existing isolated
  // architecture repair machinery. No expected output is inserted into
  // source synthesis and no source installation is implied.
  if local_acquisition["actualLocalSourceContractReproduced"]==false&&q["index"]["complete"]==true{
    if let Some(attempt)=local_acquisition["actualNativeSourceAttempts"].as_array().and_then(|v|v.last()).filter(|r|r["actualNativeExecution"]["state"]=="completed"&&!r["actualNativeExecutionRequest"]["program"].is_null()){
      let witness=json!({"actualOriginalLoweredProgram":attempt["actualNativeExecutionRequest"]["program"],"actualNativeExecutionRequest":attempt["actualNativeExecutionRequest"],"actualObservedNativeExecution":attempt["actualNativeExecution"],"externalEffectsAuthorized":false});
      if let Ok(mut child)=budget.investigation_slice(2){
        let actual=super::repository_architecture_repair::duplicated_evaluation_candidate(&q["snapshot"],&q["index"],&objective,&witness,memory,&mut child,c);
        budget.settle_investigation(&child)?;
        match actual{Ok(Some(v))=>result["actualOriginalSelfDiscoveredCompilerRepairCandidate"]=v,Ok(None)=>{},Err(e)if e.starts_with("E_CANCELLED")||e.starts_with("E_INTEGRITY")=>return Err(e),Err(e)=>result["actualOriginalSelfDiscoveredCompilerRepairUnresolved"]=json!(e)}
      }
    }
  }
  let body=json!({"schema":"asterion.control.original-source-diagnostic-probe-frontier/1","originalSourceRoot":root,"actualOriginalObjectiveSha256":hash(&objective),"actualOriginalSnapshotRevision":q["snapshot"]["revision"],"actualOriginalSnapshotManifestDigest":hash(&serde_json::to_string(&super::source_port_inventory::manifest(&q["snapshot"])?).map_err(|e|e.to_string())?),"actualOriginalCrossRepresentationAdmissionEvidence":evidence,"actualNativeLocalSourceObserverAcquisition":local_acquisition,"actualIndependentProbeExecutionRequired":true,"actualOriginalSourceRepairNotYetEstablished":true,"externalEffectsAuthorized":false,"publicationAuthorized":false});
  result["actualOriginalSourceDiagnosticProbeFrontier"]=json!({"digest":hash(&body.to_string()),"body":body});
 }
}
result["receipt"]=budget.receipt();Ok(result)
}
