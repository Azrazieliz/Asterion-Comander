//! Discover missing component programs directly from original whole-project
//! behavioral evidence and the exact requirement-role graph. The original
//! public interface is not replaced by a guessed component input contract.
use super::*;
use super::super::super::repository_system_invention::{Example,shape};
#[path="requirement_graph_latent_role_acquisition.rs"] mod latent_roles;
fn names(req:&Value,graph:&Value,objective:&str)->BTreeSet<String>{let mut terms=role_terms(req,graph);terms.extend(req["candidatePredicateForms"].as_array().into_iter().flatten().filter_map(Value::as_str).flat_map(words));for row in req["exactOriginalArguments"].as_array().into_iter().flatten(){if let Some((a,z))=span(&row["originalArgument"]["originalSpan"],objective){terms.extend(words(&objective[a..z]));}}terms}
fn ranked_output_roles(req:&Value,graph:&Value,objective:&str,fit:&[Example])->Vec<(usize,String)>{let terms=names(req,graph,objective);let predicates=req["candidatePredicateForms"].as_array().into_iter().flatten().filter_map(Value::as_str).flat_map(words).collect::<BTreeSet<_>>();let entity=role_terms(req,graph);let Some(first)=fit.first().and_then(|r|r.output.as_object())else{return vec![];};let mut result=vec![];for key in first.keys(){if !fit.iter().all(|r|r.output.get(key).is_some()){continue;}let k=words(key);let exact=terms.intersection(&k).count();if exact==0{continue;}let score=exact*20+entity.intersection(&k).count()*70+predicates.intersection(&k).count()*50+usize::from(terms.contains(key))*100;result.push((score,key.clone()));}result.sort_by_key(|(score,key)|(std::cmp::Reverse(*score),key.clone()));result}
fn used_fields(p:&Value)->Option<BTreeSet<String>>{fn scan(v:&Value,out:&mut BTreeSet<String>)->Option<()>{if v["op"]=="const"{return Some(());}if v["op"]=="input"{let path=v["path"].as_str()?;let name=path.strip_prefix('/')?.split('/').next()?.replace("~1","/").replace("~0","~");if name.is_empty(){return None;}out.insert(name);return Some(());}match v{Value::Object(o)=>for x in o.values(){scan(x,out)?;},Value::Array(a)=>for x in a{scan(x,out)?;},_=>{}}Some(())}let mut rows=BTreeSet::new();scan(p,&mut rows)?;Some(rows)}
/// More than one independently named object/result role can belong to the
/// same original behavior. Keep the joint result record instead of dropping
/// tied sibling fields or inventing a separate unrelated procedure for each.
fn explicitly_named_result(req:&Value,key:&str,objective:&str)->bool{
 let wanted=words(key);if wanted.is_empty(){return false;}
 req["exactOriginalArguments"].as_array().into_iter().flatten().any(|row|{
  let original=&row["originalArgument"];if !matches!(original["role"].as_str(),Some("obj"|"iobj"|"object"|"nsubj:pass")){return false;}
  span(&original["originalSpan"],objective).is_some_and(|(a,z)|wanted.is_subset(&words(&objective[a..z])))
 })
}
pub(super) fn project_missing(q:&Value,objective:&str,root:&str,graph:&Value,nodes:&mut[Node],fit:&[Example],catalog:&[Owned],b:&mut Budget,c:&AtomicBool)->Result<Vec<Value>,String>{
 if fit.len()<3||fit.iter().any(|r|!r.input.is_object()||!r.output.is_object()){return Ok(vec![]);}
 let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(192<<20);let mut result=vec![];let mut output_owners=BTreeMap::<String,Vec<(usize,usize)>>::new();
 for(i,n)in nodes.iter().enumerate(){if !n.options.is_empty(){continue;}let Some(req)=graph["originalRequirementNodes"].as_array().into_iter().flatten().find(|r|r["sourceClauseId"]==n.id)else{continue;};if req["negativeDirectiveSignal"]==true{continue;}
  let ranked=ranked_output_roles(req,graph,objective,fit);let Some((score,field))=ranked.first()else{continue;};
  let explicit=ranked.iter().filter(|(_,key)|explicitly_named_result(req,key,objective)).collect::<Vec<_>>();
  if explicit.len()>1{for(s,k)in explicit{output_owners.entry(k.clone()).or_default().push((i,*s));}continue;}
  if ranked.get(1).is_some_and(|(z,_)|z==score){result.push(json!({"actualOriginalRequirement":n.id,"actualCompetingObservedPublicOutputRoleProjections":ranked,"actualOriginalOutputRoleOwnershipUnresolved":true}));continue;}
  output_owners.entry(field.clone()).or_default().push((i,*score));
 }
 // Invest a metered portion of the original acquisition budget in real
 // intermediate source concepts before falling back to a public-input-only
 // program. Both may remain competing graph candidates.
 match latent_roles::discover(q,objective,root,graph,nodes,fit,catalog,&output_owners,b,c){Ok(rows)=>result.extend(rows),Err(e)if e.starts_with("E_CANCELLED")||e.starts_with("E_INTEGRITY")||e.starts_with("E_PROVENANCE")=>return Err(e),Err(e)=>result.push(json!({"actualSourceDerivedLatentRoleAcquisitionPending":e}))}
 let mut targets=BTreeMap::<usize,BTreeMap<String,usize>>::new();
 for(field,mut owners)in output_owners{owners.sort_by_key(|(i,score)|(std::cmp::Reverse(*score),*i));if owners.get(1).is_some_and(|r|r.1==owners[0].1){result.push(json!({"actualOriginalOutputRole":field,"actualCompetingSourceRequirementOwners":owners.iter().map(|(i,_)|nodes[*i].id).collect::<Vec<_>>(),"actualOriginalOutputRoleOwnershipUnresolved":true}));continue;}targets.entry(owners[0].0).or_default().insert(field,owners[0].1);}
 for(i,fields)in targets{if c.load(Ordering::Acquire){return Err("E_CANCELLED: original project component mechanism discovery".into());}let node=&nodes[i];let source_root=format!("{root}:original-public-role:{}",node.id);let field=fields.keys().next().cloned().ok_or("E_INTEGRITY: original missing result role inventory")?;
  let projected=fit.iter().map(|row|Example{input:row.input.clone(),output:Value::Object(fields.keys().map(|k|(k.clone(),row.output[k].clone())).collect()),span:row.span}).collect::<Vec<_>>();
  let roles=fields.keys().flat_map(|k|words(k)).collect::<BTreeSet<_>>();let mut related=catalog.iter().map(|o|{let s=o.port.declaration.entry["symbol"].as_str().unwrap_or("");let tokens=words(s);let compatible=o.port.signature["inputProjection"]["shape"]["fields"].as_object().is_some_and(|args|args.iter().all(|(k,t)|fit.iter().all(|r|r.input.get(k).is_some_and(|v|source_projection::matches_value_shape(t,v).unwrap_or(false)))));(tokens.intersection(&roles).count()*100+usize::from(compatible)*25,o)}).filter(|(rank,_)|*rank>0).collect::<Vec<_>>();related.sort_by_key(|(rank,o)|(std::cmp::Reverse(*rank),o.root.clone(),o.port.declaration.name.clone()));let ports=related.into_iter().take((memory/(16<<20)).max(1).min(8)as usize).map(|(_,o)|(o.root.clone(),o.port.clone())).collect::<Vec<_>>();
  let mut child=q.clone();child["sourceRoot"]=json!(source_root);if let Some(obj)=child.as_object_mut(){for key in ["nativeRepositorySharedSearchContinuation","crossSourceAbstractionCheckpoint","nativeApplicationRepresentationContinuation","independentEvaluationDocument"]{obj.remove(key);}}
  let h=match super::super::super::repository_system_invention::invent_repository_feature(&child,&projected,&ports,b,c){Ok(v)=>v,Err(e)if e.starts_with("E_CANCELLED")||e.starts_with("E_INTEGRITY")=>return Err(e),Err(e)if e.starts_with("E_RESOURCE")=>{result.push(json!({"actualOriginalRequirement":node.id,"actualOriginalPublicOutputRoles":fields.keys().collect::<Vec<_>>(),"actualMechanismResourceRenewalRequired":e}));break;},Err(e)=>{result.push(json!({"actualOriginalRequirement":node.id,"actualOriginalPublicOutputRoles":fields.keys().collect::<Vec<_>>(),"actualMechanismConstructionUnresolved":e}));continue;}};
  if h["state"]!="native-original-repository-feature-mechanism-frozen"{result.push(json!({"actualOriginalRequirement":node.id,"actualOriginalPublicOutputRoles":fields.keys().collect::<Vec<_>>(),"actualUnresolvedNativeMechanism":h}));continue;}
  let program=h["program"].clone();let original_input=h["derivedPublicInputInterface"].clone();let output=h["derivedPublicOutputInterface"].clone();let mut input=original_input.clone();if let Some(used)=used_fields(&program){if let Some(fs)=input["fields"].as_object_mut(){fs.retain(|name,_|used.contains(name));}if let Some(optional)=input["optionalFields"].as_array_mut(){optional.retain(|k|k.as_str().is_some_and(|s|used.contains(s)));}}
  let mut replay=vec![];for row in &projected{let typed=row.input.as_object().unwrap().iter().filter(|(k,_)|input["fields"].get(*k).is_some()).map(|(k,v)|(k.clone(),v.clone())).collect::<serde_json::Map<String,Value>>();let actual=b.run(&program,&Value::Object(typed),c)?;if actual["output"]!=row.output{replay.clear();break;}replay.push(json!({"originalWholeObservationSpan":row.span,"actualProjectedOriginalRoleOutcome":actual["output"],"actualNativeReceipt":actual["receipt"]}));}if replay.len()!=fit.len(){continue;}
  let identity=digest("control.requirement-constructed-mechanism",&program)?;let evidence=json!({"actualOriginalRequirement":node.id,"actualOriginalPublicOutputRole":field,"actualOriginalPublicOutputRoles":fields.keys().collect::<Vec<_>>(),"actualOriginalSourceRange":node.span,"actualExactWholeObjectiveProjectionMatched":replay,"actualNativeMechanismConstruction":h,"actualOriginalInputRoleHypothesis":input,"actualIndependentOriginalGroupSemanticsEstablished":false,"actualWholeOriginalObjectiveStillRequiresReplay":true});let source=json!({"actualProjectedOriginalWholeObjectiveMechanism":evidence,"actualOriginalSourceRoot":source_root,"nativeProgramDigest":identity,"actualInputScopeDerivedFromExecutedProgram":true});let mechanism=Mechanism{identity,root:source_root,program,input,output,source,score:380+fields.values().copied().max().unwrap_or(0)};nodes[i].options.push(mechanism);result.push(evidence);
 }
 // The ordinary source-role closure inventory consumes the original
 // unpinned prefix; the separately pinned acquisition alternatives are
 // admitted afterward by the common actual graph composer.
 for n in nodes{n.options.sort_by_key(|m|!m.source["actualPinnedJointRoleInputOrigins"].is_null());}
 Ok(result)
}
/// Exact original public observations can connect several independently
/// generated services through a real coordinator, even without private
/// component-to-component dataflow. Their actual full output must match.
pub(super) fn public_input(fit:&[Example],name:&str,expected:&Value)->bool{!fit.is_empty()&&fit.iter().all(|r|r.input.get(name).is_some_and(|v|source_projection::matches_value_shape(expected,v).unwrap_or(false)))}
pub(super) fn public_shape(fit:&[Example],output:bool)->Option<Value>{if fit.len()<3{return None;}let values=fit.iter().map(|r|if output{r.output.clone()}else{r.input.clone()}).collect::<Vec<_>>();let s=shape(&values);(s["kind"]=="record").then_some(s)}
pub(super) fn assess(p:&Value,fit:&[Example],b:&mut Budget,c:&AtomicBool)->Result<Option<Value>,String>{if fit.len()<3{return Ok(None);}let mut receipts=vec![];for row in fit{let actual=match b.run(p,&row.input,c){Ok(v)=>v,Err(e)if e.starts_with("E_CANCELLED")||e.starts_with("E_RESOURCE")=>return Err(e),Err(_)=>return Ok(None)};if actual["output"]!=row.output{return Ok(None);}receipts.push(json!({"originalWholeObjectiveObservationSpan":row.span,"actualPublicResult":actual["output"],"actualWholeArchitectureNativeReceipt":actual["receipt"]}));}Ok(Some(json!({"actualEveryOriginalWholeObjectiveFitObservationMatched":true,"actualOriginalWholeProjectFitReplay":receipts,"actualIndependentWholeProjectAcceptanceEstablished":false})))}
