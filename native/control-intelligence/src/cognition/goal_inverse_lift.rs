//! Derive a new inverse/constraint-solving procedure from an independently
//! acquired forward computation. No domain-specific inverse handler or
//! formula is assumed: typed source interfaces nominate assignments, the
//! original guarded executable checks them, and separate whole-outcome
//! evidence qualifies the resulting new search procedure.
use super::{sha,esc,st,R,engineering,native_skill,graph_operator,transition_lift};
use serde_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet};
use std::sync::atomic::{AtomicBool,Ordering};
fn stop(c:&AtomicBool)->R<()>{if c.load(Ordering::Acquire){Err("E_CANCELLED: native inverse procedure acquisition".into())}else{Ok(())}}
fn var(s:&str)->Value{json!({"op":"var","name":s})}
fn input(p:&str)->Value{json!({"op":"input","path":p})}
fn get(v:Value,p:&str)->Value{if p.is_empty(){v}else{json!({"op":"get","value":v,"path":p})}}
fn literal(v:Value)->Value{json!({"op":"const","value":v})}
fn record(fields:BTreeMap<String,Value>)->Value{json!({"op":"record","fields":fields})}
fn array(items:Vec<Value>)->Value{json!({"op":"array","items":items})}
fn push(a:Value,b:Value)->Value{json!({"op":"concat","args":[a,array(vec![b])]})}
fn choose(p:Value,a:Value,b:Value)->Value{json!({"op":"if","condition":p,"then":a,"else":b})}
fn integer(op:&str,a:Value,b:Value)->Value{json!({"op":"integer","operator":op,"args":[a,b]})}
fn equal(a:Value,b:Value)->Value{get(json!({"op":"match","value":array(vec![a,b]),"pattern":[{"$var":"source_inverse_equal_value"},{"$var":"source_inverse_equal_value"}]}),"/matched")}
fn leaf(p:&str)->String{p.rsplit('/').next().unwrap_or("").replace("~1","/").replace("~0","~")}
fn canon(s:&str)->String{s.chars().filter(|c|c.is_alphanumeric()).flat_map(char::to_lowercase).collect()}
#[derive(Clone)]pub(super) struct Port{pub path:String,pub shape:Value}
pub(super) fn readable(s:&Value,p:&str,out:&mut Vec<Port>,depth:usize,c:&AtomicBool)->R<()>{
 stop(c)?;if depth>64{return Err("E_RESOURCE: native inverse role nesting".into());}
 if s["optional"]==true||s["kind"]=="unobserved"||s["kind"]=="supplied-by-upstream"{return Ok(());}
 out.push(Port{path:p.into(),shape:s.clone()});
 if s["nullable"]!=true{for key in native_skill::common_record_keys(s){if let Some(role)=native_skill::total_port_shape(s,&[key.clone()]){readable(&role,&format!("{p}/{}",esc(&key)),out,depth+1,c)?;}}}
 Ok(())
}
pub(super) fn required(s:&Value,p:&str,out:&mut Vec<Port>,depth:usize)->Option<()>{
 if depth>64{return None;}
 if s["optional"]==true||s["kind"]=="supplied-by-upstream"{return Some(());}
 if s["kind"]=="record"&&s["nullable"]!=true{
  for(k,v)in s["fields"].as_object()?{required(v,&format!("{p}/{}",esc(k)),out,depth+1)?;}return Some(());
 }
 // A variable record must remain whole. Do not silently flatten mutually
 // exclusive branches or a variant's upstream-supplied field.
 fn supplied(s:&Value)->bool{s["kind"]=="supplied-by-upstream"||s["fields"].as_object().is_some_and(|o|o.values().any(supplied))||s["variants"].as_array().is_some_and(|a|a.iter().any(supplied))}
 if supplied(s){return None;}out.push(Port{path:p.into(),shape:s.clone()});Some(())
}
pub(super) fn current(mapping:&Value,c:&AtomicBool)->R<Vec<Port>>{let mut out=vec![];for row in mapping["inputRoles"].as_array().into_iter().flatten(){readable(&row["shape"],&format!("/{}",esc(st(row,"role")?)),&mut out,0,c)?;}Ok(out)}
pub(super) fn complete_forward_qualified(cap:&Value)->bool{
 let b=&cap["body"];let Some(stages)=b["stages"].as_array()else{return false;};
 b["wholeGraphIndependentAssessmentSource"]["supportKind"]=="independent-assessment"||
 b["actualIndependentObservedGraphQualification"]["body"]["actualWholeGraphOriginalOutcomeMatched"]==true||
 matches!(stages.as_slice(),[stage] if stage["actualIndependentObservedInterfaceExpansion"].is_object()&&stage["originalEvidenceSources"].as_array().is_some_and(|a|a.iter().any(|r|r["supportKind"]=="independent-assessment")))
}
fn compatible(a:&Value,b:&Value)->bool{native_skill::compatible(a,b)}
fn structural_result_modes(item:&[Port],target:&Value)->Vec<Value>{
 let mut out=Vec::new();
 for p in item{
  if compatible(&p.shape,target)||compatible(target,&p.shape){out.push(json!({"mode":"unique","projection":p.path}));}
  if target["kind"]=="array"&&(compatible(&p.shape,&target["item"])||compatible(&target["item"],&p.shape)){
   out.push(json!({"mode":"all","projection":p.path}));
  }
 }
 if target["kind"]=="boolean"{out.push(json!({"mode":"exists","projection":""}));}
 if matches!(target["kind"].as_str(),Some("integer"|"number")){out.push(json!({"mode":"count","projection":""}));}
 out
}
pub(super) fn preference(a:&str,b:&str)->u64{let a=canon(&leaf(a));let b=canon(&leaf(b));if !a.is_empty()&&a==b{20}else{0}}
fn port_options(role:&Port,external:&[Port],item:&[Port])->Vec<Value>{
 let mut out=vec![];
 for p in external.iter().filter(|p|compatible(&p.shape,&role.shape)){out.push(json!({"path":format!("source:{}",p.path),"literalRolePreference":preference(&p.path,&role.path)}));}
 for p in item.iter().filter(|p|compatible(&p.shape,&role.shape)){out.push(json!({"path":format!("candidate:{}",p.path),"literalRolePreference":preference(&p.path,&role.path)}));}
 out.sort_by_key(|r|(std::cmp::Reverse(r["literalRolePreference"].as_u64().unwrap_or(0)),r["path"].as_str().unwrap_or("").to_owned()));out
}
pub(super) fn available(q:&Value,mapping:&Value)->bool{
 fn collection(v:&Value)->bool{v["kind"]=="array"||v["fields"].as_object().into_iter().flatten().any(|(_,v)|collection(v))}
 q["skills"].as_object().into_iter().flatten().any(|(_,cap)|complete_forward_qualified(cap))&&mapping["inputRoles"].as_array().into_iter().flatten().any(|r|collection(&r["shape"]))
}
pub(super) fn inventory(q:&Value,mapping:&Value,corpus:&Value,c:&AtomicBool)->R<Vec<Value>>{
 let current=current(mapping,c)?;let mut plans=vec![];let mut inventory_bytes=0u64;let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(64<<20);
 let domains=current.iter().filter(|p|p.shape["kind"]=="array"&&p.shape["nullable"]!=true&&p.shape["item"]["kind"]!="unobserved").collect::<Vec<_>>();
 for domain in domains{
  stop(c)?;let mut item=vec![];readable(&domain.shape["item"],"",&mut item,0,c)?;
  let modes=structural_result_modes(&item,&mapping["outputShape"]);if modes.is_empty(){continue;}
  for(name,cap)in q["skills"].as_object().into_iter().flatten(){
   stop(c)?;if !name.starts_with("project:")&&!name.starts_with("transient-study:")||!complete_forward_qualified(cap){continue;}
   let b=&cap["body"];let Some(stages)=b["stages"].as_array()else{continue;};
   let mut source_rows=vec![];for stage in stages{
    let id=format!("acquired-skill:{name}:{}:{}",cap["digest"],stage["id"]);
    let Some(row)=corpus.as_array().into_iter().flatten().find(|r|r["sourceRoot"]==id&&r["program"]==stage["program"])else{source_rows.clear();break;};
    source_rows.push(sha(&row.to_string()));
   }
   if source_rows.len()!=stages.len(){continue;}
   native_skill::validate_capsule(cap)?;let mut native_inputs=vec![];let mut valid=true;
   for(k,s)in b["externalInputShape"]["fields"].as_object().into_iter().flatten(){if required(s,&format!("/{}",esc(k)),&mut native_inputs,0).is_none(){valid=false;break;}}
   if !valid||native_inputs.is_empty(){continue;}
   let mut forward_outputs=vec![];for(k,s)in b["outputShape"]["fields"].as_object().into_iter().flatten(){readable(s,&format!("/{}",esc(k)),&mut forward_outputs,0,c)?;}
   let mut required_choices=vec![];let mut can_search=false;
   for role in &native_inputs{let options=port_options(role,&current,&item);can_search|=options.iter().any(|v|v["path"].as_str().is_some_and(|p|p.starts_with("candidate:")));
    if options.is_empty(){valid=false;break;}required_choices.push(json!({"role":role.path,"options":options}));}
   if !valid||!can_search{continue;}
   for output in forward_outputs{
    let expected=current.iter().filter(|p|compatible(&p.shape,&output.shape)||compatible(&output.shape,&p.shape)).map(|p|json!({"path":format!("source:{}",p.path),"literalRolePreference":preference(&p.path,&output.path)})).collect::<Vec<_>>();
    if expected.is_empty(){continue;}
    let mut bindings=required_choices.clone();bindings.push(json!({"role":"expected","options":expected}));
    let interpretations=modes.iter().map(|m|json!({"path":m.to_string(),"literalRolePreference":preference(m["projection"].as_str().unwrap_or(""),mapping["fieldRole"].as_str().unwrap_or(""))})).collect::<Vec<_>>();
    bindings.push(json!({"role":"resultMode","options":interpretations}));
    bindings.sort_by_key(|r|(r["options"].as_array().map_or(0,Vec::len),r["role"].as_str().unwrap_or("").to_owned()));
    let plan=json!({"capabilityId":name,"capsuleDigest":cap["digest"],"actualOriginalStageInventoryDigests":source_rows,"actualOriginalOutputRole":output.path,
      "domainInputPath":domain.path,"bindings":bindings});
    let bytes=engineering::resident_bytes(&plan)?.saturating_mul(2);let extent=inventory_bytes.saturating_add(bytes);
    if extent>memory/2{return Err(format!("E_RESOURCE: native inverse source role inventory needs at least {} physical bytes for this frontier",extent.saturating_mul(2)));}
    inventory_bytes=extent;let digest=sha(&plan.to_string());plans.push(json!({"body":plan,"digest":digest}));
   }
  }
 }
 plans.sort_by_key(|p|{
  let b=&p["body"];let rank=b["bindings"].as_array().into_iter().flatten().map(|r|r["options"].as_array().into_iter().flatten().filter_map(|v|v["literalRolePreference"].as_u64()).max().unwrap_or(0)).sum::<u64>();
  (std::cmp::Reverse(rank),p["digest"].as_str().unwrap_or("").to_owned())
 });
 Ok(plans)
}
fn expression(source:&str,item:&str)->R<Value>{if let Some(path)=source.strip_prefix("source:"){Ok(input(path))}else if let Some(path)=source.strip_prefix("candidate:"){Ok(get(var(item),path))}else{Err("E_INTEGRITY: original finite candidate source role".into())}}
pub(super) fn make(q:&Value,plan:&Value,indices:&[usize],corpus:&Value)->R<Option<Value>>{
 let Some((selected,score))=transition_lift::choices(plan,indices)else{return Ok(None);};
 if !selected.iter().any(|(r,p)|r!="expected"&&p.starts_with("candidate:")){return Ok(None);}
 let b=&plan["body"];let cap=&q["skills"][st(b,"capabilityId")?];
 if cap["digest"]!=b["capsuleDigest"]||!complete_forward_qualified(cap){return Err("E_INTEGRITY: original independently qualified forward procedure changed".into());}
 let mut sources=BTreeSet::new();let mut content=BTreeSet::new();let mut support=BTreeMap::new();
 for p in b["actualOriginalStageInventoryDigests"].as_array().into_iter().flatten(){
  let row=corpus.as_array().into_iter().flatten().find(|r|p.as_str()==Some(sha(&r.to_string()).as_str())).ok_or("E_INTEGRITY: independent original forward source inventory changed")?;
  sources.extend(row["sourceLineage"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));
  content.extend(row["sourceContentLineage"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));
  for r in row["retainedSourceEvidence"].as_array().into_iter().flatten(){support.insert(r.to_string(),r.clone());}
 }
 if cap["body"]["wholeGraphIndependentAssessmentSource"].is_object(){let r=&cap["body"]["wholeGraphIndependentAssessmentSource"];sources.extend(r["sourceId"].as_str().map(str::to_owned));content.extend(r["sourceSha256"].as_str().map(str::to_owned));content.extend(r["originalIndependentWitnessSha256s"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));support.insert(r.to_string(),r.clone());}
 let identity=sha(&json!([plan["digest"],selected]).to_string());let item="actual_inverse_candidate";let index="actual_inverse_index";let acc="actual_inverse_matches";let matched="actual_inverse_satisfies";
 let mut forward_bindings=BTreeMap::new();let mut actual_fields=BTreeMap::new();
 for(i,(role,path))in selected.iter().filter(|(r,_)|!matches!(r.as_str(),"expected"|"resultMode")).enumerate(){let local=format!("r{i}");forward_bindings.insert(role.clone(),format!("/{local}"));actual_fields.insert(local,expression(path,item)?);}
 // The forward procedure is recompiled from the original graph and exact
 // guards. No copy of an earlier response or prior example is evaluated
 // as a substitute for its execution on the current candidate.
 let forward=graph_operator::build_external(cap,st(b,"actualOriginalOutputRole")?,&forward_bindings,&identity)?;
 let (functions,callable)=engineering::link_pure_mechanism(&forward,&format!("inverse-of-original-native-procedure:{identity}"))?;
 let expected=selected.get("expected").ok_or("E_INTEGRITY: exact current desired forward outcome")?;
 let apply=json!({"op":"call","name":callable,"args":[record(actual_fields)]});
 let predicate=equal(apply,expression(expected,item)?);let mode:Value=serde_json::from_str(selected.get("resultMode").ok_or("E_INTEGRITY: exact inverse output mode")?).map_err(|_|"E_INTEGRITY: inferred inverse result mode changed")?;let projection=mode["projection"].as_str().ok_or("E_INTEGRITY: exact inferred inverse result projection")?;
 let value=get(var(item),projection);let one=literal(json!(1));let zero=literal(json!(0));
 let (init,update)=match mode["mode"].as_str(){
  Some("all")=>(array(vec![]),choose(var(matched),push(var(acc),value),var(acc))),
  Some("count")=>(zero.clone(),choose(var(matched),integer("add",var(acc),one.clone()),var(acc))),
  Some("exists")=>(literal(json!(false)),json!({"op":"or","items":[var(acc),var(matched)]})),
  Some("unique")=>(record(BTreeMap::from([("count".into(),zero.clone()),("value".into(),literal(Value::Null))])),choose(var(matched),
      record(BTreeMap::from([("count".into(),integer("add",get(var(acc),"/count"),one.clone())),("value".into(),value)])),var(acc))),
  _=>return Err("E_INTEGRITY: inferred inverse result mode".into())
 };
 let folded=json!({"op":"fold","value":input(st(b,"domainInputPath")?),"initial":init,"itemName":item,"indexName":index,"accumulatorName":acc,
  "body":{"op":"let","bindings":[{"name":matched,"value":predicate}],"body":update}});
 // A unique solution must actually be unique. A failed forward execution
 // propagates as a blocked inverse search; absence is never substituted
 // for an unexecuted or invalid candidate.
 let body=if mode["mode"]=="unique"{let result="actual_inverse_complete_result";json!({"op":"let","bindings":[{"name":result,"value":folded}],"body":{"op":"assert","condition":equal(get(var(result),"/count"),one),"value":get(var(result),"/value"),"code":"E_SOURCE_INVERSE_NOT_UNIQUE"}})}else{folded};
 let program=engineering::program(body,&functions);engineering::validate_owned_execution(&program)?;
 let receipt=json!({"schema":"asterion.control.derived-native-source-inverse-procedure/1","actualOriginalForwardCapsuleDigest":cap["digest"],"actualOriginalStageProgramDigests":cap["body"]["stages"].as_array().into_iter().flatten().map(|s|&s["programDigest"]).collect::<Vec<_>>(),"actualOriginalForwardTypedLinksDigest":sha(&cap["body"]["links"].to_string()),"actualConstructedGuardedForwardAdapterDigest":engineering::digest("control.engineering.source",&forward)?,
   "actualFrozenOriginalDomainInputPath":b["domainInputPath"],"actualFrozenCandidateAndContextRoleBindings":selected.iter().filter(|(r,_)|r.as_str()!="resultMode").map(|(r,p)|(r.clone(),p.clone())).collect::<BTreeMap<_,_>>(),"actualFrozenForwardOutputRole":b["actualOriginalOutputRole"],"actualInferredInverseResultMode":mode,
   "actualEachCandidateCheckedByOriginalOwnedForwardExecution":true,"actualOriginalForwardContractsAndLinkedDataflowPreserved":true,"actualExactValueComparison":true,"actualIncompleteForwardExecutionNeverMeansUnsatisfied":true,"actualHistoricalOutcomeValuesReused":false,"actualWholeIndependentInverseProcedureQualificationRequired":true,"externalEffectsAuthorized":false});
 Ok(Some(json!({"sourceRoot":format!("acquired-inverse-lift:{identity}"),"sourceLineage":sources,"sourceContentLineage":content,"retainedSourceEvidence":support.into_values().collect::<Vec<_>>(),"program":program,"actualFrozenInverseLift":receipt,"actualCurrentRolePreference":score})))
}
