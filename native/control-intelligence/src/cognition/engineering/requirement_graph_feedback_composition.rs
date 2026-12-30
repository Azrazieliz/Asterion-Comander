//! Automatic invention of interconnected recursive source architecture.
//! A one-shot dataflow DAG cannot implement a genuinely cyclic objective.
//! Discover typed role assignments, condense their actual dependency graph
//! into strongly connected regions, construct explicit feedback state and a
//! synchronous fixed-point algorithm over each recursive region, and lower
//! the result into ordinary independently linked native source procedures.
//! No product family, recurrence equation, or domain-specific solver is
//! selected. Initial values and work boundaries remain explicit.
use super::*;
#[path="requirement_graph_least_fixed_point.rs"] mod least_fixed_point;
type R<T>=Result<T,String>;
type Fit=super::super::super::repository_system_invention::Example;
fn cn(v:Value)->Value{json!({"op":"const","value":v})}
fn var(n:&str)->Value{json!({"op":"var","name":n})}
fn inp(path:&str)->Value{json!({"op":"input","path":path})}
fn get(v:Value,p:&str)->Value{if p.is_empty(){v}else{json!({"op":"get","value":v,"path":p})}}
fn rec(fields:BTreeMap<String,Value>)->Value{json!({"op":"record","fields":fields})}
fn object(fields:BTreeMap<String,Value>)->Value{json!({"kind":"record","fields":fields,"additional":false})}
fn module(i:usize)->String{format!("native_feedback_component_{i}")}
fn stage(i:usize)->String{format!("graph_stage_{i}")}
fn member(i:usize)->String{format!("stage_{i}")}
fn eq(a:Value,z:Value)->Value{json!({"op":"compare","operator":"eq","args":[a,z]})}
fn abort(b:&mut Budget,c:&AtomicBool)->R<()>{if c.load(Ordering::Acquire){Err("E_CANCELLED: native recurrent requirement graph".into())}else{b.spend(1,1)}}

#[derive(Clone)]
struct Control{span:(usize,usize),maximum:Option<u64>,initial_requested:bool,report_status:bool,extremum:Option<bool>}
fn control(objective:&str)->Option<Control>{
 // A typed graph cycle alone does not establish a recurrence. Preserve
 // the exact original fixed-point connective rather than invent a loop.
 let prose=objective.split('{').next().unwrap_or(objective);
 let lower=prose.to_ascii_lowercase();
 let markers=["least fixed point","least fixed-point","greatest fixed point","greatest fixed-point","until stable","until unchanged","until no changes","until no change","until no further changes","fixed point","fixed-point","until convergence","until convergence is reached","until converged","until it converges","until they converge","iterate to convergence"];
 let (mut a,mut z)=markers.iter().filter_map(|s|lower.find(s).map(|p|(p,p+s.len()))).min_by_key(|r|r.0)?;
 // Numeric fixed-point representation is not a request for iterative
 // fixed-point convergence unless the original text establishes it.
 if matches!(&lower[a..z],"fixed point"|"fixed-point")&&["arithmetic","precision","fractional bits","decimal representation"].iter().any(|w|lower.contains(*w))&&!["converg","iterate","until stable","repeat"].iter().any(|w|lower.contains(*w)){return None;}
 let tokens=lower.split(|c:char|!c.is_alphanumeric()).filter(|s|!s.is_empty()).collect::<Vec<_>>();
 let mut bounds=BTreeSet::new();
 for (i,t) in tokens.iter().enumerate(){
  if let Ok(v)=t.parse::<u64>(){
   let unit=tokens.get(i+1).is_some_and(|s|matches!(*s,"iteration"|"iterations"|"round"|"rounds"|"steps"));
   let explicit=i>0&&matches!(tokens[i-1],"maximum"|"max"|"within"|"atmost")||
    i>=2&&matches!((tokens[i-2],tokens[i-1]),("at","most")|("limit","of")|("maximum","of"))||
    i>=3&&tokens[i-3]=="no"&&tokens[i-2]=="more"&&tokens[i-1]=="than";
   if v>0&&unit&&explicit{bounds.insert(v);}
  }
 }
 if bounds.len()>1{return None;}
 let initial_requested=tokens.iter().any(|x|matches!(*x,"initial"|"initially"|"initialize"|"initialise"|"seed"|"seeds"|"starting"|"start"));
 let report_status=lower.contains("convergence status")||lower.contains("convergence flag")||lower.contains("report convergence");
 let mut extrema=BTreeMap::<bool,(usize,usize)>::new();for(phrase,least)in [("least fixed point",true),("least fixed-point",true),("greatest fixed point",false),("greatest fixed-point",false)]{for(i,_)in lower.match_indices(phrase){let prefix=lower[..i].split(|x:char|!x.is_alphanumeric()).filter(|x|!x.is_empty()).rev().take(3).collect::<Vec<_>>();if prefix.iter().any(|w|matches!(*w,"not"|"never"|"no")){return None;}extrema.entry(least).or_insert((i,i+phrase.len()));}}if extrema.len()>1{return None;}let extremum=extrema.first_key_value().map(|(least,span)|{(a,z)=*span;*least});Some(Control{span:(a,z),maximum:bounds.pop_first(),initial_requested,report_status,extremum})
}
/// Reuse original control-scope parsing and finite product synthesis for
/// an ordinary project whose new natural typed equations form a recurrence.
pub(in super::super) fn intrinsic_control(objective:&str)->Option<Value>{let c=control(objective)?;let least=c.extremum?;Some(json!({"actualOriginalExtremalControlSpan":c.span,"actualOriginalLeastFixedPoint":least,"actualOriginalExplicitWorkLimit":c.maximum,"actualOriginalInitialValueRequested":c.initial_requested,"actualOriginalConvergenceStatusRequested":c.report_status}))}
pub(in super::super) fn intrinsic_recurrence(objective:&str,update:&Value,step_pre:&Value,input:&Value,output:&Value,b:&mut Budget,c:&AtomicBool)->R<Option<(Value,Value)>>{let Some(control)=control(objective)else{return Ok(None);};least_fixed_point::intrinsic(&control,update,step_pre,input,output,b,c)}
pub(super) fn requested(objective:&str)->bool{control(objective).is_some()}
pub(in super::super) fn intrinsic_feedback_requested(objective:&str)->bool{control(objective).is_some()}
#[derive(Clone)]
struct FormalOption{binding:Binding,dependencies:BTreeSet<usize>}
#[derive(Clone)]
struct Formal{stage:usize,name:String,shape:Value,alternatives:Vec<FormalOption>}
fn dependencies(binding:&Binding)->BTreeSet<usize>{
 let mut out=BTreeSet::new();
 match binding{Binding::Public(_)=>{},Binding::Adapted(plan)=>structural_adapter::dependencies(plan,&mut out),Binding::Invented{dependencies,..}=>out.extend(dependencies)}
 out
}
fn add_option(options:&mut Vec<FormalOption>,binding:Binding)->R<()>{
 let fingerprint=binding_expr(&binding);
 if !options.iter().any(|r|binding_expr(&r.binding)==fingerprint){
  let dependencies=dependencies(&binding);options.push(FormalOption{binding,dependencies});
 }
 Ok(())
}
/// Discover independently named, source-connected formal roles. Ambiguous
/// producers remain alternatives across the global architecture frontier,
/// never an arbitrary first matching field.
fn formals(nodes:&[Node],selected:&Selection,relations:&BTreeSet<(u64,u64)>,fit:&[Fit],b:&mut Budget,c:&AtomicBool)->R<Vec<Formal>>{
 let mut result=vec![];
 for(i,m)in selected.choices.iter().enumerate(){
  let Some(m)=m.as_ref()else{return Err("E_SCOPE: original feedback requirement lacks an executable source component".into());};
  let fields=root_input(&m.input).ok_or("E_SCOPE: feedback component requires a named original input")?;
  for (name,shape) in fields{
   abort(b,c)?;
   if source_projection::record_field_optional(&m.input,name){return Err("E_SCOPE: original optional feedback parameter semantics unresolved".into());}
   let mut alternatives=vec![];
   if let Some(pin)=m.source["actualPinnedObjectiveSourceRolePublicInputs"].get(name){
    if pin["publicRole"]!=*name||pin["originalDeclaredShape"]!=*shape||pin["actualOriginalSourceRoleHypothesis"]["role"]!=*name||m.source["actualPinnedJointRoleInputOrigins"].get(name).is_some(){return Err("E_INTEGRITY: original feedback public role source pin changed".into());}
    add_option(&mut alternatives,Binding::Public(name.clone()))?;
   }else if let Some((j,expression,source))=source_role_closure_invention::pinned_binding(nodes,selected,relations,i,name,shape,false)?{
    add_option(&mut alternatives,Binding::Invented{expression,dependencies:BTreeSet::from([j]),source})?;
   }else if fit.len()>=3&&project_evidence::public_input(fit,name,shape){
    add_option(&mut alternatives,Binding::Public(name.clone()))?;
   }else{
    // A component may depend on its own previous source output when the
    // original requirement explicitly establishes fixed-point evaluation.
    let available=selected.choices.iter().enumerate().filter(|(j,_)|*j==i||relation_possible(nodes,*j,i,relations)).filter_map(|(j,m)|m.as_ref().map(|m|(j,&m.output))).collect::<Vec<_>>();
    for &(j,output) in &available{
     abort(b,c)?;
     if let structural_adapter::Resolution::Unique(plan)=structural_adapter::resolve(&[(j,output)],name,shape){add_option(&mut alternatives,Binding::Adapted(plan))?;}
    }
    if let structural_adapter::Resolution::Unique(plan)=structural_adapter::resolve(&available,name,shape){add_option(&mut alternatives,Binding::Adapted(plan))?;}
    // For composite records with competing field owners, progressively
    // remove ambiguous owners and recover distinct complete assignments.
    let mut pending=if shape["kind"]=="record"{BTreeSet::from([available.iter().map(|(i,_)|*i).collect::<BTreeSet<_>>()])}else{BTreeSet::new()};
    let mut visited=BTreeSet::new();
    while let Some(set)=pending.pop_first(){
     abort(b,c)?;
     if set.len()<2||!visited.insert(set.clone()){continue;}
     let sources=available.iter().filter(|(j,_)|set.contains(j)).copied().collect::<Vec<_>>();
     match structural_adapter::resolve(&sources,name,shape){
      structural_adapter::Resolution::Unique(plan)=>add_option(&mut alternatives,Binding::Adapted(plan))?,
      structural_adapter::Resolution::None=>{},
      structural_adapter::Resolution::Ambiguous(_)=>{
       for &j in &set{let mut smaller=set.clone();smaller.remove(&j);if smaller.len()>=2&&!visited.contains(&smaller){pending.insert(smaller);}}
       b.memory(&json!({"actualFeedbackBindingPending":pending,"actualFeedbackBindingVisited":visited}))?;
      }
     }
    }
    if alternatives.is_empty(){add_option(&mut alternatives,Binding::Public(name.clone()))?;}
   }
   result.push(Formal{stage:i,name:name.clone(),shape:shape.clone(),alternatives});
  }
 }
 // Choose sparse formal domains first; original source stage identity is
 // recovered through the formal records rather than traversal position.
 result.sort_by_key(|r|(r.alternatives.len(),r.stage,r.name.clone()));Ok(result)
}

