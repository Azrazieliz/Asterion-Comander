//! Compose independently retained executable source principles through
//! current exact role interfaces. The graph is built without destination
//! outcome values; every intermediate is actually computed, never fetched
//! from the target row or copied from historical observations.
use super::{Source,Step,cell,hash,sealed};
use super::super::*;
use serde_json::{json,Value};
use serde::{Serialize,Deserialize};
use std::collections::{BTreeMap,BTreeSet,VecDeque};
use std::sync::atomic::{AtomicBool,Ordering};
type R<T>=Result<T,String>;
const MEMORY:&str="sourceComposedPrincipleGraphMemory";
const SCHEMA:&str="asterion.control.independently-compared-native-principle-graph/1";
fn strings(v:&Value)->BTreeSet<String>{v.as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect()}
fn pin(v:&Value)->String{hash(&v.to_string())}
fn hex(s:&str)->bool{s.len()==64&&s.bytes().all(|b|b.is_ascii_hexdigit())}
fn lineage(v:&Value)->BTreeSet<String>{v["originalIndependentWitnessSha256s"].as_array().into_iter().flatten().filter_map(Value::as_str).chain(v["sourceSha256"].as_str()).filter(|p|hex(p)).map(str::to_owned).collect()}
fn stop(c:&AtomicBool)->R<()>{if c.load(Ordering::Acquire){Err("E_CANCELLED: native source principle graph".into())}else{Ok(())}}
fn charge(work:&mut u64,n:u64,c:&AtomicBool)->R<bool>{stop(c)?;if *work<n{Ok(false)}else{*work-=n;Ok(true)}}
fn esc(s:&str)->String{s.replace('~',"~0").replace('/',"~1")}
fn pointer(rows:&[Value],raw:&str)->Option<String>{
 let direct=rows.iter().any(|r|r.get(raw).is_some());let ptr=raw.starts_with('/')&&rows.iter().any(|r|r.pointer(raw).is_some());
 if direct&&ptr{return None;}Some(if direct||!raw.starts_with('/') {format!("/{}",esc(raw))}else{raw.to_owned()})
}
fn overlap(a:&str,b:&str)->bool{a==b||a.strip_prefix(b).is_some_and(|s|s.starts_with('/'))||b.strip_prefix(a).is_some_and(|s|s.starts_with('/'))}
#[derive(Clone,Default)]
struct Lookup{
 joint:BTreeMap<(String,String),BTreeMap<String,(Value,Vec<usize>)>>,
 left:BTreeMap<String,BTreeMap<String,Vec<usize>>>,right:BTreeMap<String,BTreeMap<String,(Value,Vec<usize>)>>
}
#[derive(Clone)]
struct Op{step:Step,family:String,components:Option<(Vec<String>,Vec<String>)>,index:Lookup}
impl Op{
 fn inputs(&self)->&[String]{if self.family=="composition"{&self.step.input[..1]}else{&self.step.input}}
 fn id(&self)->String{pin(&json!([self.step.rule,self.step.input,self.step.output,self.components]))}
}
fn add_index(op:&mut Op,src:&Source,work:&mut u64,c:&AtomicBool)->R<bool>{
 if !matches!(op.family.as_str(),"composition"|"joint-concept"){return Ok(true);}
 for(i,row)in src.rows.iter().enumerate(){if !charge(work,1,c)?{return Ok(false);}
  let a=cell(row,&op.step.input[0]);let b=cell(row,&op.step.input[1]);let out=cell(row,&op.step.output);
  if op.family=="joint-concept"{if let(Some(a),Some(b),Some(z))=(a,b,out){op.index.joint.entry((a.to_string(),b.to_string())).or_default().entry(z.to_string()).or_insert_with(||(z.clone(),Vec::new())).1.push(i);}}
  else if let Some(b)=b{if let(Some(a),None)=(a,out){op.index.left.entry(a.to_string()).or_default().entry(b.to_string()).or_default().push(i);}else if let(None,Some(z))=(a,out){op.index.right.entry(b.to_string()).or_default().entry(z.to_string()).or_insert_with(||(z.clone(),Vec::new())).1.push(i);}}
 }Ok(true)
}
fn collect(s:&Interaction,checks:&Value,obs:&Value,work:&mut u64,c:&AtomicBool)->R<(BTreeMap<String,(Source,Vec<Op>)>,bool)>{
 let mut out=BTreeMap::<String,(Source,Vec<Op>)>::new();let mut complete=true;
 for profile in checks.as_array().into_iter().flatten(){
  if !sealed(profile){continue;}let b=&profile["body"];let chk=&b["currentPrinciplePlanningChecks"];if !sealed(chk)||b["externalEffectsAuthorized"]!=false{continue;}
  let Some(p)=s.discourse["sourceRelationalPrincipleProfiles"].as_array().into_iter().flatten().find(|p|p["digest"]==b["retainedOriginalStudyProfileDigest"]&&sealed(p))else{continue;};let body=&p["body"];let cap=&body["portablePrincipleCapsule"];
  if !sealed(cap)||body["actualNativeStudyReplayed"]!=true||body["historicalValuesRetained"]!=false||cap["digest"]!=chk["body"]["originalCapsuleDigest"]{continue;}
  let history=body["originalSourcePins"].as_array().into_iter().flatten().flat_map(lineage).collect::<BTreeSet<_>>();let roots=strings(&body["sourceDependencies"]);if history.is_empty()||roots.is_empty(){continue;}
  for check in chk["body"]["currentRoleChecks"].as_array().into_iter().flatten(){
   let Some(rule)=cap["body"]["rules"].as_array().into_iter().flatten().find(|r|r["digest"]==check["ruleDigest"]&&sealed(r)&&r["body"]["qualifiedOnObservedSourceDisjointCases"]==true)else{continue;};
   let rel=rule["body"]["relation"].as_str().unwrap_or("");let family=rule["body"]["family"].as_str().unwrap_or("");
   let arity=match family{"composition"|"joint-concept"|"context-revision"|"obligation-correspondence"=>3,"conditional-applicability"=>4,_=>continue};
   for mapping in check["currentRoleMappings"].as_array().into_iter().flatten(){
    if !charge(work,1,c)?{return Ok((out,false));}
    let Some(m)=mapping.as_array().filter(|v|v.len()==arity)else{continue;};let first=&m[0];
    if !m.iter().all(|n|n["sourceId"]==first["sourceId"]&&n["sourceSha256"]==first["sourceSha256"]&&n["sourceScopeDigest"]==first["sourceScopeDigest"]&&n["collectionPointer"]==first["collectionPointer"]){continue;}
    let Some(src)=obs.as_array().into_iter().flatten().find(|r|r["sourceId"]==first["sourceId"]&&r["sourceSha256"]==first["sourceSha256"]&&r["sourceScopeDigest"]==first["sourceScopeDigest"]&&r["originalSourceSelected"]==true&&r["externalEffectsAuthorized"]==false&&r["providerReportedOnly"]!=true&&r["originalSourceOperatorOnly"]!=true)else{continue;};
    let Some(raw)=src["sourceJson"].as_str()else{continue;};if src["sourceSha256"]!=hash(raw){continue;}let source_pins=lineage(src);if source_pins.is_empty()||!source_pins.is_disjoint(&history){continue;}
    let Some(path)=first["collectionPointer"].as_str()else{continue;};if src.get("selectedPointers").is_some()&&!src["selectedPointers"].as_array().into_iter().flatten().filter_map(Value::as_str).any(|p|path==p||path.strip_prefix(p).is_some_and(|x|x.starts_with('/'))){continue;}
    let key=pin(&json!([src["sourceId"],src["sourceSha256"],src["sourceScopeDigest"],path]));if !out.contains_key(&key){
     let Ok(doc)=serde_json::from_str::<Value>(raw)else{continue;};let Some(rows)=doc.pointer(path).and_then(Value::as_array)else{continue;};
     let domain=format!("{}:{}",src["sourceKind"].as_str().unwrap_or("original"),doc["schema"].as_str().unwrap_or("structured"));
     out.insert(key.clone(),(Source{key:key.clone(),domain,pins:source_pins.clone(),scope:src["sourceScopeDigest"].clone(),id:src["sourceId"].as_str().unwrap_or("").into(),path:path.into(),rows:rows.clone()},vec![]));
    }
    let item=out.get_mut(&key).unwrap();
    let raw_roles=m.iter().map(|r|r["currentRolePointer"].as_str()).collect::<Option<Vec<_>>>();let Some(raw_roles)=raw_roles else{continue;};
    let Some(mut roles)=raw_roles.iter().map(|r|pointer(&item.0.rows,r)).collect::<Option<Vec<_>>>()else{continue;};let Some(output)=roles.pop()else{continue;};if roles.iter().any(|r|overlap(r,&output)){continue;}
    let components=if family=="obligation-correspondence"{
     let mut options=BTreeSet::<(Vec<String>,Vec<String>)>::new();
     for row in check["currentRelationAssessments"].as_array().into_iter().flatten(){
      let e=&row["actualCurrentObservationRelationAssessment"];if e["sourceId"]!=src["sourceId"]||e["sourceSha256"]!=src["sourceSha256"]||e["sourceScopeDigest"]!=src["sourceScopeDigest"]{continue;}
      for r in e["actualRoleMappings"].as_array().into_iter().flatten(){if r["requirements"]!=raw_roles[0]||r["observations"]!=raw_roles[1]||r["outcome"]!=raw_roles[2]{continue;}
       let a=r["requirementComponentPointers"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect::<Vec<_>>();let b=r["observationComponentPointers"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect::<Vec<_>>();if !a.is_empty()&&a.len()==b.len(){options.insert((a,b));}
      }
     }if options.len()!=1{continue;}options.into_iter().next()
    }else{None};
    let guard=goal_learning_profile::conditional_scope_provenance(check,src);let mut scoped_history=history.clone();scoped_history.extend(strings(&guard["independentGuardOriginalWitnessPins"]));let mut scoped_roots=roots.clone();scoped_roots.extend(strings(&guard["independentGuardSourceDependencies"]));
    if !item.0.pins.is_disjoint(&scoped_history){continue;}
    let step=Step{rule:rule["digest"].as_str().unwrap_or("").into(),profile:p["digest"].as_str().unwrap_or("").into(),relation:rel.into(),input:roles,output,roots:scoped_roots,history:scoped_history,ordinary_scope_admitted:goal_learning_profile::conditional_scope_allows(check,src)};
    let mut op=Op{step,family:family.into(),components,index:Lookup::default()};
    if item.1.iter().any(|v|v.id()==op.id()){continue;}if !add_index(&mut op,&item.0,work,c)?{complete=false;return Ok((out,complete));}item.1.push(op);
   }
  }
 }
 for (_,ops)in out.values_mut(){ops.sort_by_key(Op::id);}Ok((out,complete))
}
fn edge(from:&Op,_to:&Op,input:&str)->Option<String>{if input==from.step.output{Some(String::new())}else{input.strip_prefix(&from.step.output).filter(|s|s.starts_with('/')).map(str::to_owned)}}
#[derive(Clone)]
struct Graph{ordered:Vec<usize>,shape:Value,terminals:BTreeSet<String>,external_inputs:Vec<String>,members_independent:bool,history:BTreeSet<String>,roots:BTreeSet<String>}
fn graph(ops:&[Op],selected:&BTreeSet<usize>)->Option<Graph>{
 if selected.len()<2{return None;}let mut incoming=BTreeMap::<usize,usize>::new();let mut dependencies=BTreeMap::<usize,Vec<(usize,usize,String)>>::new();
 for &i in selected{for &j in selected{if i<j&&overlap(&ops[i].step.output,&ops[j].step.output){return None;}}let mut count=0usize;
  for (k,input)in ops[i].inputs().iter().enumerate(){let parents=selected.iter().filter(|j|**j!=i).filter_map(|j|edge(&ops[*j],&ops[i],input).map(|p|(*j,p))).collect::<Vec<_>>();if parents.len()>1{return None;}if let Some((j,p))=parents.into_iter().next(){dependencies.entry(i).or_default().push((j,k,p));count+=1;}}
  incoming.insert(i,count);
 }
 if dependencies.values().map(Vec::len).sum::<usize>()==0{return None;}
 let mut ordered=Vec::new();while ordered.len()<selected.len(){let next=selected.iter().filter(|i|!ordered.contains(*i)&&dependencies.get(*i).into_iter().flatten().all(|(p,_,_)|ordered.contains(p))).min_by_key(|i|(&ops[**i].step.rule,ops[**i].id())).copied()?;ordered.push(next);}
 let positions=ordered.iter().enumerate().map(|(i,j)|(*j,i)).collect::<BTreeMap<_,_>>();let parent_nodes=dependencies.values().flatten().map(|(j,_,_)|*j).collect::<BTreeSet<_>>();
 let mut data_roles=BTreeMap::<String,usize>::new();let mut projections=BTreeMap::<(usize,String),usize>::new();let mut history=BTreeSet::new();let mut roots=BTreeSet::new();let mut prior=BTreeMap::<String,(BTreeSet<String>,BTreeSet<String>)>::new();let mut independent=true;let mut nodes=Vec::new();
 for &i in &ordered{let op=&ops[i];if let Some((pins,rs))=prior.get(&op.step.rule){if pins!=&op.step.history||rs!=&op.step.roots{independent=false;}}else{independent&=history.is_disjoint(&op.step.history)&&roots.is_disjoint(&op.step.roots);history.extend(op.step.history.iter().cloned());roots.extend(op.step.roots.iter().cloned());prior.insert(op.step.rule.clone(),(op.step.history.clone(),op.step.roots.clone()));}
  let inputs=op.inputs().iter().enumerate().map(|(k,r)|if let Some((producer,_,projection))=dependencies.get(&i).into_iter().flatten().find(|(_,j,_)|*j==k){{let next=projections.len();let component=*projections.entry((*producer,projection.clone())).or_insert(next);json!({"actualProducerNode":positions[producer],"actualComponentRoleDepth":projection.matches('/').count(),"actualComponentProjection":!projection.is_empty(),"actualComponentEqualityRole":component})}}else{let next=data_roles.len();json!({"actualOriginalInputEqualityRole":*data_roles.entry(r.clone()).or_insert(next)})}).collect::<Vec<_>>();
  nodes.push(json!({"actualIndependentRetainedRuleDigest":op.step.rule,"actualLearnedOperatorFamily":op.family,"actualOriginalRelation":op.step.relation,"actualInputDataflowRoles":inputs,"actualAlignedComponentRoleCount":op.components.as_ref().map(|(a,_)|a.len()),"actualTerminalRole":!parent_nodes.contains(&i)}));
 }
 let terminals=ordered.iter().filter(|i|!parent_nodes.contains(*i)).map(|i|ops[*i].step.output.clone()).collect::<BTreeSet<_>>();if terminals.is_empty(){return None;}let mut external=data_roles.iter().map(|(r,i)|(*i,r.clone())).collect::<Vec<_>>();external.sort();let external_inputs=external.into_iter().map(|(_,r)|r).collect();
 Some(Graph{ordered,shape:json!({"schema":"asterion.control.value-free-independent-operator-dataflow/1","actualTypedOperatorNodes":nodes,"actualIndependentDistinctMemberRuleCount":prior.len(),"actualExternalInputEqualityRoleCount":data_roles.len(),"actualTerminalRoleCount":terminals.len(),"historicalValuesRetained":false}),terminals,external_inputs,members_independent:independent&&prior.len()>=2,history,roots})
}
fn peers(rows:&[usize],target:usize)->Vec<usize>{rows.iter().filter(|i|**i!=target).copied().collect()}
fn run_operator(op:&Op,values:&[Value],target:usize,work:&mut u64,c:&AtomicBool)->R<Option<(Value,Value)>>{
 if !charge(work,1,c)?{return Ok(None);}
 match op.family.as_str(){
  "joint-concept"=>{let key=(values[0].to_string(),values[1].to_string());let Some(group)=op.index.joint.get(&key)else{return Ok(None);};let available=group.values().filter_map(|(v,rows)|{let r=peers(rows,target);(!r.is_empty()).then_some((v,r))}).collect::<Vec<_>>();if available.len()!=1||available[0].1.len()<2{return Ok(None);}let(v,rows)=&available[0];Ok(Some(((*v).clone(),json!({"actualIndependentCurrentPeerRowOrdinals":rows}))))}
  "composition"=>{let Some(centers)=op.index.left.get(&values[0].to_string())else{return Ok(None);};let mut actual=BTreeMap::<String,(Value,Vec<Value>)>::new();let mut center_count=0;for(mid,left)in centers{if !charge(work,1,c)?{return Ok(None);}let left=peers(left,target);if left.is_empty(){continue;}center_count+=1;let Some(tails)=op.index.right.get(mid)else{return Ok(None);};let mut found=false;for(z,(value,right))in tails{let right=peers(right,target);if right.is_empty(){continue;}found=true;actual.entry(z.clone()).or_insert_with(||(value.clone(),vec![])).1.push(json!({"actualFirstOriginalRowOrdinals":left,"actualSecondOriginalRowOrdinals":right}));}if !found{return Ok(None);}}
   if center_count==0||op.step.relation=="unique-step-endpoint-composition"&&center_count!=1||actual.len()!=1{return Ok(None);}let(_, (value,rows))=actual.into_iter().next().unwrap();Ok(Some((value,json!({"actualSourceChainWitnesses":rows}))))}
  "context-revision"=>Ok(crate::cognition::goal_learning_cycle::execute_context_revision_law(&values[0],&values[1],&op.step.relation).map(|v|(v,json!({"actualNativeContextOperatorExecuted":true})))),
  "conditional-applicability"=>{let Some((predicate,mode))=op.step.relation.split_once('/')else{return Ok(None);};Ok(crate::cognition::goal_learning_cycle::execute_conditional_applicability_law(&values[0],&values[1],&values[2],predicate,mode).map(|v|(json!(v),json!({"actualNativeApplicabilityOperatorExecuted":true}))))}
  "obligation-correspondence"=>{let Some((a,b))=op.components.as_ref()else{return Ok(None);};Ok(crate::cognition::goal_learning_cycle::execute_obligation_correspondence_law(&values[0],&values[1],a,b,&op.step.relation).and_then(|v|v["conditionalRequiredRoleFulfillment"].as_bool().map(|o|(json!(o),v))))}
  _=>Ok(None)
 }
}
fn execute(src:&Source,ops:&[Op],g:&Graph,target:usize,work:&mut u64,c:&AtomicBool)->R<Value>{
 let row=&src.rows[target];let mut actual=BTreeMap::<String,(Value,String)>::new();let output_roles=g.ordered.iter().map(|i|ops[*i].step.output.as_str()).collect::<BTreeSet<_>>();
 let mut steps=Vec::new();let mut original=BTreeMap::<String,Value>::new();let mut missing=Vec::new();let mut blocked=false;
 for &i in &g.ordered{if *work==0{blocked=true;break;}let op=&ops[i];let mut values=Vec::new();let mut witness=Vec::new();
  for input in op.inputs(){let producer=output_roles.iter().find(|p|input.as_str()==**p||input.strip_prefix(**p).is_some_and(|x|x.starts_with('/')));
   if let Some(p)=producer{let Some((v,digest))=actual.get(*p)else{missing.push(json!({"actualRequiredProducedRole":input,"actualProducerOutputRole":p}));continue;};let suffix=input.strip_prefix(*p).unwrap_or("");let Some(value)=(if suffix.is_empty(){Some(v)}else{v.pointer(suffix)})else{missing.push(json!({"actualRequiredProducedComponentRole":input}));continue;};
    values.push(value.clone());witness.push(json!({"actualProducedRole":input,"actualPriorStageProofDigest":digest,"actualDerivedComponentPointer":suffix,"actualValueDigest":pin(value)}));
   }else if let Some(value)=cell(row,input){values.push(value.clone());original.insert(input.clone(),value.clone());witness.push(json!({"actualOriginalInputRole":input,"actualOriginalCurrentRowOrdinal":target,"actualValueDigest":pin(value)}));}
   else{missing.push(json!({"actualUnobservedOriginalInputRole":input}));}
  }
  if values.len()!=op.inputs().len(){continue;}
  let Some((value,derived))=run_operator(op,&values,target,work,c)?else{missing.push(json!({"actualOperatorOutcomeNotEstablished":op.step.output,"actualOperatorMayBeOutsideScope":true}));if *work==0{blocked=true;}continue;};
  let proof=json!({"actualIndependentRuleDigest":op.step.rule,"actualRetainedProfileDigest":op.step.profile,"actualCurrentOutputRole":op.step.output,"actualInputWitnesses":witness,"actualOutputValueDigest":pin(&value),"actualOwnedCurrentOperatorProof":derived,"targetRowExcludedFromLearnedPeerPremises":true});let digest=pin(&proof);actual.insert(op.step.output.clone(),(value,digest));steps.push(proof);
 }
 // All original target outcomes are read only after the actual graph has
 // finished. No stage can consult a current target output label.
 let predictions=actual.into_iter().map(|(p,(v,_))|(p,v)).collect::<BTreeMap<_,_>>();let mut conflicts=Vec::new();let mut missing_values=BTreeMap::new();let mut compared=BTreeSet::new();
 for(p,v)in &predictions{if let Some(observed)=cell(row,p){compared.insert(p.clone());if observed!=v{conflicts.push(json!({"role":p,"kind":"direct-original-observation-disagrees-with-computed-constraint","actualObservedValueDigest":pin(observed),"actualComputedValueDigest":pin(v)}));}}else{missing_values.insert(p.clone(),v.clone());}}
 let complete=steps.len()==g.ordered.len()&&!blocked;Ok(json!({"actualTargetRowOrdinal":target,"proofSteps":steps,"inferredRoles":predictions,"actualTargetOriginalInputRoles":original,"missingConditionalRoleValues":missing_values,"actualMissingPrerequisiteRoles":missing,"conflicts":conflicts,"actualTerminalRoles":g.terminals,"actualOriginalComparedOutputRoles":compared,"actualEveryStageComputed":complete,"allConstraintsProved":complete&&conflicts.is_empty(),"actualResourceBlocked":blocked,"actualDestinationOutcomeLabelsNeverInput":true,"historicalValuesReused":false,"actualWorldTruthEstablished":false,"externalEffectsAuthorized":false}))
}
fn qscope(history:&[Value],g:&Graph,src:&Source,live:&BTreeMap<String,(BTreeSet<String>,Value)>)->Value{
 let id=pin(&g.shape);let mut used=BTreeSet::new();let mut inputs=BTreeSet::new();let mut domains=BTreeSet::new();let mut yes=Vec::new();let mut no=Vec::new();let mut roots=g.roots.clone();
 for item in history{let b=&item["body"];if !sealed(item)||b["schema"]!=SCHEMA||b["planDigest"]!=id||b["externalEffectsAuthorized"]!=false||b["historicalValuesRetained"]!=false{continue;}
  let Some(root)=b["currentSourceId"].as_str()else{continue;};let pins=strings(&b["currentIndependentWitnessPins"]);if pins.is_empty()||live.get(root).is_none_or(|(p,scope)|p!=&pins||scope!=&b["currentSourceScopeDigest"])||!pins.is_disjoint(&src.pins)||!pins.is_disjoint(&g.history)||!strings(&b["actualHistoricalOriginContentPins"]).is_subset(&g.history){continue;}
  if b["actualContraryOriginalOutcomeCount"].as_u64().unwrap_or(0)>0{no.push(item["digest"].clone());continue;}
  if b["actualCompleteIndependentSourceComparison"]!=true||b["actualMatchedOriginalWholeGraphCount"].as_u64().unwrap_or(0)==0||!pins.is_disjoint(&used){continue;}
  let cases=strings(&b["actualIndependentOriginalInputDigests"]);if cases.is_empty()||!cases.is_disjoint(&inputs){continue;}used.extend(pins);inputs.extend(cases);domains.insert(b["sourceDomain"].to_string());roots.insert(root.to_owned());yes.push(item["digest"].clone());
 }
 json!({"planDigest":id,"abstractProofTopology":g.shape,"sourceDependencies":roots,"independentSupportingWitnessDigests":yes,"independentCounterexampleWitnessDigests":no,"actualDistinctIndependentSourceDomainCount":domains.len(),"actualDistinctIndependentInputCount":inputs.len(),"qualified":g.members_independent&&yes.len()>=2&&inputs.len()>=2&&no.is_empty(),"actualJointScopeConditionalOnly":true,"historicalValuesRetained":false,"activationAuthorized":false,"externalEffectsAuthorized":false})
}
fn connected(ops:&[Op],set:&BTreeSet<usize>,next:usize)->bool{set.iter().any(|i|ops[next].inputs().iter().any(|p|edge(&ops[*i],&ops[next],p).is_some())||ops[*i].inputs().iter().any(|p|edge(&ops[next],&ops[*i],p).is_some()))}
#[derive(Clone,Serialize,Deserialize)]
struct Frontier{selected:BTreeSet<usize>,expand_at:usize}
#[derive(Clone,Default,Serialize,Deserialize)]
struct Progress{selected:BTreeSet<usize>,row:usize,supported:usize,counter:usize,unresolved:usize,inputs:BTreeSet<String>,cases:Vec<Value>,reports:Vec<Value>,existing:bool}
#[derive(Clone,Default,Serialize,Deserialize)]
struct SourceCursor{queue:VecDeque<Frontier>,seen:BTreeSet<BTreeSet<usize>>,active:Option<Progress>,complete:bool}
#[derive(Clone,Default,Serialize,Deserialize)]
struct Cursor{basis:String,sources:BTreeMap<String,SourceCursor>,reports:Vec<Value>}
const FRONTIER:&str="sourceComposedPrincipleCurrentGraphFrontier";
fn mapping_id(src:&Source,ops:&[Op],g:&Graph)->String{pin(&json!([src.key,g.ordered.iter().map(|i|ops[*i].id()).collect::<Vec<_>>()]))}
fn graph_record(src:&Source,ops:&[Op],g:&Graph,p:&Progress,complete:bool)->Value{
 let b=json!({"schema":SCHEMA,"planDigest":pin(&g.shape),"actualDestinationMappingDigest":mapping_id(src,ops,g),"abstractProofTopology":g.shape,"currentSourceId":src.id,"currentSourceScopeDigest":src.scope,"sourceDomain":src.domain,"currentIndependentWitnessPins":src.pins,"actualHistoricalOriginContentPins":g.history,"sourceDependencies":g.roots.iter().cloned().chain(std::iter::once(src.id.clone())).collect::<BTreeSet<_>>(),"actualOriginalIndependentComparisonDigest":pin(&json!(p.cases)),"actualIndependentOriginalInputDigests":p.inputs,"actualMatchedOriginalWholeGraphCount":p.supported,"actualContraryOriginalOutcomeCount":p.counter,"actualCompleteIndependentSourceComparison":complete&&p.unresolved==0,"actualUnresolvedCompleteInputOriginalCases":p.unresolved,"actualAllObservedOriginalGoalAndIntermediatePredictionsCompared":true,"actualCurrentOutcomeUsedToChooseMechanism":false,"historicalValuesRetained":false,"externalEffectsAuthorized":false});
 json!({"digest":pin(&b),"body":b})
}
pub(super) fn evaluate(s:&mut Interaction,checks:&Value,observations:&Value,grant:&Value,c:&AtomicBool)->R<Value>{
 let mut work=grant["work"].as_u64().or_else(||grant["steps"].as_u64()).unwrap_or(20_000)/3;let limit=work;let memory=grant["memoryBytes"].as_u64().unwrap_or(s.meaning_memory_grant)/8;
 let (sources,mut complete)=collect(s,checks,observations,&mut work,c)?;
 let live=observations.as_array().into_iter().flatten().filter(|r|r["originalSourceSelected"]==true&&r["externalEffectsAuthorized"]==false).filter_map(|r|Some((r["sourceId"].as_str()?.to_owned(),(lineage(r),r["sourceScopeDigest"].clone())))).collect::<BTreeMap<_,_>>();
 let mut history=s.discourse[MEMORY].as_array().cloned().unwrap_or_default();history.retain(|v|sealed(v)&&v["body"]["schema"]==SCHEMA&&v["body"]["historicalValuesRetained"]==false&&v["body"]["externalEffectsAuthorized"]==false);
 let mut history_bytes=serde_json::to_string(&history).map_err(|e|e.to_string())?.len()as u64;
 let basis=pin(&json!(sources.iter().map(|(key,(src,ops))|json!([key,src.pins,ops.iter().map(|o|json!([o.id(),o.step.profile,o.step.history,o.step.roots,o.step.ordinary_scope_admitted])).collect::<Vec<_>>()])).collect::<Vec<_>>()));
 let old=&s.discourse[FRONTIER];let mut cursor=if sealed(old)&&old["body"]["basis"]==basis&&complete{serde_json::from_value::<Cursor>(old["body"].clone()).unwrap_or_else(|_|Cursor{basis:basis.clone(),..Cursor::default()})}else{Cursor{basis:basis.clone(),..Cursor::default()}};
 let mut unresolved=Vec::new();let collection_complete=complete;
 let resource=|cursor:&Cursor|serde_json::to_string(cursor).map(|s|s.len()as u64).unwrap_or(u64::MAX);
 'source:for (key,(src,ops))in &sources{
  let mut current=cursor.sources.remove(key).unwrap_or_else(||{let sets=(0..ops.len()).map(|i|BTreeSet::from([i])).collect::<Vec<_>>();SourceCursor{queue:sets.iter().cloned().map(|selected|Frontier{selected,expand_at:0}).collect(),seen:sets.into_iter().collect(),active:None,complete:false}});
  if current.complete{cursor.sources.insert(key.clone(),current);continue;}
  loop{
   if !charge(&mut work,1,c)?{complete=false;cursor.sources.insert(key.clone(),current);break 'source;}
   if serde_json::to_string(&current).map_err(|e|e.to_string())?.len()as u64+resource(&cursor)>memory{complete=false;cursor.sources.insert(key.clone(),current);break 'source;}
   if current.active.is_none(){
    let Some(mut pending)=current.queue.pop_front()else{current.complete=true;break;};let set=&pending.selected;
    if set.iter().any(|i|*i>=ops.len())||pending.expand_at>ops.len(){return Err("E_INTEGRITY: exact current source graph frontier changed".into());}
    // A conflicting writer or cycle cannot be repaired by adding another
    // operator to that same DAG. Singleton seeds still expand.
    let candidate=graph(ops,set);if set.len()>1&&candidate.is_none(){continue;}
    while pending.expand_at<ops.len(){if !charge(&mut work,1,c)?{complete=false;current.queue.push_front(pending);cursor.sources.insert(key.clone(),current);break 'source;}
     let i=pending.expand_at;pending.expand_at+=1;if !set.contains(&i)&&connected(ops,set,i){let mut next=set.clone();next.insert(i);if current.seen.insert(next.clone()){current.queue.push_back(Frontier{selected:next,expand_at:0});}}
    }
    let Some(g)=candidate else{continue;};if !src.pins.is_disjoint(&g.history){continue;}let id=pin(&g.shape);let mapping=mapping_id(src,ops,&g);
    let existing=history.iter().any(|r|r["body"]["planDigest"]==id&&r["body"]["actualDestinationMappingDigest"]==mapping&&strings(&r["body"]["currentIndependentWitnessPins"])==src.pins&&r["body"]["actualCompleteIndependentSourceComparison"]==true);
    current.active=Some(Progress{selected:pending.selected,existing,..Progress::default()});
   }
   let mut progress=current.active.take().unwrap();let Some(g)=graph(ops,&progress.selected)else{return Err("E_INTEGRITY: retained exact source operator graph changed".into());};
   while progress.row<src.rows.len(){if !charge(&mut work,1,c)?{complete=false;current.active=Some(progress);cursor.sources.insert(key.clone(),current);break 'source;}
    let i=progress.row;let row=&src.rows[i];let observed_terminals=g.terminals.iter().all(|p|cell(row,p).is_some());let complete_input=g.external_inputs.iter().all(|p|cell(row,p).is_some());
    if observed_terminals&&complete_input&&progress.existing{progress.row+=1;continue;}
    let plan=execute(src,ops,&g,i,&mut work,c)?;if plan["actualResourceBlocked"]==true{complete=false;current.active=Some(progress);cursor.sources.insert(key.clone(),current);break 'source;}
    if observed_terminals&&complete_input&&!progress.existing&&plan["actualEveryStageComputed"]==true{
     let matched=plan["allConstraintsProved"]==true;let input=pin(&json!(g.external_inputs.iter().map(|p|cell(row,p)).collect::<Vec<_>>()));let outcome=pin(&json!(g.terminals.iter().map(|p|cell(row,p)).collect::<Vec<_>>()));if matched{progress.supported+=1;progress.inputs.insert(input.clone());}else{progress.counter+=1;}
     progress.cases.push(json!({"actualOriginalRowOrdinal":i,"exactOriginalInputDigest":input,"actualOriginalIndependentTerminalOutcomeDigest":outcome,"actualExecutedProofGraphDigest":pin(&plan),"matched":matched}));
    }else if observed_terminals&&complete_input&&!progress.existing{progress.unresolved+=1;}
    if !plan["missingConditionalRoleValues"].as_object().is_none_or(|m|m.is_empty())||!plan["conflicts"].as_array().is_none_or(Vec::is_empty){progress.reports.push(plan);}
    progress.row+=1;
    if serde_json::to_string(&progress).map_err(|e|e.to_string())?.len()as u64+resource(&cursor)>memory{complete=false;current.active=Some(progress);cursor.sources.insert(key.clone(),current);break 'source;}
   }
   if !progress.existing&&g.members_independent&&(progress.supported>0||progress.counter>0){let r=graph_record(src,ops,&g,&progress,true);let size=r.to_string().len()as u64;
    if history_bytes.saturating_add(size)<=memory&&!history.contains(&r){history_bytes+=size;history.push(r);}else{unresolved.push(json!({"actualDeferredPlanDigest":pin(&g.shape),"actualIndependentOriginalSourceComparisonDigest":r["digest"],"reason":"retention-memory"}));}}
   if !progress.reports.is_empty(){cursor.reports.push(json!({"sourceId":src.id,"sourceScopeDigest":src.scope,"originalSourceCollectionPointer":src.path,"sourceIndependentWitnessPins":src.pins,"sourceKeyDigest":src.key,"actualSelectedOriginalOperatorNodes":progress.selected,"actualDestinationMappingDigest":mapping_id(src,ops,&g),"ordinaryScopeAdmitted":g.members_independent&&g.ordered.iter().all(|i|ops[*i].step.ordinary_scope_admitted),"actualOriginalMemberHistoriesIndependent":g.members_independent,"actualGraphStageCount":g.ordered.len(),"actualFullSourceGraphSearchComplete":true,"currentProofPlans":progress.reports,"historicalValuesReused":false,"externalEffectsAuthorized":false}));}
  }
  cursor.sources.insert(key.clone(),current);
 }
 // A real observed contrary current graph outcome remains evidence
 // even if the remaining source comparison is suspended or cannot fit.
 for (key,current) in &cursor.sources{let Some(p)=current.active.as_ref().filter(|p|p.counter>0)else{continue;};let Some((src,ops))=sources.get(key)else{continue;};let Some(g)=graph(ops,&p.selected)else{continue;};if !g.members_independent{continue;}let r=graph_record(src,ops,&g,p,false);let size=r.to_string().len()as u64;if history_bytes.saturating_add(size)<=memory&&!history.contains(&r){history_bytes+=size;history.push(r);}}
 // Recompute qualification of already completed exact current graphs after
 // other independent sources have been considered; no old graph values
 // are reopened outside this exact immutable live input scope.
 let mut reports=Vec::new();for raw in &cursor.reports{let Some((src,ops))=raw["sourceKeyDigest"].as_str().and_then(|k|sources.get(k))else{continue;};let Ok(selected)=serde_json::from_value::<BTreeSet<usize>>(raw["actualSelectedOriginalOperatorNodes"].clone())else{continue;};let Some(g)=graph(ops,&selected)else{continue;};if raw["actualDestinationMappingDigest"]!=mapping_id(src,ops,&g){continue;}let mut report=raw.clone();report["proofQualification"]=qscope(&history,&g,src,&live);reports.push(report);}
 // Completed original source comparisons are durable value-free records.
 // An unfinished frontier has current values, is scope-bound, and is
 // deliberately discarded rather than generalized to a different source.
 if !s.discourse.is_object(){s.discourse=json!({});}s.discourse[MEMORY]=json!(history);
 let cursor_body=json!(cursor);let cursor_bytes=cursor_body.to_string().len()as u64;let retained=!complete&&collection_complete&&cursor_bytes<=memory;
 if retained{s.discourse[FRONTIER]=json!({"digest":pin(&cursor_body),"body":cursor_body});}else if let Some(o)=s.discourse.as_object_mut(){o.remove(FRONTIER);}
 let body=json!({"schema":"asterion.control.current-composed-principle-proof-plans/1","proofReports":reports,"searchComplete":complete,"actualResourceDeferredGraphQualification":unresolved,"actualNativeGraphProofWorkUsed":limit-work,"actualExactCurrentSourceFrontierRetained":retained,"actualCurrentFrontierBytes":cursor_bytes,"actualCurrentFrontierNotHistoricalLearning":true,"historicalValuesReused":false,"worldTruthEstablished":false,"externalEffectsAuthorized":false});Ok(json!({"digest":pin(&body),"body":body}))
}
