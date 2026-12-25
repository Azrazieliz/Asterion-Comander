//! Exact typed symbolic input partition for independently entered pure Rust
//! Boolean source programs. Within the admitted expression algebra, each
//! program's result is constant on every cell induced by all actual literal
//! comparisons and the relative order/equality types of related inputs. Integers and strings are not reduced to sampled values;
//! complete cell coverage witnesses the whole declared typed domain. No
//! unproved arithmetic, mixed scalar kinds, hidden state or ambient
//! effects are admitted.
#[path="source_relational_partition.rs"] mod relational;
use super::{analysis,digest,nonempty,resident_bytes};
use serde_json::{json,Value};
use std::{collections::{BTreeMap,BTreeSet},sync::atomic::{AtomicBool,Ordering}};
#[derive(Clone,Debug,PartialEq,Eq)]enum Scalar{Input(usize),Literal(Value)}
#[derive(Clone,Debug,PartialEq,Eq)]enum Class{Boolean,Scalar(Scalar)}
#[derive(Clone)]pub(super) struct Evidence{relations:BTreeSet<(usize,usize)>,types:Vec<String>,numbers:Vec<BTreeSet<i128>>,strings:Vec<BTreeSet<String>>,pub proof:Value}
fn number(v:&Value)->Option<i128>{v.as_i64().map(i128::from).or_else(||v.as_u64().map(i128::from))}
fn bounds(ty:&str)->Option<(i128,i128)>{Some(match ty{"i64"=>(i64::MIN as i128,i64::MAX as i128),"u64"=>(0,u64::MAX as i128),"i32"=>(i32::MIN as i128,i32::MAX as i128),"u32"=>(0,u32::MAX as i128),"usize"=>(0,usize::MAX as i128),_=>return None})}
fn integer(n:i128)->Result<Value,String>{if let Ok(v)=i64::try_from(n){Ok(json!(v))}else{Ok(json!(u64::try_from(n).map_err(|_|"E_TYPE: symbolic original integer domain boundary")?))}}
fn check_bool(c:Class)->Result<(),String>{if c==Class::Boolean{Ok(())}else{Err("E_UNSUPPORTED: complete symbolic source partition requires a typed Boolean expression".into())}}
fn compare(a:Class,b:Class,op:&str,numeric:&Value,evidence:&mut Evidence)->Result<Class,String>{
 if !matches!(op,"eq"|"ne"|"lt"|"le"|"gt"|"ge"|"in"){return Err("E_UNSUPPORTED: symbolic original source comparison operator".into());}let equality=matches!(op,"eq"|"ne"|"in");if !numeric.is_null()&&numeric!="exact-real"{return Err("E_UNSUPPORTED: symbolic original source comparison numeric policy".into());}
 match(a,b){
  (Class::Boolean,Class::Boolean)if equality=>(),
  (Class::Scalar(Scalar::Input(i)),Class::Scalar(Scalar::Input(j)))=>{
   let ty=&evidence.types[i];if ty!=&evidence.types[j]||(!equality&&(ty=="&str"||numeric!="exact-real")){return Err("E_UNSUPPORTED: distinct scalar inputs require equal source types and exact integer ordering or string equality".into());}
   if i!=j{evidence.relations.insert((i.min(j),i.max(j)));}
  },
  (Class::Scalar(Scalar::Literal(_)),Class::Scalar(Scalar::Literal(_)))=>(),
  (Class::Scalar(Scalar::Input(i)),Class::Scalar(Scalar::Literal(v)))|(Class::Scalar(Scalar::Literal(v)),Class::Scalar(Scalar::Input(i)))=>{
   let ty=evidence.types.get(i).ok_or("E_SCOPE: original typed symbolic formal index")?;if ty=="&str"{if !equality{return Err("E_UNSUPPORTED: string ordering is not a symbolic equality partition".into());}evidence.strings[i].insert(v.as_str().ok_or("E_TYPE: original typed string comparison literal")?.to_owned());}
   else{let(lo,hi)=bounds(ty).ok_or("E_TYPE: original symbolic scalar formal projection")?;let n=number(&v).ok_or("E_TYPE: original symbolic integer comparison literal")?;if n<lo||n>hi{return Err("E_TYPE: original symbolic comparison literal outside declared integer domain".into());}evidence.numbers[i].insert(n);}
  },
  _=>return Err("E_UNSUPPORTED: symbolic equivalence cannot establish a constant cell for distinct input relations or nonmatching values".into()),
 }Ok(Class::Boolean)
}
fn expression(node:&Value,params:&[String],locals:&BTreeMap<String,Class>,evidence:&mut Evidence,cancel:&AtomicBool,depth:usize)->Result<Class,String>{
 if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: native exact symbolic source partition proof".into());}if depth>256{return Err("E_RESOURCE: native symbolic source expression depth".into());}let op=nonempty(node,"op")?;
 Ok(match op.as_str(){
  "input"=>{let path=node["path"].as_str().and_then(|v|v.strip_prefix('/')).filter(|v|!v.contains('/')&&!v.contains('~')).ok_or("E_UNSUPPORTED: symbolic source input must be an exact original named scalar formal")?;let i=params.iter().position(|v|v==path).ok_or("E_SCOPE: symbolic input not in exact source formal signature")?;if evidence.types[i]=="bool"{Class::Boolean}else{Class::Scalar(Scalar::Input(i))}},
  "const"=>{let value=&node["value"];if value.is_boolean(){Class::Boolean}else if value.is_string()||number(value).is_some(){Class::Scalar(Scalar::Literal(value.clone()))}else{return Err("E_UNSUPPORTED: symbolic source inert scalar constant profile".into());}},
  "var"=>locals.get(&nonempty(node,"name")?).cloned().ok_or("E_SCOPE: symbolic source lexical value not bound")?,
  "let"=>{let mut nested=locals.clone();for binding in node["bindings"].as_array().ok_or("E_SCOPE: symbolic source ordered lexical bindings")?{let name=nonempty(binding,"name")?;let value=expression(&binding["value"],params,&nested,evidence,cancel,depth+1)?;nested.insert(name,value);}expression(&node["body"],params,&nested,evidence,cancel,depth+1)?},
  "not"=>{check_bool(expression(&node["value"],params,locals,evidence,cancel,depth+1)?)?;Class::Boolean},
  "and"|"or"=>{for item in node["items"].as_array().ok_or("E_SCOPE: symbolic source ordered Boolean operands")?{check_bool(expression(item,params,locals,evidence,cancel,depth+1)?)?;}Class::Boolean},
  "if"=>{check_bool(expression(&node["condition"],params,locals,evidence,cancel,depth+1)?)?;let a=expression(&node["then"],params,locals,evidence,cancel,depth+1)?;let b=expression(&node["else"],params,locals,evidence,cancel,depth+1)?;if a!=b{return Err("E_UNSUPPORTED: symbolic source conditional changes nonBoolean scalar class".into());}a},
  "compare"=>{let args=node["args"].as_array().filter(|v|v.len()==2).ok_or("E_SCOPE: symbolic source comparison arity")?;let operator=nonempty(node,"operator")?;let rhs=if operator=="in"{if args[1]["op"]!="array"{return Err("E_UNSUPPORTED: symbolic raw equality requires exact singleton membership".into());}args[1]["items"].as_array().filter(|v|v.len()==1).ok_or("E_UNSUPPORTED: symbolic raw equality requires exact singleton membership")?.first().unwrap()}else{&args[1]};let a=expression(&args[0],params,locals,evidence,cancel,depth+1)?;let b=expression(rhs,params,locals,evidence,cancel,depth+1)?;compare(a,b,&operator,&node["numeric"],evidence)?},
  _=>return Err(format!("E_UNSUPPORTED: symbolic source partition has no complete abstraction proof for {op}")),
 })
}
pub(super) fn admit(program:&Value,params:&[String],types:&[Value],cancel:&AtomicBool)->Result<Evidence,String>{
 analysis::pure_closed(program)?;if !program["functions"].as_object().is_some_and(|v|v.is_empty())||params.len()!=types.len()||params.is_empty()||params.len()>16{return Err("E_SCOPE: independently entered typed scalar source predicate profile".into());}let types=types.iter().map(|t|t.as_str().filter(|v|matches!(*v,"bool"|"&str")||bounds(v).is_some()).map(str::to_owned).ok_or("E_UNSUPPORTED: complete symbolic source partition supports exact typed Boolean/string/integer formals".into())).collect::<Result<Vec<_>,String>>()?;let mut evidence=Evidence{relations:BTreeSet::new(),numbers:vec![BTreeSet::new();types.len()],strings:vec![BTreeSet::new();types.len()],types:types.clone(),proof:Value::Null};check_bool(expression(&program["body"],params,&BTreeMap::new(),&mut evidence,cancel,0)?)?;evidence.proof=json!({"actualOriginalProgramDigest":digest("control.engineering.source",program)?,"actualOriginalTypedFormals":params,"actualOriginalFormalTypes":types,"literalIntegerThresholds":evidence.numbers.iter().map(|v|v.iter().map(|n|integer(*n)).collect::<Result<Vec<_>,_>>()).collect::<Result<Vec<_>,_>>()?,"literalStringEqualityValues":evidence.strings,"actualDistinctPositionalSourceRelations":evidence.relations,"admittedAlgebra":"immutable typed input/literal aliases, Boolean local bindings, not/and/or, conditionals, exact scalar literal comparisons, exact same-typed integer order and string equality relations; no arithmetic","staticResultConstantWithinEachInducedCell":true});Ok(evidence)
}
/// A label-free domain covering every ordering/equality pattern of same-typed
/// original arguments. It may refine an admitted source that has no scalar
/// literal cut points; a finite set of observed answers alone cannot admit it.
pub(super) fn role_domain(types:&[Value],maximum:usize,memory:u64,cancel:&AtomicBool)->Result<Value,String>{let ts=types.iter().map(|t|t.as_str().filter(|v|matches!(*v,"bool"|"&str")||bounds(v).is_some()).map(str::to_string).ok_or("E_TYPE: relational source role domain")).collect::<Result<Vec<_>,_>>()?;
 if !(2..=6).contains(&ts.len()){return Err("E_RESOURCE: relational source role arity".into());}let mut relations=BTreeSet::new();for i in 0..ts.len(){for j in i+1..ts.len(){if ts[i]==ts[j]&&ts[i]!="bool"{relations.insert((i,j));}}}
 let e=Evidence{relations,types:ts.clone(),numbers:vec![BTreeSet::new();ts.len()],strings:vec![BTreeSet::new();ts.len()],proof:json!({"scope":"complete source-independent role domain; requires separate original source constancy admission; no target or donor answers supplied","allSameTypedRelations":true})};domain(&[e],maximum,memory,cancel)}