#[derive(Clone)]
struct Assignment{arguments:Vec<BTreeMap<String,Binding>>,edges:BTreeMap<usize,BTreeSet<usize>>,public:BTreeMap<String,Value>,choices:Vec<usize>}
fn resolve_assignment(fields:&[Formal],choices:&[usize],count:usize,fit:&[Fit])->R<Assignment>{
 let mut public=if fit.len()>=3{project_evidence::public_shape(fit,false).and_then(|v|v["fields"].as_object().cloned()).unwrap_or_default().into_iter().collect::<BTreeMap<_,_>>()}else{BTreeMap::new()};
 let mut args=vec![BTreeMap::new();count];let mut edges=BTreeMap::new();
 for i in 0..count{edges.insert(i,BTreeSet::new());}
 for (r,choice) in fields.iter().zip(choices){
  let mut binding=r.alternatives[*choice].binding.clone();
  if let Binding::Public(key)=&mut binding{
   if public.get(key).is_some_and(|s|!control_source_compiler::value_projection::implies(s,&r.shape).unwrap_or(false)){
    if fit.len()>=3{return Err("Original observed public role is incompatible with feedback formal".into());}
    *key=format!("component_{}_{}",r.stage,r.name);
   }
   if fit.len()>=3&&!public.contains_key(key){return Err("Original whole-objective observations lack a necessary public feedback input".into());}
   public.entry(key.clone()).or_insert_with(||r.shape.clone());
  }
  edges.entry(r.stage).or_default().extend(r.alternatives[*choice].dependencies.iter().copied());
  args[r.stage].insert(r.name.clone(),binding);
 }
 Ok(Assignment{arguments:args,edges,public,choices:choices.to_vec()})
}

