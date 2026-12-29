//! Independent requirement witness construction over exact source-derived
//! conditions. Numeric difference constraints are solved jointly rather than
//! repeatedly mutating one field from a stale value of another. Other typed
//! conditions participate in metered competing assignments. A returned witness
//! always satisfies every original condition and public type; failure to find
//! one is NOT proof that the original objective is impossible.
use super::{condition_covers,source_projection};
use super::super::transfer_learning::Budget;
use serde_json::{json,Value};
use std::{collections::{BTreeMap,BTreeSet},sync::atomic::{AtomicBool,Ordering}};
type Path=Vec<String>;
type R<T>=Result<T,String>;
fn path(row:&Value)->Option<Path>{row.as_array()?.iter().map(|v|v.as_str().map(str::to_owned)).collect()}
fn field<'a>(mut schema:&'a Value,path:&Path)->Option<&'a Value>{for name in path{if schema["kind"]!="record"{return None;}schema=schema["fields"].get(name)?;}Some(schema)}
fn at<'a>(mut v:&'a Value,path:&Path)->Option<&'a Value>{for name in path{v=v.get(name)?;}Some(v)}
fn assign(v:&mut Value,path:&Path,value:Value)->Option<()>{let (last,parents)=path.split_last()?;let mut v=v;for name in parents{v=v.get_mut(name)?;}v.as_object_mut()?.insert(last.clone(),value);Some(())}
fn remove(v:&mut Value,path:&Path)->Option<()>{let (last,parents)=path.split_last()?;let mut v=v;for name in parents{let Some(x)=v.get_mut(name)else{return Some(());};v=x;}v.as_object_mut()?.remove(last);Some(())}
fn ensure<F>(v:&mut Value,shape:&Value,path:&Path,seed:u64,make:&F)->Option<()>where F:Fn(&Value,u64)->Option<Value>{let mut shape=shape;let mut current=v;for(i,name)in path.iter().enumerate(){shape=shape["fields"].get(name)?;let obj=current.as_object_mut()?;if !obj.contains_key(name){obj.insert(name.clone(),make(shape,seed.wrapping_add(i as u64))?);}current=obj.get_mut(name)?;}Some(())}
fn alive(b:&mut Budget,c:&AtomicBool,work:u64)->R<()>{if c.load(Ordering::Acquire){return Err("E_CANCELLED: original relational requirement witness".into());}b.spend(1,work.max(1))}
fn opposite(op:&str)->Option<&'static str>{Some(match op{"eq"=>"ne","ne"=>"eq","gt"=>"le","ge"=>"lt","lt"=>"ge","le"=>"gt","present"=>"absent","absent"=>"present",_=>return None})}
#[derive(Clone,Copy)]struct Edge{from:usize,to:usize,weight:i128}
#[derive(Clone,Copy)]struct Term{variable:usize,offset:i128}
fn less(a:Term,z:Term,strict:bool)->Option<Edge>{Some(Edge{from:z.variable,to:a.variable,weight:z.offset.checked_sub(a.offset)?.checked_sub(if strict{1}else{0})?})}
fn relation(op:&str,a:Term,z:Term)->Option<(Vec<Edge>,Option<[Edge;2]>)>{Some(match op{
 "lt"=>(vec![less(a,z,true)?],None),"le"=>(vec![less(a,z,false)?],None),"gt"=>(vec![less(z,a,true)?],None),"ge"=>(vec![less(z,a,false)?],None),"eq"=>(vec![less(a,z,false)?,less(z,a,false)?],None),"ne"=>(vec![],Some([less(a,z,true)?,less(z,a,true)?])),_=>return None})}
