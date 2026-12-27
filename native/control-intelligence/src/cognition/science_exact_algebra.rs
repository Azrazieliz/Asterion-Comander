//! Exact arbitrary-precision symbolic polynomial/rational calculus.
//! Every identity is verified by exact cross-polynomial equality, and
//! original divisor domains survive cancellation and differentiation.
use num_bigint::BigInt;use num_rational::BigRational as Q;use num_traits::{One,Zero,Signed};use serde_json::{json,Value};use std::{collections::BTreeMap,sync::atomic::{AtomicBool,Ordering}};
type Mono=Vec<(String,u32)>;type Poly=BTreeMap<Mono,Q>;
#[path="science_exact_algebra/real_analysis.rs"]mod real_analysis;
#[path="science_exact_algebra/polynomial_system.rs"]mod polynomial_system;
#[derive(Clone,Debug)]struct Rational{num:Poly,den:Poly,domain:Vec<Poly>}
struct Budget<'a>{work:u64,memory:u64,used:u64,cancel:&'a AtomicBool}
impl Budget<'_>{
 fn charge(&mut self,n:u64)->Result<(),String>{if self.cancel.load(Ordering::Acquire){return Err("E_CANCELLED: exact symbolic calculus".into());}self.used=self.used.checked_add(n).ok_or("E_RESOURCE: exact algebra work overflow")?;if self.used>self.work{return Err("E_RESOURCE: exact algebra renewable work grant".into());}Ok(())}
 fn check(&self,p:&Poly)->Result<(),String>{let bytes=p.iter().try_fold(0u64,|sum,(m,q)|sum.checked_add(160+q.numer().bits()/8+q.denom().bits()/8+m.iter().map(|(k,_)|64+k.len()as u64).sum::<u64>())).ok_or("E_RESOURCE: exact algebra memory overflow")?;if bytes.saturating_mul(8)>self.memory{return Err("E_RESOURCE: exact algebra polynomial memory grant".into());}Ok(())}
}
fn constant(q:Q)->Poly{if q.is_zero(){BTreeMap::new()}else{BTreeMap::from([(vec![],q)])}}
fn one()->Poly{constant(Q::one())}
fn variable(name:String)->Poly{BTreeMap::from([(vec![(name,1)],Q::one())])}
fn clean(p:&mut Poly){p.retain(|_,q|!q.is_zero());}
fn add(a:&Poly,b:&Poly,negative:bool,budget:&mut Budget)->Result<Poly,String>{budget.charge((a.len()+b.len())as u64)?;let mut result=a.clone();for(m,c)in b{let q=result.entry(m.clone()).or_insert_with(Q::zero);if negative{*q-=c;}else{*q+=c;}}clean(&mut result);budget.check(&result)?;Ok(result)}
fn monomial_mul(a:&Mono,b:&Mono)->Result<Mono,String>{let mut m=a.iter().cloned().collect::<BTreeMap<_,_>>();for(k,e)in b{let entry=m.entry(k.clone()).or_default();*entry=entry.checked_add(*e).ok_or("E_RESOURCE: exact polynomial exponent overflow")?;}Ok(m.into_iter().collect())}
fn mul(a:&Poly,b:&Poly,budget:&mut Budget)->Result<Poly,String>{let pairs=(a.len()as u64).checked_mul(b.len()as u64).ok_or("E_RESOURCE: exact polynomial expansion")?;budget.charge(pairs.max(1))?;
 let mut out=Poly::new();for(m,x)in a{for(n,y)in b{let k=monomial_mul(m,n)?;if (x.numer().bits()+x.denom().bits()+y.numer().bits()+y.denom().bits())/8>budget.memory/8{return Err("E_RESOURCE: exact coefficient extent".into());}let c=x*y;if c.numer().bits()/8+c.denom().bits()/8>budget.memory/8{return Err("E_RESOURCE: exact coefficient extent".into());}*out.entry(k).or_insert_with(Q::zero)+=c;}if out.len()%64==0{budget.check(&out)?;}}clean(&mut out);budget.check(&out)?;Ok(out)}