/// Strongly connected components of the *actual* selected source role graph.
/// The condensation graph is acyclic even when interacting native source
/// mechanisms require iterative evaluation. This scales with the original
/// dependency graph rather than a predeclared number of stages.
pub(in super::super) fn components(edges:&BTreeMap<usize,BTreeSet<usize>>,b:&mut Budget,c:&AtomicBool)->R<Vec<Vec<usize>>>{
 let mut visited=BTreeSet::new();let mut finish=vec![];
 for &start in edges.keys(){
  if visited.contains(&start){continue;}
  let mut stack=vec![(start,false)];
  while let Some((i,done))=stack.pop(){abort(b,c)?;
   if done{finish.push(i);continue;}if !visited.insert(i){continue;}
   stack.push((i,true));for &j in edges.get(&i).into_iter().flatten().rev(){if !visited.contains(&j){stack.push((j,false));}}
  }
 }
 let mut reverse=BTreeMap::<usize,BTreeSet<usize>>::new();
 for(&i,parents)in edges{reverse.entry(i).or_default();for &j in parents{reverse.entry(j).or_default().insert(i);}}
 let mut assigned=BTreeSet::new();let mut groups=vec![];
 for &start in finish.iter().rev(){
  if assigned.contains(&start){continue;}let mut region=vec![];let mut stack=vec![start];
  while let Some(i)=stack.pop(){abort(b,c)?;if !assigned.insert(i){continue;}region.push(i);stack.extend(reverse.get(&i).into_iter().flatten().copied().filter(|j|!assigned.contains(j)));}
  region.sort_unstable();groups.push(region);
 }
 let owner=groups.iter().enumerate().flat_map(|(i,g)|g.iter().map(move |x|(*x,i))).collect::<BTreeMap<_,_>>();
 let mut pending=groups.iter().enumerate().map(|(i,g)|(i,g.iter().flat_map(|j|edges[j].iter().map(|k|owner[k])).filter(|j|*j!=i).collect::<BTreeSet<_>>())).collect::<BTreeMap<_,_>>();
 let mut order=vec![];
 while !pending.is_empty(){abort(b,c)?;let ready=pending.iter().filter(|(_,r)|r.is_empty()).map(|(i,_)|*i).collect::<BTreeSet<_>>();
  if ready.is_empty(){return Err("E_INTEGRITY: condensation of original typed feedback graph contains a cycle".into());}
  for &i in &ready{pending.remove(&i);order.push(groups[i].clone());}for r in pending.values_mut(){r.retain(|i|!ready.contains(i));}
 }
 Ok(order)
}
fn recursive(region:&[usize],edges:&BTreeMap<usize,BTreeSet<usize>>)->bool{region.len()>1||region.first().is_some_and(|i|edges[i].contains(i))}
fn connected_graph(edges:&BTreeMap<usize,BTreeSet<usize>>)->bool{
 let Some(start)=edges.keys().next().copied()else{return false;};
 let mut reverse=BTreeMap::<usize,BTreeSet<usize>>::new();
 for (&i,parents) in edges{for &j in parents{reverse.entry(j).or_default().insert(i);}}
 let mut seen=BTreeSet::new();let mut queue=vec![start];
 while let Some(i)=queue.pop(){if !seen.insert(i){continue;}queue.extend(edges.get(&i).into_iter().flatten().copied());queue.extend(reverse.get(&i).into_iter().flatten().copied());}
 seen.len()==edges.len()
}

fn shape_implies(a:&Value,z:&Value)->bool{control_source_compiler::value_projection::implies(a,z).unwrap_or(false)}
#[derive(Clone)]
struct Seeds{fields:BTreeMap<usize,Value>,public:BTreeMap<String,Value>,max:Value,lattice_shapes:BTreeMap<usize,Value>,proof:Value,extremum:Option<bool>,exact_rounds:Option<u128>}
#[derive(Clone)]struct SeedPort{role:BTreeSet<String>,shape:Value,expression:Value}
fn seeded_roles(name:&str)->BTreeSet<String>{let mut out=words(name);for k in ["initial","initially","seed","seeds","feedback","starting","start","values","value","state"]{out.remove(k);}out}
fn seed_ports(shape:&Value,path:&str,name:&str,out:&mut Vec<SeedPort>){
 out.push(SeedPort{role:seeded_roles(name),shape:shape.clone(),expression:inp(path)});
 if let Some(fields)=shape["fields"].as_object(){for(k,v)in fields{
  if !source_projection::record_field_optional(shape,k){seed_ports(v,&format!("{path}/{}",esc(k)),k,out);}
 }}
}
/// Infer an explicit initial record from owner-supplied typed seed roles,
/// including ordinary nested initial-state objects and independently named
/// initial field values. No unobserved neutral element is guessed.
fn seed_record(shape:&Value,role:&BTreeSet<String>,ports:&[SeedPort])->Option<Value>{
 let mut matching=ports.iter().filter(|p|shape_implies(&p.shape,shape)).map(|p|(p.role.intersection(role).count(),p)).collect::<Vec<_>>();
 matching.sort_by_key(|r|(std::cmp::Reverse(r.0),r.1.expression.to_string()));
 if let Some((score,port))=matching.first(){
  if *score>0&&!matching.get(1).is_some_and(|r|r.0==*score){return Some(port.expression.clone());}
 }
 if shape["kind"]!="record"{return None;}
 let fs=shape["fields"].as_object()?;
 if fs.keys().any(|k|source_projection::record_field_optional(shape,k)){return None;}
 Some(rec(fs.iter().map(|(k,t)|Some((k.clone(),seed_record(t,&seeded_roles(k),ports)?))).collect::<Option<BTreeMap<_,_>>>()?))
}
fn seeds(control:&Control,selected:&Selection,regions:&[Vec<usize>],assignment:&Assignment,fit:&[Fit],b:&mut Budget,c:&AtomicBool)->R<Seeds>{
 if control.extremum.is_some(){
  if control.initial_requested||assignment.public.keys().any(|k|words(k).iter().any(|w|matches!(w.as_str(),"initial"|"seed"))){return Err("Original extremal fixed-point and independently supplied initial-state meanings require reconciliation".into());}
  return least_fixed_point::derive(control,selected,regions,assignment,b,c);
 }
 let mut public=assignment.public.clone();let mut fields=BTreeMap::new();
 let feedback=regions.iter().filter(|g|recursive(g,&assignment.edges)).flatten().copied().collect::<Vec<_>>();
 if feedback.is_empty(){return Err("No original typed recurrent source region discovered".into());}
 if !control.initial_requested&&fit.len()<3{return Err("Original fixed-point computation lacks explicit initial feedback values".into());}
 let mut grouped=BTreeMap::new();
 for &i in &feedback{
  let mechanism=selected.choices[i].as_ref().unwrap();
  grouped.insert(member(i),mechanism.output.clone());
 }
 let grouped_shape=object(grouped);
 if fit.len()>=3{
  let group_candidates=public.iter().filter(|(k,t)|{
   let terms=words(k);terms.contains("initial")||terms.contains("seed")||terms.contains("feedback")
  }).filter(|(_,t)|shape_implies(t,&grouped_shape)).map(|(k,_)|k.clone()).collect::<Vec<_>>();
  if let [name]=group_candidates.as_slice(){
   for &i in &feedback{fields.insert(i,get(inp(&format!("/{}",esc(name))),&format!("/{}",esc(&member(i)))));}
  }else if group_candidates.is_empty(){
   let mut ports=vec![];
   for (name,shape) in &public{
    let terms=words(name);
    if terms.contains("initial")||terms.contains("seed")||terms.contains("feedback"){seed_ports(shape,&format!("/{}",esc(name)),name,&mut ports);}
   }
   for &i in &feedback{
    let mechanism=selected.choices[i].as_ref().unwrap();
    let symbol=mechanism.source["actualSourceEntry"]["symbol"].as_str().unwrap_or("");
    let mut role=words(symbol);role.extend(seeded_roles(&member(i)));
    let Some(value)=seed_record(&mechanism.output,&role,&ports)else{return Err("Original feedback initial role missing or ambiguous in independently supplied development interface".into());};
    fields.insert(i,value);
   }
  }else{return Err("Competing original grouped feedback seed roles".into());}
 }else{
  let key="initialFeedback".to_owned();
  if public.contains_key(&key){return Err("Original public role conflicts with inferred explicit feedback seed interface".into());}
  public.insert(key.clone(),grouped_shape);
  for &i in &feedback{fields.insert(i,get(inp(&format!("/{}",esc(&key))),&format!("/{}",esc(&member(i)))));}
 }
 let max=if let Some(value)=control.maximum{cn(json!(value))}else{
  let key="maximumIterations".to_owned();let ty=json!({"kind":"integer","minimum":1});
  if fit.len()>=3{
   if !public.contains_key(&key)||!fit.iter().all(|r|r.input.get(&key).and_then(Value::as_u64).is_some_and(|v|v>0)){return Err("Original fixed-point objective lacks an explicit positive maximumIterations work boundary".into());}
   public.insert(key.clone(),ty.clone());
  }
  if public.get(&key).is_some_and(|shape|!shape_implies(shape,&ty)){return Err("Original iteration work boundary incompatible with fixed-point evaluation".into());}
  public.entry(key.clone()).or_insert(ty);
  inp(&format!("/{}",esc(&key)))
 };
 Ok(Seeds{fields,public,max,lattice_shapes:BTreeMap::new(),proof:Value::Null,extremum:None,exact_rounds:None})
}
fn remap(v:&Value,region:&BTreeSet<usize>,state:&str)->R<Value>{
 if v["op"]=="const"{return Ok(v.clone());}
 if v["op"]=="var"{
  if let Some(i)=v["name"].as_str().and_then(|n|n.strip_prefix("graph_stage_")).and_then(|n|n.parse::<usize>().ok()){
   if region.contains(&i){return Ok(get(get(var(state),"/values"),&format!("/{}",esc(&member(i)))));}
  }
 }
 Ok(match v{Value::Object(o)=>Value::Object(o.iter().map(|(k,v)|Ok((k.clone(),remap(v,region,state)?))).collect::<R<serde_json::Map<_,_>>>()?),Value::Array(a)=>Value::Array(a.iter().map(|v|remap(v,region,state)).collect::<R<Vec<_>>>()?),_=>v.clone()})
}
fn call_stage(i:usize,args:&BTreeMap<String,Binding>,region:&BTreeSet<usize>,state:&str)->R<Value>{
 let fields=args.iter().map(|(k,v)|Ok((k.clone(),remap(&binding_expr(v),region,state)?))).collect::<R<BTreeMap<_,_>>>()?;
 Ok(json!({"op":"call","name":module(i),"args":[rec(fields)]}))
}

