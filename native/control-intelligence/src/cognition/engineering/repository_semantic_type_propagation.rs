//! Dependency-driven source type acquisition. Reconsider inferred facts
//! when a later caller or normal return path contradicts them. The worklist
//! follows actual source edges to a stable state rather than a fixed number
//! of global passes; unresolved type cycles remain explicitly unresolved.
use super::*;
#[derive(Clone,Debug,Eq,PartialEq,Ord,PartialOrd)]enum Role{Formal(String,String),Returned(String)}
impl Role{fn owner(&self)->&str{match self{Self::Formal(id,_)|Self::Returned(id)=>id}}fn report(&self)->Value{match self{Self::Formal(id,p)=>json!({"actualOriginalSourceSymbol":id,"originalFormal":p}),Self::Returned(id)=>json!({"actualOriginalSourceSymbol":id,"actualOriginalReturnRole":true})}}}
fn fact<'a>(defs:&'a BTreeMap<String,Definition>,role:&Role)->Option<&'a Fact>{let d=defs.get(role.owner())?;match role{Role::Formal(_,n)=>d.params.iter().find(|p|p.name==*n)?.fact.as_ref(),Role::Returned(_)=>d.returns.as_ref()}}
fn replace(defs:&mut BTreeMap<String,Definition>,role:&Role,value:Option<Fact>)->Result<(),String>{let d=defs.get_mut(role.owner()).ok_or("E_INTEGRITY: original inferred type declaration disappeared")?;let current=match role{Role::Formal(_,n)=>&mut d.params.iter_mut().find(|p|p.name==*n).ok_or("E_INTEGRITY: original inferred formal role disappeared")?.fact,Role::Returned(_)=>&mut d.returns};if current.as_ref().is_some_and(|f|f.declared){return Err("E_INTEGRITY: source type inference attempted to replace original declared authority".into());}*current=value;Ok(())}
fn roles(defs:&BTreeMap<String,Definition>)->Vec<Role>{defs.iter().flat_map(|(id,d)|d.params.iter().filter(|p|p.fact.as_ref().is_none_or(|f|!f.declared)).map(move|p|Role::Formal(id.clone(),p.name.clone())).chain(d.returns.as_ref().is_none_or(|f|!f.declared).then_some(Role::Returned(id.clone())))).collect()}
/// Join only an established compatible public representation. Distinct,
/// incompatible source observations are preserved and do not assign an
/// arbitrary first-caller type. All inferred facts remain hypotheses.
fn join(rows:&[Fact],provenance:&str)->Option<Fact>{
 let mut shape=rows.first()?.shape.clone();for row in &rows[1..]{if compatible(&row.shape,&shape,0){continue;}if compatible(&shape,&row.shape,0){shape=row.shape.clone();}else{return None;}}
 Some(typed(shape,provenance,false))
}
fn identity(defs:&BTreeMap<String,Definition>,blocked:&BTreeSet<Role>)->Result<String,String>{digest("control.original-source-type-propagation-state",&json!({"actualCurrentInferredRoles":roles(defs).iter().map(|role|json!({"role":role.report(),"shape":fact(defs,role).map(|f|&f.shape)})).collect::<Vec<_>>(),"actualUnresolvedCyclicRoles":blocked.iter().map(Role::report).collect::<Vec<_>>() }))}
fn reroute(role:&Role,dirty:&mut BTreeSet<String>,reverse:&BTreeMap<String,BTreeSet<String>>,defs:&BTreeMap<String,Definition>){let owner=role.owner();dirty.insert(owner.to_owned());if matches!(role,Role::Returned(_)){dirty.extend(reverse.get(owner).into_iter().flatten().filter(|id|defs.contains_key(*id)).cloned());}}
pub(super) fn run(snapshot:&Value,defs:&mut BTreeMap<String,Definition>,edges:&BTreeMap<String,Vec<(String,Value)>>,b:&mut Budget,c:&AtomicBool)->Result<(BTreeMap<String,Flow>,Vec<Value>),String>{
 let mut reverse=BTreeMap::<String,BTreeSet<String>>::new();for (caller,links)in edges{for (target,_)in links{reverse.entry(target.clone()).or_default().insert(caller.clone());}}
 let mut dirty=defs.keys().cloned().collect::<BTreeSet<_>>();let mut flows=BTreeMap::new();let mut evidence=Vec::new();let mut seen=BTreeMap::<String,usize>::new();let mut history=Vec::<BTreeSet<Role>>::new();let mut blocked=BTreeSet::<Role>::new();let mut work=0u64;
 seen.insert(identity(defs,&blocked)?,0);
 loop{
  let now=std::mem::take(&mut dirty);for id in now{if c.load(Ordering::Acquire){return Err("E_CANCELLED: native source interprocedural type propagation".into());}let Some(definition)=defs.get(&id)else{continue;};let flow=analyze_one(snapshot,definition,defs,edges,b,c)?;flows.insert(id,flow);work=work.saturating_add(1);}
  let mut inputs=BTreeMap::<(String,String),Vec<Fact>>::new();for flow in flows.values(){for call in &flow.calls{b.spend(0,1)?;for(k,v)in &call.bindings{b.spend(0,1)?;inputs.entry((call.target.clone(),k.clone())).or_default().push(v.fact.clone());}}}
  let mut changed=BTreeSet::new();for role in roles(defs){if c.load(Ordering::Acquire){return Err("E_CANCELLED: native source inferred-type reconsideration".into());}b.spend(1,1)?;
   let candidates=match &role{Role::Formal(id,name)=>inputs.get(&(id.clone(),name.clone())).map(Vec::as_slice).unwrap_or(&[]),Role::Returned(id)=>flows.get(id).filter(|flow|flow.unknown_returns==0).map(|flow|flow.returns.as_slice()).unwrap_or(&[])};
   let provenance=match &role{Role::Formal(_,_)=>"compatible actual original caller operand type hypothesis",Role::Returned(_)=>"compatible original normally reachable return-type hypothesis"};
   let next=if blocked.contains(&role){None}else{join(candidates,provenance)};let prior=fact(defs,&role).cloned();if prior.as_ref().map(|f|&f.shape)==next.as_ref().map(|f|&f.shape){continue;}
   evidence.push(json!({"actualOriginalSourceTypeRole":role.report(),"actualPriorInferredType":prior.as_ref().map(|f|&f.shape),"actualNewInferredType":next.as_ref().map(|f|&f.shape),"actualSourceTypeObservationCount":candidates.len(),"actualCompetingOriginalSourceTypeEvidence":if next.is_none(){candidates.iter().map(|f|json!({"shape":f.shape,"source":f.provenance})).collect::<Vec<_>>()}else{vec![]},"actualEarlierInferredTypeRetracted":prior.is_some()&&next.is_none(),"declaredContractEstablished":false}));
   replace(defs,&role,next)?;reroute(&role,&mut dirty,&reverse,defs);changed.insert(role);
  }
  if changed.is_empty(){evidence.push(json!({"actualSourceInterproceduralTypeFixedPointEstablished":true,"actualOriginalSourceDefinitionAnalyses":work,"actualOriginalTypeInferenceRounds":history.len(),"actualUnresolvedCyclicSourceTypeRoles":blocked.iter().map(Role::report).collect::<Vec<_>>(),"actualInferredSourceTypesAreNotOriginalDeclaredAuthority":true}));b.memory(&json!(evidence))?;return Ok((flows,evidence));}
  history.push(changed);let state=identity(defs,&blocked)?;
  if let Some(first)=seen.get(&state).copied(){let unstable=history[first..].iter().flatten().cloned().collect::<BTreeSet<_>>();if unstable.is_empty(){return Err("E_INTEGRITY: original source type fixed-point cycle witness empty".into());}
   // Only the actual oscillating roles are marked unresolved; independent
   // source facts from other components remain available.
   for role in &unstable{replace(defs,role,None)?;reroute(role,&mut dirty,&reverse,defs);blocked.insert(role.clone());}
   evidence.push(json!({"actualOriginalInferredTypeCycleDetected":true,"actualCyclicHypothesesRetracted":unstable.iter().map(Role::report).collect::<Vec<_>>(),"actualDeclaredSourceTypesPreserved":true}));
   seen.clear();history.clear();seen.insert(identity(defs,&blocked)?,0);
  }else{seen.insert(state,history.len());}
  b.memory(&json!({"actualCurrentTypePropagationEvidence":evidence,"actualTypePropagationStates":seen,"actualUnresolvedOriginalRoles":blocked.iter().map(Role::report).collect::<Vec<_>>()}))?;
 }
}
