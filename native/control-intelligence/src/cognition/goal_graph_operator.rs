//! Transfer an actually qualified multi-stage native computation as a whole
//! dataflow mechanism, not disconnected stage fragments. Candidate role
//! assignments are frozen from current construction interfaces only.
use super::{engineering,native_skill,grammar_type,esc,sha,st,witness_pins,R};
use serde_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet};
#[path="goal_graph_link_overlay.rs"] mod link_overlay;
#[path="goal_graph_direct_search.rs"] pub(super) mod direct_search;
#[path="goal_cross_capsule_computation.rs"] pub(super) mod cross_capsule;
#[path="goal_compositional_native_graph.rs"] pub(super) mod compositional_graph;
#[path="goal_graph_role_decomposition.rs"] mod role_decomposition;
#[path="goal_graph_input_identity.rs"] pub(super) mod input_identity;
#[path="goal_graph_optional_binding.rs"] mod optional_binding;
fn canon(s:&str)->String{s.chars().filter(|c|c.is_alphanumeric()).flat_map(char::to_lowercase).collect()}
fn leaf(p:&str)->String{p.rsplit('/').next().unwrap_or("").replace("~1","/").replace("~0","~")}
fn related(a:&str,b:&str)->bool{a==b||a.strip_prefix(b).is_some_and(|p|p.starts_with('/'))||b.strip_prefix(a).is_some_and(|p|p.starts_with('/'))}
#[derive(Clone)]struct Port{path:String,shape:Value}
fn ports(s:&Value,p:&str,out:&mut Vec<Port>,depth:u8){if depth>10||out.len()>192||s["optional"]==true||s["kind"]=="supplied-by-upstream"{return;}if !p.is_empty()&&grammar_type(s).is_some(){out.push(Port{path:p.into(),shape:s.clone()});}if s["nullable"]==true{return;}if let Some(fs)=s["fields"].as_object(){for(k,v)in fs{ports(v,&format!("{p}/{}",esc(k)),out,depth+1);}}else if s["kind"]=="union"{for key in native_skill::common_record_keys(s){if let Some(role)=native_skill::total_port_shape(s,&[key.clone()]){ports(&role,&format!("{p}/{}",esc(&key)),out,depth+1);}}}}
fn exact_rank(a:&str,b:&str)->usize{
 let left=a.split('/').filter(|p|!p.is_empty()).map(canon).collect::<Vec<_>>();let right=b.split('/').filter(|p|!p.is_empty()).map(canon).collect::<Vec<_>>();
 left.iter().rev().zip(right.iter().rev()).take_while(|(a,b)|a==b).count()*100
}
fn stage_roles(shape:&Value,path:&str,stage:&str,links:&[Value],current:&[Port],out:&mut Vec<Port>,depth:u8)->Option<()>{
 if depth>12||out.len()>64{return None;}if links.iter().any(|l|l["toStage"]==stage&&l["toPath"]==path){return Some(());}
 let full=format!("/{stage}{path}");let has_link=links.iter().any(|l|l["toStage"]==stage&&l["toPath"].as_str().is_some_and(|p|related(p,path)||path.is_empty()));
 if !path.is_empty()&&!has_link&&current.iter().any(|r|exact_rank(&full,&r.path)>0&&native_skill::compatible(&r.shape,shape)){
  out.push(Port{path:full,shape:shape.clone()});return Some(());
 }
 if shape["optional"]==true{return Some(());}if has_link&&(shape["kind"]=="union"||shape["nullable"]==true){return None;}if let Some(fields)=shape["fields"].as_object(){for(k,v)in fields{stage_roles(v,&format!("{path}/{}",esc(k)),stage,links,current,out,depth+1)?;}return Some(());}
 if grammar_type(shape).is_none(){return None;}out.push(Port{path:full,shape:shape.clone()});Some(())
}
fn variable_role_contract(shape:&Value)->bool{
 if shape["optional"]==true||shape["nullable"]==true||shape["kind"]=="union"{return true;}
 if let Some(fields)=shape["fields"].as_object(){return fields.values().any(variable_role_contract);}
 shape.get("item").is_some_and(variable_role_contract)
}
/// Prefer the actual complete external role when an original branch-aware
/// record is available. Internal linked ports are already marked by the
/// capsule's derived externalInputShape and never become caller operands.
fn external_stage_roles(shape:&Value,path:&str,stage:&str,current:&[Port],out:&mut Vec<Port>,depth:u8)->Option<()>{
 if depth>64{return None;}if shape["kind"]=="supplied-by-upstream"{return Some(());}
 let full=format!("/{stage}{path}");
 let whole_possible=current.iter().any(|r|native_skill::compatible(&r.shape,shape));
 let exact_whole=whole_possible&&current.iter().any(|r|exact_rank(&full,&r.path)>0&&native_skill::compatible(&r.shape,shape));
 if exact_whole||whole_possible&&shape["kind"]=="record"&&variable_role_contract(shape){out.push(Port{path:full,shape:shape.clone()});return Some(());}
 if shape["optional"]==true{return Some(());}
 if shape["kind"]=="union"||shape["nullable"]==true{
  if !whole_possible{return None;}out.push(Port{path:full,shape:shape.clone()});return Some(());
 }
 if let Some(fields)=shape["fields"].as_object(){
  let mut parts=vec![];let mut complete=true;
  for(k,v)in fields{if external_stage_roles(v,&format!("{path}/{}",esc(k)),stage,current,&mut parts,depth+1).is_none(){complete=false;break;}}
  if complete{out.extend(parts);return Some(());}
 }
 if !whole_possible||grammar_type(shape).is_none(){return None;}out.push(Port{path:full,shape:shape.clone()});Some(())
}

