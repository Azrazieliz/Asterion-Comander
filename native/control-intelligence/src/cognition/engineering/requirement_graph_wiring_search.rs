//! Joint typed source wiring is an architecture problem, not an ordered
//! winner-takes-all role lookup. Preserve exact structural and acquired
//! source alternatives, then build complete acyclic callable graphs before
//! comparing the independently supplied whole objective development rows.
use super::*;

#[derive(Clone,Default)]pub(super) struct Wiring{pub(super) arguments:BTreeMap<(usize,String),Binding>,pub(super) outputs:BTreeMap<String,usize>}
impl Wiring{pub(super) fn report(&self)->Value{json!({"actualAmbiguousInputWiringChoices":self.arguments.iter().map(|((stage,formal),b)|json!({"stage":stage,"formal":formal,"binding":binding_report(b)})).collect::<Vec<_>>(),"actualAmbiguousPublicOutputWiringChoices":self.outputs})}}
#[derive(Clone)]enum Slot{Input(usize,String,Vec<Binding>),Output(String,Vec<usize>)}
fn dependencies(b:&Binding)->BTreeSet<usize>{match b{Binding::Public(_)=>BTreeSet::new(),Binding::Adapted(plan)=>{let mut out=BTreeSet::new();structural_adapter::dependencies(plan,&mut out);out},Binding::Invented{dependencies,..}=>dependencies.clone()}}
fn cycle(edges:&BTreeMap<usize,BTreeSet<usize>>)->bool{let mut todo=edges.clone();while !todo.is_empty(){let keys=todo.iter().filter(|(_,r)|r.iter().all(|i|!todo.contains_key(i))).map(|(i,_)|*i).collect::<Vec<_>>();if keys.is_empty(){return true;}for i in keys{todo.remove(&i);}}false}
fn binding_options(i:usize,name:&str,shape:&Value,nodes:&[Node],selected:&Selection,relations:&BTreeSet<(u64,u64)>,learned:&BTreeMap<(String,String,String),Value>,joint:&joint_observed::JointAdapters,source_order:bool,b:&mut Budget,c:&AtomicBool)->Result<Vec<Binding>,String>{
 let m=selected.choices[i].as_ref().ok_or("E_SCOPE: original graph wiring source component")?;
 let available=selected.choices.iter().enumerate().filter(|(j,_)|*j!=i&&(!source_order||*j<i)&&relation_possible(nodes,*j,i,relations)).filter_map(|(j,m)|m.as_ref().map(|m|(j,&m.output))).collect::<Vec<_>>();
 let resolution=structural_adapter::resolve(&available,name,shape);if let structural_adapter::Resolution::Unique(p)=resolution{return Ok(vec![Binding::Adapted(p)]);}
 let mut options=if matches!(resolution,structural_adapter::Resolution::Ambiguous(_)){structural_adapter::alternatives(&available,name,shape,b,c)?.into_iter().map(Binding::Adapted).collect::<Vec<_>>()}else{vec![]};
 for (j,_) in &available{let Some(prior)=selected.choices[*j].as_ref()else{continue;};if let Some(row)=learned.get(&(prior.identity.clone(),m.identity.clone(),name.to_owned())).filter(|row|row["actualOriginalProducerIndex"]==json!(j)){options.push(Binding::Invented{expression:row["actualInventedRepresentationExpression"].clone(),dependencies:BTreeSet::from([*j]),source:row.clone()});}}
 let available_ids=available.iter().map(|(j,_)|*j).collect::<BTreeSet<_>>();for adapter in joint.get(&(i,name.to_owned())).into_iter().flatten().filter(|a|a.dependencies.is_subset(&available_ids)){options.push(Binding::Invented{expression:adapter.expression.clone(),dependencies:adapter.dependencies.clone(),source:adapter.evidence.clone()});}
 let mut seen=BTreeSet::new();options.retain(|p|seen.insert(binding_report(p).to_string()));Ok(options)
}
/// Only exact admissible role evidence enters this inventory. Existing
/// explicit input pins and actual public interface observations are not
/// alternatives that may be silently overwritten by an intermediate role.
pub(super) fn discover(nodes:&[Node],selected:&Selection,relations:&BTreeSet<(u64,u64)>,learned:&BTreeMap<(String,String,String),Value>,joint:&joint_observed::JointAdapters,fit:&[super::super::super::repository_system_invention::Example],anchored:bool,source_order:bool,b:&mut Budget,c:&AtomicBool)->Result<(Vec<Wiring>,Value),String>{
 let mut slots=vec![];let mut fixed=BTreeMap::<usize,BTreeSet<usize>>::new();for(i,m)in selected.choices.iter().enumerate(){let Some(m)=m else{continue;};fixed.entry(i).or_default();for(name,shape)in root_input(&m.input).ok_or("E_SCOPE: original typed graph wiring formal inventory")?{if c.load(Ordering::Acquire){return Err("E_CANCELLED: source graph wiring inventory".into());}b.spend(1,1)?;
   if m.source["actualPinnedOriginalPublicInputRoles"].get(name).is_some()||m.source["actualPinnedObjectiveSourceRolePublicInputs"].get(name).is_some(){continue;}
   if let Some((j,_,_))=source_role_closure_invention::pinned_binding(nodes,selected,relations,i,name,shape,source_order)?{fixed.entry(i).or_default().insert(j);continue;}
   if anchored&&project_evidence::public_input(fit,name,shape){continue;}
   let options=binding_options(i,name,shape,nodes,selected,relations,learned,joint,source_order,b,c)?;
   if options.len()==1{fixed.entry(i).or_default().extend(dependencies(&options[0]));}else if options.len()>1{slots.push(Slot::Input(i,name.clone(),options));}
 }}
 if anchored{if let Some(expected)=project_evidence::public_shape(fit,true){for(k,t)in expected["fields"].as_object().into_iter().flatten(){let possible=selected.choices.iter().enumerate().filter(|(_,m)|m.as_ref().is_some_and(|m|control_source_compiler::value_projection::guaranteed_fields(&m.output).ok().and_then(|f|f.get(k).cloned()).is_some_and(|s|control_source_compiler::value_projection::implies(&s,t).unwrap_or(false)))).map(|(i,_)|i).collect::<Vec<_>>();if possible.len()>1{slots.push(Slot::Output(k.clone(),possible));}}}}
 if slots.is_empty(){return Ok((vec![],json!({"actualJointWiringAlternatives":0,"actualAmbiguousWiringSlots":0,"actualJointWiringSearchComplete":true})));}
 slots.sort_by_key(|s|match s{Slot::Input(_,_,rows)=>rows.len(),Slot::Output(_,rows)=>rows.len()});
 let inventory=slots.iter().map(|s|match s{Slot::Input(i,k,rows)=>json!({"consumerStage":i,"formal":k,"actualAlternatives":rows.iter().map(binding_report).collect::<Vec<_>>()}),Slot::Output(k,rows)=>json!({"publicOutput":k,"actualOriginalTypedProducers":rows})}).collect::<Vec<_>>();b.memory(&json!(inventory))?;
 if cycle(&fixed){return Ok((vec![],json!({"actualJointWiringAlternatives":0,"actualAmbiguousWiringSlots":inventory,"actualFixedSourceDependencyCycle":true,"actualJointWiringSearchComplete":true})));}
 // Compact indices rather than cloned code in the frontier. Each expanded
 // row adds one whole binding and prunes a proven dependency cycle early.
 let mut frontier=vec![(vec![],fixed)];let mut candidates=vec![];let mut considered=0u64;let mut pruned=0u64;let mut retained_bytes=0u64;
 while let Some((choices,edges))=frontier.pop(){if c.load(Ordering::Acquire){return Err("E_CANCELLED: source graph joint wiring search".into());}b.spend(1,1)?;considered=considered.saturating_add(1);
  if choices.len()==slots.len(){let mut wiring=Wiring::default();for(i,k)in choices.iter().copied().enumerate(){match &slots[i]{Slot::Input(stage,formal,options)=>{wiring.arguments.insert((*stage,formal.clone()),options[k].clone());},Slot::Output(name,options)=>{wiring.outputs.insert(name.clone(),options[k]);}}}let bytes=(wiring.report().to_string().len()as u64).saturating_mul(4).saturating_add(256);retained_bytes=retained_bytes.saturating_add(bytes);if retained_bytes>b.memory_limit()/8{return Err("E_RESOURCE: complete joint source wiring alternatives require renewed memory".into());}candidates.push(wiring);continue;}
  let slot=&slots[choices.len()];let extent=match slot{Slot::Input(_,_,rows)=>rows.len(),Slot::Output(_,rows)=>rows.len()};b.spend(extent as u64,(extent as u64).saturating_mul(selected.choices.len()as u64))?;
  for option in (0..extent).rev(){let mut next_edges=edges.clone();if let Slot::Input(stage,_,rows)=slot{next_edges.entry(*stage).or_default().extend(dependencies(&rows[option]));if cycle(&next_edges){pruned=pruned.saturating_add(1);continue;}}let mut next=choices.clone();next.push(option);frontier.push((next,next_edges));}
  let estimated=(frontier.len()as u64).saturating_mul((slots.len()as u64).saturating_mul(16).saturating_add((selected.choices.len()as u64).saturating_pow(2).saturating_mul(16)).saturating_add(256));if estimated.saturating_add(retained_bytes)>b.memory_limit()/4{return Err("E_RESOURCE: source graph joint wiring frontier requires renewed memory".into());}
 }
 let report=json!({"actualAmbiguousWiringSlots":inventory,"actualExpandedTypedDependencyWiringStates":considered,"actualProvenCyclicPartialWiringStatesPruned":pruned,"actualJointWiringAlternatives":candidates.len(),"actualJointWiringSearchComplete":true,"actualWholeOriginalObjectiveDevelopmentRowsNotUsedToInventBindings":true,"actualIndependentAuthoredEvaluationEstablished":false});b.memory(&report)?;Ok((candidates,report))
}
