//! Infer executable runtime boundaries from actual nested invocations of an
//! arbitrary frozen native program. Callable argument arity and global input
//! closure are made explicit in a generated one-record interface, not assumed
//! to match prior worker families. Original call placement and evaluation
//! order remain unchanged, including lexical loops, branches and recursion.
use super::*;
use super::invocation_observation::{self as observe,Cohort,Observation};
type R<T>=Result<T,String>;
#[derive(Clone)]struct Candidate{name:String,role:String,parameters:Vec<String>,needs_public:bool,packet_name:String,spec:ModuleSpec,fit_ids:BTreeSet<String>,callers:BTreeSet<String>}
fn definitions(p:&Value)->R<BTreeMap<String,Value>>{Ok(p["functions"].as_object().ok_or("E_SCOPE: original source callable inventory")?.iter().map(|(k,v)|(k.clone(),v.clone())).collect())}
fn graph(defs:&BTreeMap<String,Value>)->(BTreeMap<String,BTreeSet<String>>,BTreeSet<String>){let mut edges=BTreeMap::new();let mut global=BTreeSet::new();for(n,f)in defs{let mut called=BTreeSet::new();let mut direct=false;observe::calls_and_global(&f["body"],&mut called,&mut direct);if direct{global.insert(n.clone());}edges.insert(n.clone(),called);}
 loop{let add=edges.iter().filter(|(n,calls)|!global.contains(*n)&&calls.iter().any(|z|global.contains(z))).map(|(n,_)|n.clone()).collect::<Vec<_>>();if add.is_empty(){break;}global.extend(add);} (edges,global)}