fn role_assignments(required:&[Port],current:&[Port])->Vec<(usize,BTreeMap<String,String>)>{
 let mut roles=required.iter().map(|r|{let mut choices=current.iter().filter(|p|native_skill::compatible(&p.shape,&r.shape)).map(|p|(exact_rank(&r.path,&p.path),p)).collect::<Vec<_>>();choices.sort_by(|a,b|b.0.cmp(&a.0).then_with(||a.1.path.cmp(&b.1.path)));if choices.first().is_some_and(|x|x.0>0){choices.retain(|c|c.0>0);} (r,choices)}).collect::<Vec<_>>();
 roles.sort_by_key(|(_,choices)|choices.len());let mut beam=vec![(0usize,BTreeMap::<String,String>::new())];
 for(r,choices)in roles{let mut next=Vec::new();for(score,bindings)in beam{for(rank,p)in &choices{
  if bindings.iter().any(|(old,used)|related(used,&p.path)&&!(used==&p.path&&canon(&leaf(old))==canon(&leaf(&r.path))&&*rank>0)){continue;}
  let mut b=bindings.clone();b.insert(r.path.clone(),p.path.clone());next.push((score+rank,b));
 }}next.sort_by(|a,b|b.0.cmp(&a.0).then_with(||a.1.cmp(&b.1)));next.truncate(6);beam=next;if beam.is_empty(){break;}}beam
}
fn variable(stage:&str)->Value{json!({"op":"var","name":format!("graph_{stage}")})}
fn select(value:Value,p:&str)->Value{if p.is_empty(){value}else{json!({"op":"get","value":value,"path":p})}}
fn argument(shape:&Value,path:&str,stage:&str,links:&[Value],bindings:&BTreeMap<String,String>,depth:u8)->R<Option<Value>>{
 if depth>12{return Err("E_RESOURCE: transferable original graph input nesting".into());}
 if let Some(l)=links.iter().find(|l|l["toStage"]==stage&&l["toPath"]==path){return Ok(Some(select(variable(st(l,"fromStage")?),l["fromPath"].as_str().ok_or("E_SCOPE: original graph output path")?)));}
 if let Some(p)=bindings.get(&format!("/{stage}{path}")){return Ok(Some(json!({"op":"input","path":p})));}
 if shape["optional"]==true{return Ok(None);}if let Some(fields)=shape["fields"].as_object(){let mut out=BTreeMap::new();for(k,v)in fields{if let Some(x)=argument(v,&format!("{path}/{}",esc(k)),stage,links,bindings,depth+1)?{out.insert(k.clone(),x);}}return Ok(Some(json!({"op":"record","fields":out})));}
 Err("E_SCOPE: original graph donor has unmapped required input".into())
}
fn build(cap:&Value,target:&str,bindings:&BTreeMap<String,String>,scope:&str)->R<Value>{
 let stages=cap["body"]["stages"].as_array().ok_or("E_SCOPE: original graph stages")?;let links=cap["body"]["links"].as_array().ok_or("E_SCOPE: original graph links")?;
 let mut functions=BTreeMap::new();let mut lets=Vec::new();for stage in stages{let id=st(stage,"id")?;
  let (f,callable)=engineering::link_pure_mechanism(&stage["program"],&format!("qualified-graph:{scope}:{id}"))?;
  for(k,v)in f{if functions.insert(k,v).is_some(){return Err("E_INTEGRITY: original graph callable identity collided".into());}}
  let arg=argument(&stage["inputShape"],"",id,links,bindings,0)?.ok_or("E_SCOPE: original graph donor stage input unresolved")?;
  lets.push(json!({"name":format!("graph_{id}"),"value":{"op":"call","name":callable,"args":[arg]}}));
 }
 let tail=target.strip_prefix('/').ok_or("E_SCOPE: original graph target output")?;let(stage,path)=tail.split_once('/').unwrap_or((tail,""));let path=if path.is_empty(){String::new()}else{format!("/{path}")};
 let p=json!({"schema":"asterion.program/1","numericPolicy":"strict-reference-v1","functions":functions,"body":{"op":"let","bindings":lets,"body":select(variable(stage),&path)}});engineering::validate_owned_execution(&p)?;Ok(p)
}
fn external_argument(shape:&Value,path:&str,stage:&str,bindings:&BTreeMap<String,String>,assembled:&BTreeMap<String,Value>,optional:&BTreeSet<String>,depth:u8)->R<Option<Value>>{
 if depth>64{return Err("E_RESOURCE: original external graph role nesting".into());}
 if shape["kind"]=="supplied-by-upstream"{return Ok(None);}
 let full=format!("/{stage}{path}");
 if let Some(p)=bindings.get(&full){if optional.contains(&full){return Err("E_INTEGRITY: optional graph role requires original record presence insertion".into());}return Ok(Some(json!({"op":"input","path":p})));}
 let record=if let Some(mode)=assembled.get(&full){
   if mode.is_null()&&shape["kind"]=="record"{shape}
   else if shape["kind"]=="union"{shape["variants"].as_array().and_then(|a|mode.as_u64().and_then(|n|usize::try_from(n).ok()).and_then(|i|a.get(i))).filter(|r|r["kind"]=="record").ok_or("E_INTEGRITY: original graph structural record variant changed")?}
   else{return Err("E_INTEGRITY: assembled original graph role is not a recorded record variant".into());}
 }else{
   if shape["optional"]==true{return Ok(None);}
   if shape["nullable"]==true||shape["kind"]=="union"{return Err("E_SCOPE: original variant external input requires complete observed role binding".into());}
   shape
 };
 if let Some(fields)=record["fields"].as_object(){let mut record=BTreeMap::new();let mut dynamic=vec![];for(key,field)in fields{
  let child=format!("{path}/{}",esc(key));let role=format!("/{stage}{child}");
  if optional.contains(&role){if field["optional"]!=true{return Err("E_INTEGRITY: dynamic absence on required original graph role".into());}let source=bindings.get(&role).ok_or("E_INTEGRITY: original optional graph role mapping missing")?;dynamic.push(optional_binding::fragment(key,source,&role)?);continue;}
  if let Some(value)=external_argument(field,&child,stage,bindings,assembled,optional,depth+1)?{record.insert(key.clone(),value);}
 }return Ok(Some(optional_binding::merge_fields(record,dynamic)));}
 Err("E_SCOPE: original graph external role has no frozen binding".into())
}
pub(super) fn build_external(cap:&Value,target:&str,bindings:&BTreeMap<String,String>,scope:&str)->R<Value>{build_external_with_modes(cap,target,bindings,&BTreeMap::new(),scope)}
fn build_external_with_modes(cap:&Value,target:&str,bindings:&BTreeMap<String,String>,assembled:&BTreeMap<String,Value>,scope:&str)->R<Value>{build_external_with_optional_modes(cap,target,bindings,assembled,&BTreeSet::new(),scope)}
fn build_external_with_optional_modes(cap:&Value,target:&str,bindings:&BTreeMap<String,String>,assembled:&BTreeMap<String,Value>,optional:&BTreeSet<String>,scope:&str)->R<Value>{
 let body=&cap["body"];let stages=body["stages"].as_array().ok_or("E_SCOPE: original graph stages")?;let links=body["links"].as_array().ok_or("E_SCOPE: original graph links")?;
 let mut functions=BTreeMap::new();let mut lets=Vec::new();
 for stage in stages{let id=st(stage,"id")?;let external=body["externalInputShape"]["fields"].get(id).ok_or("E_INTEGRITY: exact original graph external stage contract")?;
  let (f,callable)=engineering::link_pure_mechanism(&stage["program"],&format!("qualified-graph-observed-overlay:{scope}:{id}"))?;
  for(k,v)in f{if functions.insert(k,v).is_some(){return Err("E_INTEGRITY: original graph callable identity collided".into());}}
  let arg=external_argument(external,"",id,bindings,assembled,optional,0)?;let complete=link_overlay::stage_argument(id,arg,links,scope)?;
  let guarded=engineering::guard_original_native_stage_call(stage,&callable,complete)?;
  lets.push(json!({"name":format!("graph_{id}"),"value":guarded}));
 }
 let tail=target.strip_prefix('/').ok_or("E_SCOPE: original graph target output")?;let(stage,path)=tail.split_once('/').unwrap_or((tail,""));let path=if path.is_empty(){String::new()}else{format!("/{path}")};
 let p=json!({"schema":"asterion.program/1","numericPolicy":"strict-reference-v1","functions":functions,"body":{"op":"let","bindings":lets,"body":select(variable(stage),&path)}});engineering::validate_owned_execution(&p)?;Ok(p)
}

