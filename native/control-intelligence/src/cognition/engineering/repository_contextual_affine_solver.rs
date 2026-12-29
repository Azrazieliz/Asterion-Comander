//! Exact simultaneous inverse constraints across multiple unknown source
//! invocations. Sparse rational elimination derives only mathematically
//! fixed values; free variables, nonintegral results and contradictory
//! original source observations are not turned into training labels.
use super::*;
use num_bigint::BigInt;
use num_rational::BigRational;
use num_traits::{Zero,ToPrimitive};

type Scalar=BigRational;
#[derive(Clone)]struct Row{terms:BTreeMap<Place,Scalar>,right:Scalar}
fn scalar(n:i64)->Scalar{Scalar::from_integer(BigInt::from(n))}
fn bits(x:&Scalar)->u64{x.numer().bits().saturating_add(x.denom().bits()).saturating_add(32)}
fn charge(x:&Scalar,z:&Scalar,b:&mut Budget,c:&AtomicBool)->R<()>{if c.load(Ordering::Acquire){return Err("E_CANCELLED: exact original contextual equation elimination".into());}b.spend(1,(bits(x).saturating_mul(bits(z))/64).max(1))}
fn affine_big(v:&Expr,bindings:&BTreeMap<Place,Value>,b:&mut Budget,c:&AtomicBool)->R<Option<(Scalar,BTreeMap<Place,Scalar>)>>{
 if c.load(Ordering::Acquire){return Err("E_CANCELLED: original contextual affine source extraction".into());}b.spend(1,1)?;
 if let Some(value)=assigned(v,bindings){return Ok(value.as_i64().map(|n|(scalar(n),BTreeMap::new())));}
 Ok(match v{
  Expr::Unknown(place)=>Some((scalar(0),BTreeMap::from([(place.clone(),scalar(1))]))),
  Expr::Int(op,args)=>{if op=="add"&&args.len()>2{let mut constant=scalar(0);let mut terms=BTreeMap::<Place,Scalar>::new();for term in args{let Some((a,rows))=affine_big(term,bindings,b,c)?else{return Ok(None);};charge(&constant,&a,b,c)?;constant+=a;for(k,n)in rows{let old=terms.entry(k).or_insert_with(Scalar::zero);charge(old,&n,b,c)?;*old+=n;}}terms.retain(|_,n|!n.is_zero());return Ok(Some((constant,terms)));}let Some((a,mut left))=affine_big(&args[0],bindings,b,c)?else{return Ok(None);};let Some((z,right))=affine_big(&args[1],bindings,b,c)?else{return Ok(None);};
   match op.as_str(){
    "add"|"sub"=>{let sign=scalar(if op=="add"{1}else{-1});for(k,v)in right{let prior=left.entry(k).or_insert_with(Scalar::zero);charge(prior,&v,b,c)?;*prior+=v*sign.clone();}left.retain(|_,v|!v.is_zero());charge(&a,&z,b,c)?;Some((a+z*sign,left))},
    "mul" if left.is_empty()=>{let mut terms=BTreeMap::new();for(k,v)in right{charge(&v,&a,b,c)?;let n=v*a.clone();if !n.is_zero(){terms.insert(k,n);}}charge(&a,&z,b,c)?;Some((a*z,terms))},
    "mul" if right.is_empty()=>{let mut terms=BTreeMap::new();for(k,v)in left{charge(&v,&z,b,c)?;let n=v*z.clone();if !n.is_zero(){terms.insert(k,n);}}charge(&a,&z,b,c)?;Some((a*z,terms))},
    _=>None
   }
  },_=>None})
}
fn equations(v:&Expr,wanted:&Value,bindings:&BTreeMap<Place,Value>,out:&mut Vec<Row>,b:&mut Budget,c:&AtomicBool)->R<()> {
 if c.load(Ordering::Acquire){return Err("E_CANCELLED: original contextual output equation extraction".into());}b.spend(1,1)?;
 if assigned(v,bindings).is_some(){return Ok(());}
 match v{
  Expr::Record(fields)=>if let Some(row)=wanted.as_object(){for(k,x)in fields{if let Some(z)=row.get(k){equations(x,z,bindings,out,b,c)?;}}},
  Expr::Array(fields)=>if let Some(row)=wanted.as_array(){for(x,z)in fields.iter().zip(row){equations(x,z,bindings,out,b,c)?;}},
  Expr::Int(_,_)|Expr::Unknown(_)=>if let Some(n)=wanted.as_i64(){if let Some((constant,terms))=affine_big(v,bindings,b,c)?{out.push(Row{terms,right:scalar(n)-constant});}},
  _=>{}
 }Ok(())
}
fn memory(rows:&[Row])->u64{rows.iter().map(|r|bits(&r.right)/8+96+r.terms.iter().map(|((_,path),a)|bits(a)/8+path.iter().map(|s|s.len()as u64+32).sum::<u64>()+128).fold(0u64,u64::saturating_add)).fold(0u64,u64::saturating_add)}
fn subtract(row:&mut Row,other:&Row,factor:&Scalar,b:&mut Budget,c:&AtomicBool)->R<()> {
 for(k,v)in &other.terms{charge(v,factor,b,c)?;let current=row.terms.entry(k.clone()).or_insert_with(Scalar::zero);*current-=v.clone()*factor.clone();}
 row.terms.retain(|_,v|!v.is_zero());charge(&other.right,factor,b,c)?;row.right-=other.right.clone()*factor.clone();Ok(())
}
/// Exact equal arguments of the same original pure source callable must
/// have equal results. Propagate actual partial structured bindings before
/// augmenting the affine system with equalities over still unknown roles.
pub(super) fn same_call_bindings(invocations:&[Invocation],bindings:&mut BTreeMap<Place,Value>,b:&mut Budget,c:&AtomicBool)->R<Option<(bool,Vec<(usize,usize)>)>>{
 let mut identical=BTreeMap::<(String,String),usize>::new();let mut pairs=Vec::new();
 for(i,inv)in invocations.iter().enumerate(){if c.load(Ordering::Acquire){return Err("E_CANCELLED: original contextual pure invocation equivalence".into());}b.spend(1,1)?;let Some(args)=inv.args.iter().map(|x|assigned(x,bindings)).collect::<Option<Vec<_>>>()else{continue;};let key=(inv.id.clone(),json!(args).to_string());if let Some(j)=identical.get(&key){pairs.push((*j,i));}else{identical.insert(key,i);}}
 let prior=bindings.clone();let mut changed=false;for(a,z)in &pairs{for((i,path),value)in &prior{b.spend(0,1)?;let other=if i==a{Some(*z)}else if i==z{Some(*a)}else{None};if let Some(j)=other{let Some(new)=bind_value(&(j,path.clone()),value,bindings)else{return Ok(None);};changed|=new;}}}
 Ok(Some((changed,pairs)))
}
pub(super) fn solve(v:&Expr,wanted:&Value,pairs:&[(usize,usize)],bindings:&mut BTreeMap<Place,Value>,b:&mut Budget,c:&AtomicBool)->R<Option<(bool,Value)>>{
 let mut rows=Vec::new();equations(v,wanted,bindings,&mut rows,b,c)?;
 // Include exact functional equalities at every scalar role actually
 // participating in a caller equation; no arbitrary output path is guessed.
 let mut changed=false;let vars=rows.iter().flat_map(|r|r.terms.keys().cloned()).collect::<BTreeSet<_>>();
 for(a,z)in pairs{for (_,path) in vars.iter().filter(|(i,_)|i==a||i==z){b.spend(0,1)?;let left=(*a,path.clone());let right=(*z,path.clone());let l=assigned(&Expr::Unknown(left.clone()),bindings);let r=assigned(&Expr::Unknown(right.clone()),bindings);match(l,r){(None,None)=>rows.push(Row{terms:BTreeMap::from([(left,scalar(1)),(right,scalar(-1))]),right:scalar(0)}),(Some(a),Some(z))if a!=z=>return Ok(None),(Some(value),None)=>{let Some(new)=bind_value(&right,&value,bindings)else{return Ok(None);};changed|=new;},(None,Some(value))=>{let Some(new)=bind_value(&left,&value,bindings)else{return Ok(None);};changed|=new;},_=>{}}}}
 if memory(&rows)>b.memory_limit()/4{return Err("E_RESOURCE: original simultaneous contextual equation matrix memory".into());}
 let original_count=rows.len();let variables=rows.iter().flat_map(|r|r.terms.keys().cloned()).collect::<BTreeSet<_>>();let mut pivots=0usize;
 for variable in &variables{
  if c.load(Ordering::Acquire){return Err("E_CANCELLED: original contextual sparse equation pivot".into());}b.spend(1,1)?;
  let Some(pivot)=(pivots..rows.len()).find(|i|rows[*i].terms.get(variable).is_some_and(|n|!n.is_zero()))else{continue;};rows.swap(pivots,pivot);let divisor=rows[pivots].terms[variable].clone();
  for value in rows[pivots].terms.values_mut(){charge(value,&divisor,b,c)?;*value/=divisor.clone();}charge(&rows[pivots].right,&divisor,b,c)?;rows[pivots].right/=divisor;
  let normalized=rows[pivots].clone();
  for i in 0..rows.len(){if i==pivots{continue;}if let Some(coefficient)=rows[i].terms.get(variable).cloned(){if !coefficient.is_zero(){subtract(&mut rows[i],&normalized,&coefficient,b,c)?;}}}
  pivots+=1;if memory(&rows)>b.memory_limit()/4{return Err("E_RESOURCE: original contextual rational elimination growth".into());}
 }
 let mut solved=Vec::new();for row in rows{if row.terms.is_empty(){if !row.right.is_zero(){return Ok(None);}continue;}if row.terms.len()!=1{continue;}let (key,coefficient)=row.terms.into_iter().next().unwrap();let value=row.right/coefficient;if !value.is_integer(){return Ok(None);}let Some(n)=value.to_integer().to_i64()else{return Ok(None);};let Some(new)=bind_value(&key,&json!(n),bindings)else{return Ok(None);};changed|=new;solved.push(json!({"actualOriginalInvocationRole":key.0,"actualOriginalReturnProjectionPath":key.1,"actualUniquelyEntailedIntegerValue":n}));}
 Ok(Some((changed,json!({"actualOriginalContextualSourceEquationCount":original_count,"actualOriginalUnknownScalarRoleCount":variables.len(),"actualExactRationalEliminationRank":pivots,"actualUniquelySolvedOriginalSourceRoles":solved,"actualFreeRoleValuesNotInvented":true}))))
}
