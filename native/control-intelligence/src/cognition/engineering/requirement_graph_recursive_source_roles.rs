//! Reachable computational representations in an original requirement DAG.
//! Each source callable can consume previously reached exact source outputs,
//! not just public values. Search composes only type-compatible, related
//! original roles and rejects conflicting or cyclic source-coordinate choices.
//! Original source values are computed on supplied development inputs; the
//! expected public outputs are never read by this source reachability stage.
use super::*;
use std::sync::Arc;
#[derive(Clone)]enum Origin{Public(String),Source{witness:Arc<Witness>,path:String,shape:Value}}
#[derive(Clone,Copy)]struct Choice<'a>{node:usize,base:&'a Mechanism,owned:&'a Owned}
fn normalize_role(v:&str)->String{v.chars().filter(|c|c.is_alphanumeric()).flat_map(char::to_lowercase).collect()}
fn fits(a:&Value,b:&Value)->bool{a["kind"]!="any"&&b["kind"]!="any"&&control_source_compiler::value_projection::implies(a,b).unwrap_or(false)}
fn insert_lineage(to:&mut BTreeMap<usize,String>,from:&BTreeMap<usize,String>)->bool{for(i,id)in from{if to.get(i).is_some_and(|prior|prior!=id){return false;}to.insert(*i,id.clone());}true}
pub(super) fn joint_lineage(rows:&[&Witness])->Option<BTreeMap<usize,String>>{let mut result=BTreeMap::new();for row in rows{if !insert_lineage(&mut result,&row.lineage){return None;}}Some(result)}
type Index=BTreeMap<String,Vec<(Arc<Witness>,String,Value)>>;
fn register(witness:&Arc<Witness>,index:&mut Index,b:&mut Budget,c:&AtomicBool)->R<()>{
 let mut rows=Vec::new();if let Some(symbol)=witness.entry["symbol"].as_str(){rows.push((symbol.to_owned(),String::new(),witness.shape.clone()));}projected(&witness.shape,"","",&mut rows);
 for(role,path,ty)in rows{if c.load(Ordering::Acquire){return Err("E_CANCELLED: original source role dependency projection".into());}b.spend(1,1)?;let key=normalize_role(&role);if !key.is_empty()&&shape_valid(&ty){index.entry(key).or_default().push((witness.clone(),path,ty));}}
 Ok(())
}
fn origin_report(origin:&Origin)->Value{match origin{Origin::Public(name)=>json!({"exactOriginalPublicInput":name}),Origin::Source{witness,path,shape}=>json!({"producerNode":witness.node,"programDigest":witness.identity,"outputPath":path,"outputShape":shape})}}
fn linked_source(choice:&Choice<'_>,args:&BTreeMap<String,Origin>,source_plan:&str)->R<(Value,Value,Value)>{
 let original=&choice.owned.port;let input=&original.signature["inputProjection"]["shape"];let output=&original.signature["returnProjection"]["shape"];
 let (functions,entry)=mechanism_linker::link(&original.program,&format!("exact-original-source-role-chain:{source_plan}"))?;
 let body=super::super::super::super::super::repository_system_invention::guarded_original_native_stage(&json!({"programDigest":source_plan,"inputShape":input,"outputShape":output}),&entry,json!({"op":"input","path":""}))?;
 let p=program(body,&functions);analysis::pure_closed(&p)?;
 let pins=args.iter().filter_map(|(name,origin)|if matches!(origin,Origin::Source{..}){Some((name.clone(),origin_report(origin)))}else{None}).collect::<BTreeMap<_,_>>();
 let public=args.iter().filter_map(|(name,origin)|if let Origin::Public(role)=origin{Some((name.clone(),json!({"publicRole":role,"originalDeclaredShape":input["fields"][name]})))}else{None}).collect::<BTreeMap<_,_>>();
 Ok((p,json!(pins),json!(public)))
}
fn observe(q:&Value,objective:&str,root:&str,choice:&Choice<'_>,bindings:&BTreeMap<String,Origin>,lineage:BTreeMap<usize,String>,plan:&str,fit:&[Example],b:&mut Budget,c:&AtomicBool)->R<Option<(Witness,Mechanism)>>{
 let original=&choice.owned.port;let input_shape=&original.signature["inputProjection"]["shape"];let output_shape=&original.signature["returnProjection"]["shape"];
 let (program,pins,public)=match linked_source(choice,bindings,plan){Ok(v)=>v,Err(e)if e.starts_with("E_TYPE")||e.starts_with("E_UNSUPPORTED")=>return Ok(None),Err(e)=>return Err(e)};
 let identity=digest("control.requirement-constructed-mechanism",&program)?;let mut lineage=lineage;if lineage.insert(choice.node,identity.clone()).is_some(){return Err("E_INTEGRITY: source dependency cycle was not excluded".into());}
 let mut arguments=Vec::new();let mut outputs=Vec::new();let mut receipts=Vec::new();let mut replay=Vec::new();let mut cache=BTreeMap::<String,(Value,Value,Value)>::new();
 for (i,row) in fit.iter().enumerate(){if c.load(Ordering::Acquire){return Err("E_CANCELLED: original source dependency chain witness".into());}b.spend(1,1)?;
  let mut fields=serde_json::Map::new();for(name,origin)in bindings{let value=match origin{Origin::Public(key)=>row.input.get(key),Origin::Source{witness,path,..}=>witness.outputs.get(i).and_then(|v|v.pointer(path))};let Some(value)=value else{return Err("E_INTEGRITY: exact earlier source role projection disappeared".into());};fields.insert(name.clone(),value.clone());}
  let argument=Value::Object(fields);if !source_projection::matches_value_shape(input_shape,&argument)?{return Ok(None);}let key=argument.to_string();
  let(value,receipt,guard_receipt)=if let Some(v)=cache.get(&key){v.clone()}else{let actual=match b.run(&original.program,&argument,c){Ok(v)=>v,Err(e)if e.starts_with("E_TYPE")||e.starts_with("E_EXECUTION")=>return Ok(None),Err(e)=>return Err(e)};let value=actual["output"].clone();if !source_projection::matches_value_shape(output_shape,&value)?{return Err("E_INTEGRITY: original owned source chain result violates its declared output shape".into());}
   let guarded=match b.run(&program,&argument,c){Ok(v)=>v,Err(e)if e.starts_with("E_TYPE")||e.starts_with("E_EXECUTION")=>return Ok(None),Err(e)=>return Err(e)};if guarded["output"]!=value{return Err("E_INTEGRITY: independently linked source role guard changed actual original behavior".into());}let v=(value,actual["receipt"].clone(),guarded["receipt"].clone());cache.insert(key,v.clone());v};
  arguments.push(argument.clone());outputs.push(value.clone());receipts.push(receipt.clone());replay.push(json!({"originalPublicInputSpan":row.span,"actualOriginalSourceArguments":argument,"actualOriginalSourceResult":value,"actualOriginalSourceReceipt":receipt,"actualLinkedGuardedSourceRoleReceipt":guard_receipt}));
 }
 let source_plan=json!({"originalObjectiveSha256":hash(objective),"originalObjectiveSourceRoot":root,"actualOriginalReviewedSourceRoot":choice.owned.root,"actualOriginalReviewedSourceProgramDigest":original.program_digest,"actualOriginalSourceDeclaration":original.declaration.entry,"actualOriginalSourceNode":choice.node,"actualOriginalTypedInputBindings":bindings.iter().map(|(key,v)|(key,origin_report(v))).collect::<BTreeMap<_,_>>(),"actualExactSourceDependencyAssignments":lineage,"actualSourceBindingPlanDigest":plan,"actualGuardedSourceRoleProgramDigest":identity,"actualOriginalSourceValuesDerivedWithoutPublicExpectedOutput":true,"actualOriginalSourceDevelopmentReplays":replay,"actualIndependentOriginalMeaningEstablished":false});
 let mut source=choice.base.source.clone();source["actualOriginalReviewedSourceProgramDigest"]=json!(original.program_digest);source["actualReachableOriginalSourceRoleChain"]=source_plan.clone();source["actualPinnedJointRoleInputOrigins"]=pins.clone();source["actualPinnedOriginalPublicInputRoles"]=public.clone();source["programDigest"]=json!(identity);
 let result=Mechanism{identity:identity.clone(),root:choice.owned.root.clone(),program,input:input_shape.clone(),output:output_shape.clone(),source,score:choice.base.score.saturating_add(pins.as_object().map_or(0,|p|p.len()*20))};
 let witness=Witness{node:choice.node,identity,root:choice.owned.root.clone(),entry:original.declaration.entry.clone(),closure:original.actual_source_binding["actualSourceClosure"].clone(),shape:output_shape.clone(),arguments,outputs,receipts,lineage,chain_plan:source_plan};
 b.memory(&json!({"actualProposedSourceRole":result.source,"actualSourceProgram":result.program,"actualSourceRoleWitness":report(&witness),"requestSourceRoot":q["sourceRoot"]}))?;Ok(Some((witness,result)))
}
fn choices<'a>(nodes:&'a[Node],graph:&Value,catalog:&'a[Owned],targets:&BTreeSet<usize>,b:&mut Budget,c:&AtomicBool)->R<Vec<Choice<'a>>>{
 let edges=graph_edges(graph);let mut related=targets.clone();loop{let before=related.len();for i in 0..nodes.len(){if c.load(Ordering::Acquire){return Err("E_CANCELLED: original source role reachability inventory".into());}b.spend(1,1)?;if !related.contains(&i)&&related.iter().any(|j|relation_possible(nodes,i,*j,&edges)){related.insert(i);}}if related.len()==before{break;}}
 let mut rows=Vec::new();for i in related{for m in &nodes[i].options{if let Some(owned)=catalog.iter().find(|o|o.root==m.root&&o.port.program_digest==m.identity&&o.port.program==m.program){if analysis::pure_closed(&owned.port.program).is_ok()&&root_input(&owned.port.signature["inputProjection"]["shape"]).is_some(){rows.push(Choice{node:i,base:m,owned});}}}}
 rows.sort_by_key(|r|(r.node,std::cmp::Reverse(r.base.score),r.owned.root.clone(),r.owned.port.program_digest.clone()));Ok(rows)
}
/// Real multi-hop source exploration. Every complete assignment is examined
/// at most once per source identity, even when later roles become reachable.
/// The joined dependency proof follows exact source identities, so a new
/// downstream mechanism cannot incidentally consume a competing producer.
pub(super) fn discover(q:&Value,objective:&str,root:&str,graph:&Value,nodes:&[Node],fit:&[Example],catalog:&[Owned],targets:&BTreeSet<usize>,b:&mut Budget,c:&AtomicBool)->R<(Vec<Witness>,Vec<(usize,Mechanism)>,Value)>{
 let inventory=choices(nodes,graph,catalog,targets,b,c)?;let edges=graph_edges(graph);let mut reached=Vec::<Arc<Witness>>::new();let mut index=Index::new();let mut mechanisms=Vec::<(usize,Mechanism)>::new();let mut seen=BTreeSet::<String>::new();let mut resident=0u64;let mut pending=Value::Null;let mut rounds=0usize;
 'rounds:loop{rounds+=1;let initial=reached.len();for choice in &inventory{if c.load(Ordering::Acquire){return Err("E_CANCELLED: original source role dependency reachability".into());}
  let fields=root_input(&choice.owned.port.signature["inputProjection"]["shape"]).unwrap();let mut domains=Vec::<(String,Vec<Origin>)>::new();for(name,want)in fields{if b.spend(1,1).is_err(){pending=json!({"sourceNode":choice.node,"actualOriginalSourceRoleRepresentationWorkPending":true});break 'rounds;}let mut values=Vec::new();if fit.iter().all(|r|r.input.get(name).is_some_and(|v|source_projection::matches_value_shape(want,v).unwrap_or(false))){values.push(Origin::Public(name.clone()));}
   for(prior,path,ty)in index.get(&normalize_role(name)).into_iter().flatten(){if b.spend(1,1).is_err(){pending=json!({"sourceNode":choice.node,"actualOriginalSourceRoleProjectionWorkPending":true});break 'rounds;}if prior.node==choice.node||prior.lineage.contains_key(&choice.node)||!relation_possible(nodes,prior.node,choice.node,&edges)||!fits(ty,want){continue;}values.push(Origin::Source{witness:prior.clone(),path:path.clone(),shape:ty.clone()});}
   domains.push((name.clone(),values));
  }
  if domains.iter().any(|(_,v)|v.is_empty()){continue;}
  let mut indices=vec![0usize;domains.len()];loop{if c.load(Ordering::Acquire){return Err("E_CANCELLED: original source role dependency assignment".into());}if b.spend(1,1).is_err(){pending=json!({"sourceNode":choice.node,"actualOriginalSourceRoleCombinationPending":indices});break 'rounds;}
   let bindings=domains.iter().enumerate().map(|(i,(key,values))|(key.clone(),values[indices[i]].clone())).collect::<BTreeMap<_,_>>();let mut lineage=BTreeMap::new();let compatible=bindings.values().all(|v|match v{Origin::Public(_)=>true,Origin::Source{witness,..}=>insert_lineage(&mut lineage,&witness.lineage)});
   if compatible&&!lineage.contains_key(&choice.node){let plan=digest("control.requirement.original-source-dependency-chain",&json!({"originalObjectiveSha256":hash(objective),"sourceNode":choice.node,"originalSourceRoot":choice.owned.root,"originalSourceProgram":choice.owned.port.program_digest,"actualOriginalDependencyBindings":bindings.iter().map(|(name,o)|(name,origin_report(o))).collect::<BTreeMap<_,_>>(),"lineage":lineage}))?;
    if seen.insert(plan.clone()){match observe(q,objective,root,choice,&bindings,lineage,&plan,fit,b,c){Ok(Some((w,m)))=>{let extent=super::super::super::super::super::resident_bytes(&json!({"actualSourceRole":report(&w),"program":m.program,"source":m.source}))?.saturating_mul(2);if resident.saturating_add(extent)>b.memory_limit()/8{pending=json!({"sourceNode":choice.node,"actualOriginalSourceRoleWitnessMemoryPending":true,"actualSourceRoleBindingPlan":plan});break 'rounds;}resident=resident.saturating_add(extent);let w=Arc::new(w);match register(&w,&mut index,b,c){Ok(())=>{},Err(e)if e.starts_with("E_RESOURCE")=>{pending=json!({"sourceNode":choice.node,"actualOriginalSourceRoleProjectionPending":e});reached.push(w);mechanisms.push((choice.node,m));break 'rounds;},Err(e)=>return Err(e)}reached.push(w);mechanisms.push((choice.node,m));},Ok(None)=>{},Err(e)if e.starts_with("E_RESOURCE")=>{pending=json!({"sourceNode":choice.node,"actualSourceRoleBindingPlan":plan,"actualOriginalSourceRoleExecutionPending":e});break 'rounds;},Err(e)=>return Err(e)}}
   }
   let mut at=0;while at<indices.len(){indices[at]+=1;if indices[at]<domains[at].1.len(){break;}indices[at]=0;at+=1;}if at==indices.len(){break;}
  }
 }
 if reached.len()==initial{break;}}
 let report=json!({"actualOriginalSourceChainReachability":{"actualOriginalSourceCandidateCount":inventory.len(),"actualReachableTypedSourceBindings":reached.iter().map(|w|json!({"sourceNode":w.node,"sourceIdentity":w.identity,"actualOriginalSourceDeclaration":w.entry,"actualSourceDependencyAssignments":w.lineage,"actualDirectSourceBindingPlan":w.chain_plan["actualOriginalTypedInputBindings"]})).collect::<Vec<_>>(),"actualMultiHopSourceBindingCount":reached.iter().filter(|w|w.lineage.len()>2).count(),"actualSourceAssignmentsExamined":seen.len(),"actualSourceDependencyRounds":rounds,"actualSearchPending":pending,"actualSourceChainSearchComplete":pending.is_null(),"actualSourceExpectedPublicOutputsUsed":false,"actualIndependentOriginalWholeObjectiveFulfillmentEstablished":false}});
 drop(index);Ok((reached.into_iter().map(|w|Arc::try_unwrap(w).unwrap_or_else(|w|(*w).clone())).collect(),mechanisms,report))
}
