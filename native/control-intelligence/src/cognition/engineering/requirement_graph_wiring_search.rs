//! Joint typed source wiring is an architecture problem, not an ordered
//! winner-takes-all role lookup. Preserve exact structural and acquired
//! source alternatives, then build complete acyclic callable graphs before
//! comparing the independently supplied whole objective development rows.
use super::*;

#[derive(Clone,Default)]pub(super) struct Wiring{pub(super) arguments:BTreeMap<(usize,String),Binding>,pub(super) outputs:BTreeMap<String,(usize,String)>}
impl Wiring{pub(super) fn report(&self)->Value{json!({"actualAmbiguousInputWiringChoices":self.arguments.iter().map(|((stage,formal),b)|json!({"stage":stage,"formal":formal,"binding":binding_report(b)})).collect::<Vec<_>>(),"actualAmbiguousPublicOutputWiringChoices":self.outputs})}}
#[derive(Clone)]enum Slot{Input(usize,String,Vec<Binding>),Output(String,Vec<(usize,String)>)}
fn dependencies(b:&Binding)->BTreeSet<usize>{match b{Binding::Public(_)=>BTreeSet::new(),Binding::Adapted(plan)=>{let mut out=BTreeSet::new();structural_adapter::dependencies(plan,&mut out);out},Binding::Invented{dependencies,..}=>dependencies.clone()}}
fn cycle(edges:&BTreeMap<usize,BTreeSet<usize>>)->bool{let mut todo=edges.clone();while !todo.is_empty(){let keys=todo.iter().filter(|(_,r)|r.iter().all(|i|!todo.contains_key(i))).map(|(i,_)|*i).collect::<Vec<_>>();if keys.is_empty(){return true;}for i in keys{todo.remove(&i);}}false}
fn binding_options(i:usize,name:&str,shape:&Value,nodes:&[Node],selected:&Selection,relations:&BTreeSet<(u64,u64)>,learned:&BTreeMap<(usize,usize,String),Value>,joint:&joint_observed::JointAdapters,public:Option<&Value>,source_order:bool,b:&mut Budget,c:&AtomicBool)->Result<Vec<Binding>,String>{
 let m=selected.choices[i].as_ref().ok_or("E_SCOPE: original graph wiring source component")?;
 let available=selected.choices.iter().enumerate().filter(|(j,_)|*j!=i&&(!source_order||*j<i)&&relation_possible(nodes,*j,i,relations)).filter_map(|(j,m)|m.as_ref().map(|m|(j,&m.output))).collect::<Vec<_>>();
 let resolution=structural_adapter::resolve(&available,name,shape);
 let mut options=match resolution{structural_adapter::Resolution::Unique(p)=>vec![Binding::Adapted(p)],structural_adapter::Resolution::Ambiguous(_)=>structural_adapter::alternatives(&available,name,shape,b,c)?.into_iter().map(Binding::Adapted).collect::<Vec<_>>(),structural_adapter::Resolution::None=>vec![]};
 for (j,_) in &available{let Some(prior)=selected.choices[*j].as_ref()else{continue;};if let Some(row)=learned.get(&(*j,i,name.to_owned())).filter(|row|row["actualOriginalProducerIndex"]==json!(j)&&row["actualOriginalConsumerIndex"]==json!(i)&&row["actualOriginalProducerSource"].as_str()==Some(prior.identity.as_str())&&row["actualOriginalConsumerSource"].as_str()==Some(m.identity.as_str())){options.push(Binding::Invented{expression:row["actualInventedRepresentationExpression"].clone(),dependencies:BTreeSet::from([*j]),source:row.clone()});}}
 let available_ids=available.iter().map(|(j,_)|*j).collect::<BTreeSet<_>>();for adapter in joint.get(&(i,name.to_owned())).into_iter().flatten().filter(|a|a.dependencies.is_subset(&available_ids)){options.push(Binding::Invented{expression:adapter.expression.clone(),dependencies:adapter.dependencies.clone(),source:adapter.evidence.clone()});}
 if let Some(public)=public{options.extend(public_role_projection::options(public,&available,selected,i,name,shape,b,c)?);}
 let mut seen=BTreeSet::new();options.retain(|p|seen.insert(binding_expr(p).to_string()));Ok(options)
}
/// A public observed role may be the named member of a nested component
/// result; declaration names, exact JSON-pointer paths and total type
/// implication are required. No optional, positional, guessed or unrelated
/// scalar projection is admitted. Every occurrence remains distinct.
pub(super) fn output_options(selected:&Selection,name:&str,shape:&Value)->Vec<(usize,String)>{
 use control_source_compiler::value_projection::{guaranteed_fields,implies};
 let mut candidates=vec![];
 for(i,m)in selected.choices.iter().enumerate(){let Some(m)=m else{continue;};
  let mut frontier=vec![(String::new(),m.output.clone())];
  while let Some((path,current))=frontier.pop(){let Ok(fields)=guaranteed_fields(&current)else{continue;};
   for(k,t)in fields{let p=format!("{path}/{}",esc(&k));if k==name&&implies(&t,shape).unwrap_or(false){candidates.push((i,p.clone()));}frontier.push((p,t));}
  }
 }
 candidates.sort_by_key(|(i,path)|(path.matches('/').count(),*i,path.clone()));candidates.dedup();candidates
}
/// Only exact admissible role evidence enters this inventory. Existing
/// explicit input pins are exclusive. Observed public roles and independently
/// grounded intermediate roles may compete only within their original scope.
pub(super) fn discover(nodes:&[Node],selected:&Selection,relations:&BTreeSet<(u64,u64)>,learned:&BTreeMap<(usize,usize,String),Value>,joint:&joint_observed::JointAdapters,fit:&[super::super::super::repository_system_invention::Example],anchored:bool,source_order:bool,b:&mut Budget,c:&AtomicBool)->Result<(Vec<Wiring>,Value),String>{
 let mut slots=vec![];let mut fixed_arguments=Wiring::default();let mut fixed=BTreeMap::<usize,BTreeSet<usize>>::new();let public=if anchored{project_evidence::public_shape(fit,false)}else{None};for(i,m)in selected.choices.iter().enumerate(){let Some(m)=m else{continue;};fixed.entry(i).or_default();for(name,shape)in root_input(&m.input).ok_or("E_SCOPE: original typed graph wiring formal inventory")?{if c.load(Ordering::Acquire){return Err("E_CANCELLED: source graph wiring inventory".into());}b.spend(1,1)?;
   if m.source["actualPinnedOriginalPublicInputRoles"].get(name).is_some()||m.source["actualPinnedObjectiveSourceRolePublicInputs"].get(name).is_some(){continue;}
   if let Some((j,_,_))=source_role_closure_invention::pinned_binding(nodes,selected,relations,i,name,shape,source_order)?{fixed.entry(i).or_default().insert(j);continue;}
   let mut options=binding_options(i,name,shape,nodes,selected,relations,learned,joint,public.as_ref(),source_order,b,c)?;
   // Presence of a same-named public field is evidence of interface
   // availability, not evidence that every consumer reads it directly.
   // Explicit owner/pin evidence above remains exclusive.
   if anchored&&project_evidence::public_input(fit,name,shape)&&!options.iter().any(|b|matches!(b,Binding::Public(key)if key==name)){options.insert(0,Binding::Public(name.clone()));}
   if options.len()==1{fixed.entry(i).or_default().extend(dependencies(&options[0]));if matches!(&options[0],Binding::Invented{source,..}if source.get("actualMixedPublicStructuralAdapterDigest").is_some()){fixed_arguments.arguments.insert((i,name.clone()),options[0].clone());}}else if options.len()>1{slots.push(Slot::Input(i,name.clone(),options));}
 }}
 if anchored{if let Some(expected)=project_evidence::public_shape(fit,true){for(k,t)in expected["fields"].as_object().into_iter().flatten(){let possible=output_options(selected,k,t);if possible.len()>1{slots.push(Slot::Output(k.clone(),possible));}}}}
 if slots.is_empty(){let viable=!fixed_arguments.arguments.is_empty()&&!cycle(&fixed);let candidates=if viable{vec![fixed_arguments]}else{vec![]};return Ok((candidates,json!({"actualJointWiringAlternatives":usize::from(viable),"actualAmbiguousWiringSlots":0,"actualExactUnambiguousMixedStructuralBindings":viable,"actualJointWiringSearchComplete":true})));}
 slots.sort_by_key(|s|match s{Slot::Input(_,_,rows)=>rows.len(),Slot::Output(_,rows)=>rows.len()});
 let inventory=slots.iter().map(|s|match s{Slot::Input(i,k,rows)=>json!({"consumerStage":i,"formal":k,"actualAlternatives":rows.iter().map(binding_report).collect::<Vec<_>>()}),Slot::Output(k,rows)=>json!({"publicOutput":k,"actualOriginalTypedProducers":rows})}).collect::<Vec<_>>();b.memory(&json!(inventory))?;
 if cycle(&fixed){return Ok((vec![],json!({"actualJointWiringAlternatives":0,"actualAmbiguousWiringSlots":inventory,"actualFixedSourceDependencyCycle":true,"actualJointWiringSearchComplete":true})));}
 // Compact indices rather than cloned code in the frontier. Each expanded
 // row adds one whole binding and prunes a proven dependency cycle early.
 let mut frontier=vec![(Vec::<usize>::new(),fixed)];let mut candidates=vec![];let mut considered=0u64;let mut pruned=0u64;let mut retained_bytes=0u64;let mut complete=true;let mut pending_reason=None;
 while let Some((choices,edges))=frontier.pop(){
  if c.load(Ordering::Acquire){return Err("E_CANCELLED: source graph joint wiring search".into());}
  if b.remaining_steps()==0||b.remaining_primitive()==0{frontier.push((choices,edges));complete=false;pending_reason=Some("native wiring work grant exhausted");break;}
  b.spend(1,1)?;considered=considered.saturating_add(1);
  if choices.len()==slots.len(){
   let mut wiring=fixed_arguments.clone();for(i,k)in choices.iter().copied().enumerate(){match &slots[i]{Slot::Input(stage,formal,options)=>{wiring.arguments.insert((*stage,formal.clone()),options[k].clone());},Slot::Output(name,options)=>{wiring.outputs.insert(name.clone(),options[k].clone());}}}
   let bytes=(wiring.report().to_string().len()as u64).saturating_mul(4).saturating_add(256);
   if retained_bytes.saturating_add(bytes)>b.memory_limit()/8{frontier.push((choices,edges));complete=false;pending_reason=Some("complete source candidate resident memory exhausted");break;}
   retained_bytes=retained_bytes.saturating_add(bytes);candidates.push(wiring);continue;
  }
  let slot=&slots[choices.len()];let extent=match slot{Slot::Input(_,_,rows)=>rows.len(),Slot::Output(_,rows)=>rows.len()};let work=(extent as u64).saturating_mul(selected.choices.len()as u64);
  if extent as u64>b.remaining_steps()||work>b.remaining_primitive(){frontier.push((choices,edges));complete=false;pending_reason=Some("source wiring expansion requires renewed grant");break;}b.spend(extent as u64,work)?;
  let estimated=(frontier.len().saturating_add(extent)as u64).saturating_mul((slots.len()as u64).saturating_mul(16).saturating_add((selected.choices.len()as u64).saturating_pow(2).saturating_mul(16)).saturating_add(256));
  if estimated.saturating_add(retained_bytes)>b.memory_limit()/4{frontier.push((choices,edges));complete=false;pending_reason=Some("source wiring expansion requires renewed memory");break;}
  for option in (0..extent).rev(){let mut next_edges=edges.clone();if let Slot::Input(stage,_,rows)=slot{next_edges.entry(*stage).or_default().extend(dependencies(&rows[option]));if cycle(&next_edges){pruned=pruned.saturating_add(1);continue;}}let mut next=choices.clone();next.push(option);frontier.push((next,next_edges));}
 }
 let report=json!({"actualAmbiguousWiringSlots":inventory,"actualExpandedTypedDependencyWiringStates":considered,"actualProvenCyclicPartialWiringStatesPruned":pruned,"actualJointWiringAlternatives":candidates.len(),"actualJointWiringSearchComplete":complete,"actualRemainingSourceWiringFrontierCount":frontier.len(),"actualSourceWiringSearchDeferredReason":pending_reason,"actualWholeOriginalObjectiveDevelopmentRowsUsedOnlyToAnchorPublicRoles":true,"actualIndependentAuthoredEvaluationEstablished":false});b.memory(&report)?;Ok((candidates,report))
}
