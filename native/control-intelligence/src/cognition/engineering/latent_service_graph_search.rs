//! Backward typed service dependency invention. A reviewed read can supply
//! a necessary intermediate value even if that value is not part of the
//! original pure application interface. The search derives actual request
//! dependencies from reviewed source schemas and current objective roles;
//! no network request or independent held-out label is opened here.
use super::*;
use std::sync::atomic::Ordering;
type R<T>=Result<T,String>;
#[derive(Clone)]struct Parameter{name:String,location:String,shape:Value,required:bool}
#[derive(Clone)]struct Op{key:String,network:Value,roles:BTreeSet<String>,response:BTreeMap<String,Value>,params:Vec<Parameter>}
#[derive(Clone)]struct FinalTarget{path:String,shape:Value,choices:Vec<(usize,usize,String)>}
#[derive(Clone,Default)]struct Search{at:usize,selected:BTreeSet<usize>,bindings:BTreeMap<usize,Vec<Value>>,targets:BTreeMap<String,usize>,params:BTreeMap<(usize,usize),Option<Value>>,dependencies:BTreeMap<usize,BTreeSet<usize>>,target_score:usize,parameter_score:usize,latent:BTreeSet<String>}
fn op_id(i:usize)->String{format!("read_{i}")}
fn path_words(v:&str)->BTreeSet<String>{words(&path_name(v).replace("~1","/").replace("~0","~"))}
fn contains_path(path:&str,prefix:&str)->bool{path==prefix||path.starts_with(&format!("{prefix}/"))}
fn producer(s:&Search,path:&str)->Option<usize>{s.targets.iter().find(|(target,_)|contains_path(path,target)).map(|(_,i)|*i)}
fn add_edge(s:&mut Search,consumer:usize,prior:usize)->bool{
 if consumer==prior{return false;}let mut todo=vec![prior];let mut seen=BTreeSet::new();while let Some(n)=todo.pop(){if n==consumer{return false;}if seen.insert(n){todo.extend(s.dependencies.get(&n).into_iter().flatten().copied());}}
 s.dependencies.entry(consumer).or_default().insert(prior);true
}
fn operations(api:&Value)->R<(String,Vec<Op>)>{
 let servers=api["servers"].as_array().filter(|x|x.len()==1).ok_or("E_SCOPE: exactly one reviewed original service origin")?;let url=servers[0]["url"].as_str().ok_or("E_SCOPE: reviewed service URL")?;let host=origin(url).ok_or("E_SCOPE: exact reviewed HTTPS origin")?;if servers[0].get("variables").is_some(){return Err("E_SCOPE: unresolved original server variables".into());}
 let mut out=vec![];let mut identities=BTreeSet::new();for(path,item)in api["paths"].as_object().ok_or("E_SOURCE: reviewed service operation inventory")?{
 let op=&item["get"];if !op.is_object()||op.get("servers").is_some()||item.get("servers").is_some()||op.get("requestBody").is_some()||!path.starts_with('/')||path.contains("..")||path.contains('?')||path.contains('#'){continue;}
 let Some(auth)=security(op,api)else{continue;};let Some(response)=schema(&op["responses"]["200"]["content"]["application/json"]["schema"],api,0)else{continue;};let mut response_paths=BTreeMap::new();response_paths.insert("".into(),response.clone());fields(&response,"",&mut response_paths);
 let mut parameters=BTreeMap::<(String,String),Parameter>::new();let mut valid=true;
 // OpenAPI operation-level parameter declarations override a same-name
 // path-level declaration. Duplicate declarations within either original
 // scope remain ambiguous rather than being silently overwritten.
 for parameter_source in [item.get("parameters"),op.get("parameters")]{let mut seen=BTreeSet::new();for raw in parameter_source.and_then(Value::as_array).into_iter().flatten(){
 let Some(name)=raw["name"].as_str()else{valid=false;break;};let Some(location)=raw["in"].as_str()else{valid=false;break;};if !matches!(location,"path"|"query")||raw.get("$ref").is_some()||!seen.insert((location,name)){valid=false;break;}
 let Some(ty)=schema(&raw["schema"],api,0)else{valid=false;break;};if !matches!(ty["kind"].as_str(),Some("string"|"boolean"|"integer")){valid=false;break;}let required=raw["required"]==true||location=="path";parameters.insert((location.into(),name.into()),Parameter{name:name.into(),location:location.into(),shape:ty,required});
 }}
 if !valid{continue;}let mut probe=path.clone();for r in parameters.values(){if r.location=="path"{probe=probe.replace(&format!("{{{}}}",r.name),"bound");}}if probe.contains('{')||probe.contains('}'){continue;}
 let key=op["operationId"].as_str().filter(|x|!x.is_empty()).unwrap_or(path).to_owned();if !identities.insert(key.clone()){return Err("E_SCOPE: duplicate original reviewed service operation identity".into());}
 out.push(Op{key:key.clone(),network:json!({"method":"GET","readOnlyContractMethod":true,"originalServiceBaseUrl":url,"approvedOrigin":host,"originalPathTemplate":path,"operationId":key,"responseSchema":response,"authentication":auth}),roles:words(&request_role(op,path)),response:response_paths,params:parameters.into_values().collect()});}
 Ok((host.into(),out))
}
fn final_targets(ops:&[Op],inputs:&BTreeMap<String,Value>,objective:&str)->Vec<FinalTarget>{
 let terms=words(objective.split('{').next().unwrap_or(objective));let mut targets=vec![];for(path,shape)in inputs{let name=path_words(path);if name.is_empty(){continue;}let mut choices=vec![];
 for(i,op)in ops.iter().enumerate(){let objective_match=op.roles.intersection(&terms).count();if objective_match==0{continue;}
 for(r,ty)in &op.response{if !compatible(ty,shape){continue;}let response=path_words(r);let shared=name.intersection(&response).count();let semantic=name.intersection(&op.roles).count();if shared+semantic==0{continue;}
 // Do not mistake a required request role as its own response-fed
 // original input. A distinct upstream producer may still supply it.
 if op.params.iter().any(|p|p.required&&&p.shape==shape&&words(&p.name)==name){continue;}
 choices.push((shared*1000+semantic*100+objective_match,i,r.clone()));}}
 if !choices.is_empty(){choices.sort_by(|a,b|b.0.cmp(&a.0).then(a.1.cmp(&b.1)).then(a.2.cmp(&b.2)));targets.push(FinalTarget{path:path.clone(),shape:shape.clone(),choices});}}
 targets.sort_by_key(|r|(r.path.matches('/').count(),r.path.clone()));targets
}
fn add_final(s:&Search,target:&FinalTarget,choice:&(usize,usize,String))->Search{let mut result=s.clone();result.at+=1;let (score,i,response)=choice;result.selected.insert(*i);result.targets.insert(target.path.clone(),*i);result.target_score=result.target_score.saturating_add(*score);result.bindings.entry(*i).or_default().push(json!({"targetInputPath":target.path,"responsePath":response,"targetProjection":target.shape,"actualFinalApplicationInputRole":true}));result}
fn param_json(p:&Parameter,path:&str)->Value{json!({"name":p.name,"location":p.location,"originalInputField":path,"schema":p.shape,"required":p.required})}
fn latent_path(namespace:&str,producer:usize,response:&str,shape:&Value)->R<String>{let pin=digest("control.service.latent-response-role",&json!({"operation":producer,"originalResponsePath":response,"targetShape":shape}))?;Ok(format!("/{namespace}/role_{}",&pin[..24]))}
/// Each missing parameter can be sourced from an explicitly typed original
/// request input or from a separately reviewed prior response. Missing
/// optional values are represented by a genuine omitted binding.
fn param_choices(s:&Search,i:usize,j:usize,ops:&[Op],inputs:&BTreeMap<String,Value>,namespace:&str,objective_terms:&BTreeSet<String>)->R<Vec<Search>>{
 let parameter=&ops[i].params[j];let role=words(&parameter.name);let mut out=vec![];
 for(path,shape)in inputs{if path_words(path)!=role||!compatible(shape,&parameter.shape){continue;}let mut next=s.clone();if let Some(pred)=producer(s,path){if !add_edge(&mut next,i,pred){continue;}}next.params.insert((i,j),Some(param_json(parameter,path)));next.parameter_score+=200;out.push(next);}
 for(k,op)in ops.iter().enumerate(){if k==i{continue;}for(response,ty)in &op.response{if !compatible(ty,&parameter.shape){continue;}let response_role=path_words(response);let exact=!role.is_empty()&&response_role==role;let scalar_root=response.is_empty()&&!role.is_empty()&&role.is_subset(&op.roles);if !exact&&!scalar_root{continue;}
 let mut next=s.clone();if !add_edge(&mut next,i,k){continue;}next.selected.insert(k);
 // Reuse a selected final source binding only if its exact response
 // projection and type already establish the same parameter value.
 let existing=next.bindings.get(&k).into_iter().flatten().find(|r|r["responsePath"].as_str()==Some(response.as_str())&&compatible(&r["targetProjection"],&parameter.shape)).and_then(|r|r["targetInputPath"].as_str()).map(str::to_owned);
 let bound=if let Some(path)=existing{path}else{let path=latent_path(namespace,k,response,&parameter.shape)?;if next.latent.insert(path.clone()){next.bindings.entry(k).or_default().push(json!({"targetInputPath":path,"responsePath":response,"targetProjection":parameter.shape,"actualIntermediateOnlySourceRole":true,"actualOriginalConsumerOperation":ops[i].key,"actualOriginalConsumerParameter":parameter.name}));}path};
 next.params.insert((i,j),Some(param_json(parameter,&bound)));next.parameter_score+=if exact{150}else{80};next.parameter_score+=op.roles.intersection(objective_terms).count();out.push(next);}}
 if !parameter.required{let mut next=s.clone();next.params.insert((i,j),None);out.push(next);}
 out.sort_by_key(|s|(std::cmp::Reverse(s.parameter_score),s.selected.len(),s.latent.len(),s.params.get(&(i,j)).map(|v|v.as_ref().map(Value::to_string)).unwrap_or(None)));Ok(out)
}
fn next_param(s:&Search,ops:&[Op])->Option<(usize,usize)>{for i in &s.selected{for j in 0..ops[*i].params.len(){if !s.params.contains_key(&(*i,j)){return Some((*i,j));}}}None}
fn coverage(s:&Search,targets:&[FinalTarget])->usize{targets.iter().filter(|t|s.targets.keys().any(|p|contains_path(&t.path,p))).count()}
fn score(s:&Search,targets:&[FinalTarget])->(usize,usize,std::cmp::Reverse<usize>,std::cmp::Reverse<usize>,usize){(coverage(s,targets),s.target_score,std::cmp::Reverse(s.selected.len()),std::cmp::Reverse(s.latent.len()),s.parameter_score)}
fn freeze(s:&Search,ops:&[Op],host:&str,namespace:&str)->R<(Vec<Value>,Value)>{
 let mut dependency_ids=BTreeMap::<String,BTreeSet<String>>::new();for(i,_)in ops.iter().enumerate(){if s.selected.contains(&i){let deps=s.dependencies.get(&i).into_iter().flatten().map(|n|op_id(*n)).collect();dependency_ids.insert(op_id(i),deps);}}
 let mut pending=dependency_ids.clone();let mut order=vec![];while !pending.is_empty(){let ready=pending.iter().filter(|(_,r)|r.is_empty()).map(|(k,_)|k.clone()).collect::<BTreeSet<_>>();if ready.is_empty(){return Err("E_INTEGRITY: discovered reviewed stage dependency cycle".into());}for id in &ready{pending.remove(id);order.push(id.clone());}for values in pending.values_mut(){values.retain(|n|!ready.contains(n));}}
 let mut stages=vec![];for id in &order{let i=id.strip_prefix("read_").and_then(|s|s.parse::<usize>().ok()).ok_or("E_INTEGRITY: reviewed stage ordinal")?;let op=&ops[i];let mut net=op.network.clone();let mut bindings=vec![];for(j,p)in op.params.iter().enumerate(){if let Some(v)=s.params.get(&(i,j)).and_then(|v|v.as_ref()){bindings.push(v.clone());}else if p.required{return Err("E_INTEGRITY: required reviewed request parameter unbound".into());}}
 net["requestParameterBindings"]=json!(bindings);let outputs=s.bindings.get(&i).cloned().unwrap_or_default();if outputs.is_empty(){return Err("E_INTEGRITY: selected reviewed operation has no actual consumer".into());}stages.push(json!({"id":id,"network":net,"responseBindings":outputs,"dependencies":dependency_ids[id]}));}
 Ok((stages,json!({"exactOriginalServiceOrigin":host,"readOrder":order,"dependencies":dependency_ids,"boundSourceInputPaths":s.targets.keys().collect::<Vec<_>>(),"actualIntermediateOnlyInputPaths":s.latent,"actualLatentContextNamespace":if s.latent.is_empty(){Value::Null}else{json!(namespace)},"actualLatentContextExcludedFromPureSourceInput":true,"actualReviewedRequestDependenciesDerivedByTypedSearch":true})))
}
pub(super) fn discover(api:&Value,input:&Value,state:Option<&str>,objective:&str,memory:u64,b:&mut Budget,c:&AtomicBool)->R<(Option<(Vec<Value>,Value)>,Value)>{
 let(host,ops)=operations(api)?;let mut inputs=BTreeMap::new();fields(input,"",&mut inputs);if let Some(name)=state{let p=format!("/{}",ptr(name));inputs.retain(|k,_|!contains_path(k,&p));}
 let targets=final_targets(&ops,&inputs,objective);let objective_terms=words(objective.split('{').next().unwrap_or(objective));let mut n=0u64;let namespace=loop{let k=format!("__original_service_intermediate_{n}");if input["fields"].get(&k).is_none(){break k;}n=n.checked_add(1).ok_or("E_RESOURCE: intermediate service context namespace")?;};
 if targets.is_empty(){return Ok((None,json!({"state":"native-original-reviewed-service-target-role-unresolved","actualReviewedOperations":ops.len(),"actualIndependentlyDerivedFinalTargets":0})));}let mut child=match b.investigation_slice(4){Ok(v)=>v,Err(_)=>return Ok((None,json!({"state":"native-reviewed-service-architecture-search-pending"})))};
 let mut frontier=vec![Search::default()];let mut best=BTreeMap::<String,(Vec<Value>,Value)>::new();let mut best_score=None;let mut expanded=0u64;let mut pending_reason=None;
 let scan=(||->R<()>{while let Some(s)=frontier.pop(){if c.load(Ordering::Acquire){return Err("E_CANCELLED: native reviewed service architecture search".into());}if child.spend(1,1).is_err(){frontier.push(s);pending_reason=Some("renewable-native-work-grant");break;}expanded+=1;
 if best_score.is_some_and(|best:(usize,usize,std::cmp::Reverse<usize>,std::cmp::Reverse<usize>,usize)|targets.iter().enumerate().filter(|(i,t)|*i>=s.at||s.targets.keys().any(|p|contains_path(&t.path,p))).count()<best.0){continue;}
 let mut next=vec![];
 if let Some(target)=targets.get(s.at){
   if s.targets.keys().any(|p|contains_path(&target.path,p)){let mut advanced=s.clone();advanced.at+=1;next.push(advanced);}else{let mut omitted=s.clone();omitted.at+=1;next.push(omitted);for choice in target.choices.iter().rev(){next.push(add_final(&s,target,choice));}}
 }else if let Some((i,j))=next_param(&s,&ops){let mut choices=param_choices(&s,i,j,&ops,&inputs,&namespace,&objective_terms)?;choices.reverse();next=choices;
 }else if !s.selected.is_empty(){let found=score(&s,&targets);if best_score.is_none_or(|v|found>=v){let proposal=freeze(&s,&ops,&host,&namespace)?;let pin=digest("control.service.original-typed-architecture",&json!({"stages":proposal.0,"architecture":proposal.1}))?;if best_score.is_none_or(|v|found>v){best_score=Some(found);best.clear();}best.entry(pin).or_insert(proposal);}continue;}
 let extent=frontier.iter().chain(&next).map(|p|1024u64.saturating_add((p.selected.len()+p.params.len()+p.targets.len()+p.latent.len())as u64*256)).sum::<u64>();
 if extent>memory/8{frontier.push(s);pending_reason=Some("renewable-source-architecture-memory-grant");break;}frontier.extend(next);
 }Ok(())})();b.settle_investigation(&child)?;scan?;
 let plan=if pending_reason.is_none()&&best.len()==1{best.values().next().cloned()}else{None};
 let report=json!({"state":if pending_reason.is_some(){"native-reviewed-service-architecture-search-pending"}else if plan.is_some(){"native-reviewed-service-typed-architecture-derived"}else{"native-reviewed-service-architecture-ambiguous-or-unresolved"},"actualReviewedReadOperationCount":ops.len(),"actualOriginalAnchoredTargetRoles":targets.iter().map(|t|json!({"targetInputPath":t.path,"targetProjection":t.shape,"actualOriginalResponseProducerAlternatives":t.choices.iter().map(|(rank,i,path)|json!({"originalOperationId":ops[*i].key,"actualResponsePath":path,"rank":rank})).collect::<Vec<_>>() })).collect::<Vec<_>>(),"actualExpandedNativeSourceArchitectureStates":expanded,"actualCompetingBestReviewedArchitectures":best.keys().collect::<Vec<_>>(),"actualBestCoveredOriginalRoleCount":best_score.map(|v|v.0),"actualPendingArchitectureFrontierCount":frontier.len(),"actualPendingResourceReason":pending_reason,"actualIndependentOriginalWorkflowLabelsOpened":false,"actualNetworkExecutionAuthorized":false});
 Ok((plan,report))
}
