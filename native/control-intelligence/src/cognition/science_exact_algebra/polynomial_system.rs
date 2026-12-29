//! Native arbitrary-dimensional exact rational polynomial constraint solving.
//! The lexicographic Groebner construction carries algebraic certificates,
//! independently verifies ideal membership and Buchberger's criterion, and
//! retains the exact reduction frontier between renewable grants. Original
//! rational domains are represented by explicit inverse equations, not erased.
use super::*;
use std::collections::BTreeSet;
#[path="polynomial_system/real_shape.rs"]mod real_shape;

const SCHEMA:&str="asterion.control.exact-polynomial-system/1";
type Certificate=BTreeMap<usize,Poly>;
#[derive(Clone,Debug)]
struct Label{p:Poly,certificate:Certificate}
#[derive(Clone,Debug)]
struct Reduction{label:Label,remainder:Poly}
fn exponent(m:&Mono,var:&str)->u32{m.iter().find(|(k,_)|k==var).map_or(0,|(_,n)|*n)}
fn lead<'a>(p:&'a Poly,order:&[String])->Option<(&'a Mono,&'a Q)>{
 p.iter().max_by(|(a,_),(b,_)|order.iter().map(|k|exponent(a,k).cmp(&exponent(b,k))).find(|x|!x.is_eq()).unwrap_or(std::cmp::Ordering::Equal).then(a.cmp(b)))
}
fn quotient(a:&Mono,b:&Mono)->Option<Mono>{
 if b.iter().any(|(k,n)|exponent(a,k)<*n){return None;}
 Some(a.iter().filter_map(|(k,n)|{let e=*n-exponent(b,k);(e>0).then(||(k.clone(),e))}).collect())
}
fn lcm(a:&Mono,b:&Mono)->Mono{let mut result=a.iter().cloned().collect::<BTreeMap<_,_>>();for(k,e)in b{let n=result.entry(k.clone()).or_default();*n=(*n).max(*e);}result.into_iter().collect()}
fn term(m:Mono,c:Q)->Poly{if c.is_zero(){Poly::new()}else{BTreeMap::from([(m,c)])}}
fn factor(p:&Poly,m:&Mono,c:&Q,b:&mut Budget)->Result<Poly,String>{
 b.charge(p.len()as u64)?;let mut result=Poly::new();for(a,q)in p{result.insert(monomial_mul(a,m)?,q*c);}clean(&mut result);b.check(&result)?;Ok(result)
}
fn subtract_scaled(a:&Label,z:&Label,m:&Mono,c:&Q,b:&mut Budget)->Result<Label,String>{
 let p=add(&a.p,&factor(&z.p,m,c,b)?,true,b)?;let mut cert=a.certificate.clone();
 for(i,q)in &z.certificate{let prior=cert.remove(i).unwrap_or_default();let next=add(&prior,&factor(q,m,c,b)?,true,b)?;if !next.is_empty(){cert.insert(*i,next);}}
 Ok(Label{p,certificate:cert})
}
fn scaled(a:&Label,m:&Mono,c:&Q,b:&mut Budget)->Result<Label,String>{
 let p=factor(&a.p,m,c,b)?;let certificate=a.certificate.iter().map(|(i,q)|Ok((*i,factor(q,m,c,b)?))).collect::<Result<_,String>>()?;Ok(Label{p,certificate})
}
fn s_poly(a:&Label,z:&Label,order:&[String],b:&mut Budget)->Result<Label,String>{
 let (am,ac)=lead(&a.p,order).ok_or("E_INTEGRITY: zero basis generator")?;let(zm,zc)=lead(&z.p,order).ok_or("E_INTEGRITY: zero basis generator")?;
 let common=lcm(am,zm);let l=quotient(&common,am).ok_or("E_INTEGRITY: common leading multiple")?;let r=quotient(&common,zm).ok_or("E_INTEGRITY: common leading multiple")?;
 let left=scaled(a,&l,&ac.clone().recip(),b)?;subtract_scaled(&left,z,&r,&zc.clone().recip(),b)
}
impl Reduction{
 fn new(label:Label)->Self{Self{label,remainder:Poly::new()}}
 fn advance(&self,basis:&[Label],order:&[String],b:&mut Budget)->Result<Self,String>{
  let Some((m,c))=lead(&self.label.p,order)else{return Ok(self.clone());};
  // Every exact top-term reduction descends under a well-ordered monomial
  // ordering. A nondivisible term moves permanently to the remainder.
  for row in basis{b.charge(1)?;let Some((lm,lc))=lead(&row.p,order)else{continue;};if let Some(q)=quotient(m,lm){
   let ratio=c/lc;let label=if self.label.certificate.is_empty(){plain(add(&self.label.p,&factor(&row.p,&q,&ratio,b)?,true,b)?)}else{subtract_scaled(&self.label,row,&q,&ratio,b)?};
   if lead(&label.p,order).is_some_and(|(next,_)|next==m){return Err("E_INTEGRITY: polynomial leading term did not cancel".into());}
   return Ok(Self{label,remainder:self.remainder.clone()});
  }}
  let mut result=self.clone();let removed=result.label.p.remove(m).ok_or("E_INTEGRITY: polynomial remainder term")?;result.remainder.insert(m.clone(),removed);Ok(result)
 }
 fn complete(&self)->bool{self.label.p.is_empty()}
 fn into_label(self)->Label{Label{p:self.remainder,certificate:self.label.certificate}}
}
fn input_label(index:usize,p:Poly)->Label{Label{p,certificate:BTreeMap::from([(index,one())])}}
fn plain(p:Poly)->Label{Label{p,certificate:Certificate::new()}}
fn monic(label:Label,order:&[String],b:&mut Budget)->Result<Label,String>{
 let Some((_,c))=lead(&label.p,order)else{return Ok(label);};scaled(&label,&vec![],&c.clone().recip(),b)
}
fn poly_extent(p:&Poly)->u64{p.iter().fold(0u64,|sum,(m,q)|sum.saturating_add(160+q.numer().bits()/8+q.denom().bits()/8+m.iter().map(|(k,_)|64+k.len()as u64).sum::<u64>()))}
fn label_extent(x:&Label)->u64{x.certificate.values().map(poly_extent).fold(poly_extent(&x.p),u64::saturating_add)}
fn parse_coefficient(v:&Value)->Result<Q,String>{
 let s=v.as_str().ok_or("E_TYPE: exact certificate coefficient")?;
 if let Some((a,z))=s.split_once('/') {let a=a.parse::<BigInt>().map_err(|_|"E_TYPE: certificate numerator")?;let z=z.parse::<BigInt>().map_err(|_|"E_TYPE: certificate denominator")?;if z.is_zero(){return Err("E_DOMAIN: zero certificate denominator".into());}Ok(Q::new(a,z))}
 else{Ok(Q::from_integer(s.parse::<BigInt>().map_err(|_|"E_TYPE: certificate integer")?))}
}
fn decode_poly(v:&Value,variables:&BTreeSet<String>,b:&mut Budget)->Result<Poly,String>{
 let rows=v.as_array().ok_or("E_TYPE: exact polynomial checkpoint")?;let mut p=Poly::new();
 for row in rows{if row["coefficient"].as_str().is_some_and(|s|s.len()as u64>b.memory/16){return Err("E_RESOURCE: exact certificate coefficient memory".into());}let c=parse_coefficient(&row["coefficient"])?;let fields=row["powers"].as_object().ok_or("E_TYPE: exact monomial checkpoint")?;
  let mut m=Vec::new();for(k,e)in fields{if !variables.contains(k){return Err("E_REVISION: undeclared polynomial variable".into());}let e=e.as_u64().and_then(|v|u32::try_from(v).ok()).filter(|n|*n>0).ok_or("E_TYPE: polynomial exponent")?;m.push((k.clone(),e));}m.sort_by(|a,b|a.0.cmp(&b.0));
  if c.is_zero()||p.insert(m,c).is_some(){return Err("E_INTEGRITY: noncanonical exact polynomial checkpoint".into());}
 }b.check(&p)?;Ok(p)
}
fn label_value(l:&Label)->Value{json!({"polynomial":poly_json(&l.p),"certificate":l.certificate.iter().map(|(i,p)|json!({"generator":i,"multiplier":poly_json(p)})).collect::<Vec<_>>()})}
fn decode_label(v:&Value,variables:&BTreeSet<String>,len:usize,b:&mut Budget)->Result<Label,String>{
 let p=decode_poly(&v["polynomial"],variables,b)?;let mut c=Certificate::new();
 for row in v["certificate"].as_array().ok_or("E_TYPE: polynomial certificate rows")?{let i=row["generator"].as_u64().and_then(|v|usize::try_from(v).ok()).filter(|i|*i<len).ok_or("E_CONTINUATION: generator certificate index")?;
  if c.insert(i,decode_poly(&row["multiplier"],variables,b)?).is_some(){return Err("E_INTEGRITY: duplicate generator multiplier".into());}}
 Ok(Label{p,certificate:c})
}
fn source_equations(q:&Value,b:&mut Budget)->Result<(Vec<Poly>,Vec<Poly>,Vec<Value>,BTreeSet<String>),String>{
 let rows=q["equations"].as_array().filter(|v|!v.is_empty()).ok_or("E_TYPE: original polynomial equations required")?;let mut equations=Vec::new();let mut domains=Vec::new();let mut origins=Vec::new();
 let mut variables=BTreeSet::new();
 for row in rows{let (left,right)=if let Some(raw)=row.as_str(){let(left,right)=raw.split_once('=').ok_or("E_TYPE: exact source equation requires equality")?;if right.contains('='){return Err("E_TYPE: exact source equation has multiple equality operators".into());}(left,right)}
  else{(row["left"].as_str().ok_or("E_TYPE: original equation left expression")?,row["right"].as_str().ok_or("E_TYPE: original equation right expression")?)};
  let l=parse(left,b)?;let r=parse(right,b)?;let polynomial=cross(&l,&r,b)?;for d in union_domain(&l.domain,&r.domain)?{domain_add(&mut domains,d)?;}
  for p in [&l.num,&l.den,&r.num,&r.den].into_iter().chain(l.domain.iter()).chain(r.domain.iter()){variables.extend(p.keys().flat_map(|m|m.iter().map(|(k,_)|k.clone())));}
  let extent=equations.iter().chain(&domains).map(poly_extent).fold(poly_extent(&polynomial),u64::saturating_add);if extent.saturating_mul(8)>b.memory{return Err("E_RESOURCE: original polynomial constraint memory grant".into());}
  origins.push(json!({"left":left,"right":right,"exactCrossPolynomial":poly_json(&polynomial)}));equations.push(polynomial);
 }Ok((equations,domains,origins,variables))
}
#[derive(Clone,Debug)]
struct State{
 input:Value,input_pin:String,order:Vec<String>,eliminate:BTreeSet<String>,auxiliary:Vec<String>,originals:Vec<Poly>,origins:Vec<Value>,domains:Vec<Poly>,target:Option<Poly>,target_domains:Vec<Poly>,
 basis:Vec<Label>,phase:String,index:usize,i:usize,j:usize,reduction:Option<Reduction>,verified_rows:usize,verified_pairs:u64,target_remainder:Option<Poly>,total_work:u64
}
fn pin(input:&Value)->Result<String,String>{asterion_store::operative::digest("control.exact-polynomial-input",input).map_err(|e|e.to_string())}
fn checkpoint_pin(input:&Value)->Result<String,String>{asterion_store::operative::digest("control.exact-polynomial-cursor",input).map_err(|e|e.to_string())}
impl State{
 fn start(q:&Value,b:&mut Budget)->Result<Self,String>{
  let source=q["sourceRoot"].as_str().filter(|s|!s.is_empty()).ok_or("E_EVIDENCE: original polynomial constraint source")?;
  let input=json!({"sourceRoot":source,"equations":q["equations"],"eliminateVariables":q["eliminateVariables"],"targetExpression":q["targetExpression"]});
  let(mut originals,domains,origins,mut variables)=source_equations(q,b)?;
  let (target,target_domains)=if let Some(text)=q["targetExpression"].as_str(){let r=parse(text,b)?;for p in std::iter::once(&r.num).chain(std::iter::once(&r.den)).chain(&r.domain){variables.extend(p.keys().flat_map(|m|m.iter().map(|(k,_)|k.clone())));}(Some(r.num),r.domain)}else{(None,vec![])};
  let mut eliminate=BTreeSet::new();if let Some(rows)=q["eliminateVariables"].as_array(){for v in rows{let k=v.as_str().filter(|k|variables.contains(*k)).ok_or("E_TYPE: requested elimination variable absent from original constraints")?;eliminate.insert(k.into());}}
  // Saturation by one inverse per original nonzero constraint avoids
  // multiplying all rational domains into an unnecessarily huge expression.
  let mut auxiliary=Vec::new();for(index,d)in domains.iter().enumerate(){let mut name=format!("@domain_inverse_{index}");while variables.contains(&name){name.push('_');}variables.insert(name.clone());
   let p=add(&mul(&variable(name.clone()),d,b)?,&one(),true,b)?;originals.push(p);auxiliary.push(name);}
  let order=auxiliary.iter().cloned().chain(eliminate.iter().cloned()).chain(variables.iter().filter(|k|!eliminate.contains(*k)&&!auxiliary.contains(*k)).cloned()).collect::<Vec<_>>();
  let input_pin=pin(&input)?;
  Ok(Self{input,input_pin,order,eliminate,auxiliary,originals,origins,domains,target,target_domains,basis:vec![],phase:"generators".into(),index:0,i:0,j:1,reduction:None,verified_rows:0,verified_pairs:0,target_remainder:None,total_work:0})
 }
 fn value(&self)->Value{json!({"schema":SCHEMA,"input":self.input,"inputPin":self.input_pin,"order":self.order,"eliminate":self.eliminate,"auxiliary":self.auxiliary,"originals":self.originals.iter().map(poly_json).collect::<Vec<_>>(),"origins":self.origins,"domains":self.domains.iter().map(poly_json).collect::<Vec<_>>(),
  "target":self.target.as_ref().map(poly_json),"targetDomains":self.target_domains.iter().map(poly_json).collect::<Vec<_>>(),"basis":self.basis.iter().map(label_value).collect::<Vec<_>>(),"phase":self.phase,"index":self.index,"i":self.i,"j":self.j,
  "reduction":self.reduction.as_ref().map(|r|json!({"label":label_value(&r.label),"remainder":poly_json(&r.remainder)})),"verifiedRows":self.verified_rows,"verifiedPairs":self.verified_pairs,"targetRemainder":self.target_remainder.as_ref().map(poly_json),"totalWork":self.total_work})}
 fn open(q:&Value,b:&mut Budget)->Result<Self,String>{
  let cp=&q["checkpoint"];let v=&cp["state"];if v["schema"]!=SCHEMA||cp["digest"]!=checkpoint_pin(v)?||v["inputPin"]!=pin(&v["input"])?{return Err("E_INTEGRITY: exact polynomial continuation identity".into());}
  for k in ["sourceRoot","equations","eliminateVariables","targetExpression"]{if q.get(k).is_some_and(|x|x!=&v["input"][k]){return Err("E_REVISION: original polynomial constraint input changed".into());}}
  let strings=|key:&str|serde_json::from_value::<Vec<String>>(v[key].clone()).map_err(|e|e.to_string());
  let order=strings("order")?;let vars=order.iter().cloned().collect::<BTreeSet<_>>();if vars.len()!=order.len(){return Err("E_INTEGRITY: repeated polynomial variable".into());}
  let idx=|key:&str|v[key].as_u64().and_then(|n|usize::try_from(n).ok()).ok_or_else(||format!("E_CONTINUATION: polynomial {key}"));
  let polys=|key:&str,b:&mut Budget|v[key].as_array().ok_or("E_TYPE: polynomial list".to_owned())?.iter().map(|p|decode_poly(p,&vars,b)).collect::<Result<Vec<_>,String>>();
  let originals=polys("originals",b)?;let basis=v["basis"].as_array().ok_or("E_TYPE: exact basis checkpoint")?.iter().map(|l|decode_label(l,&vars,originals.len(),b)).collect::<Result<Vec<_>,_>>()?;
  let reduction=if v["reduction"].is_null(){None}else{Some(Reduction{label:decode_label(&v["reduction"]["label"],&vars,originals.len(),b)?,remainder:decode_poly(&v["reduction"]["remainder"],&vars,b)?})};
  let target=if v["target"].is_null(){None}else{Some(decode_poly(&v["target"],&vars,b)?)};
  let target_remainder=if v["targetRemainder"].is_null(){None}else{Some(decode_poly(&v["targetRemainder"],&vars,b)?)};
  let phase=v["phase"].as_str().filter(|s|matches!(*s,"generators"|"pairs"|"verify-certificates"|"verify-generators"|"verify-pairs"|"target"|"complete")).ok_or("E_CONTINUATION: exact polynomial phase")?.to_owned();
  let state=Self{input:v["input"].clone(),input_pin:v["inputPin"].as_str().unwrap_or("").into(),order,eliminate:strings("eliminate")?.into_iter().collect(),auxiliary:strings("auxiliary")?,originals,origins:v["origins"].as_array().cloned().ok_or("E_TYPE: original equation receipts")?,domains:polys("domains",b)?,target,target_domains:polys("targetDomains",b)?,basis,phase,index:idx("index")?,i:idx("i")?,j:idx("j")?,reduction,verified_rows:idx("verifiedRows")?,verified_pairs:v["verifiedPairs"].as_u64().ok_or("E_CONTINUATION: verified pair count")?,target_remainder,total_work:v["totalWork"].as_u64().ok_or("E_CONTINUATION: polynomial work")?};
  if state.index>state.originals.len().max(state.basis.len())||state.i>state.j||state.j>state.basis.len().max(1)||state.basis.iter().any(|r|r.p.is_empty())||state.auxiliary.iter().chain(&state.eliminate).any(|k|!vars.contains(k)){return Err("E_CONTINUATION: exact polynomial cursor range".into());}Ok(state)
 }
 fn extent(&self)->u64{let base=self.originals.iter().chain(&self.domains).chain(&self.target_domains).map(poly_extent).fold(0u64,u64::saturating_add);let basis=self.basis.iter().map(label_extent).fold(base,u64::saturating_add);basis.saturating_add(self.reduction.as_ref().map_or(0,|r|label_extent(&r.label).saturating_add(poly_extent(&r.remainder)))).saturating_add(self.input.to_string().len()as u64).saturating_add(self.target.as_ref().map_or(0,poly_extent)).saturating_add(self.target_remainder.as_ref().map_or(0,poly_extent))}
 fn admit(&self,additional:u64,b:&Budget)->Result<(),String>{if self.extent().saturating_add(additional).saturating_mul(8)>b.memory{return Err("E_RESOURCE: exact polynomial system memory grant".into());}Ok(())}
 fn next_pair(&mut self){self.i+=1;if self.i>=self.j{self.i=0;self.j+=1;}}
 fn step(&mut self,b:&mut Budget)->Result<(),String>{
  b.charge(1)?;self.admit(0,b)?;
  if let Some(pending)=self.reduction.as_ref(){
   if !pending.complete(){let next=pending.advance(&self.basis,&self.order,b)?;self.admit(label_extent(&next.label).saturating_add(poly_extent(&next.remainder)),b)?;self.reduction=Some(next);return Ok(());}
   let rem=pending.remainder.clone();
   match self.phase.as_str(){
    "generators"|"pairs"=>{if !rem.is_empty(){let next=monic(pending.clone().into_label(),&self.order,b)?;self.admit(label_extent(&next),b)?;
     if next.p==one(){self.basis=vec![next];self.phase="verify-certificates".into();self.index=0;self.i=0;self.j=1;self.reduction=None;return Ok(());}
     self.basis.push(next);}if self.phase=="generators"{self.index+=1;}else{self.next_pair();}},
    "verify-generators"|"verify-pairs"=>{if !rem.is_empty(){return Err("E_INTEGRITY: frozen polynomial basis fails independent exact reduction".into());}if self.phase=="verify-generators"{self.verified_rows+=1;self.index+=1;}else{self.verified_pairs=self.verified_pairs.saturating_add(1);self.next_pair();}},
    "target"=>{self.target_remainder=Some(rem);self.phase="complete".into();},
    _=>return Err("E_CONTINUATION: reduction in unexpected polynomial phase".into())
   }self.reduction=None;return Ok(());
  }
  match self.phase.as_str(){
   "generators"=>if self.index==self.originals.len(){self.phase="pairs".into();self.i=0;self.j=1;}else{self.reduction=Some(Reduction::new(input_label(self.index,self.originals[self.index].clone())));},
   "pairs"=>if self.j>=self.basis.len(){self.phase="verify-certificates".into();self.index=0;}else{let next=s_poly(&self.basis[self.i],&self.basis[self.j],&self.order,b)?;self.admit(label_extent(&next),b)?;self.reduction=Some(Reduction::new(next));},
   "verify-certificates"=>if self.index==self.basis.len(){self.phase="verify-generators".into();self.index=0;}else{
    let l=&self.basis[self.index];let mut actual=Poly::new();for(i,p)in &l.certificate{actual=add(&actual,&mul(p,&self.originals[*i],b)?,false,b)?;}if actual!=l.p{return Err("E_INTEGRITY: exact basis certificate does not reconstruct original generators".into());}self.index+=1;
   },
   "verify-generators"=>if self.index==self.originals.len(){self.phase="verify-pairs".into();self.i=0;self.j=1;}else{self.reduction=Some(Reduction::new(plain(self.originals[self.index].clone())));},
   "verify-pairs"=>if self.j>=self.basis.len(){self.phase="target".into();}else{let a=plain(self.basis[self.i].p.clone());let z=plain(self.basis[self.j].p.clone());let next=s_poly(&a,&z,&self.order,b)?;self.admit(label_extent(&next),b)?;self.reduction=Some(Reduction::new(next));},
   "target"=>if let Some(target)=&self.target{self.reduction=Some(Reduction::new(plain(target.clone())));}else{self.phase="complete".into();},
   "complete"=>{},_=>return Err("E_CONTINUATION: unknown exact polynomial phase".into())
  }Ok(())
 }
}
pub(super) fn execute(q:&Value,b:&mut Budget)->Result<Value,String>{
 let mut state=if q.get("checkpoint").is_some(){State::open(q,b)?}else{State::start(q,b)?};
 let mut blocker=Value::Null;
 while state.phase!="complete"{
  match state.step(b){Ok(())=>{},Err(e)if e.starts_with("E_RESOURCE")||e.starts_with("E_CANCELLED")=>{blocker=json!({"kind":if e.starts_with("E_CANCELLED"){"interrupted"}else{"renewable-resource-grant"},"detail":e,"budgetPreventsCurrentStepNotExpressivity":true});break;},Err(e)=>return Err(e)}
 }
 if state.phase!="complete"{state.total_work=state.total_work.saturating_add(b.used.min(b.work));let val=state.value();return Ok(json!({"schema":SCHEMA,"state":"suspended","phase":state.phase,"basisSize":state.basis.len(),"originalConstraints":state.origins,"blocker":blocker,"checkpoint":{"digest":checkpoint_pin(&val)?,"state":val},"totalWork":state.total_work,"exactWorkThisGrant":b.used.min(b.work),"complete":false,"proofEstablished":false,"externalEffectsAuthorized":false}));}
 let excluded=state.eliminate.iter().chain(&state.auxiliary).cloned().collect::<BTreeSet<_>>();
 let elimination=state.basis.iter().filter(|l|!l.p.keys().any(|m|m.iter().any(|(k,_)|excluded.contains(k)))).map(|l|json!({"polynomial":poly_json(&l.p),"expression":poly_text(&l.p)})).collect::<Vec<_>>();
 let unit=state.basis.iter().any(|l|l.p.len()==1&&l.p.first_key_value().is_some_and(|(m,c)|m.is_empty()&&!c.is_zero()));
 let real=if !unit&&q["attemptRealParametrization"]==true{
    match real_shape::analyze(&state,q,b){
        Ok(v)=>v,
        Err(e)if e.starts_with("E_RESOURCE")||e.starts_with("E_CANCELLED")=>{
            state.total_work=state.total_work.saturating_add(b.used.min(b.work));let val=state.value();
            return Ok(json!({"schema":SCHEMA,"state":"suspended","phase":"real-coordinate-reconstruction","basisSize":state.basis.len(),"originalConstraints":state.origins,
                "blocker":{"kind":if e.starts_with("E_CANCELLED"){"interrupted"}else{"renewable-resource-grant"},"detail":e,
                    "actualVerifiedOriginalBasisRetained":true,"actualSupplementalRealAnalysisRequiresRenewal":true,"minimumNextExecutionSteps":b.used.max(b.work.saturating_add(1))},
                "checkpoint":{"digest":checkpoint_pin(&val)?,"state":val},"totalWork":state.total_work,"exactWorkThisGrant":b.used.min(b.work),
                "complete":false,"proofEstablished":false,"externalEffectsAuthorized":false}));
        },Err(e)=>return Err(e)
    }
 }else{None};
 state.total_work=state.total_work.saturating_add(b.used.min(b.work));
 Ok(json!({"schema":SCHEMA,"state":"certified-exact-polynomial-system-analysis","complete":true,"inputPin":state.input_pin,"sourceRoot":state.input["sourceRoot"],"originalConstraints":state.origins,"originalNonzeroDomains":state.domains.iter().map(poly_json).collect::<Vec<_>>(),"auxiliaryDomainVariables":state.auxiliary,"lexicographicVariableOrder":state.order,"eliminatedVariables":excluded,
 "generatorPolynomials":state.originals.iter().map(poly_json).collect::<Vec<_>>(),"basis":state.basis.iter().map(|l|json!({"polynomial":poly_json(&l.p),"expression":poly_text(&l.p),"exactGeneratorCertificate":label_value(l)["certificate"]})).collect::<Vec<_>>(),"eliminationConstraints":elimination,"originalGeneratorsVerified":state.verified_rows,"buchbergerPairsIndependentlyVerified":state.verified_pairs,"basisCertificatesVerified":true,"constraintIdealEqualityVerified":true,
 "noSolutionEvenOverComplexNumbers":unit,"realFeasibilityEstablished":real.as_ref().is_some_and(|v|v["realFeasibilityEstablished"]==true),"actualRealFeasibilityDecisionEstablished":unit||real.is_some(),"actualCertifiedRealCoordinateSystem":real,"targetExpression":state.input["targetExpression"],"targetRemainder":state.target_remainder.as_ref().map(poly_json),"targetVanishingProvedOnOriginalAndTargetDomain":state.target_remainder.as_ref().is_some_and(Poly::is_empty)&&!unit,"targetOriginalNonzeroDomains":state.target_domains.iter().map(poly_json).collect::<Vec<_>>(),"nonzeroRemainderDoesNotProveSemanticCounterexample":true,"totalWork":state.total_work,"exactWorkThisGrant":b.used.min(b.work),"proofEstablished":true,"floatingApproximationUsed":false,"externalEffectsAuthorized":false}))
}