fn cells(ty:&str,numbers:&BTreeSet<i128>,strings:&BTreeSet<String>)->Result<Vec<Value>,String>{
 if ty=="bool"{return Ok(vec![json!({"representative":false,"class":{"kind":"boolean-singleton","value":false}}),json!({"representative":true,"class":{"kind":"boolean-singleton","value":true}})]);}
 if ty=="&str"{let mut out=strings.iter().map(|s|json!({"representative":s,"class":{"kind":"string-singleton","value":s}})).collect::<Vec<_>>();let mut other="__asterion_symbolic_other_string_value".to_owned();while strings.contains(&other){other.push('_');}out.push(json!({"representative":other,"class":{"kind":"all-other-strings","excludedExactValues":strings}}));return Ok(out);}
 let (lo,hi)=bounds(ty).ok_or("E_SCOPE: original symbolic integer formal type")?;let mut out=vec![];let mut cursor=lo;for p in numbers{if cursor<*p{out.push(json!({"representative":integer(cursor)?,"class":{"kind":"integer-closed-interval","minimum":integer(cursor)?,"maximum":integer(*p-1)?}}));}out.push(json!({"representative":integer(*p)?,"class":{"kind":"integer-singleton","value":integer(*p)?}}));cursor=*p+1;}if cursor<=hi{out.push(json!({"representative":integer(cursor)?,"class":{"kind":"integer-closed-interval","minimum":integer(cursor)?,"maximum":integer(hi)?}}));}Ok(out)
}
pub(super) fn domain(evidence:&[Evidence],maximum:usize,memory:u64,cancel:&AtomicBool)->Result<Value,String>{
 let first=evidence.first().ok_or("E_SCOPE: original source symbolic domain evidence absent")?;if maximum==0||maximum>4096||evidence.iter().any(|e|e.types!=first.types){return Err("E_SCOPE: exact shared typed original source symbolic domain extent".into());}let components=relational::components(first.types.len(),evidence);let mut axes=vec![];let mut extent=1usize;for(i,ty)in first.types.iter().enumerate(){if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: complete original symbolic source domain construction".into());}let mut n=BTreeSet::new();let mut s=BTreeSet::new();for j in 0..first.types.len(){if components[i]==components[j]{for e in evidence{n.extend(e.numbers[j].iter().copied());s.extend(e.strings[j].iter().cloned());}}}let axis=cells(ty,&n,&s)?;extent=extent.checked_mul(axis.len()).filter(|v|*v<=maximum).ok_or("E_RESOURCE: complete symbolic typed source cell product exceeds grant; no sampled fallback")?;axes.push(axis);}
 let per_cell=axes.iter().map(|axis|axis.iter().map(resident_bytes).collect::<Result<Vec<_>,_>>().map(|v|v.into_iter().max().unwrap_or(0))).collect::<Result<Vec<_>,String>>()?.into_iter().sum::<u64>().saturating_add(512);if per_cell.saturating_mul(extent as u64).saturating_mul(2)>memory/4{return Err("E_RESOURCE: native complete symbolic typed cell evidence workspace".into());}
 let mut product=vec![json!({"representatives":[],"cellClasses":[]})];for axis in &axes{let mut expanded=Vec::with_capacity(product.len()*axis.len());for row in &product{for cell in axis{if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: complete symbolic source cell expansion".into());}let mut next=row.clone();next["representatives"].as_array_mut().unwrap().push(cell["representative"].clone());next["cellClasses"].as_array_mut().unwrap().push(cell["class"].clone());expanded.push(next);}}product=expanded;}
 let has_relations=evidence.iter().any(|e|!e.relations.is_empty());if has_relations{product=relational::refine(product,&components,&first.types,maximum,memory/4,cancel)?;}let extent=product.len();
 let result=json!({"schema":"asterion.control.complete-symbolic-typed-source-domain/1","actualRelatedSourceFormalComponents":components,"relationalRefinementApplied":has_relations,"orderingWitnessConstruction":"all realizable weak orders of integer inputs in each shared interval; all equality partitions of string inputs in each shared complement","originalFormalTypes":first.types,"originalSourcePartitionProofs":evidence.iter().map(|e|&e.proof).collect::<Vec<_>>(),"actualDisjointExhaustiveAxisPartitions":axes,"actualPositionalCellWitnesses":product,"completeSymbolicCellCount":extent,"completeDeclaredTypedScalarDomainCovered":true,"sourceResultProvenConstantWithinEachCell":true,"sampleBasedEquivalenceClaim":false,"targetArchitectureUsizeBits":usize::BITS,"actualHostCompilerQualificationNotEstablished":true});Ok(result)
}
