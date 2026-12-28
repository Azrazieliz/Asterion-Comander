//! Native interpretation of the original spreadsheet's pure calculation
//! graph. The original cached cells, formula text and package bytes remain
//! untouched. Only locally admitted mathematical/text/Boolean expressions
//! are evaluated; unsupported references and functions remain unresolved.
//! No spreadsheet application, remote lookup, macro or external object runs.
use super::{hash,stop};
use serde_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet};
use std::sync::{Arc,atomic::AtomicBool};
use asterion_store::owned_inference::Budget;
#[derive(Clone,Debug,PartialEq)]
enum Token{Number(f64),Text(String),Word(String),Sheet(String),Plus,Minus,Mul,Div,Pow,Percent,Join,Eq,Ne,Lt,Le,Gt,Ge,Open,Close,Comma,Colon,Bang}
fn tokenize(s:&str,b:&mut Budget,c:&AtomicBool)->Result<Vec<Token>,String>{
    b.charge(s.len()as u64+1,c).map_err(|e|e.to_string())?;
    b.reserve((s.len()as u64).saturating_mul(16).saturating_add(64)).map_err(|e|e.to_string())?;
    let raw=s.trim().strip_prefix('=').unwrap_or(s.trim());let bytes=raw.as_bytes();let mut i=0;let mut result=Vec::new();
    while i<bytes.len(){stop(c)?;let ch=bytes[i];if ch.is_ascii_whitespace(){i+=1;continue;}
        let token=match ch{
            b'+' =>Token::Plus,b'-'=>Token::Minus,b'*'=>Token::Mul,b'/'=>Token::Div,b'^'=>Token::Pow,b'%'=>Token::Percent,b'&'=>Token::Join,b'='=>Token::Eq,
            b'('=>Token::Open,b')'=>Token::Close,b','|b';'=>Token::Comma,b':'=>Token::Colon,b'!'=>Token::Bang,
            b'<'|b'>'=>{let next=bytes.get(i+1).copied();match(ch,next){(b'<',Some(b'='))=>{i+=1;Token::Le},(b'>',Some(b'='))=>{i+=1;Token::Ge},(b'<',Some(b'>'))=>{i+=1;Token::Ne},(b'<',_)=>Token::Lt,_=>Token::Gt}},
            b'"'|b'\''=>{let quote=ch;let mut text=String::new();i+=1;let mut start=i;loop{let Some(pos)=bytes.get(i).copied()else{return Err("unclosed formula string or worksheet name".into());};if pos==quote{text.push_str(raw.get(start..i).ok_or("formula UTF8 boundary")?);if bytes.get(i+1)==Some(&quote){text.push(quote as char);i+=2;start=i;continue;}break;}i+=1;}if quote==b'"'{Token::Text(text)}else{Token::Sheet(text)}},
            v if v.is_ascii_digit()||v==b'.'&&bytes.get(i+1).is_some_and(|x|x.is_ascii_digit())=>{let start=i;i+=1;while bytes.get(i).is_some_and(|x|x.is_ascii_digit()||*x==b'.'){i+=1;}if bytes.get(i).is_some_and(|x|matches!(*x,b'e'|b'E')){i+=1;if bytes.get(i).is_some_and(|x|matches!(*x,b'+'|b'-')){i+=1;}while bytes.get(i).is_some_and(|x|x.is_ascii_digit()){i+=1;}}let n=raw[start..i].parse::<f64>().ok().filter(|v|v.is_finite()).ok_or("invalid original numeric literal")?;i-=1;Token::Number(n)},
            v if v.is_ascii_alphabetic()||v==b'_'||v==b'$'||v>=128=>{let start=i;i+=1;while bytes.get(i).is_some_and(|x|x.is_ascii_alphanumeric()||matches!(*x,b'_'|b'.'|b'$')||*x>=128){i+=1;}let word=raw.get(start..i).ok_or("invalid original formula identifier")?.to_owned();i-=1;Token::Word(word)},
            _=>return Err("unsupported original formula token, name or external reference".into()),
        };result.push(token);i+=1;
    }Ok(result)
}
#[derive(Clone,Debug)]
struct Ref{sheet:Option<String>,row:u64,col:u32}
fn reference(s:&str,sheet:Option<String>)->Option<Ref>{
    let s=s.replace('$',"").to_ascii_uppercase();let(col,row)=super::table_regions::address(&s)?;
    // Coordinates are bounded by the actual OOXML worksheet format, not a
    // fixed internal inventory of formulas.
    (col<=16384&&row<=1048576).then_some(Ref{sheet,row,col})
}
#[derive(Clone,Debug)]
enum Expr{Literal(Value),Ref(Ref),Range(Ref,Ref),Unary(Token,Arc<Expr>),Binary(Token,Arc<Expr>,Arc<Expr>),Call(String,Vec<Arc<Expr>>)}
struct Parser<'a>{tokens:&'a[Token],at:usize}
impl<'a> Parser<'a>{
    fn take(&mut self)->Option<Token>{let t=self.tokens.get(self.at)?.clone();self.at+=1;Some(t)}
    fn accept(&mut self,t:&Token)->bool{if self.tokens.get(self.at)==Some(t){self.at+=1;true}else{false}}
    fn cell(&mut self,first:Token)->Result<Ref,String>{match first{
        Token::Word(x)|Token::Sheet(x)=>if self.accept(&Token::Bang){let Some(Token::Word(cell))=self.take()else{return Err("worksheet reference has no cell coordinate".into());};reference(&cell,Some(x)).ok_or_else(||"invalid worksheet cell coordinate".into())}else{reference(&x,None).ok_or_else(||"unresolved original defined name".into())},_=>Err("cell coordinate required".into())}}
    // Iterative operator chains; nesting is guarded by stack extent rather
    // than accepting untrusted XML recursively without bound.
    fn expr(&mut self,min:u8,depth:usize)->Result<Arc<Expr>,String>{
        if depth>256{return Err("native formula expression stack extent unresolved".into());}
        let first=self.take().ok_or("incomplete original formula")?;
        let mut left=match first{
            Token::Number(n)=>Arc::new(Expr::Literal(json!(n))),Token::Text(s)=>Arc::new(Expr::Literal(json!(s))),
            Token::Plus|Token::Minus=>Arc::new(Expr::Unary(first,self.expr(7,depth+1)?)),
            Token::Open=>{let x=self.expr(1,depth+1)?;if !self.accept(&Token::Close){return Err("unclosed original formula expression".into());}x},
            Token::Word(ref word) if self.tokens.get(self.at)==Some(&Token::Open)=>{self.at+=1;let mut args=Vec::new();if !self.accept(&Token::Close){loop{args.push(self.expr(1,depth+1)?);if self.accept(&Token::Close){break;}if !self.accept(&Token::Comma){return Err("original formula argument separator missing".into());}}}Arc::new(Expr::Call(word.to_ascii_uppercase(),args))},
            Token::Word(ref word) if self.tokens.get(self.at)!=Some(&Token::Bang)&&matches!(word.to_ascii_uppercase().as_str(),"TRUE"|"FALSE")=>Arc::new(Expr::Literal(json!(word.eq_ignore_ascii_case("TRUE")))),
            Token::Word(_)|Token::Sheet(_)=>{let a=self.cell(first)?;if self.accept(&Token::Colon){let endpoint=self.take().ok_or("missing range endpoint")?;let mut z=self.cell(endpoint)?;if z.sheet.is_none(){z.sheet=a.sheet.clone();}Arc::new(Expr::Range(a,z))}else{Arc::new(Expr::Ref(a))}},
            _=>return Err("unsupported original expression operand".into()),
        };
        loop{let Some(op)=self.tokens.get(self.at).cloned()else{break;};
            if op==Token::Percent{if min>8{break;}self.at+=1;left=Arc::new(Expr::Unary(op,left));continue;}
            let precedence=match op{Token::Eq|Token::Ne|Token::Lt|Token::Le|Token::Gt|Token::Ge=>1,Token::Join=>2,Token::Plus|Token::Minus=>3,Token::Mul|Token::Div=>4,Token::Pow=>5,_=>break};
            if precedence<min{break;}self.at+=1;let right=self.expr(precedence+1,depth+1)?;left=Arc::new(Expr::Binary(op,left,right));
        }Ok(left)
    }
}
fn parse(s:&str,b:&mut Budget,c:&AtomicBool)->Result<Arc<Expr>,String>{let tokens=tokenize(s,b,c)?;let mut parser=Parser{tokens:&tokens,at:0};let ast=parser.expr(1,0)?;if parser.at!=tokens.len(){return Err("trailing or unsupported original formula form".into());}Ok(ast)}
type Key=(usize,u64,u32);
#[derive(Clone)]
struct Cell{source:Value,expr:Option<Result<Arc<Expr>,String>>}
#[derive(Clone,Debug)]
enum Data{Scalar(Value),Range{values:Vec<Value>,extent:u64}}
type Outcome=Result<Data,String>;
fn data_extent(v:&Data)->u64{match v{Data::Scalar(value)=>value.as_str().map_or(48,|s|s.len()as u64+48),Data::Range{values,..}=>values.iter().map(|v|v.as_str().map_or(48,|s|s.len()as u64+48)).fold(64u64,u64::saturating_add)}}
fn outcome_extent(v:&Outcome)->u64{match v{Ok(data)=>data_extent(data),Err(e)=>e.len()as u64+48}}
fn account_values(values:&[Outcome],b:&mut Budget,c:&AtomicBool)->Result<(),String>{let extent=values.iter().map(outcome_extent).fold(0u64,u64::saturating_add);b.charge(extent.max(1),c).map_err(|e|e.to_string())?;b.reserve(extent.saturating_mul(4)).map_err(|e|e.to_string())}
fn scalar(data:Data)->Result<Value,String>{match data{Data::Scalar(v)=>Ok(v),Data::Range{..}=>Err("range used as scalar without an explicit operator".into())}}
fn number(v:&Value)->Result<f64,String>{if v.is_null(){return Ok(0.);}if let Some(b)=v.as_bool(){return Ok(if b{1.}else{0.});}v.as_f64().filter(|x|x.is_finite()).ok_or_else(||"non-numeric original scalar".into())}
fn truth(v:&Value)->Result<bool,String>{if let Some(b)=v.as_bool(){return Ok(b);}if v.is_null(){return Ok(false);}Ok(number(v)?!=0.)}
fn finite(n:f64)->Outcome{if n.is_finite(){Ok(Data::Scalar(json!(n)))}else{Err("nonfinite original calculated result".into())}}
fn text(v:&Value)->Result<String,String>{if let Some(s)=v.as_str(){return Ok(s.into());}if v.is_null(){return Ok(String::new());}if v.is_boolean(){return Ok(if v==true{"TRUE"}else{"FALSE"}.into());}if v.is_number(){return Ok(v.to_string());}Err("unsupported formula scalar formatting".into())}
fn compare(a:&Value,b:&Value)->Result<std::cmp::Ordering,String>{if a.is_number()&&b.is_number(){return number(a)?.partial_cmp(&number(b)?).ok_or_else(||"nonfinite original comparison".into());}if let(Some(a),Some(b))=(a.as_str(),b.as_str()){return Ok(a.to_lowercase().cmp(&b.to_lowercase()));}if let(Some(a),Some(b))=(a.as_bool(),b.as_bool()){return Ok(a.cmp(&b));}if a.is_null()&&b.is_null(){return Ok(std::cmp::Ordering::Equal);}Err("mixed or ambiguous spreadsheet comparison".into())}
fn unary(op:&Token,v:Data)->Outcome{let n=number(&scalar(v)?)?;finite(match op{Token::Plus=>n,Token::Minus=>-n,Token::Percent=>n/100.,_=>return Err("unsupported unary formula operator".into())})}
fn binary(op:&Token,a:Data,b:Data)->Outcome{let a=scalar(a)?;let b=scalar(b)?;use std::cmp::Ordering::*;match op{
    Token::Join=>Ok(Data::Scalar(json!(format!("{}{}",text(&a)?,text(&b)?)))),
    Token::Eq|Token::Ne|Token::Lt|Token::Le|Token::Gt|Token::Ge=>{let relation=compare(&a,&b)?;Ok(Data::Scalar(json!(match op{Token::Eq=>relation==Equal,Token::Ne=>relation!=Equal,Token::Lt=>relation==Less,Token::Le=>relation!=Greater,Token::Gt=>relation==Greater,Token::Ge=>relation!=Less,_=>unreachable!()})))},
    _=>{let(x,y)=(number(&a)?,number(&b)?);finite(match op{Token::Plus=>x+y,Token::Minus=>x-y,Token::Mul=>x*y,Token::Div if y!=0.=>x/y,Token::Div=>return Err("division by zero".into()),Token::Pow=>x.powf(y),_=>return Err("unsupported original binary formula operator".into())})}
}}
fn numeric_args(values:&[Data])->Result<Vec<f64>,String>{let mut out=vec![];for v in values{match v{Data::Scalar(s)=>{if !s.is_null(){out.push(number(s)?);}},Data::Range{values,..}=>{for s in values{if s.is_number(){out.push(number(s)?);}}}}}Ok(out)}
fn call(name:&str,args:Vec<Data>)->Outcome{
    let n=args.len();let one=||->Result<f64,String>{if n!=1{return Err("single numeric argument required".into());}number(&scalar(args[0].clone())?)};
    match name{
        "SUM"|"PRODUCT"|"AVERAGE"|"MIN"|"MAX"|"COUNT"=>{let data=numeric_args(&args)?;let value=match name{
            "SUM"=>data.iter().sum(),"PRODUCT"=>if data.is_empty(){0.}else{data.iter().product()},"COUNT"=>data.len()as f64,
            "AVERAGE" if !data.is_empty()=>data.iter().sum::<f64>()/data.len()as f64,"AVERAGE"=>return Err("average of empty range".into()),
            "MIN"=>data.into_iter().reduce(f64::min).unwrap_or(0.),_=>data.into_iter().reduce(f64::max).unwrap_or(0.)};finite(value)},
        "COUNTA"|"COUNTBLANK"=>{let mut count=0u64;for arg in args{match arg{Data::Scalar(v)=>{let yes=if name=="COUNTA"{!v.is_null()}else{v.is_null()||v==""};count+=u64::from(yes);},Data::Range{values,extent}=>{let nonblank=values.iter().filter(|v|!v.is_null()).count()as u64;let populated=values.iter().filter(|v|!v.is_null()&&**v!="").count()as u64;count=count.saturating_add(if name=="COUNTA"{nonblank}else{extent.saturating_sub(populated)});}}}finite(count as f64)},
        "ABS"=>finite(one()?.abs()),"SQRT"=>finite(one()?.sqrt()),"EXP"=>finite(one()?.exp()),"LN"=>finite(one()?.ln()),"INT"=>finite(one()?.floor()),"SIGN"=>{let v=one()?;finite(if v==0.{0.}else{v.signum()})},
        "ROUND"|"ROUNDDOWN"|"ROUNDUP" if n==2=>{let a=number(&scalar(args[0].clone())?)?;let d=number(&scalar(args[1].clone())?)?;if d.fract()!=0.||d.abs()>308.{return Err("rounding precision not representable".into());}let p=10f64.powf(d);finite(if name=="ROUND"{(a*p).round()/p}else if name=="ROUNDDOWN"{(a*p).trunc()/p}else{(a*p).abs().ceil()*a.signum()/p})},
        "AND"|"OR"=>{let mut seen=false;let mut result=name=="AND";for arg in args{match arg{Data::Scalar(v)=>{let b=truth(&v)?;seen=true;if name=="AND"{result&=b}else{result|=b}},Data::Range{values,..}=>{for v in values{if !v.is_number()&&!v.is_boolean(){continue;}let b=truth(&v)?;seen=true;if name=="AND"{result&=b}else{result|=b}}}}}if !seen{return Err("no logical argument values".into());}Ok(Data::Scalar(json!(result)))},
        "NOT" if n==1=>Ok(Data::Scalar(json!(!truth(&scalar(args[0].clone())?)?))),
        "TRUE"|"FALSE" if n==0=>Ok(Data::Scalar(json!(name=="TRUE"))),
        "LEN" if n==1=>finite(text(&scalar(args[0].clone())?)?.encode_utf16().count()as f64),
        "LOWER"|"UPPER" if n==1=>{let s=text(&scalar(args[0].clone())?)?;Ok(Data::Scalar(json!(if name=="LOWER"{s.to_lowercase()}else{s.to_uppercase()})))},
        "CONCATENATE"|"CONCAT"=>{let mut out=String::new();for arg in args{match arg{Data::Scalar(v)=>out.push_str(&text(&v)?),Data::Range{values,..}=>{for v in values{out.push_str(&text(&v)?);}}}}Ok(Data::Scalar(json!(out)))},
        _=>Err(format!("unsupported original pure function {name}")),
    }
}
struct Graph{names:Vec<String>,parts:Vec<String>,cells:BTreeMap<Key,Cell>,memo:BTreeMap<Key,Outcome>,active:BTreeSet<Key>,edges:BTreeMap<Key,BTreeSet<Key>>,ranges:BTreeMap<Key,Vec<Value>>,persistent_bytes:u64}
enum Task{Read(Key,Option<Key>),Finish(Key),Eval(Arc<Expr>,Key),Unary(Token),Binary(Token),Call(String,usize),If(Arc<Expr>,Option<Arc<Expr>>,Key),Range(usize,u64)}
impl Graph{
    fn key(&self,r:&Ref,origin:Key)->Result<Key,String>{let sh=if let Some(s)=&r.sheet{let mut rows=self.names.iter().enumerate().filter(|(_,name)|name.to_lowercase()==s.to_lowercase());let i=rows.next().ok_or("original worksheet reference absent")?.0;if rows.next().is_some(){return Err("ambiguous worksheet reference".into());}i}else{origin.0};Ok((sh,r.row,r.col))}
    fn receipt(&self,k:Key)->Value{let mut n=k.2;let mut letters=Vec::new();while n>0{n-=1;letters.push((b'A'+(n%26)as u8)as char);n/=26;}let coordinate=format!("{}{}",letters.into_iter().rev().collect::<String>(),k.1);let source=self.cells.get(&k).map(|c|&c.source);
        json!({"sheet":self.names[k.0],"partSha256":self.parts[k.0],"cell":coordinate,"originalCellPresent":source.is_some(),
            "actualOriginalCellKind":source.map(|c|&c["kind"]),"actualOriginalNonformulaValue":source.filter(|c|c["formula"].is_null()).map(|c|&c["value"]),
            "actualOriginalFormulaSha256":source.and_then(|c|c["formula"].as_str()).map(|f|hash(f.as_bytes()))})}
    fn read(&mut self,root:Key,b:&mut Budget,c:&AtomicBool)->Result<Outcome,String>{
        let start=b.live_bytes;let retained=self.persistent_bytes;let mut tasks=vec![Task::Read(root,None)];let mut values:Vec<Outcome>=vec![];
        while let Some(task)=tasks.pop(){b.charge(1,c).map_err(|e|e.to_string())?;match task{
            Task::Read(k,parent)=>{if let Some(p)=parent{let edge=self.edges.entry(p).or_default();if !edge.contains(&k){b.reserve(96).map_err(|e|e.to_string())?;self.persistent_bytes=self.persistent_bytes.saturating_add(96);edge.insert(k);}}
                if let Some(value)=self.memo.get(&k){b.reserve(outcome_extent(value)).map_err(|e|e.to_string())?;values.push(value.clone());continue;}
                let Some(cell)=self.cells.get(&k)else{values.push(Ok(Data::Scalar(Value::Null)));continue;};
                if let Some(expr)=&cell.expr{match expr{Err(e)=>values.push(Err(e.clone())),Ok(expr)=>{
                    if !self.active.insert(k){values.push(Err("circular original formula dependency".into()));continue;}
                    b.reserve(128).map_err(|e|e.to_string())?;tasks.push(Task::Finish(k));tasks.push(Task::Eval(expr.clone(),k));
                }}}else if cell.source["kind"]=="error-text"||cell.source["kind"]=="unsupported-type"{values.push(Err("original source cell error or unsupported type".into()));}else{b.reserve(cell.source["value"].as_str().map_or(48,|s|s.len()as u64+48)).map_err(|e|e.to_string())?;values.push(Ok(Data::Scalar(cell.source["value"].clone())));}
            },
            Task::Finish(k)=>{let result=values.pop().ok_or("internal formula result stack")?.and_then(|v|scalar(v).map(Data::Scalar));self.active.remove(&k);
                let bytes=match &result{Ok(Data::Scalar(v))=>v.to_string().len(),Ok(_)=>0,Err(e)=>e.len()};b.reserve(bytes as u64+128).map_err(|e|e.to_string())?;self.persistent_bytes=self.persistent_bytes.saturating_add(bytes as u64+128);self.memo.insert(k,result.clone());values.push(result);},
            Task::Eval(expr,owner)=>match expr.as_ref(){
                Expr::Literal(v)=>{b.reserve(v.as_str().map_or(48,|s|s.len()as u64+48)).map_err(|e|e.to_string())?;values.push(Ok(Data::Scalar(v.clone())));},
                Expr::Ref(r)=>match self.key(r,owner){Ok(k)=>tasks.push(Task::Read(k,Some(owner))),Err(e)=>values.push(Err(e))},
                Expr::Range(a,z)=>{let coords=self.key(a,owner).and_then(|a|self.key(z,owner).map(|z|(a,z)));match coords{Ok((a,z)) if a.0==z.0=>{let top=a.1.min(z.1);let bottom=a.1.max(z.1);let left=a.2.min(z.2);let right=a.2.max(z.2);
                    let extent=(bottom-top+1).saturating_mul(u64::from(right-left+1));let mut keys=vec![];
                    for (&k,_)in self.cells.range((a.0,top,0)..=(a.0,bottom,u32::MAX)){b.charge(1,c).map_err(|e|e.to_string())?;if (left..=right).contains(&k.2){b.reserve(64).map_err(|e|e.to_string())?;keys.push(k);}}
                    let record=json!({"from":self.receipt((a.0,top,left)),"to":self.receipt((a.0,bottom,right)),"actualCoordinateExtent":extent,"presentOriginalCells":keys.len(),"omittedCoordinatesAreSpreadsheetBlanks":true});let bytes=record.to_string().len()as u64+96;b.reserve(bytes).map_err(|e|e.to_string())?;self.persistent_bytes=self.persistent_bytes.saturating_add(bytes);self.ranges.entry(owner).or_default().push(record);
                    tasks.push(Task::Range(keys.len(),extent));for k in keys.into_iter().rev(){tasks.push(Task::Read(k,Some(owner)));}
                },Ok(_)=>values.push(Err("cross-worksheet rectangular range unresolved".into())),Err(e)=>values.push(Err(e))}},
                Expr::Unary(op,x)=>{tasks.push(Task::Unary(op.clone()));tasks.push(Task::Eval(x.clone(),owner));},
                Expr::Binary(op,a,z)=>{tasks.push(Task::Binary(op.clone()));tasks.push(Task::Eval(z.clone(),owner));tasks.push(Task::Eval(a.clone(),owner));},
                Expr::Call(name,args) if name=="IF"&&(2..=3).contains(&args.len())=>{tasks.push(Task::If(args[1].clone(),args.get(2).cloned(),owner));tasks.push(Task::Eval(args[0].clone(),owner));},
                Expr::Call(name,args)=>{tasks.push(Task::Call(name.clone(),args.len()));for arg in args.iter().rev(){tasks.push(Task::Eval(arg.clone(),owner));}},
            },
            Task::Unary(op)=>{let value=values.pop().ok_or("internal unary stack")?.and_then(|v|unary(&op,v));values.push(value);},
            Task::Binary(op)=>{if op==Token::Join{let start=values.len().checked_sub(2).ok_or("internal binary stack")?;account_values(&values[start..],b,c)?;}let right=values.pop().ok_or("internal binary stack")?;let left=values.pop().ok_or("internal binary stack")?;let value=left.and_then(|a|right.and_then(|z|binary(&op,a,z)));values.push(value);},
            Task::Call(name,n)=>{let start=values.len().checked_sub(n).ok_or("internal call stack")?;account_values(&values[start..],b,c)?;let args=values.split_off(start).into_iter().collect::<Result<Vec<_>,_>>();let value=args.and_then(|args|call(&name,args));values.push(value);},
            Task::If(yes,no,owner)=>{let check=values.pop().ok_or("internal IF stack")?.and_then(scalar).and_then(|x|truth(&x));match check{Ok(true)=>tasks.push(Task::Eval(yes,owner)),Ok(false)=>if let Some(no)=no{tasks.push(Task::Eval(no,owner))}else{values.push(Ok(Data::Scalar(json!(false))))},Err(e)=>values.push(Err(e))}},
            Task::Range(n,extent)=>{let start=values.len().checked_sub(n).ok_or("internal range stack")?;let range=values.split_off(start).into_iter().map(|r|r.and_then(scalar)).collect::<Result<Vec<_>,_>>();values.push(range.map(|values|Data::Range{values,extent}));},
        }}
        if values.len()!=1||!self.active.is_empty(){return Err("native formula dependency stack incomplete".into());}
        // Retain original dependency postings and memoized source-derived
        // scalar values; reclaim temporary operand, range and traversal
        // accounting between independently requested formula roots.
        b.release(b.live_bytes.saturating_sub(start.saturating_add(self.persistent_bytes.saturating_sub(retained))));
        Ok(values.pop().unwrap())
    }
}
/// Annotate a separate derived formula graph on the observed original model.
/// Assembled dependency receipts retain direct original edges (with transitive
/// graph identity), exact source coordinates, and independently recomputed
/// results rather than the workbook's saved cache.
pub(super) fn derive(model:&mut Value,b:&mut Budget,c:&AtomicBool)->Result<(),String>{
    if model["kind"]!="spreadsheet"{return Ok(());}
    let mut g=Graph{names:vec![],parts:vec![],cells:BTreeMap::new(),memo:BTreeMap::new(),active:BTreeSet::new(),edges:BTreeMap::new(),ranges:BTreeMap::new(),persistent_bytes:0};
    let mut roots=vec![];
    for (sheet,row)in model["worksheets"].as_array().into_iter().flatten().enumerate(){g.names.push(row["name"].as_str().ok_or("original worksheet identity")?.into());g.parts.push(row["partSha256"].as_str().ok_or("original worksheet digest")?.into());
        for cell in row["cells"].as_array().into_iter().flatten(){b.charge(1,c).map_err(|e|e.to_string())?;let Some((col,r))=cell["address"].as_str().and_then(super::table_regions::address)else{continue;};let key=(sheet,r,col);b.reserve(cell.to_string().len()as u64*4+128).map_err(|e|e.to_string())?;let source=cell.clone();
            let expr=cell["formula"].as_str().map(|text|if matches!(cell["formulaType"].as_str(),None|Some("normal"|"shared"))&&!text.trim().is_empty(){parse(text,b,c)}else{Err("original array, table, or unresolved shared formula requires additional structural interpretation".into())});if expr.is_some(){roots.push(key);}g.cells.insert(key,Cell{source,expr});
        }}
    let root_count=roots.len();let mut rows=Vec::new();let mut completed=0usize;
    for key in roots{stop(c)?;let result=g.read(key,b,c)?;let original=&g.cells[&key].source;let (status,value,reason)=match result{Ok(Data::Scalar(value))=>{completed+=1;("derived",value,Value::Null)},Ok(_)=>("unresolved",Value::Null,json!("original formula produced a non-scalar result")),Err(e)=>("unresolved",Value::Null,json!(e))};
        let related=g.edges.get(&key).into_iter().flatten().map(|k|g.receipt(*k)).collect::<Vec<_>>();let ranges=g.ranges.get(&key).cloned().unwrap_or_default();
        let cached=original["value"].clone();let cache_agreement=if status!="derived"||cached.is_null(){Value::Null}else if value.is_number()&&cached.is_number(){json!(value.as_f64()==cached.as_f64())}else{json!(value==cached)};
        let row=json!({"originalCell":g.receipt(key),"actualOriginalFormula":original["formula"],"actualOriginalFormulaSha256":hash(original["formula"].as_str().unwrap_or("").as_bytes()),"state":status,"derivedValue":value,"unresolvedReason":reason,"directOriginalDependencies":related,"actualSourceRanges":ranges,"originalCachedValue":cached,"recomputedValueExactlyMatchesCache":cache_agreement,"cachedValueUsedForDerivation":false});
        b.reserve(row.to_string().len()as u64*4+128).map_err(|e|e.to_string())?;rows.push(row);
    }
    model["nativePureFormulaGraph"]=json!({"schema":"asterion.control.source-spreadsheet-formula-graph/1","actualDerivations":rows,"actualDerivedFormulaCount":completed,"allOriginalFormulasResolved":completed==root_count,"externalRetrievalPerformed":false,"macrosOrExternalObjectsExecuted":false,"originalCachedValuesUnchanged":true});Ok(())
}

