//! Translate a complete linear equation expression to the original exact
//! rational solver. No guessed coefficients or numerical approximation.
use super::*;
use num_bigint::BigInt;
use num_rational::BigRational as Q;
use num_traits::{One,Zero};

#[derive(Clone,Debug,PartialEq,Eq)]
enum Token{Number(String),Name(String),Plus,Minus,Mul,Div,Open,Close,Equal,Next}
fn tokens(body:&str)->Result<Vec<Token>,String>{
    let mut chars=body.chars().peekable();let mut out=Vec::new();
    while let Some(c)=chars.next(){
        if c=='\n'||c==';'{if !out.is_empty()&&!matches!(out.last(),Some(Token::Next)){out.push(Token::Next);}continue;}
        if c.is_whitespace(){continue;}
        let token=match c{
            '+'=>Token::Plus,'-'|'−'=>Token::Minus,'*'|'×'=>Token::Mul,'/'|'÷'=>Token::Div,
            '('=>Token::Open,')'=>Token::Close,'='=>Token::Equal,
            c if c.is_ascii_digit()||c=='.'=>{
                let mut n=c.to_string();
                while chars.peek().is_some_and(|c|c.is_ascii_digit()||*c=='.'){n.push(chars.next().unwrap());}
                Token::Number(n)
            }
            c if c.is_alphabetic()||c=='_'=>{
                let mut n=c.to_string();
                while chars.peek().is_some_and(|c|c.is_alphanumeric()||*c=='_'){n.push(chars.next().unwrap());}
                Token::Name(n)
            }
            _=>return Err("Unsupported character in exact linear equation".into()),
        };
        out.push(token);
    }
    if matches!(out.last(),Some(Token::Next)){out.pop();}
    Ok(out)
}
fn literal(raw:&str)->Result<Q,String>{
    if let Some((whole,fraction))=raw.split_once('.'){
        if fraction.is_empty()||!fraction.bytes().all(|c|c.is_ascii_digit())||!whole.bytes().all(|c|c.is_ascii_digit()){
            return Err("Invalid exact decimal literal".into());
        }
        let digits=format!("{whole}{fraction}");
        let n=digits.parse::<BigInt>().map_err(|_|"Invalid exact decimal literal")?;
        let digits=u32::try_from(fraction.len()).map_err(|_|"Decimal precision exceeds addressable storage")?;
        Ok(Q::new(n,BigInt::from(10).pow(digits)))
    }else{
        Ok(Q::from_integer(raw.parse::<BigInt>().map_err(|_|"Invalid exact integer literal")?))
    }
}
#[derive(Clone)]
struct Affine{constant:Q,terms:BTreeMap<String,Q>}
impl Affine{
    fn number(constant:Q)->Self{Self{constant,terms:BTreeMap::new()}}
    fn name(name:String)->Self{Self{constant:Q::zero(),terms:BTreeMap::from([(name,Q::one())])}}
    fn scale(mut self,factor:&Q)->Self{
        self.constant*=factor;
        for value in self.terms.values_mut(){*value*=factor;}
        self
    }
    fn scalar(&self)->bool{self.terms.values().all(Zero::is_zero)}
    fn combine(mut self,other:Self,subtract:bool)->Self{
        if subtract{self.constant-=other.constant;}else{self.constant+=other.constant;}
        for (name,value) in other.terms{
            let entry=self.terms.entry(name).or_insert_with(Q::zero);
            if subtract{*entry-=value;}else{*entry+=value;}
        }
        self
    }
    fn multiply(self,other:Self)->Result<Self,String>{
        // Keep even canceled variable names, so x-x=0 remains a system
        // with a free x rather than silently losing its domain.
        let names=self.terms.keys().chain(other.terms.keys()).cloned().collect::<BTreeSet<_>>();
        let mut value=if self.scalar(){other.scale(&self.constant)}
            else if other.scalar(){self.scale(&other.constant)}
            else{return Err("The equation is nonlinear; a linear solution is not valid".into());};
        for name in names{value.terms.entry(name).or_insert_with(Q::zero);}
        Ok(value)
    }
}
struct Parser<'a>{tokens:&'a[Token],at:usize,cancel:&'a AtomicBool}
impl Parser<'_>{
    fn peek(&self)->Option<&Token>{self.tokens.get(self.at)}
    fn take(&mut self)->Option<Token>{let t=self.peek()?.clone();self.at+=1;Some(t)}
    fn check(&self)->Result<(),String>{if self.cancel.load(Ordering::Acquire){Err("E_CANCELLED: exact equation".into())}else{Ok(())}}
    fn expression(&mut self,depth:usize)->Result<Affine,String>{
        let mut value=self.product(depth)?;
        loop{
            self.check()?;
            let subtract=match self.peek(){Some(Token::Plus)=>false,Some(Token::Minus)=>true,_=>break};
            self.at+=1;value=value.combine(self.product(depth)?,subtract);
        }
        Ok(value)
    }
    fn product(&mut self,depth:usize)->Result<Affine,String>{
        let mut value=self.atom(depth)?;
        loop{
            self.check()?;
            let implicit=matches!(self.tokens.get(self.at.wrapping_sub(1)),Some(Token::Number(_)|Token::Close))
                &&matches!(self.peek(),Some(Token::Name(_)|Token::Open));
            let divide=match self.peek(){
                Some(Token::Mul)=>{self.at+=1;false},
                Some(Token::Div)=>{self.at+=1;true},
                _ if implicit=>false,
                _=>break,
            };
            let right=self.atom(depth)?;
            if divide{
                if !right.terms.is_empty(){return Err("Division by a variable expression is outside exact linear equations".into());}
                if right.constant.is_zero(){return Err("Division by zero is undefined".into());}
                value=value.scale(&right.constant.recip());
            }else{value=value.multiply(right)?;}
        }
        Ok(value)
    }
    fn atom(&mut self,depth:usize)->Result<Affine,String>{
        self.check()?;
        // Protect the native call stack independently of renewable heap/work.
        if depth>=128{return Err("Equation nesting exceeds the safe parser stack; simplify parentheses".into());}
        let mut negative=false;
        while matches!(self.peek(),Some(Token::Plus|Token::Minus)){
            if self.take()==Some(Token::Minus){negative=!negative;}
        }
        let value=match self.take(){
            Some(Token::Number(raw))=>Affine::number(literal(&raw)?),
            Some(Token::Name(name))=>Affine::name(name),
            Some(Token::Open)=>{
                let value=self.expression(depth+1)?;
                if self.take()!=Some(Token::Close){return Err("Missing closing parenthesis".into());}
                value
            }
            _=>return Err("Expected a number, variable or parenthesized expression".into()),
        };
        Ok(if negative{value.scale(&-Q::one())}else{value})
    }
}
fn encode(q:&Q)->Value{json!(if q.denom().is_one(){q.numer().to_string()}else{format!("{}/{}",q.numer(),q.denom())})}
/// Recognize an explicit solve expression, or a wholly symbolic equation with
/// numerical evidence. Prose containing "=" is not silently treated as algebra.
pub(super) fn surface(text:&str,language:&str)->Option<(String,bool,bool)>{
    if !matches!(language,"auto"|"en"|"fr"){return None;}
    let original=text.trim().trim_end_matches('?').trim();
    if !original.contains('='){return None;}
    let lower=original.to_lowercase();
    for (intro,french) in [("solve: ",false),("solve ",false),("résous: ",true),("résous ",true),("résoudre ",true)]{
        if lower.starts_with(intro){
            return Some((original.get(intro.len()..)?.trim().to_owned(),language=="fr"||(language=="auto"&&french),true));
        }
    }
    if original.len()>65536{return None;}
    let parsed=tokens(original).ok()?;
    // Bare equations are admitted only when specific numerical syntax is
    // present and no whitespace-separated prose occurs between names.
    if !parsed.iter().any(|t|matches!(t,Token::Number(_)))||parsed.windows(2).any(|p|matches!((&p[0],&p[1]),(Token::Name(_),Token::Name(_)))){
        return None;
    }
    Some((original.to_owned(),language=="fr",false))
}
pub(super) struct System{pub matrix:Vec<Vec<Value>>,pub rhs:Vec<Value>,pub names:Vec<String>,pub work:u64,pub memory:u64}
pub(super) fn parse(body:&str,cancel:&AtomicBool,memory:u64)->Result<System,String>{
    // Admission before allocation, including arbitrary-precision literals.
    let bytes=body.len() as u64;
    if bytes.saturating_mul(bytes).saturating_mul(16)>memory{return Err("E_RESOURCE: exact equation parsing memory".into());}
    let tokens=tokens(body)?;
    let mut p=Parser{tokens:&tokens,at:0,cancel};
    let mut rows=Vec::new();let mut names=BTreeSet::new();
    while p.at<tokens.len(){
        let left=p.expression(0)?;
        if p.take()!=Some(Token::Equal){return Err("Every equation needs one equals sign".into());}
        let row=left.combine(p.expression(0)?,true);
        names.extend(row.terms.keys().cloned());rows.push(row);
        if p.at==tokens.len(){break;}
        if p.take()!=Some(Token::Next){return Err("Separate complete equations with a semicolon or newline".into());}
    }
    if rows.is_empty()||names.is_empty(){return Err("At least one variable is required for a linear system".into());}
    let names=names.into_iter().collect::<Vec<_>>();
    let m=rows.len() as u64;let n=names.len() as u64;
    // Include elimination, transformation matrix verification and all basis
    // residuals; bounded by the dimensions and coefficient input size.
    let resident=m.saturating_mul(n).saturating_mul(2).saturating_add(m.saturating_mul(m))
        .saturating_add(n.saturating_mul(n)).saturating_add(m.saturating_mul(3));
    let coefficient_bytes=bytes.saturating_mul(m.min(n).saturating_add(1)).saturating_add(256);
    let required=resident.saturating_mul(coefficient_bytes);
    if required>memory{return Err("E_RESOURCE: exact linear system memory".into());}
    let work=bytes.saturating_add(m.saturating_mul(m).saturating_mul(n.saturating_add(m).saturating_add(1)))
        .saturating_add(m.saturating_mul(n).saturating_mul(n)).max(1);
    let matrix=rows.iter().map(|row|names.iter().map(|name|row.terms.get(name).map(encode).unwrap_or_else(||json!("0"))).collect()).collect();
    let rhs=rows.into_iter().map(|row|encode(&-row.constant)).collect();
    Ok(System{matrix,rhs,names,work,memory:required})
}
pub(super) fn solve(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<(),String>{
    let source=s.meaning["source"].as_str().ok_or("E_INPUT: exact equation source missing")?.to_owned();
    let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);
    let system=match parse(&source,cancel,memory){
        Ok(system)=>system,
        Err(error) if error.starts_with("E_RESOURCE")||error.starts_with("E_CANCELLED")=>return Err(error),
        Err(error)=>{reject(s,"linear-equation-syntax",json!({"reason":error}));return Ok(());}
    };
    let workspace_work=grant["work"].as_u64().unwrap_or(10000);
    let work=grant["executionSteps"].as_u64().unwrap_or(workspace_work);
    if system.work>work||system.work>workspace_work{
        s.blocker=json!({"kind":"formal-primitive-admission","detail":"E_RESOURCE: exact linear execution budget",
            "requestedExecutionSteps":system.work,"requestedWorkspaceWork":system.work});return Ok(());
    }
    let request=json!({"operation":"reasoning.solve_linear","matrix":system.matrix,"rhs":system.rhs,"names":system.names,"memory_bytes":memory});
    let result=crate::reasoning::execute_cancelable(&request,cancel)?;
    if result["verification"]["certificate_recomputed"]!=true{return Err("E_VERIFY: exact linear certificate missing".into());}
    experience(s,"reasoning.solve_linear",system.work,Some(true),Value::Null);
    // Do not let a previous unrelated scalar silently answer "double it"
    // after a system with multiple solutions or variables.
    if !s.discourse.is_object(){s.discourse=json!({});}
    if let Some(record)=s.discourse.as_object_mut(){
        for key in ["lastValue","lastValueSource","lastValueSources","lastGroundedValue","exactValueSource","lastValueConversation","lastValueProject","lastQuantity"]{record.remove(key);}
    }
    if result["status"]=="unique"&&result["names"].as_array().is_some_and(|names|names.len()==1){
        s.discourse["lastValue"]=result["particular"][0].clone();
        s.discourse["lastValueSource"]=json!(s.source);s.discourse["lastValueSources"]=json!([s.source]);
        s.discourse["exactValueSource"]=json!(s.source);
    }
    let mut answer=match result["status"].as_str(){
        Some("unique")=>if s.language=="fr"{"Solution exacte unique".to_owned()}else{"Unique exact solution".to_owned()},
        Some("underdetermined")=>if s.language=="fr"{"Famille de solutions ; une solution particulière".to_owned()}else{"Solution family; one particular solution".to_owned()},
        Some("inconsistent")=>if s.language=="fr"{"Aucune solution".to_owned()}else{"No solution".to_owned()},
        _=>return Err("E_VERIFY: unrecognized exact linear result".into()),
    };
    if let (Some(names),Some(particular))=(result["names"].as_array(),result["particular"].as_array()){
        for (name,value) in names.iter().zip(particular){
            answer.push_str(&format!("\n{} = {}",name.as_str().unwrap_or("?"),value.as_str().unwrap_or("?")));
        }
    }
    s.meaning["utteranceSource"]=json!(s.source);
    s.answers=json!({"status":"linear-solved","result":result,"matrixInput":request,"estimatedMemoryBytes":system.memory,"estimatedPrimitiveWork":system.work,"naturalLanguageAcquired":false});
    s.responses.push(json!({"state":"computed","text":answer,"naturalLanguageAcquired":false}));
    s.blocker=Value::Null;s.phase="done".into();Ok(())
}
