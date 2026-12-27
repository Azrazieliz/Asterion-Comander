//! Representation-neutral relational concept graph from actual authored
//! source rules. Explicit record/array container layouts may differ; one
//! original predicate retains consistent argument role slots across every
//! occurrence, and repeated source variables/constants retain coidentity.
//! Role-slot identities may be permuted between independent source domains,
//! but never separately within repeated occurrences of one predicate.
use super::{Graph,term,Rule,Value,BTreeMap};
const MARKER:&str="representation-neutral-relational-role-topology";
pub(super) fn neutral(g:&Graph)->bool{g.labels.iter().any(|label|label==MARKER)}
fn variable(v:&Value)->bool{v.as_object().is_some_and(|o|o.len()==1&&o.get("var").is_some_and(Value::is_string))}
fn flatten<'a>(v:&'a Value,path:&str,terms:&mut Vec<&'a Value>,paths:&mut Vec<String>,depth:u8)->Option<()>{
 if depth>64{return None;}
 if !variable(v){match v{
  Value::Object(o)if !o.is_empty()=>{for(k,x)in o{let key=k.replace('~',"~0").replace('/',"~1");flatten(x,&format!("{path}/field:{key}"),terms,paths,depth+1)?;}return Some(());},
  Value::Array(a)if !a.is_empty()=>{for(i,x)in a.iter().enumerate(){flatten(x,&format!("{path}/item:{i}"),terms,paths,depth+1)?;}return Some(());},
  _=>{}
 }}
 terms.push(v);paths.push(path.to_owned());Some(())
}
pub(super) fn graph(rule:&Rule)->Option<Graph>{
 let mut g=Graph{labels:vec![],edges:vec![]};g.node(MARKER.into());let mut terms=BTreeMap::new();
 let mut predicates=BTreeMap::<(String,usize),(Vec<String>,usize,Vec<usize>)>::new();
 for(a,head)in std::iter::once((&rule.conclusion,true)).chain(rule.premises.iter().map(|a|(a,false))){
  let mut leaves=vec![];let mut paths=vec![];for(i,v)in a.arguments.iter().enumerate(){flatten(v,&format!("argument:{i}"),&mut leaves,&mut paths,0)?;}
  let key=(a.predicate.clone(),a.arguments.len());
  let (predicate,slots)=if let Some((old,p,slots))=predicates.get(&key){if old!=&paths{return None;}(*p,slots.clone())}else{
   let p=g.node(format!("predicate-role:{}",leaves.len()));let mut slots=vec![];
   for _ in &leaves{let slot=g.node("predicate-argument-role-slot".into());g.edge(p,slot,"role-slot".into());slots.push(slot);}
   predicates.insert(key,(paths,p,slots.clone()));(p,slots)
  };
  let atom=g.node(format!("{}:{}:{}",if head{"conclusion"}else{"premise"},a.negative,leaves.len()));g.edge(atom,predicate,"predicate".into());
  for(v,slot)in leaves.into_iter().zip(slots){
   let binding=g.node("predicate-argument-occurrence".into());let term_id=term(&mut g,v,&mut terms,false);
   g.edge(atom,binding,"argument-role".into());g.edge(binding,slot,"slot".into());g.edge(binding,term_id,"value".into());
  }
 }
 g.edges.sort();Some(g)
}
/// Reconstruct a representative positional executable pattern using one
/// fixed local order of role slots for each predicate. The graph's
/// isomorphism deliberately permits a consistent cross-source permutation,
/// not an independent arbitrary permutation for each premise occurrence.
pub(super) fn role_arguments(g:&Graph,atom:usize,predicate:usize,arity:usize)->Option<Vec<usize>>{
 let mut slots=g.edges.iter().filter(|(from,_,kind)|*from==predicate&&kind=="role-slot").map(|(_,to,_)|*to).collect::<Vec<_>>();slots.sort_unstable();slots.dedup();
 if slots.len()!=arity{return None;}
 let bindings=g.edges.iter().filter(|(from,_,kind)|*from==atom&&kind=="argument-role").map(|(_,to,_)|*to).collect::<Vec<_>>();
 if bindings.len()!=arity{return None;}
 let mut terms=BTreeMap::new();
 for binding in bindings{
  let assigned=g.edges.iter().filter(|(from,_,kind)|*from==binding&&kind=="slot").map(|(_,to,_)|*to).collect::<Vec<_>>();
  let values=g.edges.iter().filter(|(from,_,kind)|*from==binding&&kind=="value").map(|(_,to,_)|*to).collect::<Vec<_>>();
  if assigned.len()!=1||values.len()!=1||!slots.contains(&assigned[0])||terms.insert(assigned[0],values[0]).is_some(){return None;}
 }
 slots.iter().map(|slot|terms.get(slot).copied()).collect()
}