fn potential(n:usize,edges:&[Edge],extra:&[Edge],b:&mut Budget,c:&AtomicBool)->R<Option<Vec<i128>>>{let mut values=vec![0i128;n];for round in 0..n{alive(b,c,(edges.len()+extra.len())as u64)?;let mut changed=false;for row in edges.iter().chain(extra){let next=values[row.from].checked_add(row.weight).ok_or("E_RESOURCE: exact original numeric requirement extent")?;if next<values[row.to]{values[row.to]=next;changed=true;}}if !changed{let zero=values[0];for value in &mut values{*value=value.checked_sub(zero).ok_or("E_RESOURCE: exact original numeric requirement normalization")?;}return Ok(Some(values));}if round+1==n{return Ok(None);}}Ok(None)}
fn integer_shape(shape:&Value)->bool{shape["kind"]=="integer"}
fn exact_integer(row:&Value,shape:&Value)->bool{row["numericPolicy"]!="finite-ecmascript-number"&&path(&row["path"]).and_then(|p|field(shape,&p)).is_some_and(integer_shape)&&row.get("valueExpression").map_or_else(||row["value"].as_i64().is_some(),|x|x["op"]=="input-field"&&path(&x["path"]).and_then(|p|field(shape,&p)).is_some_and(integer_shape))}
/// Difference-system feasibility uses integral potentials, including exact
/// declared range bounds; disjunctive non-equalities branch in either
/// direction. No fixed magnitude search or sequence of guesses is required.
fn integer_model(shape:&Value,conditions:&[Value],seed:u64,base:&Value,b:&mut Budget,c:&AtomicBool)->R<Option<BTreeMap<Path,Value>>>{
 let mut ids=BTreeMap::<Path,usize>::new();let rows=conditions.iter().filter(|row|exact_integer(row,shape)).collect::<Vec<_>>();for row in &rows{for p in std::iter::once(&row["path"]).chain(row.get("valueExpression").map(|v|&v["path"])){let Some(p)=path(p)else{return Ok(None);};let next=ids.len()+1;ids.entry(p).or_insert(next);}}
 if ids.is_empty(){return Ok(Some(BTreeMap::new()));}let mut edges=Vec::new();let mut alternatives=Vec::new();
 for (p,id) in &ids{let Some(s)=field(shape,p)else{return Ok(None);};let a=s["minimum"].as_i64().unwrap_or(i64::MIN)as i128;let z=s["maximum"].as_i64().unwrap_or(i64::MAX)as i128;if a>z{return Ok(None);}edges.push(Edge{from:*id,to:0,weight:-a});edges.push(Edge{from:0,to:*id,weight:z});}
 for row in rows{let Some(p)=path(&row["path"])else{return Ok(None);};let t=Term{variable:ids[&p],offset:0};let z=if let Some(v)=row.get("valueExpression"){let Some(p)=path(&v["path"])else{return Ok(None);};Term{variable:ids[&p],offset:0}}else{let Some(v)=row["value"].as_i64()else{return Ok(None);};Term{variable:0,offset:v as i128}};let Some((mut required,choice))=relation(row["operator"].as_str().unwrap_or(""),t,z)else{return Ok(None);};edges.append(&mut required);if let Some(choice)=choice{alternatives.push(choice);}}
 b.memory(&json!({"exactIntegerVariables":ids.keys().collect::<Vec<_>>(),"exactConstraintEdgeCount":edges.len(),"exactAlternatingRelationCount":alternatives.len()}))?;
 let mut selected=Vec::<Edge>::new();let mut positions=vec![0u8;alternatives.len()];let mut depth=0usize;
 let values=loop{let feasible=potential(ids.len()+1,&edges,&selected,b,c)?;if let Some(v)=feasible{if depth==alternatives.len(){break v;}if positions[depth]<2{let which=((positions[depth]as u64).wrapping_add(seed.rotate_left((depth%64)as u32))%2)as usize;positions[depth]+=1;selected.push(alternatives[depth][which]);depth+=1;continue;}}
  if depth<positions.len(){positions[depth]=0;}if depth==0{return Ok(None);}depth-=1;selected.pop();if positions[depth]<2{let which=((positions[depth]as u64).wrapping_add(seed.rotate_left((depth%64)as u32))%2)as usize;positions[depth]+=1;selected.push(alternatives[depth][which]);depth+=1;}
 };
 // Seek a second meaningful feasible boundary assignment, without relaxing
 // any original condition. Pin one typed source field if its independent
 // seed value is compatible with the complete constraint system.
 let mut values=values;if let Some((p,id))=ids.iter().nth((seed%(ids.len()as u64))as usize){if let Some(n)=at(base,p).and_then(Value::as_i64){let t=Term{variable:*id,offset:0};let z=Term{variable:0,offset:n as i128};if let Some((mut pin,_))=relation("eq",t,z){let start=selected.len();selected.append(&mut pin);if let Some(v)=potential(ids.len()+1,&edges,&selected,b,c)?{values=v;}selected.truncate(start);}}}
 let mut result=BTreeMap::new();for(p,id)in ids{let n=i64::try_from(values[id]).map_err(|_|"E_INTEGRITY: original integer requirement assignment exceeds source range")?;result.insert(p,json!(n));}Ok(Some(result))
}
struct Domain{path:Path,values:Vec<Value>,degree:usize}
fn literal_neighbors(value:&Value,seed:u64)->Vec<Value>{let mut out=vec![value.clone()];if let Some(n)=value.as_i64(){if let Some(v)=n.checked_sub(1){out.push(json!(v));}if let Some(v)=n.checked_add(1){out.push(json!(v));}}if let Some(n)=value.as_f64(){let step=(n.abs()*f64::EPSILON).max(f64::MIN_POSITIVE);for v in [n-step,n+step]{if v.is_finite(){out.push(json!(v));}}}if let Some(s)=value.as_str(){out.push(json!(format!("{s}{seed}")));}if let Some(v)=value.as_bool(){out.push(json!(!v));}out}
fn solve<F>(shape:&Value,conditions:&[Value],seed:u64,mut base:Value,make:&F,b:&mut Budget,c:&AtomicBool)->R<Option<Value>>where F:Fn(&Value,u64)->Option<Value>{
 let mut paths=BTreeMap::<Path,usize>::new();let mut absent=BTreeSet::<Path>::new();let mut literals=Vec::new();let mut compared=BTreeSet::new();
 for row in conditions{alive(b,c,1)?;let Some(p)=path(&row["path"])else{return Ok(None);};if p.is_empty()||field(shape,&p).is_none(){return Ok(None);}if row["operator"]=="absent"{absent.insert(p);continue;}*paths.entry(p.clone()).or_default()+=1;if row["operator"]!="present"{compared.insert(p.clone());}if let Some(r)=row.get("valueExpression"){if r["op"]!="input-field"{return Ok(None);}let Some(p)=path(&r["path"])else{return Ok(None);};if p.is_empty()||field(shape,&p).is_none(){return Ok(None);}*paths.entry(p.clone()).or_default()+=1;compared.insert(p);}else if let Some(v)=row.get("value"){literals.extend(literal_neighbors(v,seed));}}
 for p in paths.keys(){if absent.iter().any(|a|p.starts_with(a)){return Ok(None);}if ensure(&mut base,shape,p,seed,make).is_none(){return Ok(None);}}for p in &absent{if remove(&mut base,p).is_none(){return Ok(None);}}
 if conditions.iter().all(|row|condition_covers(row,&base))&&source_projection::matches_value_shape(shape,&base)?{return Ok(Some(base));}
 let Some(integers)=integer_model(shape,conditions,seed,&base,b,c)?else{return Ok(None);};for(p,value)in &integers{if assign(&mut base,p,value.clone()).is_none(){return Ok(None);}}
 if conditions.iter().all(|row|condition_covers(row,&base))&&source_projection::matches_value_shape(shape,&base)?{return Ok(Some(base));}
 // Non-integer or mixed constraints retain a typed search over values
 // derived from original compared data, source literals, and independent
 // typed boundaries. This is intentionally not an unsatisfiability proof.
 let mut domains=Vec::new();let mut observed=literals;observed.extend(paths.keys().filter_map(|p|at(&base,p).cloned()));let count=paths.len().saturating_add(conditions.len()).saturating_add(1);let mut bytes=0u64;
 for (p,degree) in paths{if !compared.contains(&p){continue;}alive(b,c,1)?;let Some(s)=field(shape,&p)else{return Ok(None);};let mut values=Vec::new();let mut unique=BTreeSet::new();let original=at(&base,&p).cloned();let source=original.into_iter().chain(observed.iter().cloned()).chain((0..count).filter_map(|i|make(s,seed.wrapping_add(i as u64))));
  for value in source{alive(b,c,1)?;if !source_projection::matches_value_shape(s,&value)?{continue;}let key=value.to_string();if unique.insert(key.clone()){bytes=bytes.saturating_add(key.len()as u64+128);if bytes>b.memory_limit()/8{return Err("E_RESOURCE: original typed requirement witness domain inventory".into());}values.push(value);}}
  if values.is_empty(){return Ok(None);}domains.push(Domain{path:p,values,degree});}
 domains.sort_by_key(|r|(r.values.len(),std::cmp::Reverse(r.degree),r.path.clone()));let mut positions=vec![0usize;domains.len()];let mut depth=0usize;let mut assigned=BTreeMap::<Path,Value>::new();
 loop{alive(b,c,(conditions.len()+assigned.len())as u64)?;if depth==domains.len(){let mut input=base.clone();let materialized=assigned.iter().all(|(p,v)|assign(&mut input,p,v.clone()).is_some());if materialized&&conditions.iter().all(|row|condition_covers(row,&input))&&source_projection::matches_value_shape(shape,&input)?{return Ok(Some(input));}if depth==0{return Ok(None);}depth-=1;assigned.remove(&domains[depth].path);continue;}
  let d=&domains[depth];if positions[depth]>=d.values.len(){positions[depth]=0;assigned.remove(&d.path);if depth==0{return Ok(None);}depth-=1;assigned.remove(&domains[depth].path);continue;}
  let value=d.values[positions[depth]].clone();positions[depth]+=1;assigned.insert(d.path.clone(),value);
  // Reconstruct from the original base for each partial assignment. This
  // avoids stale fields from another branch and applies parent record
  // assignments before children. Do not prune an ancestor condition until
  // all its overlapping fields have actually been assigned.
  let mut input=base.clone();let materialized=assigned.iter().all(|(p,v)|assign(&mut input,p,v.clone()).is_some());
  let ready=|p:&Path|compared.iter().filter(|q|q.starts_with(p)||p.starts_with(q)).all(|q|assigned.contains_key(q));
  let compatible=materialized&&conditions.iter().all(|row|{let Some(p)=path(&row["path"])else{return false;};let complete=ready(&p)&&row.get("valueExpression").is_none_or(|r|path(&r["path"]).is_some_and(|p|ready(&p)));!complete||condition_covers(row,&input)});if compatible{depth+=1;}else{assigned.remove(&d.path);}
 }
}
/// Source requirements are the sole semantics. For contrastive probes,
/// preserve every other original predicate and negate exactly one.
pub(super) fn construct<F>(shape:&Value,conditions:&[Value],negate:Option<usize>,seed:u64,base:Value,make:F,b:&mut Budget,c:&AtomicBool)->R<Option<Value>>where F:Fn(&Value,u64)->Option<Value>{let mut rows=conditions.to_vec();if let Some(i)=negate{let Some(row)=rows.get_mut(i)else{return Ok(None);};let Some(op)=opposite(row["operator"].as_str().unwrap_or(""))else{return Ok(None);};row["operator"]=json!(op);}solve(shape,&rows,seed,base,&make,b,c)}