#[derive(Clone)]
struct Compiled{program:Value,input:Value,output:Value,architecture:Value,regions:Vec<Vec<usize>>,assignment:Assignment,seeds:Seeds,outputs:BTreeMap<String,(usize,String)>,status:bool}
fn compile(control:&Control,nodes:&[Node],selected:&Selection,assignment:Assignment,regions:Vec<Vec<usize>>,seed:Seeds,fit:&[Fit])->R<Compiled>{
 let mut functions=BTreeMap::new();
 for(i,m)in selected.choices.iter().enumerate(){
  let m=m.as_ref().ok_or("E_SCOPE: missing original feedback component")?;
  let (linked,entry)=mechanism_linker::link(&m.program,&format!("requirement-feedback:{}:{}",nodes[i].id,m.identity))?;
  for(k,v)in linked{if functions.insert(k,v).is_some(){return Err("E_INTEGRITY: linked original feedback mechanism namespace collision".into());}}
  functions.insert(module(i),json!({"parameters":["argument"],"body":{"op":"call","name":entry,"args":[{"op":"var","name":"argument"}]}}));
 }
 let mut bindings=vec![];let mut feedback_report=vec![];
 let mut convergence_flags=vec![];
 for (r,region) in regions.iter().enumerate(){
  if !recursive(region,&assignment.edges){
   let i=region[0];bindings.push(json!({"name":stage(i),"value":call_stage(i,&assignment.arguments[i],&BTreeSet::new(),"unused")?}));continue;
  }
  let members=region.iter().copied().collect::<BTreeSet<_>>();
  let state=format!("feedback_region_state_{r}");let index=format!("feedback_region_iteration_{r}");let next=format!("feedback_region_next_{r}");let iteration=format!("feedback_region_result_{r}");
  let initial=rec(region.iter().map(|i|(member(*i),seed.fields[i].clone())).collect());
  let candidate=rec(region.iter().map(|i|Ok((member(*i),call_stage(*i,&assignment.arguments[*i],&members,&state)?))).collect::<R<BTreeMap<_,_>>>()?);
  let next_record=json!({"op":"record","fields":{"values":var(&next),"converged":eq(var(&next),get(var(&state),"/values"))}});
  let guarded=if seed.lattice_shapes.is_empty(){next_record}else{
   let checks=region.iter().map(|i|{let path=format!("/{}",esc(&member(*i)));least_fixed_point::guard(&seed.lattice_shapes[i],get(get(var(&state),"/values"),&path),get(var(&next),&path),0,seed.extremum.unwrap_or(true))}).collect::<R<Vec<_>>>()?;
   json!({"op":"assert","condition":{"op":"and","items":checks},"code":"E_ORIGINAL_SOURCE_EXTREMAL_FIXED_POINT_DOMAIN_OR_MONOTONICITY_VIOLATION","value":next_record})
  };
  let body=json!({"op":"let","bindings":[{"name":next,"value":candidate}],"body":guarded});
  let iter=json!({"op":"iterate","stateName":state,"indexName":index,"initial":{"op":"record","fields":{"values":initial,"converged":cn(json!(false))}},"maximum":seed.max,"condition":{"op":"not","value":get(var(&state),"/converged")},"body":body});let iter=if let Some(rounds)=seed.exact_rounds{least_fixed_point::quantized_iteration(iter,rounds,r)?}else{iter};
  bindings.push(json!({"name":iteration,"value":iter}));
  let complete=get(var(&iteration),"/complete");convergence_flags.push(complete.clone());
  let state_value=get(get(var(&iteration),"/state"),"/values");
  let checked=if control.report_status{state_value}else{json!({"op":"assert","condition":complete,"code":"E_ORIGINAL_SOURCE_GRAPH_FIXED_POINT_NOT_REACHED","value":state_value})};
  let final_name=format!("feedback_region_final_{r}");
  bindings.push(json!({"name":final_name,"value":checked}));
  for i in region{bindings.push(json!({"name":stage(*i),"value":get(var(&final_name),&format!("/{}",esc(&member(*i))))}));}
  feedback_report.push(json!({"actualStronglyConnectedSourceStages":region,"actualSourceFixedPointIteration":"synchronous evaluation of every original source component against the preceding region state","actualOriginalSeedRoleExpressions":region.iter().map(|i|(*i,&seed.fields[i])).collect::<BTreeMap<_,_>>(),"actualOriginalIterationWorkBoundary":seed.max,"actualOriginalRegionResultBinding":iteration,"actualIncompleteIterationBehavior":if control.report_status{"explicit incomplete convergence status"}else{"source result rejected until actual convergence"}}));
 }
 let mut out_shape=BTreeMap::new();let mut outputs=BTreeMap::new();
 let actual=selected.choices.iter().enumerate().filter_map(|(i,m)|m.as_ref().map(|m|(i,m))).collect::<Vec<_>>();
 if fit.len()>=3{
  let shape=project_evidence::public_shape(fit,true).ok_or("Original feedback public output lacks exact observed record projection")?;
  for(key,target) in shape["fields"].as_object().ok_or("Original feedback public output fields")?{
   if key=="converged"&&control.report_status{continue;}
   let candidates=actual.iter().filter(|(_,m)|m.output["fields"].get(key).is_some_and(|src|!source_projection::record_field_optional(&m.output,key)&&shape_implies(src,target))).map(|(i,_)|*i).collect::<Vec<_>>();
   let [i]=candidates.as_slice()else{return Err(format!("Original feedback result role {key} has no unique source producer"));};
   out_shape.insert(key.clone(),target.clone());outputs.insert(key.clone(),(*i,format!("/{}",esc(key))));
  }
 }else{
  let group_owner=regions.iter().enumerate().flat_map(|(r,g)|g.iter().map(move|i|(*i,r))).collect::<BTreeMap<_,_>>();
  let mut consumed=BTreeSet::new();
  for (i,parents) in &assignment.edges{for j in parents{if group_owner[i]!=group_owner[j]{consumed.insert(group_owner[j]);}}}
  for(i,m)in actual.into_iter().filter(|(i,_)|!consumed.contains(&group_owner[i])){
   if let Some(fields)=m.output["fields"].as_object().filter(|f|f.keys().all(|k|!source_projection::record_field_optional(&m.output,k))){
    for(k,shape)in fields{
     let key=if out_shape.contains_key(k){format!("component_{i}_{k}")}else{k.clone()};
     if out_shape.insert(key.clone(),shape.clone()).is_some(){return Err("Competing original feedback output role".into());}
     outputs.insert(key,(i,format!("/{}",esc(k))));
    }
   }else{
    let key=format!("component_{i}_result");out_shape.insert(key.clone(),m.output.clone());outputs.insert(key,(i,String::new()));
   }
  }
 }
 if outputs.is_empty(){return Err("Original feedback architecture has no materializable output".into());}
 let mut out=outputs.iter().map(|(k,(i,p))|(k.clone(),get(var(&stage(*i)),p))).collect::<BTreeMap<_,_>>();
 if control.report_status{
  if out.contains_key("converged"){return Err("Original feedback convergence status conflicts with original source output role".into());}
  out_shape.insert("converged".into(),json!({"kind":"boolean"}));out.insert("converged".into(),json!({"op":"and","items":convergence_flags}));
 }
 let p=program(json!({"op":"let","bindings":bindings,"body":rec(out)}),&functions);analysis::pure_closed(&p)?;
 let architecture=json!({"actualOriginalTypedFeedbackEdges":assignment.edges,"actualSourceStronglyConnectedRegionOrder":regions,"actualNativeRecursiveSourceRegions":feedback_report,"actualOriginalSourceBindings":selected.choices.iter().enumerate().map(|(i,m)|json!({"actualOriginalRequirement":nodes[i].id,"actualSourceComponent":module(i),"actualOriginalSourceMechanism":m.as_ref().map(|p|&p.source),"actualSourceFormalRoles":assignment.arguments[i].iter().map(|(k,v)|(k,binding_report(v))).collect::<BTreeMap<_,_>>() })).collect::<Vec<_>>(),"actualOriginalPublicOutputBindings":outputs,"actualOriginalFixedPointConnectiveByteSpan":control.span,"actualOriginalExtremalFixedPointConstructionProof":seed.proof,"actualNoPredeterminedProductRecurrenceUsed":true});
 Ok(Compiled{program:p,input:object(seed.public.clone()),output:object(out_shape),architecture,regions,assignment,seeds:seed,outputs,status:control.report_status})
}

