//! Broad owner objective -> source-backed engineering work graph. Preserve the
//! original language graph, derive actual source roles and dependencies, select
//! an applicable source construction/repair mechanism, and independently
//! evaluate the frozen candidate. No invented user examples or implicit effects.
use super::{analysis,digest,mechanism_linker,nonempty,program,source_port_inventory,source_projection,transfer_learning::Budget};
#[path="requirement_intelligence.rs"] mod requirement_intelligence;
#[path="requirement_graph_construction.rs"] mod requirement_graph_construction;
#[path="requirement_control_flow_invention.rs"] mod requirement_control_flow_invention;
#[path="requirement_constraint_search.rs"] mod requirement_constraint_search;
#[path="requirement_contract_constructive_synthesis.rs"] mod requirement_contract_constructive_synthesis;
#[path="requirement_durable_workflow_invention.rs"] mod requirement_durable_workflow_invention;
#[path="interaction_contract_discovery.rs"] mod interaction_contract_discovery;
#[path="executed_procedure_composition.rs"] mod executed_procedure_composition;
#[path="repository_feature_invention.rs"] mod repository_feature_invention;
use serde_json::{json,Value};use std::{collections::{BTreeMap,BTreeSet},sync::atomic::{AtomicBool,Ordering}};
fn hash(s:&str)->String{asterion_store::persistence::hash(s.as_bytes())}
fn esc(s:&str)->String{s.replace('~',"~0").replace('/',"~1")}
fn words(s:&str)->BTreeSet<String>{super::repository_autodiscovery::words(s)}
fn span(v:&Value,text:&str)->Option<(usize,usize)>{let a=v[0].as_u64()? as usize;let z=v[1].as_u64()? as usize;if a<z&&text.get(a..z).is_some(){Some((a,z))}else{None}}
#[derive(Clone)]struct Owned{root:String,port:source_port_inventory::Port}
/// Repository-scale admission uses the actual source index and ranks exact
/// declared role evidence before linking, rather than trying to execute every
/// function in an unfamiliar repository. Omitted source stays visible.
fn ranked_declarations(snapshot:&Value,q:&Value,b:&mut Budget,c:&AtomicBool)->Result<(Vec<source_port_inventory::Declaration>,Value),String>{
 let objective=nonempty(q,"objective")?;let terms=words(&objective);let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(192<<20);
 let count=snapshot["files"].as_array().map(Vec::len).unwrap_or(0);
 if count<=24{match source_port_inventory::declarations(snapshot,&q["grant"],b,c){Ok(mut rows)=>{let n=rows.len();let limit=q["grant"]["maxRelevantSourceRoles"].as_u64().unwrap_or(24).clamp(4,48)as usize;if n>limit{rows.sort_by_key(|d|{let a=words(d.entry["symbol"].as_str().unwrap_or(""));let p=words(d.entry["path"].as_str().unwrap_or(""));std::cmp::Reverse(a.intersection(&terms).count()*100+p.intersection(&terms).count()*10)});rows.truncate(limit);}return Ok((rows,json!({"actualInventoryMode":"whole-bounded-source-ranked-by-original-objective","actualDeclaredRoleCount":n,"omittedRoleCount":n.saturating_sub(limit)})));},Err(e)if e.starts_with("E_CANCELLED")=>return Err(e),Err(e)if e.starts_with("E_RESOURCE")&&!e.contains("callable inventory exceeds admitted extent")=>return Err(e),Err(_)=>{}}}
 let work=q["grant"]["maxSourceIndexWork"].as_u64().unwrap_or(4096).clamp(128,8192);b.spend(1,work)?;
 let index=super::repository::index(&json!({"snapshot":snapshot,"grant":{"memoryBytes":memory,"work":work}}),c)?;
 if index["state"]!="indexed"{return Ok((vec![],json!({"actualInventoryMode":"repository-index-incomplete","actualIndexState":index["state"],"indexCheckpoint":index["checkpoint"],"unresolvedSourceInventory":true})));}super::repository::validate_completed_index(snapshot,&index,c)?;
 let mut ranked=vec![];for unit in index["units"].as_array().into_iter().flatten().filter(|x|x["status"]=="indexed"){let(rows,_)=super::repository_autodiscovery::unit_candidates(unit);for row in rows{let e=&row["entry"];let lang=nonempty(e,"language")?;let path=nonempty(e,"path")?;let sym=nonempty(e,"symbol")?;let n=words(&sym);let p=words(&path);let score=n.intersection(&terms).count()*100+p.intersection(&terms).count()*10+usize::from(!n.is_empty()&&n.is_subset(&terms))*1000;
 if score==0{continue;}let id=digest("control.whole-project.source-role-id",e)?;ranked.push((score,source_port_inventory::Declaration{name:format!("{lang}:{path}::{sym}:{}",&id[..12]),language:lang,entry:e.clone(),indexed:row}));}}
 let n=ranked.len();let limit=q["grant"]["maxRelevantSourceRoles"].as_u64().unwrap_or(24).clamp(4,48)as usize;ranked.sort_by(|a,b|b.0.cmp(&a.0).then(a.1.name.cmp(&b.1.name)));ranked.truncate(limit);
 Ok((ranked.into_iter().map(|(_,d)|d).collect(),json!({"actualInventoryMode":"original-objective-ranked-completed-source-index","relevantDeclaredRolesBeforeBound":n,"selectedRelevantRoleLimit":limit,"omittedRelevantRoles":n.saturating_sub(limit),"unrelatedRolesNotExecuted":true,"globalRepositoryUnderstandingEstablished":false})))
}
fn source_catalog(q:&Value,b:&mut Budget,c:&AtomicBool)->Result<(Vec<Owned>,Vec<Value>),String>{
 let mut catalog=vec![];let mut unsupported=vec![];let mut seen=BTreeSet::new();
 let mut sources=q["reviewedSourceRepositories"].as_array().cloned().unwrap_or_default();
 if q["snapshot"]["files"].as_array().is_some_and(|x|!x.is_empty()){sources.push(json!({"sourceRoot":q["sourceRoot"],"snapshot":q["snapshot"]}));}
 if sources.len()>8{return Err("E_RESOURCE: whole-project independently reviewed source repository extent".into());}
 for row in sources{let root=nonempty(&row,"sourceRoot")?;if !seen.insert(root.clone()){return Err("E_PROVENANCE: duplicate whole-project source identity".into());}
 let snapshot=&row["snapshot"];source_port_inventory::manifest(snapshot)?;
 let (declared,inventory)=ranked_declarations(snapshot,q,b,c)?;unsupported.push(json!({"sourceRoot":root,"sourceInventoryCoverage":inventory}));for declaration in declared{if catalog.len()>=64{unsupported.push(json!({"sourceRoot":root,"entry":declaration.entry,"unresolved":"shared relevant original source role linking bound"}));continue;}match source_port_inventory::link(snapshot,&declaration,&q["grant"],b,c){Ok(port)=>{catalog.push(Owned{root:root.clone(),port});},Err(e)if e.starts_with("E_RESOURCE")||e.starts_with("E_CANCELLED")=>return Err(e),Err(e)=>unsupported.push(json!({"sourceRoot":root,"entry":declaration.entry,"unresolved":e}))}}}
 Ok((catalog,unsupported))
}
pub(super) fn direct_original_source_architecture(q:&Value,objective:&str,obligations:&Value,b:&mut Budget,c:&AtomicBool)->Result<Option<Value>,String>{
 if !super::original_source_architecture_dag::requested(q,objective){return Ok(None);}
 let(catalog,_)=source_catalog(q,b,c)?;
 super::original_source_architecture_dag::run(q,objective,obligations,&catalog.iter().map(|o|&o.port).collect::<Vec<_>>(),b,c)
}
pub(super) fn direct_background_source_project(q:&Value,objective:&str,obligations:&Value,b:&mut Budget,c:&AtomicBool)->Result<Option<Value>,String>{
 if !super::plain_source_task_project::requested(q,objective){return Ok(None);}
 let(catalog,_)=source_catalog(q,b,c)?;
 super::plain_source_task_project::run(q,objective,obligations,&catalog.iter().map(|o|&o.port).collect::<Vec<_>>(),b,c)
}
fn evidence_text(clause:&Value,objective:&str)->String{
 let mut ss=vec![];for v in clause["sourceSpans"].as_array().into_iter().flatten(){if let Some((a,z))=span(v,objective){ss.push(&objective[a..z]);}}
 if ss.is_empty(){if let Some((a,z))=span(&clause["predicateSpan"],objective){ss.push(&objective[a..z]);}}
 for row in clause["originalArgumentRoles"].as_array().into_iter().flatten(){if let Some((a,z))=span(&row["originalSpan"],objective){ss.push(&objective[a..z]);}}ss.join(" ")
}
fn role_match(clause:&Value,objective:&str,catalog:&[Owned],requirement_graph:&Value)->Vec<(usize,usize)>{
 let text=evidence_text(clause,objective);let mut want=words(&text);
 let body=&requirement_graph["body"];if let Some(row)=body["originalRequirementNodes"].as_array().into_iter().flatten().find(|r|r["sourceClauseId"]==clause["clauseId"]){for f in row["candidatePredicateForms"].as_array().into_iter().flatten().filter_map(Value::as_str){want.extend(words(f));}for role in row["directEntityRoleCandidates"].as_array().into_iter().flatten(){if let Some(entity)=body["entityRoleHypotheses"].as_array().into_iter().flatten().find(|e|e["roleId"]==*role){for f in entity["sourceHeadForms"].as_array().into_iter().flatten().filter_map(Value::as_str){want.extend(words(f));}}}}let mut ranked=vec![];
 for(i,p)in catalog.iter().enumerate(){let symbol=p.port.declaration.entry["symbol"].as_str().unwrap_or("");let candidate=words(symbol);if candidate.is_empty()||!candidate.is_subset(&want){continue;}
 let exact=text.split(|c:char|!c.is_alphanumeric()&&c!='_').any(|w|w.eq_ignore_ascii_case(symbol));let args=p.port.signature["inputProjection"]["shape"]["fields"].as_object().map(|o|o.keys().flat_map(|k|words(k)).collect::<BTreeSet<_>>()).unwrap_or_default();let score=candidate.len()*100+usize::from(exact)*1000+args.intersection(&want).count()*10;
 ranked.push((score,i));}ranked.sort_by(|a,b|b.cmp(a));ranked
}
fn owned_row(o:&Owned)->Value{json!({"sourceRoot":o.root,"actualEntry":o.port.declaration.entry,"actualTypedSignature":o.port.signature,"actualSourceClosure":o.port.actual_source_binding["actualSourceClosure"],"actualResolvedSymbols":o.port.actual_source_binding["actualResolvedSymbols"],"programDigest":o.port.program_digest})}
fn graph(q:&Value,contract:&Value,objective:&str,catalog:&[Owned])->(Vec<Value>,Vec<(usize,usize)>,Vec<Value>){
 let mut rows=vec![];let mut stages=vec![];let mut missing=vec![];let mut selected=BTreeSet::new();
 for clause in contract["candidateObligations"].as_array().into_iter().flatten(){let options=role_match(clause,objective,catalog,&q["nativeOriginalRequirementGraph"]);let unique=options.first().filter(|(score,_)|options.get(1).is_none_or(|x|x.0!=*score));let pos=span(&clause["predicateSpan"],objective).map(|x|x.0).unwrap_or(0);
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
fn compatible(a:&Value,b:&Value)->bool{
 if a==b{return true;}if b["kind"]=="any"{return true;}if a["kind"]!=b["kind"]{return false;}
 match a["kind"].as_str(){Some("record")=>{let(Some(x),Some(y))=(a["fields"].as_object(),b["fields"].as_object())else{return false;};(b["additional"]==true||x.keys().eq(y.keys()))&&y.iter().all(|(k,v)|x.get(k).is_some_and(|s|compatible(s,v)))},Some("array")=>compatible(&a["items"],&b["items"]),Some("integer")=>{let amin=a["minimum"].as_i64().unwrap_or(i64::MIN);let amax=a["maximum"].as_i64().unwrap_or(i64::MAX);amin>=b["minimum"].as_i64().unwrap_or(i64::MIN)&&amax<=b["maximum"].as_i64().unwrap_or(i64::MAX)},_=>false}
}
fn boundary_value(shape:&Value,seed:usize,depth:usize)->Option<Value>{if depth>10{return None;}Some(match shape["kind"].as_str()?{
 "integer"=>{let lo=shape["minimum"].as_i64().unwrap_or(i64::MIN);let hi=shape["maximum"].as_i64().unwrap_or(i64::MAX);if lo>hi{return None;}json!(([0,1,-1,7,23][seed%5] as i64).clamp(lo,hi))},
 "number"=>json!(([0,1,-1,7,23][seed%5])as f64),
 "boolean"=>json!(seed%2==0),"string"=>json!(match seed%4{0=>String::new(),1=>"source".to_owned(),2=>"Ω".to_owned(),_=>format!("role-{seed}")}),
 "null"=>Value::Null,"any"=>json!(seed),
 "record"=>json!(shape["fields"].as_object()?.iter().enumerate().map(|(i,(k,v))|Some((k,boundary_value(v,seed+i,depth+1)?))).collect::<Option<BTreeMap<_,_>>>()?),
 "array"=>{let n=shape["length"].as_u64().unwrap_or((seed%4)as u64);if n>16{return None;}json!((0..n as usize).map(|i|boundary_value(&shape["items"],seed+i,depth+1)).collect::<Option<Vec<_>>>()?)},_=>return None})}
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
 if stages.len()<2||stages.len()>8{return Ok(None);}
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
pub(super) fn probe_ordinary_intent(original:&str,root:&str,memory:u64,c:&AtomicBool)->Result<Option<Value>,String>{
 if original.len()>8192{return Ok(None);}
 let terms=original.split(|c:char|!c.is_alphanumeric()).filter(|w|!w.is_empty()).map(str::to_lowercase).collect::<Vec<_>>();
 let directive=terms.iter().take(7).any(|x|matches!(x.as_str(),"create"|"build"|"write"|"implement"|"develop"|"code"|"construct"|"design"|"make"|"créer"|"développer"|"concevoir"|"implémenter"|"programmer"));
 let software=terms.iter().any(|x|matches!(x.as_str(),"application"|"app"|"software"|"program"|"repository"|"project"|"system"|"tool"|"service"|"platform"|"client"|"server"|"website"|"extension"|"module"|"logiciel"|"programme"|"projet"|"système"|"outil"));
 if !directive||!software{return Ok(None);}
 if terms.first().is_some_and(|x|matches!(x.as_str(),"why"|"what"|"how"|"when"|"which"|"where"|"explain"|"describe"|"pourquoi"|"comment"|"quel"|"quand"|"explique"))&&!terms.iter().take(4).any(|x|x=="please"||x=="svp"){return Ok(None);}
 use control_language_structure::{embedded,embedded_boundary,embedded_semantic,objective as language};
 let contract=if memory>=48<<20{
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
pub(super) fn run(q:&Value,c:&AtomicBool)->Result<Value,String>{
 let objective=nonempty(q,"objective")?;let root=nonempty(q,"sourceRoot")?;
 let mut resumed=None;
 if let Some(cp)=q.get("checkpoint").filter(|v|!v.is_null()){
    let body=&cp["body"];
    if body["schema"]!="asterion.control.whole-project-architecture-cursor/1"||cp["digest"]!=digest("control.whole-project-architecture.cursor",body)?||
       body["sourceRoot"]!=root||body["originalObjectiveSha256"]!=hash(&objective){return Err("E_INTEGRITY: exact original whole-project architecture continuation changed".into());}
    let mut child=q.clone();child["architectureIndexCheckpoint"]=body["indexCheckpoint"].clone();child.as_object_mut().unwrap().remove("checkpoint");resumed=Some(child);
 }
 let q=resumed.as_ref().unwrap_or(q);let mut budget=Budget::new(q)?;budget.memory(q)?;let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(192<<20);
 use control_language_structure::{embedded,embedded_boundary,embedded_semantic,objective as language};let m=embedded::model(memory)?;let sem=embedded_semantic::model(m,memory)?;let bd=embedded_boundary::model(memory)?;let contract=language::source_contract(m,Some(sem),Some(bd),&objective,memory,c)?;
 let mut earlier_architecture=None;
 if q["reviewedEffectProtocolContract"].is_null()&&!super::natural_source_project::admitted_original_declarations(&objective)&&q["reviewedExecutedSourceProcedures"].as_array().is_none_or(|rows|rows.is_empty())&&q["reviewedServiceContractDocuments"].is_null()&&!super::typed_program_source_lifting::requested(q,&objective){
   if let Some(project)=super::repository_architecture_repair::run(q,&objective,&contract,&mut budget,c)?{
      if project["state"]=="native-original-architecture-index-incomplete"{
          let index=&project["architectureIndexCheckpoint"];if index.is_null(){return Err("E_RESOURCE: original architecture index continuation absent".into());}
          let body=json!({"schema":"asterion.control.whole-project-architecture-cursor/1","sourceRoot":root,"originalObjectiveSha256":hash(&objective),"indexCheckpoint":index});
          return Ok(json!({"schema":"asterion.control.whole-project-original-goal/1","originalObjective":objective,"sourceRoot":root,"state":"suspended","phase":"original-repository-architecture-index","checkpoint":{"body":body,"digest":digest("control.whole-project-architecture.cursor",&body)?},"progress":project["originalSourceIndexProgress"],"blocker":project["blocker"],"complete":false,"objectiveComplete":false,"productionActivationAuthorized":false,"externalEffectsAuthorized":false,"publicationAuthorized":false}));
      }
      if project["state"]=="native-frozen-semantic-dependency-failed-independent-assessment"{return Ok(json!({"schema":"asterion.control.whole-project-original-goal/1","originalObjective":objective,"sourceRoot":root,"originalObligationContract":contract,"nativeEngineeringRouteResults":[{"route":"original-source-semantic-dependency-coordinated-repair","unresolved":project}],"originalObjectiveFullyUnderstood":false,"actualWholeOriginalObjectiveFulfillmentEstablished":false,"productionActivationAuthorized":false,"externalEffectsAuthorized":false,"publicationAuthorized":false,"state":"native-original-goal-architecture-needs-unresolved-requirement-meaning","receipt":budget.receipt()}));}
      if (repository_feature_invention::requested(q,&objective)||requirement_control_flow_invention::requested(&objective)||requirement_constraint_search::requested(&objective)||requirement_contract_constructive_synthesis::requested(&objective)||requirement_durable_workflow_invention::requested(&objective)||super::repository_architecture_repair::semantic_dependency_requested(&objective))&&project["candidateSnapshot"]["files"].as_array().is_none_or(|a|a.is_empty())&&project["generatedFiles"].as_array().is_none_or(|a|a.is_empty()){earlier_architecture=Some(project);}
      else{return Ok(json!({"schema":"asterion.control.whole-project-original-goal/1","originalObjective":objective,"sourceRoot":root,"originalObligationContract":contract,"nativeEngineeringRouteResults":[{"route":"original-source-multi-module-architecture-diagnosis-and-repair","result":project}],"originalObjectiveFullyUnderstood":false,"actualWholeOriginalObjectiveFulfillmentEstablished":false,"productionActivationAuthorized":false,"externalEffectsAuthorized":false,"publicationAuthorized":false,"state":"native-original-goal-source-candidate-or-assessment-produced","receipt":budget.receipt()}));}
   }
 }
 let requirement_graph=match requirement_intelligence::derive(&objective,&contract,m,memory,c){Ok(v)=>v,Err(e)if e.starts_with("E_CANCELLED")=>return Err(e),Err(e)=>json!({"state":"native-original-requirement-graph-unresolved","actualDiagnostic":e,"originalObjectiveSha256":hash(&objective),"externalEffectsAuthorized":false})};
 let mut requirement_query=q.clone();requirement_query["nativeOriginalRequirementGraph"]=requirement_graph.clone();let q=&requirement_query;
 let(catalog,unsupported)=source_catalog(q,&mut budget,c)?;let(roles,stages,dependencies)=graph(q,&contract,&objective,&catalog);
 let assessment=contract["candidateObligations"].as_array().into_iter().flatten().map(|clause|json!({"originalClauseId":clause["clauseId"],"exactOriginalPredicate":clause["originalPredicate"],"exactOriginalArguments":clause["originalArgumentRoles"],"originalScopeAndModifierSignals":clause["attachedModifierHypotheses"],"negativeDirective":clause["negativeDirectiveSignal"],"independentOutcomeEvidenceNeeded":true,"actualExpectedBehaviorUnknownUntilIndependentOriginalMeaningEstablished":true})).collect::<Vec<_>>();
 let mut result=json!({"schema":"asterion.control.whole-project-original-goal/1","originalObjective":objective,"sourceRoot":root,"originalObligationContract":contract,"actualSourceRoleInventory":catalog.iter().map(owned_row).collect::<Vec<_>>(),"originalClauseSourceRoleHypotheses":roles,"originalRequirementAssessmentPlan":assessment,"originalArchitecturalDependenciesAndUnresolvedObligations":dependencies,"originalRequirementIntelligenceGraph":requirement_graph,"unqualifiedOriginalSourceDeclarations":unsupported,"originalObjectiveFullyUnderstood":false,"actualWholeOriginalObjectiveFulfillmentEstablished":false,"productionActivationAuthorized":false,"externalEffectsAuthorized":false,"publicationAuthorized":false});
 // Do not generate imaginary behavior for a freeform objective. Use an
 // independently admitted construction or original documentation repair where
 // actual source and requirements establish the input to that mechanism.
 let direct=super::natural_source_project::admitted_original_declarations(&objective);
 let discovered_interaction=if q["reviewedEffectProtocolContract"].is_null(){match interaction_contract_discovery::discover(q,&objective,&requirement_graph,&catalog,&mut budget,c){Ok(v)=>v,Err(e)if e.starts_with("E_CANCELLED")=>return Err(e),Err(e)=>{result["originalInteractionDiscoveryBlocker"]=json!(e);None}}}else{None};
 result["originalInteractionContractDiscovery"]=json!(discovered_interaction);
 result["earlierOriginalRepositoryArchitectureInvestigation"]=json!(earlier_architecture);
 if q["reviewedEffectProtocolContract"].is_null()&&requirement_durable_workflow_invention::requested(&objective){match requirement_durable_workflow_invention::run(q,&objective,&root,&requirement_graph,&catalog,&mut budget,c){Ok(Some(candidate))=>{if candidate["generatedFiles"].as_array().is_some_and(|f|!f.is_empty()){result["nativeEngineeringRouteResults"]=json!([{"route":"original-natural-durable-stateful-workflow-invention","result":candidate,"independentOriginalWholeObjectiveEvidenceStillRequired":true}]);result["state"]=json!("native-original-goal-source-candidate-or-assessment-produced");result["receipt"]=budget.receipt();return Ok(result);}if candidate["state"]=="native-frozen-durable-workflow-failed-independent-assessment"{result["nativeEngineeringRouteResults"]=json!([{"route":"original-natural-durable-stateful-workflow-invention","unresolved":candidate}]);result["state"]=json!("native-original-goal-architecture-needs-unresolved-requirement-meaning");result["receipt"]=budget.receipt();return Ok(result);}result["originalDurableWorkflowInventionUnresolved"]=candidate;},Ok(None)=>{},Err(e)if e.starts_with("E_CANCELLED")||e.starts_with("E_RESOURCE")||e.starts_with("E_INTEGRITY")||e.starts_with("E_PROVENANCE")||e.starts_with("E_EVIDENCE")=>return Err(e),Err(e)=>result["originalDurableWorkflowInventionBlocker"]=json!(e)}}

 let repository_feature=if q["reviewedEffectProtocolContract"].is_null(){match repository_feature_invention::run(q,&objective,&contract,&root,&catalog,&mut budget,c){Ok(v)=>v,Err(e)if e.starts_with("E_CANCELLED")||e.starts_with("E_PROVENANCE")||e.starts_with("E_EVIDENCE")||e.starts_with("E_INTEGRITY")=>return Err(e),Err(e)=>{result["originalRepositoryFeatureInventionBlocker"]=json!(e);None}}}else{None};
 if let Some(candidate)=&repository_feature{if candidate["candidateSnapshot"]["files"].as_array().is_none_or(|a|a.is_empty()){result["originalRepositoryFeatureInventionUnresolved"]=candidate.clone();}}
 if let Some(candidate)=repository_feature.as_ref().filter(|v|v["state"]=="native-frozen-repository-feature-failed-original-independent-assessment"){result["nativeEngineeringRouteResults"]=json!([{"route":"actual-repository-source-linked-feature-mechanism-invention","unresolved":candidate}]);result["state"]=json!("native-original-goal-architecture-needs-unresolved-requirement-meaning");result["receipt"]=budget.receipt();return Ok(result);}
 let control_invention=if q["reviewedEffectProtocolContract"].is_null()&&repository_feature.as_ref().is_none_or(|p|p["candidateSnapshot"]["files"].as_array().is_none_or(|a|a.is_empty())){match requirement_control_flow_invention::run(q,&objective,&root,&requirement_graph,&catalog,&mut budget,c){Ok(candidate)=>candidate,Err(e)if e.starts_with("E_CANCELLED")||e.starts_with("E_RESOURCE")||e.starts_with("E_INTEGRITY")||e.starts_with("E_PROVENANCE")||e.starts_with("E_EVIDENCE")=>return Err(e),Err(e)=>{result["originalControlFlowInventionBlocker"]=json!(e);None}}}else{None};
 if let Some(candidate)=&control_invention{if candidate["generatedFiles"].as_array().is_none_or(|f|f.is_empty()){result["originalControlFlowInventionUnresolved"]=candidate.clone();}}
 if let Some(candidate)=control_invention.as_ref().filter(|v|v["state"]=="native-frozen-requirement-control-failed-independent-assessment"){result["nativeEngineeringRouteResults"]=json!([{"route":"original-requirement-native-control-flow-invention","unresolved":candidate}]);result["state"]=json!("native-original-goal-architecture-needs-unresolved-requirement-meaning");result["receipt"]=budget.receipt();return Ok(result);}
 let contract_invention=if q["reviewedEffectProtocolContract"].is_null()&&repository_feature.as_ref().is_none_or(|p|p["candidateSnapshot"]["files"].as_array().is_none_or(|a|a.is_empty()))&&control_invention.as_ref().is_none_or(|p|p["generatedFiles"].as_array().is_none_or(|a|a.is_empty())){match requirement_contract_constructive_synthesis::run(q,&objective,&root,&requirement_graph,&catalog,&mut budget,c){Ok(candidate)=>candidate,Err(e)if e.starts_with("E_CANCELLED")||e.starts_with("E_RESOURCE")||e.starts_with("E_INTEGRITY")||e.starts_with("E_PROVENANCE")||e.starts_with("E_EVIDENCE")=>return Err(e),Err(e)=>{result["originalContractArchitectureInventionBlocker"]=json!(e);None}}}else{None};
 if let Some(candidate)=&contract_invention{if candidate["generatedFiles"].as_array().is_none_or(|a|a.is_empty()){result["originalContractArchitectureInventionUnresolved"]=candidate.clone();}}
 if let Some(candidate)=contract_invention.as_ref().filter(|v|v["state"]=="native-frozen-natural-contract-failed-independent-assessment"){result["nativeEngineeringRouteResults"]=json!([{"route":"original-executable-contract-native-architecture-invention","unresolved":candidate}]);result["state"]=json!("native-original-goal-architecture-needs-unresolved-requirement-meaning");result["receipt"]=budget.receipt();return Ok(result);}
 let constraint_invention=if q["reviewedEffectProtocolContract"].is_null()&&contract_invention.as_ref().is_none_or(|p|p["generatedFiles"].as_array().is_none_or(|a|a.is_empty()))&&repository_feature.as_ref().is_none_or(|p|p["candidateSnapshot"]["files"].as_array().is_none_or(|a|a.is_empty()))&&control_invention.as_ref().is_none_or(|p|p["generatedFiles"].as_array().is_none_or(|a|a.is_empty())){match requirement_constraint_search::run(q,&objective,&root,&requirement_graph,&catalog,&mut budget,c){Ok(candidate)=>candidate,Err(e)if e.starts_with("E_CANCELLED")||e.starts_with("E_RESOURCE")||e.starts_with("E_INTEGRITY")||e.starts_with("E_PROVENANCE")||e.starts_with("E_EVIDENCE")=>return Err(e),Err(e)=>{result["originalConstraintSearchInventionBlocker"]=json!(e);None}}}else{None};
 if let Some(candidate)=&constraint_invention{if candidate["generatedFiles"].as_array().is_none_or(|a|a.is_empty()){result["originalConstraintSearchInventionUnresolved"]=candidate.clone();}}
 if let Some(candidate)=constraint_invention.as_ref().filter(|v|v["state"]=="native-frozen-natural-constraint-failed-independent-assessment"){result["nativeEngineeringRouteResults"]=json!([{"route":"original-natural-source-constraint-search-invention","unresolved":candidate}]);result["state"]=json!("native-original-goal-architecture-needs-unresolved-requirement-meaning");result["receipt"]=budget.receipt();return Ok(result);}
 let mut route_results=vec![];
 if let Some(project)=repository_feature.filter(|p|p["candidateSnapshot"]["files"].as_array().is_some_and(|a|!a.is_empty())){route_results.push(json!({"route":"actual-repository-source-linked-feature-mechanism-invention","result":project}));}
 else if let Some(project)=control_invention.filter(|v|v["generatedFiles"].as_array().is_some_and(|f|!f.is_empty())){route_results.push(json!({"route":"original-requirement-native-control-flow-invention","result":project,"independentOriginalWholeObjectiveEvidenceStillRequired":true}));}
 else if let Some(project)=contract_invention.filter(|v|v["generatedFiles"].as_array().is_some_and(|f|!f.is_empty())){route_results.push(json!({"route":"original-executable-contract-native-architecture-invention","result":project,"independentOriginalWholeObjectiveEvidenceStillRequired":true}));}
 else if let Some(project)=constraint_invention.filter(|v|v["generatedFiles"].as_array().is_some_and(|f|!f.is_empty())){route_results.push(json!({"route":"original-natural-source-constraint-search-invention","result":project,"independentOriginalWholeObjectiveEvidenceStillRequired":true}));}
 else if let Some(project)=super::effect_protocol_invention::run(q,&objective,&contract,&mut budget,c)?{if project["generatedFiles"].as_array().is_some_and(|a|!a.is_empty()){route_results.push(json!({"route":"original-effect-capability-and-transition-ir-invention","result":project}));}else{route_results.push(json!({"route":"original-effect-capability-and-transition-ir-invention","unresolved":project}));}}
 else if let Some(project)=if let Some(d)=&discovered_interaction{interaction_contract_discovery::synthesize(q,&objective,d,c)?}else{None}{if project["generatedFiles"].as_array().is_some_and(|a|!a.is_empty()){route_results.push(json!({"route":"discovered-original-interaction-constraints-native-program-invention","result":project}));}else{route_results.push(json!({"route":"discovered-original-interaction-constraints-native-program-invention","unresolved":project}));}}
 else if let Some(project)=executed_procedure_composition::run(q,&objective,&root,&requirement_graph["body"],&catalog,&mut budget,c)?{if project["generatedFiles"].as_array().is_some_and(|f|!f.is_empty()){route_results.push(json!({"route":"source-carrying-executed-procedure-composition","result":project}));}else{route_results.push(json!({"route":"source-carrying-executed-procedure-composition","unresolved":project}));}}
 else if let Some(project)=super::typed_program_source_lifting::run(q,&objective,&contract,&catalog.iter().map(|o|&o.port).collect::<Vec<_>>(),&mut budget,c)?{route_results.push(json!({"route":"actual-original-source-type-directed-language-transfer","result":project}));}
 else if let Some(project)=super::original_source_architecture_dag::run(q,&objective,&contract,&catalog.iter().map(|o|&o.port).collect::<Vec<_>>(),&mut budget,c)?{route_results.push(json!({"route":"original-source-backward-architectural-project","result":project}));}
 else if let Some(project)=super::plain_source_task_project::run(q,&objective,&contract,&catalog.iter().map(|o|&o.port).collect::<Vec<_>>(),&mut budget,c)?{route_results.push(json!({"route":"original-source-background-task-project","result":project}));}
 else if let Some(project)=super::multi_resource_source_architecture::run(q,&objective,&contract,&mut budget,c)?{route_results.push(json!({"route":"plain-original-goal-direct-multi-resource-source-project","result":project}));}
 else if direct{let mut task=q.clone();task["operation"]=json!("cognition.engineering.project.construct_ordinary_source");match super::natural_source_project::run(&task,c){Ok(r)=>route_results.push(json!({"route":"direct-ordinary-source","result":r})),Err(e)if e.starts_with("E_RESOURCE")||e.starts_with("E_CANCELLED")=>return Err(e),Err(e)=>route_results.push(json!({"route":"direct-ordinary-source","unresolved":e}))}}
 else if q["snapshot"]["files"].as_array().is_some_and(|x|!x.is_empty())&&super::repository_semantic_search::documented::eligible(q){let mut task=q.clone();task["probeObjective"]=json!(objective);task["operation"]=json!("cognition.engineering.repository.objective_repair");
 if let Some(r)=super::repository_semantic_search::documented::try_run(&task,c)?{route_results.push(json!({"route":"actual-original-documentary-repository-source-repair","result":r}));}}
 else if super::repository_system_invention::examples(&objective).is_ok_and(|r|r.len()>=3){
 match super::repository_system_invention::run(q,c){Ok(r)=>route_results.push(json!({"route":"original-examples-source-system-invention","result":r})),Err(e)if e.starts_with("E_RESOURCE")||e.starts_with("E_CANCELLED")=>return Err(e),Err(e)=>route_results.push(json!({"route":"original-examples-source-system-invention","unresolved":e}))}}
 else if let Some(project)=super::plain_state_android_source::run(q,&objective,&contract,c)?{route_results.push(json!({"route":"plain-original-goal-state-android-source-project","result":project}));}
 else if let Some(project)=super::plain_dataflow_android_source::run(q,&objective,&contract,c)?{route_results.push(json!({"route":"plain-original-goal-dataflow-android-source-project","result":project}));}
 else if let Some(project)=super::original_relational_rule_project::run(q,&objective,&contract,&mut budget,c)?{route_results.push(json!({"route":"plain-original-goal-relational-rule-project","result":project}));}
 else if let Some(project)=super::original_constraint_project::run(q,&objective,&contract,&mut budget,c)?{route_results.push(json!({"route":"plain-original-goal-constraint-assignment-project","result":project}));}
 else if let Some(project)=super::plain_goal_dataflow_source::synthesize_original_constraints(q,&objective,&contract,c)?{let actual=project["program"].is_object()&&project["generatedFiles"].as_array().is_some_and(|f|!f.is_empty());if actual{route_results.push(json!({"route":"original-typed-relation-constraint-to-native-program-synthesis","result":project}));}else{route_results.push(json!({"route":"original-typed-relation-constraint-to-native-program-synthesis","unresolved":project}));}}
 else if let Some(project)=super::plain_goal_dataflow_source::run(q,&objective,&contract,&mut budget,c)?{route_results.push(json!({"route":"plain-original-goal-typed-dataflow-source-project","result":project}));}
 else if let Some(project)=super::plain_goal_state_architecture::run(q,&objective,&contract,&mut budget,c)?{route_results.push(json!({"route":"plain-original-goal-direct-state-architecture-source-project","result":project}));}
 else if let Some(project)=super::plain_goal_lifecycle_source::run(q,&objective,&contract,&mut budget,c)?{route_results.push(json!({"route":"plain-original-goal-direct-lifecycle-source-project","result":project}));}
 else if let Some(workflow)=source_sequence(q,&objective,&stages,&catalog,&mut budget,c)?{route_results.push(json!({"route":"original-source-role-workflow","result":workflow}));}
 else{let admission=super::probe_original_construction(&objective,&root,memory,c)?;result["otherNativeSourceConstructionAdmission"]=json!(admission);
 if let Some(admitted)=admission.filter(|v|v["contract"]["complete"]==true&&v["externalEffectsAuthorized"]==false){let op=nonempty(&admitted,"operation")?;let mut request=json!({"operation":op,"objective":objective,"sourceRoot":root,"grant":q["grant"]});if request["grant"]["executionSteps"].is_null(){request["grant"]["executionSteps"]=q["grant"]["steps"].clone();}
 match super::execute_cancelable(&request,c){Ok(candidate)=>route_results.push(json!({"route":"actual-native-original-contract-construction","result":candidate,"independentOriginalWholeObjectiveEvidenceStillRequired":true})),Err(e)if e.starts_with("E_RESOURCE")||e.starts_with("E_CANCELLED")=>return Err(e),Err(e)=>route_results.push(json!({"route":"actual-native-original-contract-construction","unresolved":e}))}}
 }
 if q["reviewedEffectProtocolContract"].is_null()&&route_results.iter().all(|r|r.get("result").is_none())&&["reviewedSourceRepositories","reviewedInventedAlgorithms","reviewedCompositeAbstractions"].iter().any(|k|q[*k].as_array().is_some_and(|rows|!rows.is_empty())){
  match super::repository_system_invention::run(q,c){Ok(candidate)=>{let actual=candidate["program"].is_object()&&candidate["generatedFiles"].as_array().is_some_and(|files|!files.is_empty());if actual{route_results.push(json!({"route":"ordinary-original-source-goal-architecture-discovery","result":candidate,"independentOriginalWholeObjectiveEvidenceStillRequired":true}));}else{route_results.push(json!({"route":"ordinary-original-source-goal-architecture-discovery","unresolved":candidate}));}},Err(e)if e.starts_with("E_RESOURCE")||e.starts_with("E_CANCELLED")=>return Err(e),Err(e)=>route_results.push(json!({"route":"ordinary-original-source-goal-architecture-discovery","unresolved":e}))}
 }
 if q["reviewedEffectProtocolContract"].is_null()&&route_results.iter().all(|r|r["result"]["generatedFiles"].as_array().is_none_or(|f|f.is_empty())&&r["result"]["candidateSnapshot"]["files"].as_array().is_none_or(|f|f.is_empty()))&&q["snapshot"]["files"].as_array().is_some_and(|f|!f.is_empty()){
  let mut child=q.clone();child["probeObjective"]=json!(objective);let evidence=json!({"actualUnqualifiedOriginalSourceDeclarations":unsupported,"originalRepositoryCatalogued":true,"pureTypedRolesDoNotExcludeEffectfulSourceDiagnosis":true});
  if let Some(candidate)=super::repository_autodiscovery::structural_temporal_candidate(&child,&evidence,c)?{let actual=candidate["candidateSnapshot"]["files"].as_array().is_some_and(|f|!f.is_empty());if actual{route_results.push(json!({"route":"actual-original-effectful-temporal-source-repair","result":candidate,"independentOriginalWholeObjectiveEvidenceStillRequired":true}));}else{route_results.push(json!({"route":"actual-original-effectful-temporal-source-repair","unresolved":candidate}));}}
 }
 if q["reviewedEffectProtocolContract"].is_null()&&route_results.iter().all(|r|r["result"]["generatedFiles"].as_array().is_none_or(|f|f.is_empty())&&r["result"]["candidateSnapshot"]["files"].as_array().is_none_or(|f|f.is_empty())){
  match requirement_graph_construction::run(q,&objective,&root,&requirement_graph,&catalog,&mut budget,c){Ok(Some(candidate))=>{let actual=candidate["generatedFiles"].as_array().is_some_and(|f|!f.is_empty());if actual{route_results.push(json!({"route":"original-requirement-graph-mechanism-construction","result":candidate,"independentOriginalWholeObjectiveEvidenceStillRequired":true}));}else{route_results.push(json!({"route":"original-requirement-graph-mechanism-construction","unresolved":candidate}));}},Ok(None)=>{},Err(e)if e.starts_with("E_RESOURCE")||e.starts_with("E_CANCELLED")=>return Err(e),Err(e)=>route_results.push(json!({"route":"original-requirement-graph-mechanism-construction","unresolved":e}))}
 }
 result["nativeEngineeringRouteResults"]=json!(route_results);result["state"]=json!(if route_results.iter().any(|r|r.get("result").is_some()){"native-original-goal-source-candidate-or-assessment-produced"}else{"native-original-goal-architecture-needs-unresolved-requirement-meaning"});result["receipt"]=budget.receipt();Ok(result)
}
