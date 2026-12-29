//! Exact source role dependencies for conditional finite domains. A domain is
//! an actual source callable over public input and earlier output roles, not
//! a precomputed sample bank. The same relation binds candidate construction,
//! independent source guards and legacy development witness enumeration.
use super::*;

pub(super) fn output_dependencies(contract:&Contract,catalog:&[Owned],index:usize)->BTreeSet<String>{
 args(&catalog[index].port).into_iter().flatten().filter(|(k,_)|contract.outputs.iter().any(|r|&r.name==*k)).map(|(k,_)|k.clone()).collect()
}
pub(super) fn fields(contract:&Contract,catalog:&[Owned],index:usize)->Option<serde_json::Map<String,Value>>{
 Some(args(&catalog.get(index)?.port)?.keys().map(|k|(k.clone(),input(&format!("/{}/{}",if contract.outputs.iter().any(|r|&r.name==k){"output"}else{"input"},esc(k))))).collect())
}
fn symbol_names_role(symbol:&str,role:&str)->bool{let tokens=symbol.split(|ch:char|!ch.is_alphanumeric()).filter(|s|!s.is_empty()).collect::<Vec<_>>();let parts=role.split('_').filter(|s|!s.is_empty()).collect::<Vec<_>>();!parts.is_empty()&&tokens.windows(parts.len()).any(|w|w.iter().zip(&parts).all(|(a,b)|a.eq_ignore_ascii_case(b)))}
/// A source domain association must preserve the direction of its actual
/// formal roles, including the target's independent shape. Ambiguous source
/// names never acquire an arbitrary target simply because types match.
pub(super) fn assign(contract:&mut Contract,catalog:&[Owned])->Result<(),Value>{
 let mut candidates=BTreeMap::<String,Vec<usize>>::new();
 let mut public=vec![];
 for (i,o) in catalog.iter().enumerate(){
  let p=&o.port;let Some(formals)=args(p)else{continue;};
  if output(p)["kind"]!="array"||analysis::pure_closed(&p.program).is_err()||anchor(name(p),&contract.clause.outputs).is_none(){continue;}
  if !formals.iter().all(|(k,t)|contract.inputs.get(k)==Some(t)||contract.outputs.iter().any(|r|&r.name==k&&&r.shape==t)){continue;}
  let deps=output_dependencies(contract,catalog,i);
  let plausible=contract.outputs.iter().filter(|r|output(p)["items"]==r.shape&&!deps.contains(&r.name)).collect::<Vec<_>>();
  if plausible.is_empty(){continue;}
  // Retain original public-only associations. A newly admitted conditional
  // source must point uniquely at a distinct role, or explicitly name it in
  // the source symbol; an output-valued formal is never its own producer.
  if deps.is_empty(){public.push((i,plausible.iter().map(|r|r.name.clone()).collect::<Vec<_>>()));continue;}
  let named=plausible.iter().filter(|r|symbol_names_role(name(p),&r.name)).collect::<Vec<_>>();
  let target=if plausible.len()==1{Some(plausible[0])}else if named.len()==1{Some(*named[0])}else{None};
  let Some(target)=target else{return Err(json!({"actualConditionalOutputDomainTargetAmbiguity":owned_row(o),"actualCandidateResultRoles":plausible.iter().map(|r|&r.name).collect::<Vec<_>>(),"actualRequiredPriorOutputRoles":deps}));};
  candidates.entry(target.name.clone()).or_default().push(i);
 }
 let have_conditional=!candidates.is_empty();
 for (i,mut roles) in public{
  // In mixed source graphs a public provider with a uniquely named role
  // may coexist with a different provider whose domain depends on it. Do
  // not apply the former to every identically typed row. For older purely
  // public graphs the original association remains exactly as before.
  if have_conditional&&roles.len()>1{let named=roles.iter().filter(|r|symbol_names_role(name(&catalog[i].port),r)).cloned().collect::<Vec<_>>();if named.len()==1{roles=named;}}
  for role in roles{candidates.entry(role).or_default().push(i);}
 }
 for r in &mut contract.outputs{if let Some(options)=candidates.remove(&r.name){if options.len()!=1{return Err(json!({"actualOutputDomainSourceAmbiguity":r.name,"actualCandidateSources":options.iter().map(|i|owned_row(&catalog[*i])).collect::<Vec<_>>()}));}r.domain=Some(options[0]);}}
 Ok(())
}
/// Legacy observation route and native solver both require a topological
/// source dependency order. A cyclic source relation is not finite domain
/// generation; it remains unresolved rather than pretending a chosen value
/// is known before it is generated.
pub(super) fn order(contract:&Contract,catalog:&[Owned],prior:&[String])->Option<Vec<String>>{
 let mut assigned=BTreeSet::new();let mut result=vec![];
 while result.len()<prior.len(){let next=prior.iter().find(|k|!assigned.contains(*k)&&contract.outputs.iter().find(|r|&r.name==*k).is_some_and(|r|r.domain.is_none_or(|i|output_dependencies(contract,catalog,i).is_subset(&assigned))))?.clone();assigned.insert(next.clone());result.push(next);}
 Some(result)
}
