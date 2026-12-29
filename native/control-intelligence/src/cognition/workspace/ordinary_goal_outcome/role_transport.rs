//! An ordinary failure can seed a fresh engineering objective whose source
//! names are wholly different. Construct the hypothesis from the exact live
//! dependency closure and original typed ports, not independent outcome
//! values or a learnt synonym list. No ambiguous role matching is silently
//! chosen, and this is only an owner-reviewable computational hypothesis.
use super::*;

#[derive(Clone)]
struct Role {
    name:String,
    shape:Value,
    cap:String,
    port:String,
    node:String,
    binding:Value,
}
fn canonical(name:&str)->String{name.chars().filter(|c|c.is_alphanumeric()).flat_map(char::to_lowercase).collect()}
fn complete(shape:&Value)->bool{
 if shape["optional"]==true||shape["kind"]=="unobserved"{return false;}
 match shape["kind"].as_str(){
  Some("record")=>shape["fields"].as_object().is_some_and(|o|!o.is_empty()&&o.values().all(complete)),
  Some("array")=>complete(&shape["item"]),
  Some("union")=>shape["variants"].as_array().is_some_and(|a|!a.is_empty()&&a.iter().all(complete)),
  Some("integer"|"number"|"boolean"|"string"|"null")=>true,
  _=>false,
 }
}
fn equivalent(a:&Value,b:&Value)->bool{complete(a)&&complete(b)&&native_skill::compatible(a,b)&&native_skill::compatible(b,a)}
fn old_roles(e:&Value)->Option<Vec<Role>>{
 let recipe=&e["actualOrdinaryProcedureRecipe"]["body"];let nodes=recipe["nodes"].as_array()?;
 let mut seen=BTreeSet::new();let mut out=Vec::new();
 for r in e["actualOriginalTypedExternalInputRoles"].as_array()?{
  let name=r["logicalRole"].as_str()?.to_owned();if canonical(&name).is_empty()||!seen.insert(canonical(&name)){return None;}
  let node=r["originalNativeNode"].as_str()?.to_owned();let cap=nodes.iter().find(|n|n["id"]==node)?["capsuleDigest"].as_str()?.to_owned();
  let port=r["originalNativeInputPath"].as_str()?.to_owned();
  if cap.is_empty()||port.is_empty(){return None;}
  out.push(Role{name,shape:r["actualOriginalInputShape"].clone(),cap,port,node,binding:Value::Null});
 }
 if out.is_empty(){None}else{Some(out)}
}
fn current_roles(body:&Value,target:&Value)->Option<Vec<Role>>{
 let nodes=body["nodes"].as_array()?;let selected=target["node"].as_str()?;
 let mut relevant=BTreeSet::new();let mut pending=vec![selected.to_owned()];
 while let Some(node)=pending.pop(){
  if !relevant.insert(node.clone()){continue;}
  let n=nodes.iter().find(|n|n["id"]==node)?;
  for l in body["links"].as_array()?.iter().filter(|l|l["toNode"]==node){pending.push(l["fromNode"].as_str()?.to_owned());}
  for after in n["after"].as_array().into_iter().flatten(){pending.push(after.as_str()?.to_owned());}
 }
 if body["missingEvidence"].as_array().into_iter().flatten().any(|r|r["node"].as_str().is_some_and(|id|relevant.contains(id))){return None;}
 let mut seen=BTreeSet::new();let mut out=Vec::new();
 for b in body["inputBindings"].as_array()?.iter().filter(|b|b["node"].as_str().is_some_and(|id|relevant.contains(id))){
  let node=b["node"].as_str()?.to_owned();let n=nodes.iter().find(|n|n["id"]==node)?;
  let cap=n["capabilityDigest"].as_str()?.to_owned();let port=b["inputPath"].as_str()?.to_owned();
  let bound=n["inputs"].pointer(&port)?;
  let (name,binding)=if b["kind"]=="exact-observed-source-field"{
   let source=&b["source"];let ptr=source["originalPointer"].as_str().filter(|p|!p.is_empty()).unwrap_or(&port);
   if source["observedValueSha256"]!=sha(bound)||source["exactSourceBytesVerified"]!=true{return None;}
   let name=leaf(ptr);
   (name,json!({"kind":"exact-observed-source-field","sourceId":source["sourceId"],"sourceSha256":source["sourceSha256"],"sourceScopeDigest":source["sourceScopeDigest"],"actualOriginalPointer":source["originalPointer"],"actualOriginalInputDigest":source["observedValueSha256"]}))
  }else if b["kind"]=="explicit-owner-input"&&b["valueSha256"]==sha(bound){
   (leaf(b["inputKey"].as_str().unwrap_or(&port)),json!({"kind":"explicit-owner-input","actualOwnerRole":b["inputKey"],"actualOriginalInputDigest":b["valueSha256"]}))
  }else{return None;};
  if canonical(&name).is_empty()||!seen.insert(canonical(&name)){return None;}
  out.push(Role{name,shape:native_skill::shape(&[bound]).ok()?,cap,port,node,binding});
 }
 if out.is_empty(){None}else{Some(out)}
}
/// Find a complete matching, then exclude every chosen edge in turn.
/// Another complete matching means that the role interpretation is not
/// unique. This is polynomial and avoids enumerating factorial alternatives.
fn matching(edges:&[Vec<usize>],size:usize,banned:Option<(usize,usize)>)->Option<Vec<usize>>{
 fn augment(i:usize,edges:&[Vec<usize>],owners:&mut[Option<usize>],seen:&mut[bool],banned:Option<(usize,usize)>)->bool{
  for &j in &edges[i]{if banned==Some((i,j))||seen[j]{continue;}seen[j]=true;
   let before=owners[j];if before.is_none_or(|old|augment(old,edges,owners,seen,banned)){owners[j]=Some(i);return true;}
  }false
 }
 let mut owners=vec![None;size];
 for i in 0..edges.len(){if !augment(i,edges,&mut owners,&mut vec![false;size],banned){return None;}}
 let mut out=vec![usize::MAX;edges.len()];for(j,i)in owners.into_iter().enumerate(){if let Some(i)=i{out[i]=j;}}
 out.iter().all(|i|*i!=usize::MAX).then_some(out)
}
pub(super) fn propose(e:&Value,body:&Value,old_output:&str,old_shape:&Value)->Option<Value>{
 let old=old_roles(e)?;let target=&body["selectedGoal"];let new=current_roles(body,target)?;
 if old.len()!=new.len()||old_output.is_empty()||!equivalent(old_shape,&target["shape"]){return None;}
 let output_path=target["outputPath"].as_str()?;let current_output=leaf(output_path);
 if canonical(&current_output).is_empty()||new.iter().any(|r|named(&r.name,&current_output)){return None;}
 // Exact live capsule/port is strongest. A label match is next; otherwise
 // a complete compatible structural role match is only a hypothesis. If
 // labels or capsules conflict with the global bijection, no role is forced.
 let mut edges=Vec::new();for a in &old{
  let mut options=new.iter().enumerate().filter(|(_,b)|equivalent(&a.shape,&b.shape)).map(|(j,b)|{
   let rank=if a.cap==b.cap&&a.port==b.port{2}else if named(&a.name,&b.name){1}else{0};
   (j,rank)
  }).collect::<Vec<_>>();let rank=options.iter().map(|(_,r)|*r).max()?;
  options.retain(|(_,r)|*r==rank);edges.push(options.into_iter().map(|(j,_)|j).collect());
 }
 let map=matching(&edges,new.len(),None)?;
 if map.iter().enumerate().any(|(i,j)|matching(&edges,new.len(),Some((i,*j))).is_some()){return None;}
 let rows=old.iter().enumerate().map(|(i,a)|{let b=&new[map[i]];json!({"priorRole":a.name,"currentRole":b.name,"priorExactCapsuleDigest":a.cap,"priorExactNativePort":a.port,"currentExactCapsuleDigest":b.cap,"currentExactNativeNode":b.node,"currentExactNativePort":b.port,"priorOriginalShape":a.shape,"currentOriginalShape":b.shape,"actualCurrentBinding":b.binding,"actualReason":if a.cap==b.cap&&a.port==b.port{"same-live-native-port"}else if named(&a.name,&b.name){"exact-semantic-label-and-complete-type"}else{"unique-complete-typed-role-hypothesis"}})}).collect::<Vec<_>>();
 let recipe=&e["actualOrdinaryProcedureRecipe"];let transport=json!({"schema":"asterion.control.ordinary-error-structural-role-transport/1","priorRecipeDigest":recipe["digest"],"priorOutputRole":old_output,"currentOutputRole":current_output,"currentSelectedNativeNode":target["node"],"currentSelectedNativeOutputPath":output_path,"priorOutputShape":old_shape,"currentOutputShape":target["shape"],"roleCorrespondence":rows,"actualCompleteInjectiveRoleMatchingUnique":true,"actualLabelsAreNotEstablishedSynonyms":true,"actualCurrentObjectiveRoleReviewStillRequired":true,"evaluationOutcomeValuesUsed":false,"actualHistoricalInputValuesTransferred":false,"externalEffectsAuthorized":false});
 Some(json!({"body":transport,"digest":sha(&transport)}))
}
/// Reopen every construction anchor after a partition has actually been
/// chosen. A source-selected live graph may have been formulated earlier;
/// its current bindings cannot double as fresh independent evaluation
/// evidence, nor can a different wrapper over the same upstream body.
pub(super) fn review_partition(v:&Value,q:&Value)->bool{
 if v.is_null(){return true;}
 if names(v).is_none(){return false;}
 let fit=q["fitSourceIds"].as_array().into_iter().flatten().filter_map(Value::as_str).collect::<BTreeSet<_>>();
 let held=q["evaluationSourceIds"].as_array().into_iter().flatten().filter_map(Value::as_str).collect::<BTreeSet<_>>();
 if fit.is_empty()||held.is_empty()||!fit.is_disjoint(&held){return false;}
 let Some(sources)=q["sourceObservations"].as_array()else{return false;};
 let held_content=sources.iter().filter(|r|r["sourceId"].as_str().is_some_and(|id|held.contains(id))).flat_map(pins).collect::<BTreeSet<_>>();
 if held_content.is_empty(){return false;}
 let anchored=v["body"]["actualCurrentOriginalConstructionRoleWitnesses"].as_array().into_iter().flatten().chain(v["body"]["roleCorrespondence"].as_array().into_iter().flatten().filter_map(|row|row["actualCurrentBinding"]["sourceId"].is_string().then_some(&row["actualCurrentBinding"])));
 for anchor in anchored{
  let Some(id)=anchor["sourceId"].as_str()else{return false;};if held.contains(id){return false;}
  let exact=sources.iter().filter(|r|r["sourceId"]==id&&r["sourceSha256"]==anchor["sourceSha256"]&&r["sourceScopeDigest"]==anchor["sourceScopeDigest"]&&r["originalSourceSelected"]==true&&r["externalEffectsAuthorized"]==false).collect::<Vec<_>>();
  let [source]=exact.as_slice()else{return false;};let lineage=pins(source);if lineage.is_empty()||!lineage.is_disjoint(&held_content){return false;}
  if let Some(raw)=source["sourceJson"].as_str(){if hash(raw)!=source["sourceSha256"].as_str().unwrap_or(""){return false;}}else{return false;}
  if anchor["actualSourceIsConstructionOnly"]==true&&(!fit.contains(id)||anchor["actualOriginalIndependentWitnessPins"]!=json!(lineage)){return false;}
 }
 true
}
pub(super) fn names(v:&Value)->Option<(BTreeMap<String,String>,String)>{
 let b=&v["body"];if v["digest"]!=sha(b)||b["schema"]!="asterion.control.ordinary-error-structural-role-transport/1"||b["actualCompleteInjectiveRoleMatchingUnique"]!=true||b["evaluationOutcomeValuesUsed"]!=false||b["externalEffectsAuthorized"]!=false{return None;}
 let mut map=BTreeMap::new();let mut current=BTreeSet::new();for r in b["roleCorrespondence"].as_array()?{
  let a=r["priorRole"].as_str()?.to_owned();let c=r["currentRole"].as_str()?.to_owned();if map.insert(a,c.clone()).is_some()||!current.insert(c){return None;}
 }
 if map.is_empty(){return None;}Some((map,b["currentOutputRole"].as_str()?.to_owned()))
}

