//! Derive exact runtime search intervals directly from the ordered original
//! source predicate. Integer type extents may be implicit or depend on the
//! current input and previously assigned variables. Never manufacture a
//! fixed sample range or treat a resource suspension as exhaustion.
use super::*;
#[derive(Clone)]pub(super) struct Bound{lower:bool,strict:bool,expression:Value,original:Value}
/// Only contiguous available conjuncts may narrow the next original source
/// variable. Do not evaluate a later RHS ahead of an unresolved earlier
/// source predicate, or infer a relation from a non-ordered condition.
pub(super) fn ordered_bounds(rows:&[Value],variable:&Variable,variables:&[Variable],assigned:&BTreeSet<usize>,packet:&Value)->Vec<Bound>{
 let mut result=Vec::new();for row in rows{
  let Some(args)=row["args"].as_array().filter(|a|a.len()==2&&row["op"]=="compare")else{break;};let operation=row["operator"].as_str().unwrap_or("");
  let (actual,rhs)=if args[0]["op"]=="input"&&args[0]["path"]==variable.path{(operation,&args[1])}else if args[1]["op"]=="input"&&args[1]["path"]==variable.path{(match operation{"lt"=>"gt","le"=>"ge","gt"=>"lt","ge"=>"le",_=>""},&args[0])}else{break;};
  let(lower,strict)=match actual{"gt"=>(true,true),"ge"=>(true,false),"lt"=>(false,true),"le"=>(false,false),_=>break};
  let Some(expression)=lower_partial(rhs,variables,assigned,packet)else{break;};result.push(Bound{lower,strict,expression,original:row.clone()});
 }result
}
pub(super) fn report(bounds:&[Bound])->Value{json!(bounds.iter().map(|b|json!({"actualOriginalSourceConjunct":b.original,"actualDerivedRuntimeBoundaryExpression":b.expression,"direction":if b.lower{"lower"}else{"upper"},"exclusive":b.strict,"actualEarlierSourcePredicateOrderPreserved":true})).collect::<Vec<_>>())}
fn signed(value:Value)->Value{and(vec![g(json!({"op":"match","value":value.clone(),"pattern":{"$var":"constraint_source_signed_integer","$type":"integer"}}),"/matched"),cmp("ge",value.clone(),cn(json!(i64::MIN))),cmp("le",value,cn(json!(i64::MAX)))])}
fn max(a:Value,z:Value)->Value{iff(cmp("ge",a.clone(),z.clone()),a,z)}
fn min(a:Value,z:Value)->Value{iff(cmp("le",a.clone(),z.clone()),a,z)}
fn interval(lower:Value,upper:Value,empty:Value)->Value{r(vec![("lower",lower),("upper",upper),("empty",empty)])}
fn intersection(domain:Value,lower:Value,upper:Value)->Value{
 bind(vec![("narrowed_lower",max(g(domain.clone(),"/lower"),lower)),("narrowed_upper",min(g(domain.clone(),"/upper"),upper))],interval(v("narrowed_lower"),v("narrowed_upper"),or(vec![g(domain,"/empty"),cmp("gt",v("narrowed_lower"),v("narrowed_upper"))])))
}
fn apply_bound(domain:Value,bound:&Bound)->Value{
 let source=v("source_bound_value");let extreme=if bound.lower{i64::MAX}else{i64::MIN};
 let edge=if bound.strict{integer(if bound.lower{"add"}else{"sub"},source.clone(),cn(json!(1)))}else{source.clone()};
 let narrowed=if bound.lower{intersection(domain.clone(),edge,cn(json!(i64::MAX)))}else{intersection(domain.clone(),cn(json!(i64::MIN)),edge)};
 let narrowed=if bound.strict{iff(cmp("eq",source.clone(),cn(json!(extreme))),interval(g(domain.clone(),"/lower"),g(domain.clone(),"/upper"),cn(json!(true))),narrowed)}else{narrowed};
 // An unexpected non-signed numeric value does not establish a safe exact
 // integer bound: retain the original domain and full predicate assessment.
 // Once a prior bound proves emptiness, never evaluate a later RHS.
 iff(g(domain.clone(),"/empty"),domain.clone(),bind(vec![("source_bound_value",bound.expression.clone())],iff(signed(source),narrowed,domain)))
}
pub(super) fn narrow(domain:Value,bounds:&[Bound])->Value{
 if bounds.is_empty(){return domain;}
 let mut assignments=vec![json!({"name":"source_interval_0","value":domain})];for(i,bound)in bounds.iter().enumerate(){assignments.push(json!({"name":format!("source_interval_{}",i+1),"value":apply_bound(v(&format!("source_interval_{i}")),bound)}));}
 json!({"op":"let","bindings":assignments,"body":v(&format!("source_interval_{}",bounds.len()))})
}
fn running(state:Value,existential:bool)->Value{not(g(state,if existential{"/found"}else{"/ambiguous"}))}
/// All signed i64 coordinates, including both extreme endpoints, are
/// represented exactly in four disjoint pieces. Every nonempty intersection
/// has an extent representable by the signed-i64 target-language iteration
/// ABI. No allocation of a candidate list or global fixed search cap occurs.
/// The enclosing native execution grant suspends execution when necessary.
fn segment(domain:Value,lower:i64,upper:i64,initial:Value,next:&impl Fn(Value)->Value,existential:bool)->Value{
 let ordinal=v("source_interval_ordinal");let state=v("source_interval_state");let choice=integer("add",g(v("source_segment"),"/lower"),ordinal);
 let step=bind(vec![("source_segment_solution",next(choice))],combine(state.clone(),v("source_segment_solution"),existential));
 let extent=integer("add",integer("sub",g(v("source_segment"),"/upper"),g(v("source_segment"),"/lower")),cn(json!(1)));
 let iter=json!({"op":"iterate","stateName":"source_interval_state","indexName":"source_interval_ordinal","maximum":extent,"condition":running(state,existential),"initial":initial,"body":step});
 bind(vec![("source_segment",intersection(domain,cn(json!(lower)),cn(json!(upper))))],iff(g(v("source_segment"),"/empty"),initial,g(iter,"/state")))
}
pub(super) fn enumerate(domain:Value,declared_lower:i64,declared_upper:i64,next:&impl Fn(Value)->Value,existential:bool)->Value{
 // A formerly admitted small declared range stays a single iteration.
 // Source intersection cannot expand it, so no additional runtime branches
 // or extent arithmetic beyond that single safe signed interval are needed.
 if declared_upper as i128-declared_lower as i128+1<=i64::MAX as i128{return segment(domain,declared_lower,declared_upper,dbefore(),next,existential);}
 let ranges=[(i64::MIN,i64::MIN),(i64::MIN+1,-1),(0,i64::MAX-1),(i64::MAX,i64::MAX)];
 let mut bindings=vec![json!({"name":"source_interval_result_0","value":dbefore()})];for(i,(lo,hi))in ranges.into_iter().enumerate(){let prior=v(&format!("source_interval_result_{i}"));let body=iff(running(prior.clone(),existential),segment(domain.clone(),lo,hi,prior.clone(),next,existential),prior);bindings.push(json!({"name":format!("source_interval_result_{}",i+1),"value":body}));}
 json!({"op":"let","bindings":bindings,"body":v("source_interval_result_4")})
}
