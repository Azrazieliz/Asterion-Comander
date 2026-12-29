//! Exact real solution reconstruction when an independently certified basis
//! admits one univariate generator and polynomial coordinate relations.
//! This is an open reusable algebraic method, not a formula for a named
//! application. Systems without this proof shape remain explicitly open.
use super::*;
type Mapping=BTreeMap<String,Poly>;
fn degree(p:&Poly,pivot:&str)->Option<u32>{
    if p.keys().any(|m|m.iter().any(|(v,_)|v!=pivot)){return None;}
    Some(p.keys().map(|m|exponent(m,pivot)).max().unwrap_or(0))
}
fn leading(p:&Poly,pivot:&str)->Option<(u32,Q)>{
    let n=degree(p,pivot)?;p.iter().find(|(m,_)|exponent(m,pivot)==n).map(|(_,q)|(n,q.clone()))
}
fn monic_univariate(p:&Poly,pivot:&str,b:&mut Budget)->Result<Poly,String>{
    if p.is_empty(){return Ok(Poly::new());}
    let(_,q)=leading(p,pivot).ok_or("E_INTEGRITY: original univariate coefficient scope")?;
    scale(p,&q.recip(),b)
}
fn remainder(mut p:Poly,divisor:&Poly,pivot:&str,b:&mut Budget)->Result<Poly,String>{
    let(d,coefficient)=leading(divisor,pivot).ok_or("E_DOMAIN: zero univariate divisor")?;
    while let Some((n,a))=leading(&p,pivot){
        if n<d{break;}
        b.charge(1)?;
        let power=n-d;let shift=if power==0{vec![]}else{vec![(pivot.into(),power)]};
        let multiple=factor(divisor,&shift,&(a/&coefficient),b)?;
        p=add(&p,&multiple,true,b)?;
        if leading(&p,pivot).is_some_and(|(next,_)|next>=n){return Err("E_INTEGRITY: exact univariate remainder did not descend".into());}
    }
    Ok(p)
}
fn gcd(mut a:Poly,mut z:Poly,pivot:&str,b:&mut Budget)->Result<Poly,String>{
    while !z.is_empty(){let r=remainder(a,&z,pivot,b)?;a=z;z=r;}
    monic_univariate(&a,pivot,b)
}
fn substitute(p:&Poly,map:&Mapping,b:&mut Budget)->Result<Poly,String>{
    let mut out=Poly::new();
    for(m,coefficient)in p{
        b.charge(1)?;
        let mut term=constant(coefficient.clone());
        for(var,power)in m{
            let value=map.get(var).ok_or("E_INTEGRITY: missing original coordinate substitution")?;
            term=mul(&term,&pow_poly(value.clone(),*power,b)?,b)?;
        }
        out=add(&out,&term,false,b)?;
    }
    Ok(out)
}
/// Read a basis relation of exactly the form a*v + f(t) = 0, with
/// a a nonzero rational constant. Division by an unknown coefficient
/// would lose an entire component and is not admitted.
fn coordinate(p:&Poly,var:&str,pivot:&str,b:&mut Budget)->Result<Option<Poly>,String>{
    let key=vec![(var.to_owned(),1)];let Some(coefficient)=p.get(&key)else{return Ok(None);};
    if coefficient.is_zero()||p.keys().any(|m|m!=&key&&m.iter().any(|(k,_)|k!=pivot)){return Ok(None);}
    let mut rest=p.clone();rest.remove(&key);
    Ok(Some(scale(&rest,&(-coefficient.clone()).recip(),b)?))
}
struct Shape{pivot:String,polynomial:Poly,pivot_basis:usize,coordinate_basis:BTreeMap<String,usize>,map:Mapping}
fn acquire(state:&State,b:&mut Budget)->Result<Option<Shape>,String>{
    // Elimination-only objectives ask for a different projection. Never
    // conflate its requested coordinates with a full original solution.
    if !state.eliminate.is_empty(){return Ok(None);}
    let original=state.order.iter().filter(|v|!state.auxiliary.contains(v)).cloned().collect::<Vec<_>>();
    if original.is_empty(){return Ok(None);}
    let mut seeds=Vec::<(u32,String,usize)>::new();
    for pivot in &original{for(i,l)in state.basis.iter().enumerate(){
        b.charge(1)?;if let Some(n)=degree(&l.p,pivot).filter(|n|*n>0){seeds.push((n,pivot.clone(),i));}
    }}
    seeds.sort_by(|a,b|a.cmp(b));
    for(_,pivot,index)in seeds{
        b.charge(1)?;
        let mut map=Mapping::from([(pivot.clone(),variable(pivot.clone()))]);let mut coordinate_basis=BTreeMap::new();
        for var in original.iter().filter(|v|*v!=&pivot){
            let mut selected=None::<(usize,Poly)>;
            // Every distinct independently verified basis row competes;
            // original polynomial identities, not a predefined variable
            // order or application template, establish its coordinate.
            for(i,l)in state.basis.iter().enumerate(){
                b.charge(1)?;
                if let Some(value)=coordinate(&l.p,var,&pivot,b)?{
                    if selected.as_ref().is_none_or(|(old,p)|(value.len(),i)<(p.len(),*old)){selected=Some((i,value));}
                }
            }
            let Some((i,value))=selected else{break;};
            map.insert(var.clone(),value);coordinate_basis.insert(var.clone(),i);
        }
        if map.len()==original.len(){
            let polynomial=monic_univariate(&state.basis[index].p,&pivot,b)?;
            return Ok(Some(Shape{pivot,polynomial,pivot_basis:index,coordinate_basis,map}));
        }
    }
    Ok(None)
}
pub(super) fn analyze(state:&State,q:&Value,b:&mut Budget)->Result<Option<Value>,String>{
    let Some(shape)=acquire(state,b)?else{return Ok(None);};
    // Every actual original assignment must satisfy the certified basis
    // shape. Conversely, substitute the entire coordinate map into every
    // original equality and all excluded rational denominators. Intersect
    // the pivot root set with exact univariate GCDs; no field of a root is
    // invented by a candidate or inferred from a floating approximation.
    let mut pivot_polynomial=shape.polynomial.clone();let mut original_substitutions=Vec::new();
    for equation in state.originals.iter().take(state.origins.len()){
        let p=substitute(equation,&shape.map,b)?;
        if !p.is_empty(){pivot_polynomial=gcd(pivot_polynomial,p.clone(),&shape.pivot,b)?;}
        original_substitutions.push(p);
    }
    let mut domains=Vec::new();let mut excluded_all=false;
    for domain in &state.domains{
        let d=substitute(domain,&shape.map,b)?;
        excluded_all|=d.is_empty();domains.push(d);
    }
    let mut remainders=Vec::new();
    for p in &original_substitutions{
        let rem=remainder(p.clone(),&pivot_polynomial,&shape.pivot,b)?;
        if !rem.is_empty(){return Err("E_INTEGRITY: original real-coordinate equation certificate differs".into());}
        remainders.push(poly_json(&rem));
    }
    let roots=if excluded_all{json!({"state":"certified-no-real-root-original-domain-identically-excluded",
        "variable":shape.pivot,"certifiedDistinctRealRootCount":0,"rootCompletenessProvedByOriginalDomain":true,"originalDomainPreserved":true})}
        else{
            let r=Rational{num:pivot_polynomial.clone(),den:one(),domain:domains.clone()};
            real_analysis::roots(&r,&shape.pivot,q,b)?
        };
    let count=roots["certifiedDistinctRealRootCount"].as_u64().ok_or("E_INTEGRITY: finite original coordinate root count missing")?;
    let coordinates=shape.map.iter().map(|(var,p)|json!({"originalVariable":var,"polynomial":poly_json(p),"expression":poly_text(p),
        "actualOriginalCoordinateBasisIndex":shape.coordinate_basis.get(var)})).collect::<Vec<_>>();
    Ok(Some(json!({"schema":"asterion.control.certified-original-real-coordinate-system/1","state":"certified-complete-real-parametrization",
        "pivotVariable":shape.pivot,"originalPivotBasisIndex":shape.pivot_basis,"originalPivotBasisPolynomial":poly_json(&shape.polynomial),
        "actualAdmissibleDefiningPolynomial":poly_json(&pivot_polynomial),"actualAdmissibleDefiningExpression":poly_text(&pivot_polynomial),
        "actualOriginalVariableCoordinates":coordinates,"realPivotRootAnalysis":roots,"certifiedDistinctRealSolutionCount":count,
        "actualOriginalEquationSubstitutions":original_substitutions.iter().map(poly_json).collect::<Vec<_>>(),
        "actualOriginalEquationRemainders":remainders,"actualOriginalDomainSubstitutions":domains.iter().map(|d|json!({"polynomial":poly_json(d),"expression":format!("{} != 0",poly_text(d))})).collect::<Vec<_>>(),
        "actualAllOriginalAssignmentsRepresentedByCertifiedCoordinateShape":true,"actualAllAdmissiblePivotRootsSatisfyOriginalEquations":true,
        "actualAllOriginalDomainExclusionsRetained":true,"actualCoordinatePolynomialRelationsDerivedFromVerifiedBasis":true,
        "realFeasibilityEstablished":count>0,"noRealSolutionProved":count==0,"floatingApproximationUsed":false,"externalEffectsAuthorized":false})))
}