/// Discover an executable role hypothesis even when the new objective has
/// no available producer at all. The original source-derived gap names the
/// desired outcome. Only explicitly selected fresh construction sources can
/// describe its input interface. Holdout fields and labels are not consulted.
pub(super) fn propose_from_gap(e:&Value,goal:&Value,q:&Value,old_output:&str,old_shape:&Value,old_roots:&BTreeSet<String>,old_content:&BTreeSet<String>)->Option<Value>{
 let old=old_roles(e)?;let b=&goal["body"];
 if b["selectedGoal"]["node"].is_string(){return None;}
 let gaps=crate::cognition::experience_kernel::acquisition_gap_choices(goal);
 let [gap]=gaps.as_slice()else{return None;};
 let current_output=gap["unfulfilledObjectiveRole"]["actualPredicateSymbol"].as_str()?;
 if canonical(current_output).is_empty()||!equivalent(old_shape,&gap["requiredOutputShape"]){return None;}
 let fit=q["fitSourceIds"].as_array()?.iter().filter_map(Value::as_str).collect::<BTreeSet<_>>();
 let held=q["evaluationSourceIds"].as_array()?.iter().filter_map(Value::as_str).collect::<BTreeSet<_>>();
 if fit.is_empty()||held.is_empty()||!fit.is_disjoint(&held){return None;}
 let held_content=q["sourceObservations"].as_array()?.iter().filter(|r|r["sourceId"].as_str().is_some_and(|id|held.contains(id))).flat_map(pins).collect::<BTreeSet<_>>();
 let mut work=q["grant"]["steps"].as_u64().or_else(||q["grant"]["work"].as_u64()).unwrap_or(10000);
 let mut hypotheses=BTreeMap::<String,(Vec<Value>,Vec<Value>)>::new();
 for source in q["sourceObservations"].as_array()?.iter(){
  let root=source["sourceId"].as_str()?;if !fit.contains(root)||old_roots.contains(root)||source["originalSourceSelected"]!=true||source["providerReportedOnly"]==true||source["originalSourceOperatorOnly"]==true||source["externalEffectsAuthorized"]!=false{continue;}
  let lineage=pins(source);if lineage.is_empty()||!lineage.is_disjoint(old_content)||!lineage.is_disjoint(&held_content){continue;}
  let raw=source["sourceJson"].as_str()?;if hash(raw)!=source["sourceSha256"].as_str()?{return None;}
  let doc:Value=serde_json::from_str(raw).ok()?;let mut pending=vec![(String::new(),&doc)];
  while let Some((path,node))=pending.pop(){
   if work==0{return None;}work-=1;
   if let Some(record)=node.as_object(){
    if selected_pointer(source,&path)&&record.len()==old.len()+1&&record.keys().filter(|k|named(k,current_output)).count()==1{
     // The original output role is known from the goal's unfulfilled
     // obligation. Do not inspect even its fit value to choose a mapping.
     let mut names=BTreeSet::new();let mut new=Vec::new();
     for(name,value)in record.iter().filter(|(name,_)|!named(name,current_output)){
      let pointer=format!("{path}/{}",esc(name));if !selected_pointer(source,&pointer)||canonical(name).is_empty()||!names.insert(canonical(name)){new.clear();break;}
      new.push((name.clone(),native_skill::shape(&[value]).ok()?,pointer));
     }
     if new.len()==old.len()&&record.keys().filter(|name|named(name,current_output)).all(|name|selected_pointer(source,&format!("{path}/{}",esc(name)))){
      let mut edges=Vec::new();for a in &old{
       let mut opts=new.iter().enumerate().filter(|(_,(_,shape,_))|equivalent(&a.shape,shape)).map(|(i,(name,_,_))|(i,usize::from(named(&a.name,name)))).collect::<Vec<_>>();
       let Some(rank)=opts.iter().map(|(_,r)|*r).max()else{edges.clear();break;};opts.retain(|(_,r)|*r==rank);edges.push(opts.into_iter().map(|(i,_)|i).collect());
      }
      if edges.len()==old.len(){if let Some(map)=matching(&edges,new.len(),None){
       // An ambiguous fit record cannot establish a unique meaning from
       // the mere existence of multiple equally typed columns.
       if map.iter().enumerate().any(|(i,j)|matching(&edges,new.len(),Some((i,*j))).is_some()){return None;}
       let roles=old.iter().enumerate().map(|(i,a)|{let(name,shape,_)=&new[map[i]];json!({"priorRole":a.name,"currentRole":name,"priorExactCapsuleDigest":a.cap,"priorExactNativePort":a.port,"priorOriginalShape":a.shape,"currentOriginalShape":shape,"actualReason":if named(&a.name,name){"exact-semantic-label-and-complete-type"}else{"unique-complete-typed-construction-role-hypothesis"}})}).collect::<Vec<_>>();
       let signature=sha(&json!(roles));
       let witness=json!({"sourceId":root,"sourceSha256":source["sourceSha256"],"sourceScopeDigest":source["sourceScopeDigest"],"actualOriginalRecordPointer":path,"actualCurrentRolePointers":new.iter().map(|(name,_,p)|json!([name,p])).collect::<Vec<_>>(),"actualOriginalIndependentWitnessPins":lineage,"actualSourceIsConstructionOnly":true});
       let (_,witnesses)=hypotheses.entry(signature).or_insert((roles,Vec::new()));
       if !witnesses.iter().any(|v|v["sourceId"]==root){witnesses.push(witness);}
      }}
     }
    }
    for (name,value)in record{if value.is_array()||value.is_object(){pending.push((format!("{path}/{}",esc(name)),value));}}
   }else if let Some(array)=node.as_array(){for(i,value)in array.iter().enumerate(){if value.is_array()||value.is_object(){pending.push((format!("{path}/{i}"),value));}}}
  }
 }
 if hypotheses.len()!=1{return None;}let (_, (roles,mut witnesses))=hypotheses.into_iter().next()?;witnesses.sort_by_key(Value::to_string);
 let transport=json!({"schema":"asterion.control.ordinary-error-structural-role-transport/1","priorRecipeDigest":e["actualOrdinaryProcedureRecipe"]["digest"],"priorOutputRole":old_output,"currentOutputRole":current_output,"currentOriginalUnfulfilledGoalRole":gap["unfulfilledObjectiveRole"],"currentOriginalCausalGapBasisDigest":sha(gap),"actualCurrentOriginalConstructionRoleWitnesses":witnesses,"priorOutputShape":old_shape,"currentOutputShape":gap["requiredOutputShape"],"roleCorrespondence":roles,"actualCompleteInjectiveRoleMatchingUnique":true,"actualLabelsAreNotEstablishedSynonyms":true,"actualCurrentObjectiveRoleReviewStillRequired":true,"actualNoCurrentNativeProducerEstablished":true,"evaluationOutcomeValuesUsed":false,"actualHistoricalInputValuesTransferred":false,"externalEffectsAuthorized":false});
 Some(json!({"body":transport,"digest":sha(&transport)}))
}