pub(super) fn donors(name:&str,cap:&Value,mapping:&Value)->R<Vec<Value>>{
 if !name.starts_with("project:")&&!name.starts_with("transient-study:"){return Ok(vec![]);}let b=&cap["body"];
 let stages=b["stages"].as_array().ok_or("E_SCOPE: actual graph stages")?;if stages.len()<2||stages.len()>8{return Ok(vec![]);}
 let links=b["links"].as_array().ok_or("E_SCOPE: actual graph links")?;if links.is_empty(){return Ok(vec![]);}
 let mut support=stages.iter().flat_map(|s|s["originalEvidenceSources"].as_array().into_iter().flatten()).cloned().collect::<Vec<_>>();
 if b["wholeGraphIndependentAssessmentSource"].is_object(){support.push(b["wholeGraphIndependentAssessmentSource"].clone());}
 if !support.iter().any(|r|r["supportKind"]=="independent-assessment"){return Ok(vec![]);}
 let mut seen=BTreeSet::new();support.retain(|r|seen.insert(r.to_string()));
 let mut current=Vec::new();for role in mapping["inputRoles"].as_array().into_iter().flatten(){ports(&role["shape"],&format!("/{}",esc(st(role,"role")?)),&mut current,0);}
 let observed_overlay=stages.iter().any(|s|variable_role_contract(&s["inputShape"])||variable_role_contract(&s["outputShape"]));
 let mut required=Vec::new();for stage in stages{let id=st(stage,"id")?;let resolved=if observed_overlay{let shape=b["externalInputShape"]["fields"].get(id).ok_or("E_INTEGRITY: original external stage role contract")?;external_stage_roles(shape,"",id,&current,&mut required,0)}else{stage_roles(&stage["inputShape"],"",id,links,&current,&mut required,0)};if resolved.is_none(){return Ok(vec![]);}}
 let assignments=role_assignments(&required,&current);if assignments.is_empty(){return Ok(vec![]);}
 let mut outputs=Vec::new();ports(&b["outputShape"],"",&mut outputs,0);let desired=st(mapping,"fieldRole")?;
 let mut targets=outputs.into_iter().filter(|p|(p.path.matches('/').count()>=2||p.shape["kind"]!="record")&&(native_skill::compatible(&p.shape,&mapping["outputShape"])||observed_overlay&&native_skill::compatible(&mapping["outputShape"],&p.shape))).collect::<Vec<_>>();
 if targets.iter().any(|p|canon(&leaf(&p.path))==canon(desired)){targets.retain(|p|canon(&leaf(&p.path))==canon(desired));}
 if targets.is_empty()||targets.len()>4{return Ok(vec![]);}targets.sort_by(|a,b|a.path.cmp(&b.path));
 let mut roots=stages.iter().filter_map(|s|s["sourceRoot"].as_str()).map(str::to_owned).collect::<BTreeSet<_>>();roots.extend(support.iter().filter_map(|r|r["sourceId"].as_str()).map(str::to_owned));roots.extend(b["derivedSkillSources"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));roots.insert(st(b,"creationSource")?.to_owned());
 let mut pins=support.iter().flat_map(witness_pins).collect::<BTreeSet<_>>();pins.extend(b["originalSourceContentPins"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));
 let types=current.iter().filter_map(|p|Some((p.path.clone(),grammar_type(&p.shape)?))).collect::<BTreeMap<_,_>>();let mut result=Vec::new();
 for(score,bindings)in assignments{for target in &targets{let identity=sha(&json!([cap["digest"],bindings,target.path]).to_string());let Ok(program)=(if observed_overlay{build_external(cap,&target.path,&bindings,&identity)}else{build(cap,&target.path,&bindings,&identity)})else{continue;};
  let mut candidate=json!({"sourceRoot":format!("qualified-graph-operator:{identity}"),"sourceLineage":roots,"sourceContentLineage":pins,"retainedSourceEvidence":support,"program":program,"inputTypes":types,
   "actualFrozenWholeGraphDonor":{"originalCapsuleDigest":cap["digest"],"exactStageProgramDigests":stages.iter().map(|s|&s["programDigest"]).collect::<Vec<_>>(),"originalTypedLinkDigest":sha(&json!(links).to_string()),"currentInputRoleCorrespondence":bindings,"originalTargetOutputPath":target.path,"currentOutputType":mapping["outputType"],"literalRoleScore":score,"historicalValuesReused":false,"freshIndependentQualificationEstablished":false}});
  if observed_overlay{candidate["actualFrozenWholeGraphDonor"]["originalExternalRoleContractUsed"]=json!(true);candidate["actualFrozenWholeGraphDonor"]["exactOriginalNestedLinksPreserved"]=json!(true);candidate["actualFrozenWholeGraphDonor"]["completeOriginalStageContractsGuarded"]=json!(true);candidate["actualFrozenWholeGraphDonor"]["currentOutputNarrowingRequiresFreshAssessment"]=json!(!native_skill::compatible(&target.shape,&mapping["outputShape"]));}
  result.push(candidate);if result.len()>=4{return Ok(result);}
 }}Ok(result)
}
/// Keep only explicitly lifted graph bodies as complete reusable production
/// candidates; ordinary corpus fragments retain their existing policy.
pub(super) fn augment(grammar:&Value,corpus:&Value)->R<Value>{let mut out=grammar.clone();let mut complete=Vec::new();let mut seen=BTreeSet::new();
 for row in corpus.as_array().into_iter().flatten().filter(|r|r["actualFrozenWholeGraphDonor"].is_object()&&!r["actualPartialOriginalFitCoverage"].is_object()){
  let target=st(&row["actualFrozenWholeGraphDonor"],"currentOutputType")?;let root=st(row,"sourceRoot")?;let p=&row["program"];let key=sha(&p.to_string());if !seen.insert(key.clone()){continue;}
  let fields=out["functions"].as_object_mut().ok_or("E_TYPE: actual acquired grammar functions")?;for(k,v)in p["functions"].as_object().into_iter().flatten(){if fields.get(k).is_some_and(|old|old!=v){return Err("E_INTEGRITY: original lifted graph source helper changed".into());}fields.insert(k.clone(),v.clone());}
  let mut lineage=row["sourceLineage"].as_array().cloned().unwrap_or_default();lineage.push(json!(root));complete.push(json!({"id":format!("whole-graph-{}",&key[..20]),"resultType":target,"template":p["body"],"requires":{},"sourceRoots":lineage}));
 }
 if !complete.is_empty(){let productions=out["productions"].as_array_mut().ok_or("E_TYPE: actual acquired grammar productions")?;complete.append(productions);*productions=complete;}Ok(out)
}