fn scale(p:&Poly,factor:&Q,budget:&mut Budget)->Result<Poly,String>{budget.charge(p.len()as u64)?;let mut p=p.iter().map(|(m,c)|(m.clone(),c*factor)).collect();clean(&mut p);budget.check(&p)?;Ok(p)}
fn pow_poly(mut p:Poly,mut e:u32,budget:&mut Budget)->Result<Poly,String>{let mut out=one();while e>0{budget.charge(1)?;if e%2==1{out=mul(&out,&p,budget)?;}e/=2;if e>0{p=mul(&p,&p,budget)?;}}Ok(out)}
fn mono_gcd(p:&Poly)->Mono{let Some((m,_))=p.first_key_value()else{return vec![]};let mut common=m.iter().cloned().collect::<BTreeMap<_,_>>();for(m,_)in p.iter().skip(1){let terms=m.iter().cloned().collect::<BTreeMap<_,_>>();common.retain(|k,e|if let Some(n)=terms.get(k){*e=(*e).min(*n);*e>0}else{false});}common.into_iter().collect()}
fn common(a:&Mono,b:&Mono)->Mono{let m=b.iter().cloned().collect::<BTreeMap<_,_>>();a.iter().filter_map(|(k,e)|m.get(k).map(|v|(k.clone(),(*e).min(*v)))).collect()}
fn strip(p:&Poly,divisor:&Mono)->Poly{let d=divisor.iter().cloned().collect::<BTreeMap<_,_>>();p.iter().map(|(m,q)|(m.iter().filter_map(|(k,e)|{let n=e-d.get(k).copied().unwrap_or(0);(n>0).then(||(k.clone(),n))}).collect(),q.clone())).collect()}
fn domain_add(domain:&mut Vec<Poly>,p:Poly)->Result<(),String>{if p.is_empty(){return Err("E_DOMAIN: original divisor identically zero".into());}if p.len()==1&&p.first_key_value().is_some_and(|(m,_)|m.is_empty()){return Ok(());}if !domain.contains(&p){domain.push(p);}Ok(())}
fn union_domain(a:&[Poly],b:&[Poly])->Result<Vec<Poly>,String>{let mut out=a.to_vec();for p in b{domain_add(&mut out,p.clone())?;}Ok(out)}
impl Rational{
 fn from_poly(num:Poly)->Self{Self{num,den:one(),domain:vec![]}}
 fn normalize(mut self,budget:&mut Budget)->Result<Self,String>{
  if self.den.is_empty(){return Err("E_DOMAIN: identically zero denominator".into());}
  if self.num.is_empty(){self.den=one();return Ok(self);}
  let common=common(&mono_gcd(&self.num),&mono_gcd(&self.den));if !common.is_empty(){self.num=strip(&self.num,&common);self.den=strip(&self.den,&common);}
  let lead=self.den.last_key_value().unwrap().1.clone();if !lead.is_one(){let reciprocal=lead.recip();self.num=scale(&self.num,&reciprocal,budget)?;self.den=scale(&self.den,&reciprocal,budget)?;}
  budget.check(&self.num)?;budget.check(&self.den)?;Ok(self)
 }
 fn add(&self,b:&Self,negative:bool,budget:&mut Budget)->Result<Self,String>{Self{num:add(&mul(&self.num,&b.den,budget)?,&mul(&b.num,&self.den,budget)?,negative,budget)?,den:mul(&self.den,&b.den,budget)?,domain:union_domain(&self.domain,&b.domain)?}.normalize(budget)}
 fn mul(&self,b:&Self,budget:&mut Budget)->Result<Self,String>{Self{num:mul(&self.num,&b.num,budget)?,den:mul(&self.den,&b.den,budget)?,domain:union_domain(&self.domain,&b.domain)?}.normalize(budget)}
 fn div(&self,b:&Self,budget:&mut Budget)->Result<Self,String>{let mut domain=union_domain(&self.domain,&b.domain)?;domain_add(&mut domain,b.num.clone())?;Self{num:mul(&self.num,&b.den,budget)?,den:mul(&self.den,&b.num,budget)?,domain}.normalize(budget)}
 fn pow(&self,e:i32,budget:&mut Budget)->Result<Self,String>{let n=e.unsigned_abs();let mut domain=self.domain.clone();let(a,b)=if e<0{domain_add(&mut domain,self.num.clone())?;(&self.den,&self.num)}else{(&self.num,&self.den)};Self{num:pow_poly(a.clone(),n,budget)?,den:pow_poly(b.clone(),n,budget)?,domain}.normalize(budget)}
 fn negate(&self,budget:&mut Budget)->Result<Self,String>{Ok(Self{num:scale(&self.num,&-Q::one(),budget)?,den:self.den.clone(),domain:self.domain.clone()})}
}
#[derive(Clone,Debug,PartialEq,Eq)]enum Token{Number(String),Name(String),Plus,Minus,Mul,Div,Pow,Open,Close}
fn tokens(text:&str,budget:&mut Budget)->Result<Vec<Token>,String>{if text.len()as u64>budget.memory/16{return Err("E_RESOURCE: original algebra expression extent".into());}let mut chars=text.chars().peekable();let mut out=vec![];while let Some(c)=chars.next(){if c.is_whitespace(){continue;}budget.charge(1)?;
 let token=match c{'+' =>Token::Plus,'-'|'−'=>Token::Minus,'*'|'×'=>Token::Mul,'/'|'÷'=>Token::Div,'^'=>Token::Pow,'('=>Token::Open,')'=>Token::Close,
 c if c.is_ascii_digit()||c=='.'=>{let mut n=c.to_string();while chars.peek().is_some_and(|x|x.is_ascii_digit()||*x=='.'){n.push(chars.next().unwrap());}Token::Number(n)},
 c if c.is_alphabetic()||c=='_'=>{let mut n=c.to_string();while chars.peek().is_some_and(|x|x.is_alphanumeric()||*x=='_'){n.push(chars.next().unwrap());}Token::Name(n)},_=>return Err("E_SYNTAX: unsupported exact mathematical expression token".into())};out.push(token);
 }Ok(out)}
