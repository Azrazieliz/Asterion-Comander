//! Fraction-free elimination of arbitrary coupled original integer output
//! equations. Constructive source expressions remain runtime-checked against
//! the original predicate; nonlinear or representation-overflow cases fall
//! back to the existing general source search rather than guessing.
use super::*;

#[derive(Clone)]
struct Affine{coefficients:BTreeMap<String,i64>,residual:Value}
#[derive(Clone)]
struct Row{coefficients:BTreeMap<String,i64>,rhs:Value,provenance:Value}
fn int_op(op:&str,a:Value,z:Value)->Value{
 if let(Some(a),Some(z))=(a["value"].as_i64().filter(|_|a["op"]=="const"),z["value"].as_i64().filter(|_|z["op"]=="const")){
  let reduced=match op{"add"=>a.checked_add(z),"sub"=>a.checked_sub(z),"mul"=>a.checked_mul(z),_=>None};if let Some(v)=reduced{return cn(json!(v));}
 }
 if (op=="add"||op=="sub")&&z==cn(json!(0))||op=="mul"&&z==cn(json!(1)){return a;}
 if op=="add"&&a==cn(json!(0))||op=="mul"&&a==cn(json!(1)){return z;}
 json!({"op":"integer","operator":op,"args":[a,z]})
}
fn scaled(value:Value,coefficient:i64)->Value{if coefficient==0{cn(json!(0))}else if coefficient==1{value}else{int_op("mul",cn(json!(coefficient)),value)}}
fn scale(mut form:Affine,coefficient:i64)->Option<Affine>{for value in form.coefficients.values_mut(){*value=value.checked_mul(coefficient)?;}form.coefficients.retain(|_,v|*v!=0);form.residual=scaled(form.residual,coefficient);Some(form)}
fn sum(m:Affine,n:Affine,subtract:bool)->Option<Affine>{let mut coefficients=m.coefficients;for(key,value)in n.coefficients{let old=coefficients.get(&key).copied().unwrap_or(0);let next=if subtract{old.checked_sub(value)?}else{old.checked_add(value)?};if next==0{coefficients.remove(&key);}else{coefficients.insert(key,next);}}Some(Affine{coefficients,residual:int_op(if subtract{"sub"}else{"add"},m.residual,n.residual)})}
fn affine(expr:&Value)->Option<Affine>{
 if let Some(path)=output_path(expr){return Some(Affine{coefficients:BTreeMap::from([(path,1)]),residual:cn(json!(0))});}
 if !source_dependent(expr,false){return Some(Affine{coefficients:BTreeMap::new(),residual:expr.clone()});}
 if expr["op"]!="integer"{return None;}
 let args=expr["args"].as_array().filter(|a|a.len()==2)?;
 match expr["operator"].as_str()?{
  "add"|"sub"=>sum(affine(&args[0])?,affine(&args[1])?,expr["operator"]=="sub"),
  "mul"=>{if let Some(n)=args[0]["value"].as_i64().filter(|_|args[0]["op"]=="const"){scale(affine(&args[1])?,n)}
   else if let Some(n)=args[1]["value"].as_i64().filter(|_|args[1]["op"]=="const"){scale(affine(&args[0])?,n)}else{None}},
  _=>None
 }
}
fn row(eq:&Value)->Option<Row>{
 if eq["op"]!="compare"||eq["operator"]!="eq"{return None;}
 let args=eq["args"].as_array().filter(|a|a.len()==2)?;
 // A direct equality of arbitrary records/strings belongs to the existing
 // structural equation mechanism. Algebra is admitted only when original
 // arithmetic actually occurs.
 if !args.iter().any(|a|a["op"]=="integer"||output_path(a).is_some()){return None;}
 let left=affine(&args[0])?;let right=affine(&args[1])?;let rhs=int_op("sub",right.residual.clone(),left.residual.clone());let difference=sum(left,right,true)?;
 if difference.coefficients.is_empty(){return None;}
 Some(Row{coefficients:difference.coefficients,rhs,provenance:eq.clone()})
}
fn isolate(row:&Row,path:&str,allow_exact_division:bool)->Option<Value>{
 let coefficient=*row.coefficients.get(path)?;if coefficient==0{return None;}
 let mut rhs=row.rhs.clone();for(other,n)in &row.coefficients{if other!=path{rhs=int_op("sub",rhs,scaled(reference(other),*n));}}
 if coefficient==1{return Some(rhs);}if coefficient==-1{return Some(int_op("sub",cn(json!(0)),rhs));}
 if !allow_exact_division{return None;}
 let name="predicate_exact_linear_rhs";let value=variable(name);let divisor=cn(json!(coefficient));
 Some(json!({"op":"let","bindings":[{"name":name,"value":rhs}],"body":{"op":"assert","condition":{"op":"compare","operator":"eq","args":[{"op":"integer","operator":"rem","args":[value,divisor]},cn(json!(0))]},"code":"E_ORIGINAL_SOURCE_LINEAR_EQUATION_NONINTEGRAL","value":{"op":"integer","operator":"div","args":[value,divisor]}}}))
}
pub(super) fn isolate_unit(eq:&Value,path:&str)->Option<Value>{
 if eq["op"]!="compare"||eq["operator"]!="eq"{return None;}
 let sides=eq["args"].as_array().filter(|v|v.len()==2)?;
 // The finite search shortcut admits only a single reversible checked
 // operator. If the original equation has a valid represented integer
 // solution, the inverse's single result is that integer. Fraction-free
 // multi-step arithmetic stays in the separately checked constructive
 // alternative rather than risking premature finite-domain pruning.
 for (expr,rhs) in [(&sides[0],&sides[1]),(&sides[1],&sides[0])]{if expr["op"]!="integer"{continue;}let Some(args)=expr["args"].as_array().filter(|v|v.len()==2)else{continue;};
  let left=output_path(&args[0]).as_deref()==Some(path);let right=output_path(&args[1]).as_deref()==Some(path);
  if left==right{continue;}
  match (expr["operator"].as_str(),left){
   (Some("add"),true)=>return Some(int_op("sub",rhs.clone(),args[1].clone())),
   (Some("add"),false)=>return Some(int_op("sub",rhs.clone(),args[0].clone())),
   (Some("sub"),true)=>return Some(int_op("add",rhs.clone(),args[1].clone())),
   (Some("sub"),false)=>return Some(int_op("sub",args[0].clone(),rhs.clone())),
   _=>{}
  }
 }None
}
fn conjuncts(v:&Value,out:&mut Vec<Value>){if v["op"]=="and"{if let Some(items)=v["items"].as_array(){for i in items{conjuncts(i,out);}return;}}out.push(v.clone());}
fn common_divisor(mut a:u64,mut z:u64)->u64{while z!=0{let r=a%z;a=z;z=r;}a.max(1)}
pub(super) fn eliminate(symbolic:&Value,output_shape:&Value,b:&mut Budget,c:&AtomicBool)->R<(Equations,Value)>{
 let mut clauses=Vec::new();conjuncts(symbolic,&mut clauses);
 let mut rows=Vec::<Row>::new();for clause in clauses{if let Some(row)=row(&clause){
  if row.coefficients.keys().all(|p|shape_at(output_shape,p).is_some_and(|s|s["kind"]=="integer")){rows.push(row);}
 }}
 let columns=rows.iter().flat_map(|r|r.coefficients.keys().cloned()).collect::<BTreeSet<_>>();
 let mut pivots=Vec::new();let mut steps=Vec::new();let mut rank=0;
 for column in columns{
  if c.load(Ordering::Acquire){return Err("E_CANCELLED: original affine source elimination".into());}b.spend(1,1)?;
  let candidate=(rank..rows.len()).filter(|i|rows[*i].coefficients.get(&column).is_some_and(|n|*n!=0)).min_by_key(|i|rows[*i].coefficients[&column].unsigned_abs());
  let Some(pivot)=candidate else{continue;};rows.swap(rank,pivot);let p=rows[rank].clone();let pc=p.coefficients[&column];let mut changed=Vec::new();
  for i in rank+1..rows.len(){let Some(rc)=rows[i].coefficients.get(&column).copied().filter(|n|*n!=0)else{continue;};b.spend(1,1)?;
   let gcd=common_divisor(pc.unsigned_abs(),rc.unsigned_abs()) as i128;let row_scale=(pc as i128/gcd)as i64;let pivot_scale=(rc as i128/gcd)as i64;
   let Some(a)=scale(Affine{coefficients:rows[i].coefficients.clone(),residual:rows[i].rhs.clone()},row_scale)else{return Ok((Equations::default(),json!({"actualOriginalLinearCoefficientRepresentationOverflow":true})));};
   let Some(z)=scale(Affine{coefficients:p.coefficients.clone(),residual:p.rhs.clone()},pivot_scale)else{return Ok((Equations::default(),json!({"actualOriginalLinearCoefficientRepresentationOverflow":true})));};
   let Some(next)=sum(a,z,true)else{return Ok((Equations::default(),json!({"actualOriginalLinearCoefficientRepresentationOverflow":true})));};
   if next.coefficients.contains_key(&column){return Err("E_INTEGRITY: original affine elimination did not cancel pivot".into());}
   b.memory(&next.residual)?;let original=rows[i].provenance.clone();
   rows[i]=Row{coefficients:next.coefficients,rhs:next.residual,provenance:json!({"originalRow":original,"pivotRow":p.provenance,"rowScale":row_scale,"pivotScale":pivot_scale,"cancelledOutputPath":column})};changed.push(i);
  }
  steps.push(json!({"originalOutputPivotPath":column,"actualPivotRoleCoefficient":pc,"actualEliminatedDependentEquations":changed}));pivots.push((rank,column));rank+=1;
 }
 let mut equations=Equations::default();for(i,path)in pivots.into_iter().rev(){if let Some(rhs)=isolate(&rows[i],&path,true){equations.add(path,rhs);}}
 let report=json!({"actualOriginalAffineRowCount":rows.len(),"actualOriginalAffineRank":rank,"actualOriginalDerivedFractionFreeEliminationSteps":steps,"actualOriginalReducedRows":rows.iter().map(|r|json!({"coefficients":r.coefficients,"symbolicRhs":r.rhs,"actualOriginalRowDerivation":r.provenance})).collect::<Vec<_>>(),"actualOriginalIntegerDivisibilityChecked":true,"actualOriginalCheckedArithmeticPotentialOverflowRemainsUnqualified":true});b.memory(&report)?;
 Ok((equations,report))
}