/// Discover a compositional source procedure from complementary actual
/// behavior, not a predetermined operation family. Every member is a
/// previously source-qualified graph/procedure, freshly executed on current
/// original fit inputs. No held label is consulted by this cover planner.
pub(super) fn partial_composition_plan(corpus:&Value,fit:&Value)->R<Option<Value>>{
 let rows=fit.as_array().ok_or("E_INTEGRITY: original partial-composition fit observations")?;if rows.len()<2||rows.iter().any(|r|r["partition"]!="fit"){return Ok(None);}
 let fit_digest=sha(&fit.to_string());let universe=rows.iter().filter_map(|r|r["id"].as_str()).map(str::to_owned).collect::<BTreeSet<_>>();if universe.len()!=rows.len(){return Err("E_INTEGRITY: original partial procedure fit identity extent".into());}
 let mut candidates=Vec::<(Value,BTreeSet<String>,BTreeSet<String>)>::new();let mut seen=BTreeSet::new();
 for donor in corpus.as_array().into_iter().flatten(){let coverage=&donor["actualPartialOriginalFitCoverage"];if coverage["actualOriginalFitDigest"]!=fit_digest||coverage["actualCompleteNativeProcedureFitEstablished"]!=false||coverage["independentOutcomeLabelsConsulted"]!=false||!donor["actualFrozenWholeGraphDonor"].is_object(){continue;}
  let Some(cases)=coverage["actualCompleteComparedFitCases"].as_array().filter(|a|a.len()==rows.len())else{continue;};let mut matched=BTreeSet::new();let mut valid=true;
  for (case,row) in cases.iter().zip(rows){if case["originalFitObservation"]!=row["id"]||case["originalSourceRoot"]!=row["sourceRoot"]||case["actualOriginalFitInputDigest"]!=sha(&row["input"].to_string())||case["actualNativeFitReceiptDigest"].as_str().is_none_or(|s|s.len()!=64)||!case["actualCompleteOriginalFitOutcomeMatched"].is_boolean(){valid=false;break;}if case["actualCompleteOriginalFitOutcomeMatched"]==true{matched.insert(row["id"].as_str().unwrap().to_owned());}}
  let origins=donor["sourceContentLineage"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect::<BTreeSet<_>>();
  if !valid||matched.is_empty()||matched.len()==rows.len()||origins.is_empty()||!seen.insert(sha(&donor["program"].to_string())){continue;}
  candidates.push((donor.clone(),matched,origins));
 }
 if candidates.len()<2||candidates.iter().flat_map(|(_,m,_)|m.iter().cloned()).collect::<BTreeSet<_>>()!=universe{return Ok(None);}
 candidates.sort_by_key(|(donor,match_,_)|(std::cmp::Reverse(match_.len()),sha(&donor["program"].to_string())));
 let mut best:Option<(Vec<usize>,usize)>=None;
 // Greedy source-disjoint cover from every observed first member; new
 // branches must contribute an actually different successful fit extent.
 // A complete cover merely proposes a guard-learning problem.
 for first in 0..candidates.len(){let mut selection=vec![first];let mut covered=candidates[first].1.clone();let mut source=candidates[first].2.clone();
  while covered!=universe{let next=candidates.iter().enumerate().filter(|(i,(_,_,pins))|!selection.contains(i)&&pins.is_disjoint(&source)).map(|(i,(_,matches,_))|(i,matches.difference(&covered).count())).filter(|(_,n)|*n>0).max_by(|a,b|a.1.cmp(&b.1).then_with(||b.0.cmp(&a.0)));let Some((i,_))=next else{break;};selection.push(i);covered.extend(candidates[i].1.iter().cloned());source.extend(candidates[i].2.iter().cloned());}
  if covered==universe&&selection.len()>1{let extent=selection.iter().map(|i|candidates[*i].0["program"].to_string().len()).sum();if best.as_ref().is_none_or(|(old,n)|(selection.len(),extent)<(old.len(),*n)){best=Some((selection,extent));}}
 }
 let Some((selected,_))=best else{return Ok(None);};let mut remaining=universe.clone();let mut members=Vec::new();
 for i in selected{let(donor,matched,_)=&candidates[i];let assigned=remaining.intersection(matched).cloned().collect::<BTreeSet<_>>();if assigned.is_empty(){continue;}remaining=remaining.difference(&assigned).cloned().collect();members.push(json!({"donor":donor,"actualAssignedOriginalFitCases":assigned,"actualRemainingAfterMember":remaining}));}
 if !remaining.is_empty()||members.len()<2{return Ok(None);}let body=json!({"schema":"asterion.control.actual-complementary-source-procedure-construction/1","actualOriginalFitDigest":fit_digest,"actualSourceDisjointMemberProcedures":members,"actualCompleteFitCaseCoverFromObservedMemberExecutions":true,"historicalValuesReused":false,"independentOutcomeLabelsConsulted":false,"externalEffectsAuthorized":false});
 Ok(Some(json!({"digest":sha(&body.to_string()),"body":body})))
}
/// Renewably synthesize the branching guards using the actual original
/// typed grammar and only the observed current-fit routing obligations.
/// The resulting complete executable must still replay all whole-fit cases
/// and pass the existing protected independent assessment.
pub(super) fn resume_partial_composition(plan:&Value,fit:&Value,grammar:&Value,checkpoint:&Value,grant:&Value,c:&std::sync::atomic::AtomicBool)->R<Value>{
 let b=&plan["body"];if plan["digest"]!=sha(&b.to_string())||b["actualOriginalFitDigest"]!=sha(&fit.to_string())||b["externalEffectsAuthorized"]!=false{return Err("E_INTEGRITY: original conditional composition fit scope changed".into());}
 let members=b["actualSourceDisjointMemberProcedures"].as_array().filter(|a|a.len()>=2).ok_or("E_EVIDENCE: complementary original procedure cover")?;
 let mut cursor=if checkpoint.is_null(){json!({"actualPlanDigest":plan["digest"],"actualGrammarDigest":sha(&grammar.to_string()),"nextGuard":0,"guardPrograms":[],"child":null})}else{checkpoint.clone()};
 if cursor["actualPlanDigest"]!=plan["digest"]||cursor["actualGrammarDigest"]!=sha(&grammar.to_string()){return Err("E_INTEGRITY: original partial procedure guard frontier changed".into());}
 let at=cursor["nextGuard"].as_u64().unwrap_or(u64::MAX)as usize;if at>=members.len()||cursor["guardPrograms"].as_array().is_none_or(|a|a.len()!=at){return Err("E_INTEGRITY: partial procedure guard cursor position".into());}
 if at+1<members.len(){
  if cursor["child"].is_null(){let chosen=members[at]["actualAssignedOriginalFitCases"].as_array().unwrap().iter().filter_map(Value::as_str).collect::<BTreeSet<_>>();let future=members[at]["actualRemainingAfterMember"].as_array().unwrap().iter().filter_map(Value::as_str).collect::<BTreeSet<_>>();
   let observations=fit.as_array().unwrap().iter().filter_map(|r|{let id=r["id"].as_str()?;if !chosen.contains(id)&&!future.contains(id){return None;}let mut row=r.clone();row["output"]=json!(chosen.contains(id));Some(row)}).collect::<Vec<_>>();
   let mut guard_grammar=grammar.clone();guard_grammar["start"]=json!("boolean");
   cursor["child"]=engineering::start_search(&json!({"grammar":guard_grammar,"observations":observations}),false)?;
  }
  let search=engineering::resume_search(&cursor["child"],grant,c)?;
  match search["state"].as_str(){Some("suspended")=>{cursor["child"]=search["checkpoint"].clone();return Ok(json!({"state":"suspended","checkpoint":cursor,"reason":search["reason"]}));},Some("candidate")=>{
    let candidate=&search["candidate"];if candidate["fit"]["allObservedCasesMatched"]!=true{return Err("E_INTEGRITY: native conditional guard lacks all original routing fits".into());}
    cursor["guardPrograms"].as_array_mut().unwrap().push(json!({"program":candidate["program"],"actualGuardProgramDigest":candidate["programDigest"],"actualFitRoutingEvidence":candidate["fit"],"productionDerivation":candidate["productionDerivation"],"actualGuardTrainingRoots":candidate["trainingRoots"]}));
    cursor["nextGuard"]=json!(at+1);cursor["child"]=Value::Null;return Ok(json!({"state":"suspended","checkpoint":cursor,"reason":{"kind":"next-original-routing-obligation"}}));
   },_=>return Ok(json!({"state":"exhausted","actualUnresolvedGuardIndex":at,"actualOriginalMemberCoverRetained":true,"independentOutcomeLabelsConsulted":false}))}
 }
 let guards=cursor["guardPrograms"].as_array().unwrap();let mut functions=BTreeMap::new();let mut branches=Vec::new();
 for(i,member)in members.iter().enumerate(){let(d,call)=engineering::link_pure_mechanism(&member["donor"]["program"],&format!("partial-procedure-{}-{i}",plan["digest"].as_str().unwrap_or("")))?;for(k,v)in d{if functions.insert(k,v).is_some(){return Err("E_INTEGRITY: acquired conditional branch callable collision".into());}}branches.push(json!({"op":"call","name":call,"args":[{"op":"input","path":""}]}));}
 let mut condition_calls=Vec::new();for(i,guard)in guards.iter().enumerate(){let(d,call)=engineering::link_pure_mechanism(&guard["program"],&format!("partial-procedure-guard-{}-{i}",plan["digest"].as_str().unwrap_or("")))?;for(k,v)in d{if functions.insert(k,v).is_some(){return Err("E_INTEGRITY: acquired conditional guard callable collision".into());}}condition_calls.push(json!({"op":"call","name":call,"args":[{"op":"input","path":""}]}));}
 let mut body=branches.pop().ok_or("E_INVARIANT: complementary native branch")?;for(condition,branch)in condition_calls.into_iter().zip(branches).rev(){body=json!({"op":"if","condition":condition,"then":branch,"else":body});}
 let program=json!({"schema":"asterion.program/1","numericPolicy":"strict-reference-v1","functions":functions,"body":body});engineering::validate_owned_execution(&program)?;
 let roots=fit.as_array().into_iter().flatten().filter_map(|r|r["sourceRoot"].as_str()).map(str::to_owned).chain(members.iter().flat_map(|m|m["donor"]["sourceLineage"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned))).chain(guards.iter().flat_map(|r|r["actualGuardTrainingRoots"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned))).collect::<BTreeSet<_>>();
 let candidate=json!({"program":program,"programDigest":engineering::digest("control.engineering.source",&program)?,"trainingRoots":roots,"fit":{"allObservedCasesMatched":false,"actualOriginalRoutingGuardFitsEstablished":true,"actualCompleteWholeComposedFitReplayRequired":true},"actualFrozenPartialProcedureComposition":{"plan":plan,"actualGuardPrograms":guards,"actualCompleteWholeComposedFitReplayRequired":true,"independentOutcomeLabelsConsulted":false},"independentOutcomeLabelsConsulted":false});
 Ok(json!({"state":"candidate","candidate":candidate,"receipt":{"actualSourceDisjointComplementaryProceduresCombined":members.len(),"actualNativeRoutingGuardCount":guards.len(),"actualWholeFitReplayRequired":true,"independentOutcomeLabelsConsulted":false}}))
}