fn reachable(n:&str,graph:&BTreeMap<String,BTreeSet<String>>)->BTreeSet<String>{let mut out=BTreeSet::new();let mut todo=vec![n.to_owned()];while let Some(n)=todo.pop(){if !out.insert(n.clone()){continue;}todo.extend(graph.get(&n).into_iter().flatten().cloned());}out}
fn arg_key(i:usize,count:usize)->String{let width=count.max(1).to_string().len();format!("arg_{i:0width$}")}
fn packet(args:&[Value],global:Option<&Value>)->Value{let mut fields=args.iter().enumerate().map(|(i,v)|(arg_key(i,args.len()),v.clone())).collect::<BTreeMap<_,_>>();if let Some(value)=global{fields.insert("public_context".into(),value.clone());}json!(fields)}
fn observed_packet(row:&Observation,cohort:&Cohort,needs_public:bool)->R<Value>{let context=if needs_public{Some(cohort.fit_inputs.get(&row.fit_identity).ok_or("E_INTEGRITY: exact original global operand observation unavailable")?)}else{None};Ok(packet(&row.input,context))}
fn original_role(name:&str,outputs:&[Value],objective:&str)->String{
 let words=crate::cognition::engineering::repository_autodiscovery::words(objective);let mut roles=BTreeSet::from([name.to_owned()]);for o in outputs{if let Some(fields)=o.as_object(){for k in fields.keys(){let split=crate::cognition::engineering::repository_autodiscovery::words(k);if !split.is_empty()&&split.is_subset(&words){roles.insert(k.clone());}}}}roles.into_iter().collect::<Vec<_>>().join(" ")
}
fn candidates(p:&Value,defs:&BTreeMap<String,Value>,globals:&BTreeSet<String>,cohort:&Cohort,input_shape:&Value,objective:&str)->R<(Vec<Candidate>,Vec<Value>)>{
 let langs=languages(objective);let mut rows=BTreeMap::<String,Vec<&Observation>>::new();for row in &cohort.observations{rows.entry(row.name.clone()).or_default().push(row);}
 let all_text=p.to_string();let mut result=vec![];let mut issues=vec![];
 for(name,observations)in rows{let f=defs.get(&name).ok_or("E_INTEGRITY: observed original function missing")?;let parameters=f["parameters"].as_array().ok_or("E_SCOPE: original native function declaration")?.iter().map(|v|v.as_str().map(str::to_owned).ok_or("E_SCOPE: actual original formal role".into())).collect::<R<Vec<_>>>()?;
  if observations.iter().any(|r|r.input.len()!=parameters.len()){return Err("E_INTEGRITY: original native observation changed declared argument arity".into());}
  // Avoid allocating a separate worker for the VM's literal/projection
  // identity adapters unless they contain actual nontrivial computation.
  if matches!(f["body"]["op"].as_str(),Some("const"|"var"|"input")){continue;}
  let needs_public=globals.contains(&name);let mut unique=BTreeMap::<String,(Value,Value)>::new();let mut fit_ids=BTreeSet::new();let mut callers=BTreeSet::new();
  for row in &observations{let packet=observed_packet(row,cohort,needs_public)?;let id=packet.to_string();if let Some((_,existing))=unique.get(&id){if existing!=&row.output{return Err("E_INTEGRITY: actual same native explicit packet has conflicting source results".into());}}else{unique.insert(id,(packet,row.output.clone()));}fit_ids.insert(row.fit_identity.clone());callers.insert(row.caller.clone());}
  if unique.is_empty(){continue;}let samples=unique.into_values().collect::<Vec<_>>();let inputs=samples.iter().map(|r|r.0.clone()).collect::<Vec<_>>();let outputs=samples.iter().map(|r|r.1.clone()).collect::<Vec<_>>();let mut input=shape(&inputs);if needs_public{input["fields"]["public_context"]=input_shape.clone();}let output=shape(&outputs);
  if !wire::accepts_shape(&input,0)||!wire::accepts_shape(&output,0)||samples.iter().any(|(a,z)|wire::roundtrip(a).is_err()||wire::roundtrip(z).is_err()){continue;}
  let role=original_role(&name,&outputs,objective);let explicit_target_language=match role_language(objective,&role,&langs){Ok(x)=>x,Err(e)=>{issues.push(json!({"actualOriginalFunction":name,"actualOriginalRoleText":role,"actualUnresolvedTargetLanguageMeaning":e}));continue;}};
  let pin=digest("control.polyglot.original-callable-boundary",&json!({"actualOriginalFunction":name,"actualOriginalSource":f,"actualArgumentRoles":parameters,"actualInput":input,"actualOutput":output,"actualGlobalOperandRequired":needs_public}))?;
  let packet_name=format!("native_invocation_boundary_{}",&pin[..24]);if all_text.contains(&packet_name){return Err("E_INTEGRITY: exact generated source boundary namespace collides".into());}
  let spec=ModuleSpec{name:packet_name.clone(),role:role.clone(),input,output,samples,source_language:None,explicit_target_language};result.push(Candidate{name,role,parameters,needs_public,packet_name,spec,fit_ids,callers});
 }
 Ok((result,issues))
}
fn selected_order<'a>(candidates:&'a[Candidate],edges:&BTreeMap<String,BTreeSet<String>>,objective:&str)->Vec<Vec<&'a Candidate>>{
 let expanded=candidates.iter().map(|r|(r.name.clone(),reachable(&r.name,edges))).collect::<BTreeMap<_,_>>();let langs=languages(objective);let lower=objective.to_ascii_lowercase();let ts=tokens(objective);let explicit_coordinator=ts.windows(3).filter(|r|r[0].2=="coordinator"&&matches!(r[1].2.as_str(),"in"|"using")).filter_map(|r|super::super::super::source_backends::canonical(&r[2].2)).collect::<BTreeSet<_>>();let coord=if explicit_coordinator.len()==1{*explicit_coordinator.iter().next().unwrap()}else if (lower.contains("without python")||lower.contains("no python"))&&langs.iter().any(|l|l=="javascript"){"javascript"}else{"python"};let required=langs.iter().filter(|l|l.as_str()!=coord).cloned().collect::<BTreeSet<_>>();let minimum=required.len().max(2);
 let quality=|c:&Candidate| (usize::from(c.spec.explicit_target_language.is_some()),c.fit_ids.len(),c.spec.samples.len(),c.callers.len());
 // Start from witnessed nested dependency pairs, not from arbitrary
 // function counts or a manually chosen architecture. Mutually recursive
 // source mechanisms must stay within one selected worker closure.
 let by_name=candidates.iter().map(|r|(r.name.as_str(),r)).collect::<BTreeMap<_,_>>();let mut pairs=vec![];for z in candidates{for caller in &z.callers{let Some(a)=by_name.get(caller.as_str()).copied()else{continue;};if a.name==z.name||expanded[&z.name].contains(&a.name){continue;}pairs.push((a,z));}}
 pairs.sort_by_key(|(a,z)|(std::cmp::Reverse(usize::from(a.spec.explicit_target_language.is_some()&&z.spec.explicit_target_language.is_some()&&a.spec.explicit_target_language!=z.spec.explicit_target_language)),std::cmp::Reverse(quality(a)),std::cmp::Reverse(quality(z)),a.name.clone(),z.name.clone()));
 let mut alternatives=vec![];let mut unique=BTreeSet::new();for(a,z)in pairs{
  let mut selected=vec![a,z];let mut possible=candidates.iter().filter(|r|r.name!=a.name&&r.name!=z.name).collect::<Vec<_>>();
  while selected.len()<minimum{let covered=selected.iter().filter_map(|s|s.spec.explicit_target_language.as_ref()).cloned().collect::<BTreeSet<_>>();possible.sort_by_key(|c|(std::cmp::Reverse(c.spec.explicit_target_language.as_ref().is_some_and(|l|required.contains(l)&&!covered.contains(l))),std::cmp::Reverse(quality(c)),c.name.clone()));
   let Some(i)=possible.iter().position(|c|selected.iter().all(|s|!(expanded[&c.name].contains(&s.name)&&expanded[&s.name].contains(&c.name))))else{break;};selected.push(possible.remove(i));}
  if selected.len()<minimum{continue;}let fixed=selected.iter().filter_map(|x|x.spec.explicit_target_language.as_ref()).cloned().collect::<BTreeSet<_>>();let unbound=selected.iter().filter(|x|x.spec.explicit_target_language.is_none()).count();if required.difference(&fixed).count()>unbound{continue;}
  // Actual source boundaries are stable by original callable identity.
  selected.sort_by_key(|c|c.name.clone());let pin=selected.iter().map(|c|c.name.clone()).collect::<Vec<_>>();if unique.insert(pin){alternatives.push(selected);}
 }alternatives
}
fn explicit_input(value:Value,path:&str)->Value{if path.is_empty(){value}else{json!({"op":"get","value":value,"path":path})}}
fn rewrite(v:&Value,context:Option<&str>,globals:&BTreeSet<String>,selected:&BTreeMap<String,&Candidate>)->R<Value>{
 if v["op"]=="const"{return Ok(v.clone());}
 if v["op"]=="input"{return Ok(if let Some(n)=context{explicit_input(variable(n),v["path"].as_str().unwrap_or(""))}else{v.clone()});}
 if v["op"]=="call"{let name=v["name"].as_str().ok_or("E_SCOPE: exact source call role")?;let mut args=v["args"].as_array().ok_or("E_TYPE: actual original source call operands")?.iter().map(|x|rewrite(x,context,globals,selected)).collect::<R<Vec<_>>>()?;
  let actual_context=if globals.contains(name){Some(context.map(variable).unwrap_or_else(||input("")))}else{None};
  if let Some(c)=selected.get(name){if args.len()!=c.parameters.len(){return Err("E_INTEGRITY: exact original component call arity changed".into());}let fields=packet(&args,actual_context.as_ref());return Ok(call(&c.packet_name,json!({"op":"record","fields":fields})));}
  if let Some(value)=actual_context{args.push(value);}return Ok(json!({"op":"call","name":name,"args":args}));}
 Ok(match v{Value::Object(o)=>Value::Object(o.iter().map(|(k,x)|Ok((k.clone(),if v["op"]=="match"&&k=="pattern"{x.clone()}else{rewrite(x,context,globals,selected)?}))).collect::<R<serde_json::Map<String,Value>>>()?),Value::Array(a)=>Value::Array(a.iter().map(|x|rewrite(x,context,globals,selected)).collect::<R<Vec<_>>>()?),_=>v.clone()})
}
fn compile_partition(p:&Value,defs:&BTreeMap<String,Value>,globals:&BTreeSet<String>,chosen:&[&Candidate])->R<Value>{
 let selected=chosen.iter().map(|c|(c.name.clone(),*c)).collect::<BTreeMap<_,_>>();let text=p.to_string();let mut serial=0u64;let context=loop{let name=format!("__original_explicit_public_context_{serial}");if !text.contains(&name){break name;}serial=serial.checked_add(1).ok_or("E_RESOURCE: native source lexical namespace")?;};
 let mut revised=BTreeMap::new();for(n,f)in defs{let mut original=f.clone();let explicit=globals.contains(n);if explicit{original["parameters"].as_array_mut().ok_or("E_SCOPE: original function parameters")?.push(json!(context));}original["body"]=rewrite(&f["body"],explicit.then_some(context.as_str()),globals,&selected)?;revised.insert(n.clone(),original);}
 for c in chosen{let mut args=c.parameters.iter().enumerate().map(|(i,_)|explicit_input(variable("packet"),&format!("/{}",arg_key(i,c.parameters.len())))).collect::<Vec<_>>();if c.needs_public{args.push(explicit_input(variable("packet"),"/public_context"));}
  if revised.insert(c.packet_name.clone(),json!({"parameters":["packet"],"body":{"op":"call","name":c.name,"args":args}})).is_some(){return Err("E_INTEGRITY: source interface boundary function collision".into());}}
 let mut result=program(rewrite(&p["body"],None,globals,&selected)?,&revised);if let Some(policy)=p.get("numericPolicy"){result["numericPolicy"]=policy.clone();}analysis::pure_closed(&result)?;Ok(result)
}
/// Attempt the actual nested source graph before the old closed-expression
/// extraction. A resource-bounded structural alternative can fail without
/// interpreting its absence as absence of possible software architectures.
pub(super) fn discover(p:&Value,fit:&[Example],input_shape:&Value,output_shape:&Value,state:Option<&str>,objective:&str,b:&mut Budget,c:&AtomicBool)->R<(Option<(Vec<Value>,Value,Value)>,Value)>{
 let defs=definitions(p)?;if defs.len()<2{return Ok((None,json!({"state":"insufficient-original-callable-declarations"})));}let(edges,globals)=graph(&defs);if !edges.values().any(|z|!z.is_empty()){return Ok((None,json!({"state":"no-original-nested-call-relationship"})));}
 let cohort=observe::run(p,fit,b,c)?;let observation=observe::report(&cohort,fit.len());let (candidates,candidate_issues)=candidates(p,&defs,&globals,&cohort,input_shape,objective)?;let choices=selected_order(&candidates,&edges,objective);
 let mut report=json!({"actualNativeOriginalInvocationStudy":observation,"actualOriginalExplicitPublicContextRoles":globals,"actualOriginalSourceBoundaryCandidates":candidates.iter().map(|v|json!({"actualOriginalFunction":v.name,"actualOriginalFormalRoles":v.parameters,"actualOriginalRoleText":v.role,"actualDerivedInputContract":v.spec.input,"actualDerivedOutputContract":v.spec.output,"actualDistinctOriginalFitSources":v.fit_ids,"actualObservedCallerRoles":v.callers,"actualOriginalTargetRoleHypothesis":v.spec.explicit_target_language,"actualObservedContractIsNotAUniversalProof":true})).collect::<Vec<_>>(),"actualUnresolvedOriginalBoundaryLanguageRoles":candidate_issues,"actualCompetingNestedBoundarySetCount":choices.len(),"actualSelectionUsesOnlyFitSourceInvocations":true,"actualOriginalIndependentLabelsOpened":false});
 if choices.is_empty(){report["state"]=json!("native-original-nested-boundary-meaning-unresolved");return Ok((None,report));}
 // Reserve the remaining ordinary source-emission budget. Candidate syntax
 // comparison and actual fit replay use only a bounded exploration slice.
 let mut investigation=match b.investigation_slice(2){Ok(v)=>v,Err(_)=>{report["state"]=json!("native-original-nested-boundary-search-resource-pending");return Ok((None,report));}};
 let mut attempts=vec![];let attempt=(||->R<Option<(Vec<Value>,Value,Value)>>{for chosen in &choices{if c.load(Ordering::Acquire){return Err("E_CANCELLED: native nested source architecture choice".into());}investigation.spend(1,1)?;
   let transformed=compile_partition(p,&defs,&globals,chosen)?;let specs=chosen.iter().map(|x|x.spec.clone()).collect::<Vec<_>>();let revised_defs=definitions(&transformed)?;let guarded=nested_boundaries::guarded_definitions(&revised_defs,&specs)?;let mut checked=program(transformed["body"].clone(),&guarded);if let Some(policy)=transformed.get("numericPolicy"){checked["numericPolicy"]=policy.clone();}analysis::pure_closed(&checked)?;
   let mut actual_fit=vec![];let mut rejected=None;for row in fit{match investigation.run(&checked,&row.input,c){Ok(actual)if actual["output"]==row.output=>actual_fit.push(json!({"actualOriginalFitInput":row.input,"actualTransformedSourceOutput":actual["output"],"actualReachedCallContractReceipt":actual["receipt"]})),Ok(_)=>{rejected=Some("exact transformed source changed original fit".to_owned());break;},Err(e)if e.starts_with("E_RESOURCE")||e.starts_with("E_CANCELLED")=>return Err(e),Err(e)=>{rejected=Some(e);break;}}}
   let identity=chosen.iter().map(|x|&x.name).collect::<Vec<_>>();if let Some(reason)=rejected{attempts.push(json!({"actualOriginalBoundaryFunctions":identity,"actualTypedSourceFitReplayRejected":reason}));continue;}
   match compile_owned(&transformed,&specs,input_shape,output_shape,state,objective,&mut investigation,c){Ok((files,mut target))=>{target["actualAutomaticSourceInvocationBoundaryConstruction"]=json!({"actualOriginalBoundaryFunctions":identity,"actualOriginalProgramDigest":digest("control.target-source-program",p)?,"actualLiftedNativeSourceProgramDigest":digest("control.target-source-program",&transformed)?,"actualExplicitGlobalInputClosureConverted":true,"actualEachOriginalArgumentEvaluatedInOriginalOrder":true,"actualAllOriginalFitNestedCallShapeReplays":actual_fit,"actualIndependentWholeObjectiveEvidenceStillRequired":true});return Ok(Some((files,target,transformed)));},
    Err(e)if e.starts_with("E_CANCELLED")||e.starts_with("E_RESOURCE")||e.starts_with("E_INTEGRITY")=>return Err(e),Err(e)=>attempts.push(json!({"actualOriginalBoundaryFunctions":identity,"actualNativeSourceLoweringBlocker":e}))}
  }Ok(None)})();
 b.settle_investigation(&investigation)?;report["actualSourceBoundarySearchAttempts"]=json!(attempts);match attempt{Ok(Some(mut v))=>{report["state"]=json!("native-original-invocation-boundary-source-package-proposed");v.1["actualOriginalNativeInvocationArchitectureDiscovery"]=report.clone();Ok((Some(v),report))},Ok(None)=>{report["state"]=json!("native-original-invocation-boundary-source-lowering-unresolved");Ok((None,report))},Err(e)if e.starts_with("E_RESOURCE")=>{report["state"]=json!("native-original-invocation-boundary-search-resource-pending");report["actualSourceBoundaryResourceBlocker"]=json!(e);Ok((None,report))},Err(e)=>Err(e)}
}