fn number(raw:&str,budget:&mut Budget)->Result<Q,String>{budget.charge(raw.len()as u64)?;if raw.len()as u64>budget.memory/16{return Err("E_RESOURCE: exact literal precision".into());}if let Some((a,b))=raw.split_once('.') {if b.is_empty()||!a.bytes().all(|c|c.is_ascii_digit())||!b.bytes().all(|c|c.is_ascii_digit()){return Err("E_SYNTAX: exact decimal literal".into());}let n=format!("{a}{b}").parse::<BigInt>().map_err(|_|"E_SYNTAX: exact decimal numerator")?;let scale=u32::try_from(b.len()).map_err(|_|"E_RESOURCE: decimal precision")?;Ok(Q::new(n,BigInt::from(10).pow(scale)))}else{Ok(Q::from_integer(raw.parse::<BigInt>().map_err(|_|"E_SYNTAX: exact integer literal")?))}}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
enum Operator{Open{negative:bool,base:usize},Add,Subtract,Multiply,Divide}
impl Operator{fn precedence(self)->u8{match self{Self::Open{..}=>0,Self::Add|Self::Subtract=>1,Self::Multiply|Self::Divide=>2}}}
fn apply_operator(op:Operator,values:&mut Vec<Rational>,budget:&mut Budget)->Result<(),String>{
 let right=values.pop().ok_or("E_SYNTAX: missing algebra right operand")?;
 let left=values.pop().ok_or("E_SYNTAX: missing algebra left operand")?;
 let next=match op{Operator::Add=>left.add(&right,false,budget)?,Operator::Subtract=>left.add(&right,true,budget)?,Operator::Multiply=>left.mul(&right,budget)?,Operator::Divide=>left.div(&right,budget)?,Operator::Open{..}=>return Err("E_SYNTAX: unclosed algebra parentheses".into())};values.push(next);Ok(())
}
fn push_operator(op:Operator,operators:&mut Vec<Operator>,values:&mut Vec<Rational>,budget:&mut Budget)->Result<(),String>{
 while operators.last().is_some_and(|v|v.precedence()>=op.precedence()){
  apply_operator(operators.pop().unwrap(),values,budget)?;
 }operators.push(op);Ok(())
}
fn finish_operand(mut value:Rational,negative:bool,tokens:&[Token],at:&mut usize,budget:&mut Budget)->Result<Rational,String>{
 if tokens.get(*at)==Some(&Token::Pow){
  *at+=1;let paren=tokens.get(*at)==Some(&Token::Open);if paren{*at+=1;}
  let sign=if tokens.get(*at)==Some(&Token::Minus){*at+=1;-1i64}else{if tokens.get(*at)==Some(&Token::Plus){*at+=1;}1};
  let Some(Token::Number(n))=tokens.get(*at)else{return Err("E_SYNTAX: integer exponent required for exact rational algebra".into())};*at+=1;
  let e=n.parse::<i64>().map_err(|_|"E_SYNTAX: exact integer exponent")?.checked_mul(sign).and_then(|n|i32::try_from(n).ok()).ok_or("E_RESOURCE: exact exponent extent")?;
  if paren{if tokens.get(*at)!=Some(&Token::Close){return Err("E_SYNTAX: exponent parenthesis".into());}*at+=1;}
  value=value.pow(e,budget)?;
 }
 if negative{value.negate(budget)}else{Ok(value)}
}
fn parse<'a>(text:&str,budget:&mut Budget<'a>)->Result<Rational,String>{let ts=tokens(text,budget)?;parse_tokens(&ts,budget)}
fn rational_memory(r:&Rational)->u64{std::iter::once(&r.num).chain(std::iter::once(&r.den)).chain(&r.domain).flat_map(|p|p.iter()).fold(0u64,|sum,(m,q)|sum.saturating_add(160+q.numer().bits()/8+q.denom().bits()/8+m.iter().map(|(k,_)|64+k.len()as u64).sum::<u64>()))}
fn stack_memory(operators:&[Operator],values:&[Rational],budget:&Budget)->Result<(),String>{
 let resident=values.iter().map(rational_memory).fold((operators.len()as u64).saturating_mul(64),u64::saturating_add);
 if resident.saturating_mul(8)>budget.memory{return Err("E_RESOURCE: exact algebra operand stack memory; increase renewable grant".into());}Ok(())
}
fn parse_tokens(tokens:&[Token],budget:&mut Budget)->Result<Rational,String>{
 let mut at=0;let mut values=Vec::<Rational>::new();let mut ops=Vec::<Operator>::new();let mut expect_operand=true;
 while at<tokens.len(){
  budget.charge(1)?;
  if expect_operand{
   let mut negative=false;while matches!(tokens.get(at),Some(Token::Plus|Token::Minus)){if tokens[at]==Token::Minus{negative=!negative;}at+=1;budget.charge(1)?;}
   let token=tokens.get(at).ok_or("E_SYNTAX: expected exact mathematical operand")?;at+=1;
   let value=match token{
    Token::Open=>{ops.push(Operator::Open{negative,base:values.len()});stack_memory(&ops,&values,budget)?;continue;},
    Token::Number(n)=>Rational::from_poly(constant(number(n,budget)?)),
    Token::Name(n)=>Rational::from_poly(variable(n.clone())),
    _=>return Err("E_SYNTAX: expected exact mathematical operand".into())
   };
   values.push(finish_operand(value,negative,tokens,&mut at,budget)?);expect_operand=false;
  }else if tokens[at]==Token::Close{
   at+=1;let (negative,base)=loop{match ops.pop(){Some(Operator::Open{negative,base})=>break(negative,base),Some(op)=>apply_operator(op,&mut values,budget)?,None=>return Err("E_SYNTAX: unmatched closing algebra parenthesis".into())}};
   if values.len()!=base+1{return Err("E_SYNTAX: malformed grouped algebra expression".into());}
   let value=values.pop().unwrap();values.push(finish_operand(value,negative,tokens,&mut at,budget)?);
  }else{
   let op=match &tokens[at]{
    Token::Plus=>{at+=1;Operator::Add},Token::Minus=>{at+=1;Operator::Subtract},
    Token::Mul=>{at+=1;Operator::Multiply},Token::Div=>{at+=1;Operator::Divide},
    Token::Name(_)|Token::Open=>Operator::Multiply,
    _=>return Err("E_SYNTAX: unconsumed exact algebra expression".into())
   };
   push_operator(op,&mut ops,&mut values,budget)?;expect_operand=true;
  }
  stack_memory(&ops,&values,budget)?;
 }
 if expect_operand{return Err("E_SYNTAX: missing exact mathematical operand".into());}
 while let Some(op)=ops.pop(){if matches!(op,Operator::Open{..}){return Err("E_SYNTAX: missing closing algebra parenthesis".into());}apply_operator(op,&mut values,budget)?;}
 if values.len()!=1{return Err("E_SYNTAX: exact algebra operand count".into());}Ok(values.pop().unwrap())
}
fn derivative_poly(p:&Poly,var:&str,budget:&mut Budget)->Result<Poly,String>{budget.charge(p.len()as u64)?;let mut out=Poly::new();for(m,c)in p{if let Some((_,e))=m.iter().find(|(k,_)|k==var){let n=m.iter().filter_map(|(k,v)|{let x=if k==var{v-1}else{*v};(x>0).then(||(k.clone(),x))}).collect::<Mono>();*out.entry(n).or_insert_with(Q::zero)+=c*Q::from_integer(BigInt::from(*e));}}clean(&mut out);budget.check(&out)?;Ok(out)}
fn derivative(p:&Rational,var:&str,budget:&mut Budget)->Result<Rational,String>{let n=derivative_poly(&p.num,var,budget)?;let d=derivative_poly(&p.den,var,budget)?;Rational{num:add(&mul(&n,&p.den,budget)?,&mul(&p.num,&d,budget)?,true,budget)?,den:mul(&p.den,&p.den,budget)?,domain:p.domain.clone()}.normalize(budget)}
fn cross(a:&Rational,b:&Rational,budget:&mut Budget)->Result<Poly,String>{add(&mul(&a.num,&b.den,budget)?,&mul(&b.num,&a.den,budget)?,true,budget)}
fn rational_text(q:&Q)->String{if q.denom().is_one(){q.numer().to_string()}else{format!("{}/{}",q.numer(),q.denom())}}
fn poly_text(p:&Poly)->String{if p.is_empty(){return "0".into();}p.iter().map(|(m,q)|{let coeff=rational_text(q);let terms=m.iter().map(|(v,e)|if *e==1{v.clone()}else{format!("{v}^{e}")}).collect::<Vec<_>>();if terms.is_empty(){coeff}else if q.is_one(){terms.join("*")}else{format!("({coeff})*{}",terms.join("*"))}}).collect::<Vec<_>>().join(" + ")}
fn poly_json(p:&Poly)->Value{json!(p.iter().map(|(m,q)|json!({"coefficient":rational_text(q),"powers":m.iter().cloned().collect::<BTreeMap<_,_>>()})).collect::<Vec<_>>())}
fn rational_json(r:&Rational)->Value{let numerator=poly_text(&r.num);let denominator=poly_text(&r.den);json!({"numerator":poly_json(&r.num),"denominator":poly_json(&r.den),"expression":if r.den==one(){numerator}else{format!("({numerator})/({denominator})")},"originalNonzeroDomains":r.domain.iter().map(|p|json!({"polynomial":poly_json(p),"expression":format!("{} != 0",poly_text(p))})).collect::<Vec<_>>()})}
fn signed_monomial(exps:&BTreeMap<String,i64>,coeff:Q,domain:Vec<Poly>,budget:&mut Budget)->Result<Rational,String>{let mut n=vec![];let mut d=vec![];for(k,e)in exps{if *e>0{n.push((k.clone(),u32::try_from(*e).map_err(|_|"E_RESOURCE: Laurent exponent")?));}else if *e<0{d.push((k.clone(),u32::try_from(e.unsigned_abs()).map_err(|_|"E_RESOURCE: Laurent exponent")?));}}Rational{num:BTreeMap::from([(n,coeff)]),den:BTreeMap::from([(d,Q::one())]),domain}.normalize(budget)}
fn integrate(p:&Rational,var:&str,budget:&mut Budget)->Result<(Rational,Vec<Rational>),String>{
 if p.den.len()!=1{return Err("E_UNSUPPORTED: exact integration currently admits polynomial/Laurent rational expressions; general rational partial fractions not yet acquired".into());}
 let (den,dc)=p.den.first_key_value().unwrap();let mut integral=Rational::from_poly(Poly::new());integral.domain=p.domain.clone();let mut logs=vec![];
 for(m,coeff)in &p.num{let mut exps=m.iter().map(|(k,e)|(k.clone(),*e as i64)).collect::<BTreeMap<_,_>>();for(k,e)in den{*exps.entry(k.clone()).or_default()-=*e as i64;}
  let x=exps.get(var).copied().unwrap_or(0);let q=coeff/dc;if x==-1{exps.remove(var);logs.push(signed_monomial(&exps,q,p.domain.clone(),budget)?);}else{let next=x+1;exps.insert(var.into(),next);let term=signed_monomial(&exps,q/Q::from_integer(BigInt::from(next)),p.domain.clone(),budget)?;integral=integral.add(&term,false,budget)?;}
 }
 // Exact independent cross-polynomial identity of antiderivative derivative
 // and original integrand, on the retained original domain.
 let mut check=derivative(&integral,var,budget)?;let divisor=Rational::from_poly(variable(var.into()));for coeff in &logs{let term=coeff.div(&divisor,budget)?;check=check.add(&term,false,budget)?;}
 if !cross(&check,p,budget)?.is_empty(){return Err("E_INVARIANT: symbolic antiderivative failed exact derivative identity".into());}
 Ok((integral,logs))
}
fn scalar(r:&Rational)->Option<Q>{if !r.domain.is_empty(){return None;}if r.num.is_empty(){return Some(Q::zero());}let(m,n)=r.num.first_key_value()?;let(d,v)=r.den.first_key_value()?;if r.num.len()==1&&r.den.len()==1&&m.is_empty()&&d.is_empty(){Some(n/v)}else{None}}
fn substitute(p:&Poly,var:&str,value:&Q,budget:&mut Budget)->Result<Poly,String>{budget.charge(p.len()as u64)?;let mut out=Poly::new();for(m,c)in p{let e=m.iter().find(|(k,_)|k==var).map(|(_,e)|*e).unwrap_or(0);let mut power=Q::one();let mut base=value.clone();let mut k=e;while k>0{budget.charge(1)?;if k%2==1{power*= &base;}k/=2;if k>0{base= &base*&base;}if (power.numer().bits()+power.denom().bits()+base.numer().bits()+base.denom().bits())/8>budget.memory/8{return Err("E_RESOURCE: exact definite integral coefficient extent".into());}}let m=m.iter().filter(|(k,_)|k!=var).cloned().collect();*out.entry(m).or_insert_with(Q::zero)+=c*power;}clean(&mut out);budget.check(&out)?;Ok(out)}
fn substitute_rational(r:&Rational,var:&str,value:&Q,budget:&mut Budget)->Result<Rational,String>{let mut domain=vec![];for p in &r.domain{domain_add(&mut domain,substitute(p,var,value,budget)?)?;}Rational{num:substitute(&r.num,var,value,budget)?,den:substitute(&r.den,var,value,budget)?,domain}.normalize(budget)}
pub(super) fn execute(q:&Value,cancel:&AtomicBool)->Result<Value,String>{
 let root=q["sourceRoot"].as_str().filter(|s|!s.is_empty()).ok_or("E_EVIDENCE: original exact algebra source")?;let mode=q["mode"].as_str().ok_or("E_TYPE: exact algebra mode")?;
 let mut budget=Budget{work:q["grant"]["steps"].as_u64().unwrap_or(1_000_000),memory:q["grant"]["memoryBytes"].as_u64().unwrap_or(64<<20),used:0,cancel};if budget.work==0||budget.memory<1024{return Err("E_RESOURCE: exact algebra grant".into());}
 if matches!(mode,"polynomial-system"|"eliminate"|"ideal-membership"){return polynomial_system::execute(q,&mut budget);}
 let original=q["expression"].as_str().ok_or("E_TYPE: original exact mathematical expression")?;
 let p=parse(original,&mut budget)?;let mut output=json!({"schema":"asterion.control.native-exact-symbolic-algebra/1","state":"native-exact-symbolic-algebra-completed","originalExpression":original,"sourceRoot":root,"normalizedOriginal":rational_json(&p),"exactArbitraryPrecisionRationalArithmetic":true,"originalDomainPreserved":true,"floatingApproximationUsed":false,"externalEffectsAuthorized":false});
 match mode{
 "normalize"=>output["result"]=rational_json(&p),
 "roots"|"solve-real"=>{let var=q["variable"].as_str().filter(|s|!s.is_empty()).ok_or("E_TYPE: original nonlinear equation variable")?;output["realRootAnalysis"]=real_analysis::roots(&p,var,q,&mut budget)?;},
 "limit"=>{let var=q["variable"].as_str().filter(|s|!s.is_empty()).ok_or("E_TYPE: original limit variable")?;let at=q["at"].as_str().ok_or("E_TYPE: exact original limit approach")?;output["limitAnalysis"]=real_analysis::limit(&p,var,at,&mut budget)?;},
 "sign-chart"|"inequality-domain"=>{let var=q["variable"].as_str().filter(|s|!s.is_empty()).ok_or("E_TYPE: original sign analysis variable")?;output["signAnalysis"]=real_analysis::sign_chart(&p,var,q,&mut budget)?;},
 "differentiate"|"gradient"=>{let vars=if mode=="differentiate"{vec![q["variable"].as_str().ok_or("E_TYPE: original derivative variable")?.to_owned()]}else{q["variables"].as_array().ok_or("E_TYPE: derivative variables")?.iter().map(|x|x.as_str().map(str::to_owned).ok_or("E_TYPE: derivative variable string")).collect::<Result<Vec<_>,_>>()?};if vars.is_empty()||vars.iter().any(|s|s.is_empty()){return Err("E_TYPE: exact derivative variables".into());}
  let mut derivatives=vec![];for var in vars{let d=derivative(&p,&var,&mut budget)?;derivatives.push(json!({"variable":var,"result":rational_json(&d),"rule":"formal exact polynomial derivative and quotient rule"}));}output["derivatives"]=json!(derivatives);},
 "identity"=>{let other=q["otherExpression"].as_str().ok_or("E_TYPE: other original expression")?;let b=parse(other,&mut budget)?;let difference=cross(&p,&b,&mut budget)?;let domain=union_domain(&p.domain,&b.domain)?;output["identityHoldsOnCommonOriginalDomain"]=json!(difference.is_empty());output["exactCrossPolynomialDifference"]=poly_json(&difference);output["commonOriginalNonzeroDomains"]=json!(domain.iter().map(|p|format!("{} != 0",poly_text(p))).collect::<Vec<_>>());},
 "integrate"=>{let var=q["variable"].as_str().filter(|s|!s.is_empty()).ok_or("E_TYPE: original integration variable")?;let(integral,logs)=integrate(&p,var,&mut budget)?;output["antiderivative"]=json!({"rationalPart":rational_json(&integral),"logTerms":logs.iter().map(|c|json!({"coefficient":rational_json(c),"logAbsoluteVariable":var})).collect::<Vec<_>>(),"constantOfIntegration":true,"exactDerivativeIdentityVerified":true});
  if q.get("lower").is_some()||q.get("upper").is_some(){let lower=scalar(&parse(q["lower"].as_str().ok_or("E_TYPE: exact lower bound")?,&mut budget)?).ok_or("E_TYPE: exact scalar lower bound")?;let upper=scalar(&parse(q["upper"].as_str().ok_or("E_TYPE: exact upper bound")?,&mut budget)?).ok_or("E_TYPE: exact scalar upper bound")?;
   // Only prove interval domain for original nonzero monomials. Do not
   // cancel a removed pole and then claim definite integrability.
   for d in &p.domain{let depends=d.keys().any(|m|m.iter().any(|(k,_)|k==var));if !depends{continue;}if d.len()!=1{return Err("E_UNSUPPORTED: proof of nonzero general polynomial over integration interval not established".into());}
    if lower.is_zero()||upper.is_zero()||lower.is_negative()!=upper.is_negative(){return Err("E_DOMAIN: definite integral crosses an original excluded denominator zero".into());}}
   let value=substitute_rational(&integral,var,&upper,&mut budget)?.add(&substitute_rational(&integral,var,&lower,&mut budget)?,true,&mut budget)?;
   let log_ratio=if logs.is_empty(){None}else{Some((upper.abs()/lower.abs()).abs())};output["definiteIntegral"]=json!({"rationalPart":rational_json(&value),"logTerms":logs.iter().map(|c|json!({"coefficient":rational_json(c),"logExactPositiveRatio":rational_text(log_ratio.as_ref().unwrap())})).collect::<Vec<_>>(),"lower":rational_text(&lower),"upper":rational_text(&upper),"exactOnOriginalProvenIntervalDomain":true});}
 },
 _=>return Err("E_UNSUPPORTED: exact symbolic algebra mode".into())
 }
 output["exactAlgebraWorkConsumed"]=json!(budget.used);Ok(output)
}