fn record_sample(samples:&mut BTreeMap<usize,Vec<(Value,Value)>>,i:usize,argument:Value,actual:Value)->R<()>{
 let rows=samples.entry(i).or_default();if let Some((_,prior))=rows.iter().find(|(input,_)|input==&argument){if prior!=&actual{return Err("E_INTEGRITY: exact original pure source feedback argument changed outcome".into());}}else{rows.push((argument,actual));}Ok(())
}
struct Replay{output:Option<Value>,converged:bool,trace:Vec<Value>,samples:BTreeMap<usize,Vec<(Value,Value)>>}
fn observe_stage(selected:&Selection,assignment:&Assignment,i:usize,input:&Value,values:&BTreeMap<usize,Value>,b:&mut Budget,c:&AtomicBool)->R<Option<(Value,Value,Value)>>{
 let m=selected.choices[i].as_ref().ok_or("E_INTEGRITY: original feedback component unavailable")?;
 let mut fields=serde_json::Map::new();
 for (name,binding) in &assignment.arguments[i]{
  let v=match binding{
   Binding::Public(key)=>input.get(key).cloned(),
   Binding::Adapted(plan)=>structural_adapter::value(plan,values),
   Binding::Invented{expression,..}=>Some(latent_representation_search::evaluate_binding(expression,input,values,b,c)?)
  };
  let Some(v)=v else{return Ok(None);};
  if !source_projection::matches_value_shape(&m.input["fields"][name],&v)?{return Ok(None);}
  fields.insert(name.clone(),v);
 }
 let argument=Value::Object(fields);
 let actual=match b.run(&m.program,&argument,c){
  Ok(v)=>v,Err(e)if e.starts_with("E_CANCELLED")||e.starts_with("E_RESOURCE")=>return Err(e),Err(_)=>return Ok(None)
 };
 if !source_projection::matches_value_shape(&m.output,&actual["output"])?{return Ok(None);}
 Ok(Some((argument,actual["output"].clone(),actual["receipt"].clone())))
}
/// An independent source execution of the recurrence, without executing the
/// fused candidate program. Every original component sees precisely the
/// preceding recursive region values; independent observations establish the
/// new coordinator's actual execution semantics, not owner intent.
fn separate(compiled:&Compiled,selected:&Selection,input:&Value,b:&mut Budget,c:&AtomicBool)->R<Replay>{
 let mut values=BTreeMap::<usize,Value>::new();let mut trace=vec![];let mut samples=BTreeMap::<usize,Vec<(Value,Value)>>::new();
 let maximum=if let Some(n)=compiled.seeds.exact_rounds{n}else{latent_representation_search::evaluate_binding(&compiled.seeds.max,input,&values,b,c)?.as_u64().ok_or("E_TYPE: original explicit feedback iteration bound")? as u128};
 let mut all_converged=true;
 for region in &compiled.regions{
  abort(b,c)?;
  if !recursive(region,&compiled.assignment.edges){
   let i=region[0];
   let Some((argument,actual,receipt))=observe_stage(selected,&compiled.assignment,i,input,&values,b,c)?else{return Ok(Replay{output:None,converged:false,trace,samples});};
   record_sample(&mut samples,i,argument.clone(),actual.clone())?;
   trace.push(json!({"actualAcyclicSourceStage":i,"actualOriginalSourceInput":argument,"actualOriginalSourceOutput":actual,"actualOriginalSourceReceipt":receipt}));
   values.insert(i,actual);continue;
  }
  let mut state=BTreeMap::<usize,Value>::new();
  for &i in region{
   let seed=latent_representation_search::evaluate_binding(&compiled.seeds.fields[&i],input,&values,b,c)?;
   if !source_projection::matches_value_shape(&selected.choices[i].as_ref().unwrap().output,&seed)?{return Ok(Replay{output:None,converged:false,trace,samples});}
   state.insert(i,seed);
  }
  let original_seed=state.clone();let mut converged=false;let mut rounds=vec![];
  for round in 0..maximum{
   abort(b,c)?;
   let mut prior=values.clone();prior.extend(state.clone());
   let mut next=BTreeMap::new();let mut receipts=vec![];
   for &i in region{
    let Some((argument,actual,receipt))=observe_stage(selected,&compiled.assignment,i,input,&prior,b,c)?else{return Ok(Replay{output:None,converged:false,trace,samples});};
    record_sample(&mut samples,i,argument.clone(),actual.clone())?;
    receipts.push(json!({"actualSourceStage":i,"actualOriginalSourceInput":argument,"actualOriginalSourceOutput":actual,"actualOriginalSourceReceipt":receipt}));
    next.insert(i,actual);
   }
   if !compiled.seeds.lattice_shapes.is_empty()&&region.iter().any(|i|!least_fixed_point::progress(&compiled.seeds.lattice_shapes[i],&state[i],&next[i],compiled.seeds.extremum.unwrap_or(true))){return Ok(Replay{output:None,converged:false,trace,samples});}
   converged=next==state;
   rounds.push(json!({"actualIteration":u64::try_from(round+1).map(|v|json!(v)).unwrap_or_else(|_|json!((round+1).to_string())),"actualPriorFeedbackState":state,"actualNextFeedbackState":next,"actualOriginalComponentExecutions":receipts,"converged":converged}));
   b.memory(&json!(rounds))?;
   state=next;
   if converged{break;}
  }
  all_converged&=converged;
  trace.push(json!({"actualRecursiveSourceRegion":region,"actualOriginalSeedState":original_seed,"actualIndependentSourceIterations":rounds,"actualFinalSourceRegionState":state,"actualRegionConverged":converged}));
  if !converged&&!compiled.status{return Ok(Replay{output:None,converged:false,trace,samples});}
  values.extend(state);
 }
 let mut output=serde_json::Map::new();
 for (name,(i,path)) in &compiled.outputs{
  let Some(value)=values.get(i).and_then(|v|v.pointer(path))else{return Ok(Replay{output:None,converged:false,trace,samples});};
  output.insert(name.clone(),value.clone());
 }
 if compiled.status{output.insert("converged".into(),json!(all_converged));}
 Ok(Replay{output:Some(Value::Object(output)),converged:all_converged,trace,samples})
}
struct Qualified{compiled:Compiled,assignment_index:usize,replay:Vec<Value>,samples:BTreeMap<usize,Vec<(Value,Value)>>,score:(usize,usize,usize)}
fn development(q:&Value,compiled:&Compiled,selected:&Selection,fit:&[Fit],b:&mut Budget,c:&AtomicBool)->R<Option<(Vec<Value>,BTreeMap<usize,Vec<(Value,Value)>>)>>{
 let mut probes=if fit.is_empty(){vec![]}else{fit.iter().map(|r|(r.input.clone(),Some(r.output.clone()))).collect::<Vec<_>>()};
 if fit.is_empty(){
  let extent=q["grant"]["maxFeedbackDevelopmentProbes"].as_u64().unwrap_or(8);
  let mut seen=BTreeSet::new();
  for i in 0..extent{abort(b,c)?;let Some(x)=boundary_value(&compiled.input,i as usize,0)else{continue;};if seen.insert(x.to_string()){probes.push((x,None));}}
 }
 let mut rows=vec![];let mut samples=BTreeMap::<usize,Vec<(Value,Value)>>::new();let mut converged=0usize;
 for (input,expected) in probes{
  if !source_projection::matches_value_shape(&compiled.input,&input)?{if expected.is_some(){return Ok(None);}continue;}
  let independent=separate(compiled,selected,&input,b,c)?;
  let candidate=match b.run(&compiled.program,&input,c){
   Ok(v)=>Some(v),
   Err(e)if e.starts_with("E_CANCELLED")||e.starts_with("E_RESOURCE")=>return Err(e),
   Err(_)=>None
  };
  let matched=match (&independent.output,&candidate){(None,None)=>true,(Some(want),Some(got))=>want==&got["output"],_=>false};
  if !matched{return Err("E_INTEGRITY: compiled feedback architecture differs from independent original source recurrence".into());}
  if expected.as_ref().is_some_and(|e|independent.output.as_ref()!=Some(e)){return Ok(None);}
  converged+=usize::from(independent.converged&&independent.output.is_some());
  for (i,v) in independent.samples{for(argument,actual)in v{record_sample(&mut samples,i,argument,actual)?;}}
  let actual_success=independent.output.is_some()&&candidate.is_some();
  rows.push(json!({"input":input,"actualSeparatelyExecutedOriginalSourceRecurrence":independent.trace,"actualOriginalSourceConverged":independent.converged,"actualExpectedFromActualSourceRecurrence":independent.output,"actualNativeComposedFeedbackOutput":candidate.as_ref().map(|r|r["output"].clone()),"actualComposedNativeExecutionReceipt":candidate.as_ref().map(|r|r["receipt"].clone()),"actualOriginalDevelopmentWholeOutput":expected,"actualMatchedOriginalSourceRecurrence":actual_success,"actualBothSourceAndCandidateRejected":!actual_success,"actualExactRejectionMeaningEstablished":false,"actualIndependentOwnerOutcomeEstablished":false}));
 }
 if converged==0||rows.is_empty(){return Ok(None);}
 Ok(Some((rows,samples)))
}
fn architecture_score(compiled:&Compiled)->(usize,usize,usize){
 let stages=compiled.regions.iter().filter(|r|r.len()>1).map(Vec::len).sum::<usize>();
 let edges=compiled.assignment.edges.iter().map(|(i,parents)|parents.iter().filter(|j|*j!=i).count()).sum::<usize>();
 (stages,edges,usize::MAX-compiled.assignment.public.len())
}
pub(super) fn construct(q:&Value,objective:&str,root:&str,nodes:&[Node],assignments:&[Selection],relations:&BTreeSet<(u64,u64)>,fit:&[Fit],catalog:&[Owned],b:&mut Budget,c:&AtomicBool)->R<Option<Value>>{
 let Some(control)=control(objective)else{return Ok(None);};
 let mut child=match b.investigation_slice(2){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")=>return Ok(Some(json!({"state":"native-original-feedback-architecture-resource-pending","actualResourceRenewalRequired":e}))),Err(e)=>return Err(e)};
 let mut reports=vec![];let mut proposals=vec![];let mut qualified=vec![];let mut generated=BTreeSet::new();let mut pending=false;
 let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(128<<20)/4;let mut retained=0u64;
 let acquisition=(||->R<()>{
  for (assignment_index,selected) in assignments.iter().enumerate(){
   abort(&mut child,c)?;
   if selected.choices.iter().any(Option::is_none){continue;}
   let fields=match formals(nodes,selected,relations,fit,&mut child,c){Ok(v)=>v,Err(e)if e.starts_with("E_CANCELLED")||e.starts_with("E_RESOURCE")=>return Err(e),Err(e)=>{reports.push(json!({"assignmentRank":assignment_index,"actualOriginalFeedbackFormalRoleUnresolved":e}));continue;}};
   // A global joint role assignment rather than independent greedy binding.
   let mut frontier=vec![vec![]];
   while let Some(choices)=frontier.pop(){
    abort(&mut child,c)?;
    if choices.len()!=fields.len(){
     let i=choices.len();
     for j in (0..fields[i].alternatives.len()).rev(){let mut next=choices.clone();next.push(j);frontier.push(next);}
     child.memory(&json!({"actualPendingFeedbackRoleAssignments":frontier}))?;continue;
    }
    let assignment=match resolve_assignment(&fields,&choices,nodes.len(),fit){Ok(v)=>v,Err(_)=>continue};
    let regions=components(&assignment.edges,&mut child,c)?;
    if !regions.iter().any(|r|recursive(r,&assignment.edges)){continue;}if fit.is_empty()&&control.extremum.is_none()&&!connected_graph(&assignment.edges){continue;}
    let seed=match seeds(&control,selected,&regions,&assignment,fit,&mut child,c){Ok(v)=>v,Err(e)if e.starts_with("E_CANCELLED")||e.starts_with("E_RESOURCE")=>return Err(e),Err(e)=>{reports.push(json!({"assignmentRank":assignment_index,"actualFeedbackSeedRoleUnresolved":e,"actualTypedFeedbackRegions":regions}));continue;}};
    let candidate=match compile(&control,nodes,selected,assignment,regions,seed,fit){Ok(v)=>v,Err(e)if e.starts_with("E_INTEGRITY")=>return Err(e),Err(e)=>{reports.push(json!({"assignmentRank":assignment_index,"actualFeedbackSourceProgramUnresolved":e}));continue;}};
    let pin=digest("control.original-source-feedback-architecture",&candidate.program)?;
    if !generated.insert(pin.clone()){continue;}
    child.memory(&candidate.program)?;
    let score=architecture_score(&candidate);
    retained=retained.saturating_add(super::super::super::resident_bytes(&candidate.program)?.saturating_mul(4)).saturating_add(super::super::super::resident_bytes(&candidate.architecture)?.saturating_mul(3));
    if retained>memory{return Err("E_RESOURCE: native recursive architecture competition resident memory".into());}
    reports.push(json!({"assignmentRank":assignment_index,"actualNativeFeedbackArchitectureCandidateDigest":pin,"actualTypedArchitectureScore":score,"actualOriginalSourceRecurrenceDevelopmentQualified":false}));
    proposals.push((score,assignment_index,pin,candidate));
   }
  }
  // Rank complete source architecture hypotheses before executing them.
  // Lower-ranked graphs cannot displace an already qualified better
  // source-grounded architecture; equivalent best alternatives still compete.
  proposals.sort_by_key(|r|(std::cmp::Reverse(r.0),r.1,r.2.clone()));
  for (score,assignment_index,pin,candidate) in proposals.drain(..){
   if qualified.first().is_some_and(|r:&Qualified|score<r.score){break;}
   let selected=&assignments[assignment_index];
   match development(q,&candidate,selected,fit,&mut child,c){
    Ok(Some((replay,samples)))=>{
     reports.push(json!({"assignmentRank":assignment_index,"actualExecutableFeedbackCandidateDigest":pin,"actualTypedArchitectureScore":score,"actualOriginalSourceRecurrenceDevelopmentQualified":true}));
     qualified.push(Qualified{compiled:candidate,assignment_index,replay,samples,score});
    },
    Ok(None)=>reports.push(json!({"assignmentRank":assignment_index,"actualOriginalFeedbackCandidateDigest":pin,"actualOriginalConvergenceOrWholeFitUnresolved":true})),
    Err(e)=>return Err(e)
   }
  }
  Ok(())
 })();
 b.settle_investigation(&child)?;
 match acquisition{Ok(())=>{},Err(e)if e.starts_with("E_RESOURCE")=>{pending=true;reports.push(json!({"actualOriginalFeedbackSearchRenewalRequired":e}));},Err(e)=>return Err(e)}
 let mut result=json!({"schema":"asterion.control.original-source-feedback-architecture/1","state":"native-original-source-feedback-architecture-unresolved","originalObjective":objective,"sourceRoot":root,"actualOriginalFixedPointConnectiveByteSpan":control.span,"actualOriginalFeedbackArchitectureSearchAlternatives":reports,"actualFeedbackArchitectureSearchPending":pending,"actualWholeOriginalObjectiveFulfillmentEstablished":false,"actualIndependentOriginalMeaningEstablished":false,"actualHostCompilationEstablished":false,"productionActivationAuthorized":false,"publicationAuthorized":false,"externalEffectsAuthorized":false,"receipt":b.receipt()});
 if pending||qualified.is_empty(){return Ok(Some(result));}
 qualified.sort_by_key(|r|(std::cmp::Reverse(r.score),r.assignment_index));
 if qualified.get(1).is_some_and(|r|r.score==qualified[0].score){
  result["state"]=json!("native-original-source-feedback-architecture-ambiguous");result["actualCompetingQualifiedRecursiveArchitectures"]=json!(qualified.iter().map(|r|json!({"actualOriginalRoleAssignmentRank":r.assignment_index,"actualFeedbackArchitecture":r.compiled.architecture,"actualTypedArchitectureScore":r.score})).collect::<Vec<_>>());return Ok(Some(result));
 }
 let Qualified{compiled,assignment_index,replay,samples,..}=qualified.remove(0);
 let selected=&assignments[assignment_index];
 let p=&compiled.program;let input=&compiled.input;let output=&compiled.output;
 result["derivedPublicInputInterface"]=input.clone();result["derivedPublicOutputInterface"]=output.clone();result["actualProposedSourceFeedbackArchitecture"]=compiled.architecture.clone();result["actualIndependentOriginalSourceRecurrenceReplay"]=json!(replay);
 let modules=compiled.regions.iter().flatten().map(|i|module(*i)).collect::<Vec<_>>();
 let (mut files,language,complete)=if super::super::super::repository_system_invention::cross_language_requested(objective){
  let specs=compiled.regions.iter().flatten().map(|i|{
   let m=selected.choices[*i].as_ref().unwrap();
   (module(*i),format!("{} {}",nodes[*i].group,m.source["actualSourceEntry"]["symbol"].as_str().unwrap_or("")),m.input.clone(),m.output.clone(),samples.get(i).cloned().unwrap_or_default())
  }).collect::<Vec<_>>();
  match super::super::super::repository_system_invention::polyglot_owned_component_package(p,&specs,input,output,None,objective,b,c){
   Ok((f,l))=>(f,l,false),Err(e)if e.starts_with("E_CANCELLED")||e.starts_with("E_RESOURCE")=>return Err(e),Err(e)=>{result["actualCrossLanguageFeedbackSourceLoweringUnresolved"]=json!(e);return Ok(Some(result));}
  }
 }else{
  let(f,l,done)=super::super::super::repository_system_invention::package_inferred_source_workflow(p,None,input,output,objective,&[],None)?;
  let target=l["selectedLanguage"].as_str().unwrap_or("");
  let inputs=replay.iter().filter(|r|r["actualOriginalSourceConverged"]==true).map(|r|r["input"].clone()).collect::<Vec<_>>();
  match super::super::super::repository_system_invention::contract_component_source_graph(p,&modules,target,objective,&inputs,b,c){
   Ok((mut modular,proof))=>{
    if target=="python"{if let Some(boundary)=f.iter().find(|r|r["path"]=="interfaces.py"){modular.push(boundary.clone());}}
    result["actualStaticNativeFeedbackSourceComponentGraph"]=proof;(modular,l,done)
   },
   Err(e)if e.starts_with("E_CANCELLED")||e.starts_with("E_INTEGRITY")=>return Err(e),
   Err(e)=>{result["actualStaticNativeFeedbackSourceComponentGraphUnresolved"]=json!(e);(f,l,done)}
  }
 };
 if files.is_empty(){result["actualOriginalFeedbackSourceLanguageUnresolved"]=language;return Ok(Some(result));}
 if let Some(ui)=super::super::application_runtime_ui::derive(objective,&mut files,&language,input,output,&compiled.architecture,&Value::Null,&Value::Null)?{result["actualOriginalFeedbackApplicationInteractionArchitecture"]=ui;}
 let manifest=digest("control.source-feedback-architecture-source-manifest",&json!(files.iter().map(|r|json!({"path":r["path"],"sha256":r["sha256"]})).collect::<Vec<_>>()))?;
 let frozen=digest("control.source-feedback-architecture-frozen",&json!({"objective":hash(objective),"program":p,"input":input,"output":output,"manifest":manifest}))?;
 result["program"]=p.clone();result["actualFrozenFeedbackProgramDigest"]=json!(frozen);result["actualSourceManifestDigest"]=json!(manifest);result["generatedFiles"]=json!(files);result["actualGeneratedSourceLanguage"]=language;result["actualNativeSourcePackageConstructed"]=json!(complete);
 // The actual independent original document is opened only after the
 // source architecture and complete generated manifest are frozen.
 if let Some(document)=q.get("independentEvaluationDocument").filter(|d|!d.is_null()){
  let (source,text,pin)=super::super::super::source_effect_architecture::exact_document(document)?;
  if source==root||catalog.iter().any(|o|o.root==source)||pin==hash(objective)||q["snapshot"]["files"].as_array().into_iter().flatten().any(|r|r["source"].as_str().is_some_and(|s|hash(s)==pin)){
   return Err("E_PROVENANCE: independent original feedback evaluation overlaps objective or actual source".into());
  }
  let held=super::super::super::repository_system_invention::examples(&text)?;
  let mut assessed=vec![];let mut all=true;let mut seen=BTreeSet::new();
  for row in held{
   if replay.iter().any(|r|r["input"]==row.input)||!seen.insert(row.input.to_string()){continue;}
   let actual=match b.run(p,&row.input,c){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")||e.starts_with("E_CANCELLED")=>return Err(e),Err(e)=>{all=false;assessed.push(json!({"input":row.input,"actualIndependentExpected":row.output,"actualNativeFeedbackError":e,"matched":false}));continue;}};
   let matched=actual["output"]==row.output;all&=matched;assessed.push(json!({"input":row.input,"actualIndependentExpected":row.output,"actualComposedFeedbackOutput":actual["output"],"actualComposedFeedbackReceipt":actual["receipt"],"matched":matched}));
  }
  result["actualFrozenIndependentAuthoredFeedbackAssessment"]=json!({"originalIndependentSource":source,"originalIndependentSourceDigest":pin,"actualAssessments":assessed,"matched":all&&!assessed.is_empty()});
  if all&&!assessed.is_empty(){result["actualIndependentOriginalMeaningEstablished"]=json!(true);}
  else if !assessed.is_empty(){result["state"]=json!("native-frozen-source-feedback-architecture-failed-independent-assessment");result["receipt"]=b.receipt();return Ok(Some(result));}
 }
 result["state"]=json!("native-original-source-feedback-architecture-source-candidate");
 result["receipt"]=b.receipt();Ok(Some(result))
}