fn original_references(objective:&str)->BTreeSet<String>{
    objective.split(|c:char|!(c.is_ascii_alphanumeric()||c=='$')).filter_map(|word|{
        let value=word.replace('$',"").to_ascii_uppercase();reference(&value,None).map(|_|value)
    }).collect()
}
pub(super) fn answer(q:&Value,model:&Value)->Result<Option<Value>,String>{
    let graph=&model["nativePureFormulaGraph"];if graph["schema"]!="asterion.control.source-spreadsheet-formula-graph/1"{return Ok(None);}
    let objective=super::required(q,"objective")?;let coordinates=original_references(objective);if coordinates.is_empty(){return Ok(None);}
    let objective_lower=objective.to_lowercase();let named=model["worksheets"].as_array().into_iter().flatten().filter_map(|sheet|sheet["name"].as_str()).filter(|name|{let lower=name.to_lowercase();objective_lower.match_indices(lower.as_str()).any(|(i,s)|{
        let before=objective_lower.get(..i).and_then(|v|v.chars().last());let after=objective_lower.get(i+s.len()..).and_then(|v|v.chars().next());
        before.is_none_or(|c|!c.is_alphanumeric()&&c!='_')&&after.is_none_or(|c|!c.is_alphanumeric()&&c!='_')
    })}).collect::<BTreeSet<_>>();
    let mut selected=vec![];
    for coord in coordinates{
        let candidates=graph["actualDerivations"].as_array().into_iter().flatten().filter(|row|row["originalCell"]["cell"]==coord&&(named.is_empty()||row["originalCell"]["sheet"].as_str().is_some_and(|n|named.contains(n)))).collect::<Vec<_>>();
        if candidates.is_empty(){return Ok(None);}if candidates.len()!=1{return Ok(Some(json!({"state":"unresolved","reason":format!("Original formula cell {coord} occurs on more than one worksheet; identify its worksheet."),"possibleOriginalCells":candidates.iter().map(|r|&r["originalCell"]).collect::<Vec<_>>(),"externalEffectsAuthorized":false})));}selected.push(candidates[0]);
    }
    let mut texts=vec![];let mut witnesses=vec![];let mut results=vec![];let mut all_resolved=true;
    for row in selected{
        let cell=&row["originalCell"];let name=format!("{}!{}",cell["sheet"].as_str().unwrap_or(""),cell["cell"].as_str().unwrap_or(""));
        if row["state"]=="derived"{let v=&row["derivedValue"];let deps=row["directOriginalDependencies"].as_array().map(Vec::len).unwrap_or(0);
            let d=if row["recomputedValueExactlyMatchesCache"]==false{" The saved workbook cache differs."}else{""};texts.push(format!("{name}: {} yields {} from {deps} directly referenced original cells.{d}",row["actualOriginalFormula"].as_str().unwrap_or(""),v.as_str().map(str::to_owned).unwrap_or_else(||v.to_string())));
            results.push(json!({"group":name,"value":v,"rowCount":deps}));
            witnesses.push(json!({"factId":hash(row.to_string().as_bytes()),"path":name,"observedValue":v,"evidenceKind":"native-computed-source-value","originalCellOrRowEvidence":{"kind":"native-derived-formula-cell","sheet":cell["sheet"],"partSha256":cell["partSha256"],"sourceCell":{"address":cell["cell"],"actualOriginalFormula":row["actualOriginalFormula"]},"actualNativeFormulaDerivation":row}}));
        }else{all_resolved=false;texts.push(format!("{name}: the original formula could not be fully interpreted ({})",row["unresolvedReason"].as_str().unwrap_or("unresolved calculation")));}
    }
    Ok(Some(json!({"state":if all_resolved{"answered"}else{"unresolved"},"schema":"asterion.control.original-office-relational-answer/1","originalSource":q["sourceRoot"],"originalSha256":q["sha256"],"originalObjective":objective,"answer":texts.join("\n"),"derivedQuery":{"operation":"pure-source-formula-derivation","results":results},"observationWitnesses":witnesses,"nativeFormulaDependencyGraph":graph,"formulaExecutionEstablished":all_resolved,"cachedValuesUsedForDerivation":false,"externalRetrievalPerformed":false,"externalEffectsAuthorized":false})))
}
