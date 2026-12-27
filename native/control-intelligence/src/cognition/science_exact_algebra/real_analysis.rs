//! Exact univariate real analysis over the existing arbitrary-precision
//! rational polynomial model. Sturm isolation, common-factor exclusion,
//! rational limits and sign intervals carry verifiable mathematical
//! invariants rather than finite floating-point probes.
use super::*;
use std::collections::VecDeque;
type Dense=Vec<Q>;
const MAX_DEGREE:usize=512;
const MAX_BITS:u32=128;

fn trim(p:&mut Dense){while p.last().is_some_and(Zero::is_zero){p.pop();}}
fn degree(p:&Dense)->usize{p.len().saturating_sub(1)}
fn dense(p:&Poly,var:&str,b:&mut Budget)->Result<Dense,String>{
 let mut d=0usize;for mono in p.keys(){if mono.iter().any(|(name,_)|name!=var){return Err("E_UNSUPPORTED: exact univariate real analysis requires resolved original other variables".into());}let e=mono.first().map_or(0,|(_,n)|*n as usize);d=d.max(e);}
 if d>MAX_DEGREE{return Err("E_RESOURCE: native real-analysis polynomial degree extent".into());}
 b.charge((d+1+p.len())as u64)?;let mut result=vec![Q::zero();d+1];for(m,c)in p{result[m.first().map_or(0,|(_,e)|*e as usize)]+=c;}trim(&mut result);check_dense(&result,b)?;Ok(result)
}
fn check_dense(p:&Dense,b:&Budget)->Result<(),String>{let bytes=p.iter().fold(0u64,|sum,q|sum.saturating_add(100+q.numer().bits()/8+q.denom().bits()/8));if bytes.saturating_mul(16)>b.memory{return Err("E_RESOURCE: native real-analysis coefficient memory".into());}Ok(())}
fn check_scalar(q:&Q,b:&Budget)->Result<(),String>{if (q.numer().bits()+q.denom().bits())/8>b.memory/16{return Err("E_RESOURCE: native real-analysis rational extent".into());}Ok(())}
fn eval(p:&Dense,x:&Q,b:&mut Budget)->Result<Q,String>{b.charge(p.len().max(1)as u64)?;let mut y=Q::zero();for a in p.iter().rev(){y=y*x+a;check_scalar(&y,b)?;}Ok(y)}
fn diff(p:&Dense,b:&mut Budget)->Result<Dense,String>{b.charge(p.len()as u64)?;let mut out=p.iter().enumerate().skip(1).map(|(i,c)|c*Q::from_integer(BigInt::from(i))).collect::<Dense>();trim(&mut out);check_dense(&out,b)?;Ok(out)}
fn multiply_dense(a:&Dense,z:&Dense,b:&mut Budget)->Result<Dense,String>{
 if a.is_empty()||z.is_empty(){return Ok(vec![]);}let n=a.len().saturating_add(z.len()).saturating_sub(1);if n>MAX_DEGREE+1{return Err("E_RESOURCE: real-analysis product degree".into());}b.charge((a.len()as u64).saturating_mul(z.len()as u64))?;let mut out=vec![Q::zero();n];for(i,x)in a.iter().enumerate(){for(j,y)in z.iter().enumerate(){out[i+j]+=x*y;check_scalar(&out[i+j],b)?;}}trim(&mut out);check_dense(&out,b)?;Ok(out)
}
fn div_rem(a:&Dense,z:&Dense,b:&mut Budget)->Result<(Dense,Dense),String>{
 if z.is_empty(){return Err("E_DOMAIN: exact polynomial division by zero".into());}let mut rem=a.clone();let mut quotient=vec![Q::zero();a.len().saturating_sub(z.len()).saturating_add(1)];
 while !rem.is_empty()&&rem.len()>=z.len(){b.charge(z.len()as u64)?;let k=rem.len()-z.len();let c=rem.last().unwrap()/z.last().unwrap();check_scalar(&c,b)?;quotient[k]+=&c;for(i,v)in z.iter().enumerate(){rem[k+i]-=&c*v;check_scalar(&rem[k+i],b)?;}trim(&mut rem);}
 trim(&mut quotient);check_dense(&quotient,b)?;check_dense(&rem,b)?;Ok((quotient,rem))
}
fn divide_exact(a:&Dense,z:&Dense,b:&mut Budget)->Result<Dense,String>{let(q,r)=div_rem(a,z,b)?;if !r.is_empty(){return Err("E_INTEGRITY: native exact polynomial division left a remainder".into());}Ok(q)}
fn monic(mut p:Dense,b:&mut Budget)->Result<Dense,String>{if let Some(c)=p.last().cloned(){b.charge(p.len()as u64)?;for v in &mut p{*v/=&c;}}check_dense(&p,b)?;Ok(p)}
fn gcd(mut a:Dense,mut z:Dense,b:&mut Budget)->Result<Dense,String>{while !z.is_empty(){let(_,r)=div_rem(&a,&z,b)?;a=z;z=r;}monic(a,b)}
fn squarefree(p:&Dense,b:&mut Budget)->Result<Dense,String>{if p.len()<2{return Ok(p.clone());}let d=diff(p,b)?;let g=gcd(p.clone(),d,b)?;monic(divide_exact(p,&g,b)?,b)}
// Each next Sturm polynomial is the negative remainder; positive-only
// rescaling preserves the sign sequence. This is not numerical sampling.
fn sturm(p:&Dense,b:&mut Budget)->Result<Vec<Dense>,String>{
 if p.len()<2{return Ok(vec![p.clone()]);}let mut rows=vec![p.clone(),diff(p,b)?];
 while rows.last().is_some_and(|v|!v.is_empty()){
  let n=rows.len();let(_,mut rem)=div_rem(&rows[n-2],&rows[n-1],b)?;if rem.is_empty(){break;}
  let scale=rem.last().unwrap().abs();for c in &mut rem{*c=-c.clone()/&scale;}check_dense(&rem,b)?;rows.push(rem);
 }
 Ok(rows)
}
fn variations(rows:&[Dense],x:&Q,b:&mut Budget)->Result<usize,String>{let mut last=0i8;let mut changes=0;for p in rows{let y=eval(p,x,b)?;let sign=if y.is_positive(){1}else if y.is_negative(){-1}else{0};if sign!=0{if last!=0&&last!=sign{changes+=1;}last=sign;}}Ok(changes)}
fn count(rows:&[Dense],lo:&Q,hi:&Q,b:&mut Budget)->Result<usize,String>{let a=variations(rows,lo,b)?;let z=variations(rows,hi,b)?;a.checked_sub(z).ok_or("E_INTEGRITY: exact Sturm root count order".into())}
fn root_bound(p:&Dense,b:&mut Budget)->Result<Q,String>{let lead=p.last().ok_or("E_DOMAIN: zero polynomial has unbounded roots")?.abs();let mut bound=Q::zero();for a in p.iter().take(p.len()-1){b.charge(1)?;let v=a.abs()/&lead;if v>bound{bound=v;}}Ok(bound+Q::from_integer(BigInt::from(2)))}
#[derive(Clone,Debug)]
struct Root{low:Q,high:Q,exact:bool}
impl Root{fn json(&self)->Value{if self.exact{json!({"kind":"exact-rational","value":rational_text(&self.low),"distinctRealRoots":1})}else{json!({"kind":"certified-real-algebraic-isolation","lower":rational_text(&self.low),"upper":rational_text(&self.high),"distinctRealRoots":1,"endpointsAreNotRoots":true})}}}
/// Isolates every distinct real root of a square-free polynomial. Each
/// interval carries an exact Sturm count; an encountered exact rational
/// root is factored out and future intervals are separated from it.
fn isolate(mut p:Dense,bits:u32,b:&mut Budget)->Result<Vec<Root>,String>{
 let resolution=Q::new(BigInt::one(),BigInt::one()<<bits);let mut exact:Vec<Q>=vec![];
 loop{
  if p.len()<2{let mut result=exact.into_iter().map(|x|Root{low:x.clone(),high:x,exact:true}).collect::<Vec<_>>();result.sort_by(|a,b|a.low.cmp(&b.low));return Ok(result);}
  let seq=sturm(&p,b)?;let bound=root_bound(&p,b)?;let lo=-bound.clone();let hi=bound;
  if eval(&p,&lo,b)?.is_zero()||eval(&p,&hi,b)?.is_zero(){return Err("E_INTEGRITY: strict polynomial root bound".into());}
  let mut split=exact.iter().filter(|v|**v>lo&&**v<hi).cloned().collect::<Vec<_>>();split.sort();split.insert(0,lo);split.push(hi);
  let mut pending=VecDeque::new();for pair in split.windows(2){let n=count(&seq,&pair[0],&pair[1],b)?;if n>0{pending.push_back((pair[0].clone(),pair[1].clone(),n));}}
  let mut isolated=vec![];let mut found_exact=None;
  while let Some((lo,hi,n))=pending.pop_front(){b.charge(1)?;
   // Keep isolating boundaries separated from any earlier exact root.
   if n==1&&&hi-&lo<=resolution&&!exact.iter().any(|r|r==&lo||r==&hi){isolated.push(Root{low:lo,high:hi,exact:false});continue;}
   let mid=(&lo+&hi)/Q::from_integer(BigInt::from(2));check_scalar(&mid,b)?;
   if eval(&p,&mid,b)?.is_zero(){found_exact=Some(mid);break;}
   let left=count(&seq,&lo,&mid,b)?;let right=count(&seq,&mid,&hi,b)?;
   if left+right!=n{return Err("E_INTEGRITY: exact root interval count conservation".into());}
   if left>0{pending.push_back((lo,mid.clone(),left));}if right>0{pending.push_back((mid,hi,right));}
   if pending.len().saturating_add(isolated.len())>MAX_DEGREE{return Err("E_RESOURCE: real-root isolation interval count".into());}
  }
  if let Some(root)=found_exact{p=divide_exact(&p,&vec![-root.clone(),Q::one()],b)?;exact.push(root);continue;}
  isolated.extend(exact.into_iter().map(|x|Root{low:x.clone(),high:x,exact:true}));isolated.sort_by(|a,b|a.low.cmp(&b.low));return Ok(isolated);
 }
}
fn domain_polys(r:&Rational,var:&str,b:&mut Budget)->Result<Vec<Dense>,String>{let mut result=vec![dense(&r.den,var,b)?];for p in &r.domain{let d=dense(p,var,b)?;if d.is_empty(){return Err("E_DOMAIN: original denominator identically zero".into());}if !result.contains(&d){result.push(d);}}Ok(result)}
fn bits(q:&Value)->Result<u32,String>{let n=q["isolationBits"].as_u64().unwrap_or(40);if !(4..=MAX_BITS as u64).contains(&n){return Err("E_RESOURCE: exact root isolation precision extent".into());}Ok(n as u32)}
pub(super) fn roots(r:&Rational,var:&str,q:&Value,b:&mut Budget)->Result<Value,String>{
 let p=dense(&r.num,var,b)?;let domains=domain_polys(r,var,b)?;
 if p.is_empty(){return Ok(json!({"state":"identity-on-original-domain","allRealInDomainAreSolutions":true,"finiteRootSet":false,"originalDomainPreserved":true}));}
 let sf=squarefree(&p,b)?;let original_distinct_degree=degree(&sf);let mut admissible=sf;
 for d in &domains{if admissible.len()<2{break;}let excluded=gcd(admissible.clone(),d.clone(),b)?;if excluded.len()>1{admissible=divide_exact(&admissible,&excluded,b)?;}}
 let remaining_degree=degree(&admissible);let result=isolate(admissible,bits(q)?,b)?;
 Ok(json!({"state":"certified-real-root-isolation","variable":var,"normalizedNumeratorDegree":degree(&p),"squareFreeNumeratorDegree":original_distinct_degree,"admissibleSquareFreeDegree":remaining_degree,"excludedCommonDomainFactorDegree":original_distinct_degree.saturating_sub(remaining_degree),"certifiedDistinctRealRootCount":result.len(),"realRoots":result.iter().map(Root::json).collect::<Vec<_>>(),"rootCompletenessProvedBySturmCount":true,"originalDomainPreserved":true,"floatingApproximationUsed":false}))
}
fn multiplicity(mut p:Dense,x:&Q,b:&mut Budget)->Result<(usize,Q),String>{let mut order=0usize;if p.is_empty(){return Ok((0,Q::zero()));}loop{let v=eval(&p,x,b)?;if !v.is_zero(){return Ok((order,v));}if p.len()<2{return Err("E_INTEGRITY: nonzero polynomial root multiplicity".into());}p=divide_exact(&p,&vec![-x.clone(),Q::one()],b)?;order+=1;}}
fn infinity(sign:i8)->Value{json!({"kind":if sign>0{"positive-infinity"}else{"negative-infinity"}})}
fn finite(q:&Q)->Value{json!({"kind":"exact-rational","value":rational_text(q)})}
fn sign(q:&Q)->i8{if q.is_positive(){1}else if q.is_negative(){-1}else{0}}
pub(super) fn limit(r:&Rational,var:&str,at:&str,b:&mut Budget)->Result<Value,String>{
 let numerator=dense(&r.num,var,b)?;let denominator=dense(&r.den,var,b)?;let domains=domain_polys(r,var,b)?;
 if denominator.is_empty(){return Err("E_DOMAIN: original rational limit denominator".into());}
 if numerator.is_empty(){return Ok(json!({"kind":"finite","limit":finite(&Q::zero()),"originalDomainPreserved":true,"puncturedDomainCertified":true}));}
 if matches!(at,"infinity"|"+infinity"|"-infinity"){
  let nd=degree(&numerator);let dd=degree(&denominator);let coefficient=numerator.last().unwrap()/denominator.last().unwrap();let value=if nd<dd{finite(&Q::zero())}else if nd==dd{finite(&coefficient)}else{let mut s=sign(&coefficient);if at=="-infinity"&&(nd-dd)%2==1{s=-s;}infinity(s)};
  return Ok(json!({"kind":"at-infinity","direction":at,"limit":value,"normalizedNumeratorDegree":nd,"normalizedDenominatorDegree":dd,"exactLeadingCoefficientRatio":rational_text(&coefficient),"originalDomainPreserved":true,"asymptoticDomainNonzeroCertified":true}));
 }
 let x=scalar(&parse(at,b)?).ok_or("E_TYPE: exact scalar limit point")?;
 let excluded=domains.iter().map(|p|eval(p,&x,b).map(|v|v.is_zero())).collect::<Result<Vec<_>,_>>()?.into_iter().any(|v|v);
 let(n_order,n)=multiplicity(numerator,&x,b)?;let(d_order,d)=multiplicity(denominator,&x,b)?;let coefficient=n/d;
 let (left,right)=if n_order>d_order{(finite(&Q::zero()),finite(&Q::zero()))}else if n_order==d_order{(finite(&coefficient),finite(&coefficient))}else{let right_sign=sign(&coefficient);let left_sign=if (d_order-n_order)%2==1{-right_sign}else{right_sign};(infinity(left_sign),infinity(right_sign))};
 Ok(json!({"kind":"finite-point","point":rational_text(&x),"leftLimit":left,"rightLimit":right,"twoSidedLimit":if left==right{Some(left.clone())}else{None},"twoSidedExtendedRealLimitExists":left==right,"numeratorVanishingOrder":n_order,"denominatorVanishingOrder":d_order,"exactLeadingLocalCoefficientRatio":rational_text(&coefficient),"pointExcludedByOriginalDomain":excluded,"puncturedDomainCertified":true,"originalDomainPreserved":true}))
}
fn root_of(p:&Dense,root:&Root,b:&mut Budget)->Result<bool,String>{
 if p.is_empty(){return Ok(true);}if p.len()<2{return Ok(false);}if root.exact{return Ok(eval(p,&root.low,b)?.is_zero());}
 let sf=squarefree(p,b)?;let seq=sturm(&sf,b)?;if eval(&sf,&root.low,b)?.is_zero()||eval(&sf,&root.high,b)?.is_zero(){return Err("E_INTEGRITY: boundary root isolator endpoint".into());}
 Ok(count(&seq,&root.low,&root.high,b)?>0)
}
pub(super) fn sign_chart(r:&Rational,var:&str,q:&Value,b:&mut Budget)->Result<Value,String>{
 let numerator=dense(&r.num,var,b)?;let denominator=dense(&r.den,var,b)?;let domains=domain_polys(r,var,b)?;
 if denominator.is_empty(){return Err("E_DOMAIN: original denominator zero".into());}
 // Square-free union via incremental LCM, rather than repeatedly
 // multiplying duplicate original pole factors into a huge polynomial.
 let mut boundary=vec![Q::one()];for p in std::iter::once(&numerator).chain(&domains){if p.len()<2{continue;}let sf=squarefree(p,b)?;let common=gcd(boundary.clone(),sf.clone(),b)?;boundary=monic(multiply_dense(&boundary,&divide_exact(&sf,&common,b)?,b)?,b)?;}
 let roots=isolate(boundary,bits(q)?,b)?;let mut boundaries=vec![];
 for root in &roots{let mut forbidden=false;for p in &domains{if root_of(p,root,b)?{forbidden=true;break;}}let zero=!forbidden&&root_of(&numerator,root,b)?;boundaries.push(json!({"root":root.json(),"originalDomainExcluded":forbidden,"admissibleZero":zero}));}
 let mut regions=vec![];for i in 0..=roots.len(){let sample=match (i.checked_sub(1).and_then(|j|roots.get(j)),roots.get(i)){
   (None,None)=>Q::zero(),(None,Some(next))=>next.low.clone()-Q::one(),(Some(prev),None)=>prev.high.clone()+Q::one(),(Some(prev),Some(next))=>{if prev.high>next.low{return Err("E_INTEGRITY: disjoint real-root isolator intervals".into());}if prev.high==next.low{prev.high.clone()}else{(&prev.high+&next.low)/Q::from_integer(BigInt::from(2))}}
  };
  for p in &domains{if eval(p,&sample,b)?.is_zero(){return Err("E_INTEGRITY: exact sign chart sample intersects original domain exclusion".into());}}
  let value=eval(&numerator,&sample,b)?/eval(&denominator,&sample,b)?;let label=if value.is_positive(){"positive"}else if value.is_negative(){"negative"}else{"zero"};
  regions.push(json!({"leftBoundaryIndex":i.checked_sub(1),"rightBoundaryIndex":if i<roots.len(){Some(i)}else{None},"exactRationalSample":rational_text(&sample),"exactSampleValue":rational_text(&value),"constantSignOnOpenRegion":label,"originalDomainAdmitted":true}));
 }
 Ok(json!({"state":"certified-rational-sign-chart","variable":var,"boundaryRoots":boundaries,"openRegions":regions,"allSignChangingOrDomainBoundariesIsolated":true,"originalDomainPreserved":true,"floatingApproximationUsed":false}))
}
