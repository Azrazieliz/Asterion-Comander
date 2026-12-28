//! Exact closed C/C++ fixed-width value source compiler. The native engine
//! consumes original translation units and exact named header declarations;
//! no C preprocessor, compiler, host execution or dynamic linker participates
//! in inference. Unsupported ABI, pointer/effect and conditional compilation
//! mechanisms remain explicit unqualified source, not invented behavior.
use super::{HostSemantics,nonempty,raw_digest,lexer::{tokens,Token}};
use serde_json::{json,Value};
use std::{collections::{BTreeMap,BTreeSet},sync::atomic::{AtomicBool,Ordering}};
type R<T>=Result<T,String>;
fn sha(v:&str)->String{raw_digest(v)}
#[derive(Clone,Debug,Eq,PartialEq,Ord,PartialOrd)]enum Ty{Bool,I32,U32,Double,Size,String(bool),CStringLiteral,Vector(Box<Ty>,bool),Auto(bool),OutputNamed(String),OutputSlot(Box<Ty>),Callback(String,Vec<Ty>,Box<Ty>),Named(String),Borrowed(String,bool),Record(String,Vec<(String,Ty)>),RefRecord(String,Vec<(String,Ty)>,bool),Array(Box<Ty>,usize)}
impl Ty{fn shape(&self)->R<Value>{Ok(match self{Self::Bool=>json!({"kind":"boolean"}),Self::I32=>json!({"kind":"integer","minimum":i32::MIN,"maximum":i32::MAX}),Self::U32=>json!({"kind":"unsignedInteger","minimum":0,"maximum":u32::MAX}),Self::Double=>json!({"kind":"number"}),Self::Size=>json!({"kind":"unsignedInteger","minimum":0,"maximum":u64::MAX}),Self::String(_)=>json!({"kind":"string"}),Self::Vector(item,_)=>json!({"kind":"array","items":item.shape()?}),Self::Record(_,fields)|Self::RefRecord(_,fields,_)=>json!({"kind":"record","additional":false,"fields":fields.iter().map(|(n,t)|Ok((n.clone(),t.shape()?))).collect::<R<serde_json::Map<String,Value>>>()?}),Self::Array(item,size)=>json!({"kind":"array","items":item.shape()?,"length":size}),_=>return Err("E_DEPENDENCY: C original record type unresolved".into())})}fn numeric(&self)->bool{matches!(self,Self::I32|Self::U32|Self::Double|Self::Size)}}
#[derive(Clone,Debug)]enum Expr{Var(String),Const(Value,Ty),Field(Box<Expr>,String,bool),Index(Box<Expr>,Box<Expr>),Call(String,Vec<Expr>),Method(Box<Expr>,String,Vec<Expr>),Move(Box<Expr>),Unary(String,Box<Expr>),Binary(String,Box<Expr>,Box<Expr>,usize,usize),Choice(Box<Expr>,Box<Expr>,Box<Expr>),Record(String,Vec<Expr>)}
#[derive(Clone,Debug)]enum Stmt{Return(Expr),Continue,Decl(String,Ty,Expr,bool),Set(String,Expr),SetPath(String,Vec<String>,Expr),If(Expr,Vec<Stmt>,Vec<Stmt>),For(String,Ty,Expr,Expr,Vec<Stmt>),ForEach(String,Ty,Expr,Vec<Stmt>),While(Expr,Vec<Stmt>),Block(Vec<Stmt>)}
#[derive(Clone,Debug)]struct Function{params:Vec<(String,Ty)>,result:Ty,body:Option<Vec<Token>>,internal:bool,a:usize,b:usize,template:Option<String>}
#[derive(Clone,Debug,Default)]struct Unit{headers:Vec<String>,stdlib:BTreeSet<String>,types:BTreeMap<String,Vec<(String,Ty)>>,functions:BTreeMap<String,Function>}
fn preprocessing(source:&str,header:bool,cpp:bool)->R<(String,Vec<String>,BTreeSet<String>)>{
 let mut bytes=source.as_bytes().to_vec();let mut offset=0usize;let mut includes=vec![];let mut stdlib=BTreeSet::new();let mut guard=None;let mut guard_defined=false;let mut guard_ended=false;let mut seen_code=false;
 for line in source.split_inclusive('\n'){let t=line.trim();if t.starts_with('#'){
  let body=t[1..].trim_start();let (directive,rest)=body.split_once(char::is_whitespace).map(|(a,b)|(a,b.trim())).unwrap_or((body,""));
  match directive{"include"=>{if rest.starts_with('"')&&rest.ends_with('"'){let name=&rest[1..rest.len()-1];if name.is_empty()||name.contains('\\'){return Err("E_SCOPE: C original include path".into())}includes.push(name.into());}else if rest.starts_with('<')&&rest.ends_with('>'){let name=&rest[1..rest.len()-1];if !matches!(name,"stdint.h"|"stdbool.h"|"stddef.h"|"cstdint"|"cstddef")&&!(cpp&&matches!(name,"vector"|"string"|"utility")){return Err(format!("E_UNSUPPORTED: C standard/external header {name} has no admitted semantic profile"));}stdlib.insert(name.into());}else{return Err("E_UNSUPPORTED: computed C include directive".into())}},
   "ifndef" if header&&!seen_code&&guard.is_none()&&!guard_ended&&rest.bytes().all(|b|b.is_ascii_alphanumeric()||b==b'_')&&!rest.is_empty()=>guard=Some(rest.to_string()),
   "define" if guard.as_deref()==Some(rest)&&!guard_defined&&!seen_code=>guard_defined=true,
   "endif" if rest.is_empty()&&guard.is_some()&&guard_defined&&!guard_ended=>guard_ended=true,
   "pragma" if header&&rest=="once"=>{},
   _=>return Err(format!("E_UNSUPPORTED: C conditional/macro source directive #{directive} requires original compiler configuration"))}
  for b in &mut bytes[offset..offset+line.len()]{if *b!=b'\n'&&*b!=b'\r'{*b=b' ';}}
 }else if !t.is_empty()&&!t.starts_with("//")&&!t.starts_with("/*"){if guard_ended{return Err("E_UNSUPPORTED: C source after exact header guard".into())}seen_code=true;}
 offset+=line.len();}if guard.is_some()&&(!guard_defined||!guard_ended){return Err("E_SOURCE: incomplete conventional C header guard".into())}Ok((String::from_utf8(bytes).map_err(|_|"E_SOURCE: C exact preprocessor byte extent")?,includes,stdlib))}
fn lex(source:&str,language:&str,c:&AtomicBool)->R<Vec<Token>>{
 let raw=tokens(source,language,c)?;let mut result=vec![];let mut i=0;while i<raw.len(){let mut t=raw[i].clone();
  if t.word=="<literal>"{t.word=source[t.byte..t.end].into();}
  else if t.word.bytes().all(|b|b.is_ascii_digit())&&t.word.len()==1{let start=t.byte;let mut end=t.end;let bytes=source.as_bytes();while end<bytes.len()&&bytes[end].is_ascii_digit(){end+=1;}if bytes.get(end)==Some(&b'.')&&bytes.get(end+1).is_some_and(u8::is_ascii_digit){end+=1;while end<bytes.len()&&bytes[end].is_ascii_digit(){end+=1;}}if matches!(bytes.get(end),Some(b'e'|b'E')){end+=1;if matches!(bytes.get(end),Some(b'+'|b'-')){end+=1;}while end<bytes.len()&&bytes[end].is_ascii_digit(){end+=1;}}if matches!(bytes.get(end),Some(b'u'|b'U')){end+=1;}t.word=source[start..end].into();t.end=end;while i+1<raw.len()&&raw[i+1].byte<end{i+=1;}}
  else if let Some(op)=["<<=",">>=","->","&&","||","==","!=","<=",">=","++","--","+=","-=","*=","<<",">>","::"].into_iter().find(|op|source[t.byte..].starts_with(op)){t.word=op.into();t.end=t.byte+op.len();while i+1<raw.len()&&raw[i+1].byte<t.end{i+=1;}}
 result.push(t);i+=1;}Ok(result)}
struct Parser{tokens:Vec<Token>,at:usize,depth:usize,cpp:bool}
impl Parser{
 fn word(&self)->&str{self.tokens.get(self.at).map(|t|t.word.as_str()).unwrap_or("")}
 fn peek(&self,n:usize)->&str{self.tokens.get(self.at+n).map(|t|t.word.as_str()).unwrap_or("")}
 fn next(&mut self)->R<Token>{let v=self.tokens.get(self.at).cloned().ok_or("E_SOURCE: truncated C source syntax")?;self.at+=1;Ok(v)}
 fn take(&mut self,s:&str)->bool{if self.word()==s{self.at+=1;true}else{false}}
 fn expect(&mut self,s:&str)->R<()>{if self.take(s){Ok(())}else{Err(format!("E_SOURCE: expected C {s}, observed {}",self.word()))}}
 fn ident(&mut self)->R<String>{let t=self.next()?;if t.identifier&&t.word.bytes().all(|b|b.is_ascii_alphanumeric()||b==b'_'){Ok(t.word)}else{Err("E_SOURCE: C identifier expected".into())}}
 fn group(&mut self,open:&str,close:&str)->R<Vec<Token>>{let begin=self.at;self.expect(open)?;let mut level=1usize;while level>0{let t=self.next()?;if t.word==open{level+=1;if level>256{return Err("E_RESOURCE: C body extent nesting".into())}}else if t.word==close{level-=1;}}Ok(self.tokens[begin..self.at].to_vec())}
 fn enter(&mut self)->R<()>{self.depth+=1;if self.depth>128{Err("E_RESOURCE: C syntax nesting".into())}else{Ok(())}}
 fn close_template(&mut self)->R<()>{
  if self.take(">"){return Ok(())}if self.word()==">>"{let token=&mut self.tokens[self.at];token.word=">".into();token.byte+=1;return Ok(())}
  Err("E_SOURCE: expected exact C++ standard type closing bracket".into())
 }
 fn ty(&mut self)->R<Ty>{
  let readonly=self.take("const");let mut qualified=false;
  let name=if self.take("struct"){self.ident()?}else{let a=self.ident()?;if a=="std"&&self.take("::"){qualified=true;self.ident()?}else{a}};
  let ty=if self.cpp&&qualified&&name=="vector"{self.expect("<")?;let inner=self.ty()?;self.close_template()?;Ty::Vector(Box::new(inner),false)}
  else if self.cpp&&qualified&&name=="string"{Ty::String(false)}
  else if self.cpp&&qualified&&name=="size_t"{Ty::Size}
  else if self.cpp&&!qualified&&name=="auto"{Ty::Auto(false)}
  else{match name.as_str(){"bool"|"_Bool"=>Ty::Bool,"int32_t"|"int"=>Ty::I32,"uint32_t"=>Ty::U32,"double"=>Ty::Double,_=>Ty::Named(name)}};
  let readonly=readonly||self.take("const");let pointer=self.take("*");let reference=!pointer&&self.cpp&&self.take("&");
  if pointer||reference{
    if !readonly{if self.cpp&&reference{if let Ty::Named(name)=ty{return Ok(Ty::OutputNamed(name))}}return Err("E_UNSUPPORTED: mutable or escaping C pointer/reference outside exact write-only output projection".into())}
    match ty{
      Ty::Named(name)=>Ok(Ty::Borrowed(name,pointer)),
      Ty::Vector(item,false)if reference=>Ok(Ty::Vector(item,true)),
      Ty::String(false)if reference=>Ok(Ty::String(true)),
      Ty::Auto(false)if reference=>Ok(Ty::Auto(true)),
      _=>Err("E_UNSUPPORTED: original C scalar pointer/reference outside profile".into())
    }
  }else{Ok(ty)}
 }

 fn fields(&mut self)->R<Vec<(String,Ty)>>{let mut fields=vec![];let mut seen=BTreeSet::new();self.expect("{")?;while !self.take("}"){let mut ty=self.ty()?;let name=self.ident()?;if !seen.insert(name.clone()){return Err("E_SOURCE: duplicate original C struct field".into())}if self.take("["){let n=self.next()?.word.parse::<usize>().ok().filter(|n|*n>0&&*n<=4096).ok_or("E_UNSUPPORTED: C fixed array extent must be original finite decimal literal")?;self.expect("]")?;ty=Ty::Array(Box::new(ty),n);}self.expect(";")?;fields.push((name,ty));}Ok(fields)}
 fn params(&mut self)->R<Vec<(String,Ty)>>{self.expect("(")?;let mut result=vec![];let mut seen=BTreeSet::new();if self.peek(0)=="void"&&self.peek(1)==")"{self.at+=2;return Ok(result)}if self.take(")"){return Ok(result)}loop{let ty=self.ty()?;let name=self.ident()?;if !seen.insert(name.clone()){return Err("E_SOURCE: duplicate C parameter".into())}result.push((name,ty));if self.take(")"){break;}self.expect(",")?;}Ok(result)}
 fn inline_lambda(&mut self)->R<(Vec<(String,Ty)>,Expr)>{
  self.expect("[")?;self.expect("]")?;self.expect("(")?;let mut params=vec![];let mut seen=BTreeSet::new();
  while !self.take(")"){let ty=self.ty()?;let name=if matches!(self.word(),","|")"){format!("_asterion_unnamed_lambda_parameter_{}",params.len())}else{self.ident()?};if !seen.insert(name.clone()){return Err("E_SOURCE: duplicate original C++ lambda parameter".into())}params.push((name,ty));if self.take(")"){break}self.expect(",")?;}
  let body=self.block()?;let [Stmt::Return(value)]=body.as_slice()else{return Err("E_UNSUPPORTED: original no-capture C++ callback must contain an exact single return expression".into())};
  if self.at!=self.tokens.len(){return Err("E_SOURCE: C++ original callback extent contains extra syntax".into())}Ok((params,value.clone()))
 }
 fn declaration(mut self,mut unit:Unit)->R<Unit>{while self.at<self.tokens.len(){if self.take(";"){continue;}let begin=self.tokens[self.at].byte;
  if self.take("typedef"){self.expect("struct")?;let tag=if self.word()=="{"{None}else{Some(self.ident()?)};let fields=self.fields()?;let name=self.ident()?;self.expect(";")?;if unit.types.insert(name.clone(),fields.clone()).is_some(){return Err("E_SOURCE: duplicate C typedef record".into())}if let Some(tag)=tag.filter(|t|t!=&name){if unit.types.insert(tag,fields).is_some(){return Err("E_SOURCE: duplicate C struct tag".into())}}continue;}
  if self.word()=="struct"&&self.peek(2)=="{"{self.at+=1;let name=self.ident()?;let fields=self.fields()?;self.expect(";")?;if unit.types.insert(name,fields).is_some(){return Err("E_SOURCE: duplicate C struct".into())}continue;}
  let template=if self.cpp&&self.take("template"){self.expect("<")?;if !self.take("class")&&!self.take("typename"){return Err("E_UNSUPPORTED: original C++ generic declaration requires exact single type parameter".into())}let param=self.ident()?;self.close_template()?;Some(param)}else{None};
  let internal=self.take("static");self.take("inline");self.take("extern");let result=self.ty()?;let name=self.ident()?;let params=self.params()?;let body=if self.take(";"){None}else{Some(self.group("{","}")?)};let end=self.tokens[self.at-1].end;
  let f=Function{params,result,body,internal,a:begin,b:end,template};if let Some(previous)=unit.functions.get(&name){if previous.params.iter().map(|(_,t)|t).ne(f.params.iter().map(|(_,t)|t))||previous.result!=f.result||previous.template!=f.template||previous.internal!=f.internal||previous.body.is_some()&&f.body.is_some(){return Err("E_SCOPE: ambiguous C exact function declaration".into())}if f.body.is_none(){continue;}}
  unit.functions.insert(name,f);
 }Ok(unit)}
 fn block(&mut self)->R<Vec<Stmt>>{self.enter()?;self.expect("{")?;let mut out=vec![];while !self.take("}"){if self.take(";"){continue;}out.push(self.statement()?);}self.depth-=1;Ok(out)}
 fn assignment_ahead(&self)->bool{
  let Some(first)=self.tokens.get(self.at)else{return false};if !first.identifier{return false}
  let mut i=self.at+1;
  while self.tokens.get(i).is_some_and(|t|t.word==".")&&self.tokens.get(i+1).is_some_and(|t|t.identifier){i+=2;}
  self.tokens.get(i).is_some_and(|t|matches!(t.word.as_str(),"="|"+="|"-="|"*="|"++"|"--"))
 }
 fn local_assignment(&mut self)->R<Stmt>{
  let name=self.ident()?;let mut path=vec![];let mut prior=Expr::Var(name.clone());
  while self.take("."){let field=self.ident()?;prior=Expr::Field(Box::new(prior),field.clone(),false);path.push(field);}
  let op=self.next()?;
  let postfix=matches!(op.word.as_str(),"++"|"--");let value=if postfix{Expr::Const(json!(1),Ty::I32)}else{self.expr(0)?};self.expect(";")?;
  let expr=if op.word=="="{value}else{
   // Postfix +/- token is a two-character update, not an ordinary one-byte
   // binary source token; do not fabricate a mutation frontier site.
   let(a,b)=if postfix{(op.byte,op.byte)}else{(op.byte,op.end-1)};
   Expr::Binary(op.word[..1].into(),Box::new(prior),Box::new(value),a,b)
  };
  Ok(if path.is_empty(){Stmt::Set(name,expr)}else{Stmt::SetPath(name,path,expr)})
 }
 fn statement(&mut self)->R<Stmt>{if self.take("continue"){self.expect(";")?;return Ok(Stmt::Continue)}if self.take("return"){let x=self.expr(0)?;self.expect(";")?;Ok(Stmt::Return(x))}else if self.take("if"){self.expect("(")?;let x=self.expr(0)?;self.expect(")")?;let yes=if self.word()=="{"{self.block()?}else{vec![self.statement()?]};let no=if self.take("else"){if self.word()=="{"{self.block()?}else{vec![self.statement()?]}}else{vec![]};Ok(Stmt::If(x,yes,no))}else if self.take("for"){self.expect("(")?;let ty=self.ty()?;let name=self.ident()?;if self.cpp&&self.take(":"){let values=self.expr(0)?;self.expect(")")?;let body=if self.word()=="{"{self.block()?}else{vec![self.statement()?]};return Ok(Stmt::ForEach(name,ty,values,body));}self.expect("=")?;let start=self.expr(0)?;self.expect(";")?;let condition=self.expr(0)?;self.expect(";")?;let incr=if self.take("++"){self.ident()?}else{let i=self.ident()?;self.expect("++")?;i};if incr!=name{return Err("E_UNSUPPORTED: C source loop lacks exact original monotone induction increment".into())}self.expect(")")?;let body=if self.word()=="{"{self.block()?}else{vec![self.statement()?]};Ok(Stmt::For(name,ty,start,condition,body))}else if self.take("while"){self.expect("(")?;let condition=self.expr(0)?;self.expect(")")?;let body=if self.word()=="{"{self.block()?}else{vec![self.statement()?]};Ok(Stmt::While(condition,body))}else if self.word()=="{"{Ok(Stmt::Block(self.block()?))}else if self.assignment_ahead(){self.local_assignment()}else{
  let start=self.at;let ty=self.ty()?;let readonly=self.tokens[start..self.at].iter().any(|t|t.word=="const");let name=self.ident()?;
  let expr=if self.cpp&&self.take("{"){
   let Ty::Named(record)=&ty else{return Err("E_UNSUPPORTED: C++ direct brace initialization requires an exact original owned aggregate declaration".into())};Expr::Record(record.clone(),self.arguments("}")?)
  }else{self.expect("=")?;self.expr(0)?};
  self.expect(";")?;Ok(Stmt::Decl(name,ty,expr,readonly))
 }}

 fn expr(&mut self,min:u8)->R<Expr>{self.enter()?;let mut left=self.atom()?;loop{if self.take("."){let name=self.ident()?;if self.cpp&&self.take("("){left=Expr::Method(Box::new(left),name,self.arguments(")")?);}else{left=Expr::Field(Box::new(left),name,false);}continue}if self.take("->"){left=Expr::Field(Box::new(left),self.ident()?,true);continue}if self.take("["){let index=self.expr(0)?;self.expect("]")?;left=Expr::Index(Box::new(left),Box::new(index));continue}
  let binding=match self.word(){"||"=>1,"&&"=>2,"|"=>3,"^"=>4,"&"=>5,"=="|"!="=>6,"<"|"<="|">"|">="=>7,"<<"|">>"=>8,"+"|"-"=>9,"*"|"/"|"%"=>10,_=>0};if binding==0||binding<min{break;}let t=self.next()?;let right=self.expr(binding+1)?;left=Expr::Binary(t.word,Box::new(left),Box::new(right),t.byte,t.end);}
  if min==0&&self.take("?"){let yes=self.expr(0)?;self.expect(":")?;let no=self.expr(0)?;left=Expr::Choice(Box::new(left),Box::new(yes),Box::new(no));}self.depth-=1;Ok(left)}
 fn arguments(&mut self,end:&str)->R<Vec<Expr>>{let mut values=vec![];while !self.take(end){values.push(self.expr(0)?);if !self.take(","){self.expect(end)?;break;}}Ok(values)}
 fn atom(&mut self)->R<Expr>{if matches!(self.word(),"!"|"-"|"~"|"+"){let op=self.next()?.word;return Ok(Expr::Unary(op,Box::new(self.expr(11)?)))}if self.take("("){if self.peek(1)==")"&&self.peek(2)=="{"{let name=self.ident()?;self.expect(")")?;self.expect("{")?;return Ok(Expr::Record(name,self.arguments("}")?))}let x=self.expr(0)?;self.expect(")")?;return Ok(x)}let t=self.next()?;
  if self.cpp&&t.word.starts_with('"'){let text=cpp_string_literal(&t.word)?;return Ok(Expr::Const(json!(text),Ty::CStringLiteral))}
  if t.word=="true"||t.word=="false"{return Ok(Expr::Const(json!(t.word=="true"),Ty::Bool))}if t.word.bytes().next().is_some_and(|b|b.is_ascii_digit()){let raw=t.word;let suffix=raw.ends_with('u')||raw.ends_with('U');let n=if suffix{&raw[..raw.len()-1]}else{&raw};if n.contains(['.','e','E']){let f=n.parse::<f64>().ok().filter(|n|n.is_finite()).ok_or("E_UNSUPPORTED: C floating constant")?;if suffix{return Err("E_SOURCE: invalid C floating suffix".into())}return Ok(Expr::Const(json!(f),Ty::Double))}let value=n.parse::<u64>().map_err(|_|"E_UNSUPPORTED: C decimal literal")?;if suffix&&value<=u32::MAX as u64{return Ok(Expr::Const(json!(value),Ty::U32))}if !suffix&&value<=i32::MAX as u64{return Ok(Expr::Const(json!(value),Ty::I32))}return Err("E_UNSUPPORTED: C original integer literal wider than fixed 32-bit type".into())}
  if !t.identifier{return Err("E_UNSUPPORTED: C expression outside typed value profile".into())}
  if self.cpp&&t.word=="std"&&self.take("::"){let method=self.ident()?;if method=="move"{self.expect("(")?;let value=self.expr(0)?;self.expect(")")?;return Ok(Expr::Move(Box::new(value)))}if method=="size_t"{self.expect("(")?;return Ok(Expr::Call("std::size_t".into(),self.arguments(")")?))}return Err("E_UNSUPPORTED: standard C++ qualified expression outside exact owned value profile".into())}
  if self.take("("){return Ok(Expr::Call(t.word,self.arguments(")")?))}if self.cpp&&self.take("{"){return Ok(Expr::Record(t.word,self.arguments("}")?))}Ok(Expr::Var(t.word))}
}
fn cpp_string_literal(source:&str)->R<String>{
 if !source.starts_with('"')||!source.ends_with('"'){return Err("E_SOURCE: invalid C++ narrow string literal".into())}
 let mut chars=source[1..source.len()-1].chars();let mut result=String::new();
 while let Some(c)=chars.next(){if c=='\\'{result.push(match chars.next().ok_or("E_SOURCE: incomplete C++ string escape")?{'\\'=>'\\','"'=>'"','n'=>'\n','r'=>'\r','t'=>'\t',_=>return Err("E_UNSUPPORTED: C++ string escape outside exact UTF-8 profile".into())})}
 else{if c.is_control(){return Err("E_UNSUPPORTED: C++ literal control byte source extent".into())}result.push(c)}}
 Ok(result)
}
fn string_ty(t:&Ty)->bool{matches!(t,Ty::String(_)|Ty::CStringLiteral)}
fn cpp_string_eq(a:Value,b:Value)->Value{json!({"op":"compare","operator":"in","args":[a,{"op":"array","items":[b]}]})}
fn constant(v:Value)->Value{json!({"op":"const","value":v})}fn var(n:&str)->Value{json!({"op":"var","name":n})}fn int(op:&str,a:Value,b:Value)->Value{json!({"op":"integer","operator":op,"args":[a,b]})}fn real(op:&str,args:Vec<Value>)->Value{json!({"op":"arithmetic","operator":op,"args":args})}fn cmp(op:&str,a:Value,b:Value)->Value{json!({"op":"compare","operator":op,"numeric":"exact-real","args":[a,b]})}fn not(v:Value)->Value{json!({"op":"not","value":v})}fn ifv(c:Value,a:Value,b:Value)->Value{json!({"op":"if","condition":c,"then":a,"else":b})}fn logical(op:&str,a:Value,b:Value)->Value{json!({"op":op,"items":[a,b]})}fn field(v:Value,n:&str)->Value{json!({"op":"get","value":v,"path":format!("/{}",n.replace('~',"~0").replace('/',"~1"))})}fn letv(n:&str,v:Value,b:Value)->Value{json!({"op":"let","bindings":[{"name":n,"value":v}],"body":b})}
fn numeric_eq(a:Value,b:Value)->Value{logical("and",cmp("le",a.clone(),b.clone()),cmp("ge",a,b))}fn truth(v:Value,t:&Ty)->R<Value>{match t{Ty::Bool=>Ok(v),Ty::I32|Ty::U32|Ty::Double|Ty::Size=>Ok(not(numeric_eq(v,constant(json!(0))))),_=>Err("E_UNSUPPORTED: C scalar truth condition does not admit pointer identity".into())}}
fn double(v:Value)->Value{real("neg",vec![real("neg",vec![v])])}
fn bounded_u32(v:Value)->Value{int("rem",v,constant(json!(4294967296u64)))}
// C++ size_t is explicitly qualified as the 64-bit unsigned target
// profile. Never materialize an out-of-range intermediate in the JSON WP09
// value domain: decompose wrapped operations into exact bounded limbs.
fn size_add(a:Value,b:Value,serial:&str)->Value{
 let x=format!("{serial}_a");let y=format!("{serial}_b");let bound=int("sub",constant(json!(u64::MAX)),var(&y));
 letv(&x,a,letv(&y,b,ifv(cmp("le",var(&x),bound.clone()),int("add",var(&x),var(&y)),int("sub",int("sub",var(&x),bound),constant(json!(1))))))
}
fn size_sub(a:Value,b:Value,serial:&str)->Value{
 let x=format!("{serial}_a");let y=format!("{serial}_b");
 letv(&x,a,letv(&y,b,ifv(cmp("ge",var(&x),var(&y)),int("sub",var(&x),var(&y)),int("add",int("sub",constant(json!(u64::MAX)),int("sub",var(&y),var(&x))),constant(json!(1))))))
}
fn size_mul(a:Value,b:Value,serial:&str)->Value{
 let x=format!("{serial}_a");let y=format!("{serial}_b");let radix=constant(json!(4294967296u64));
 let al=bounded_u32(var(&x));let bl=bounded_u32(var(&y));let ah=int("div",var(&x),radix.clone());let bh=int("div",var(&y),radix.clone());
 let low=int("mul",al.clone(),bl.clone());let cross=bounded_u32(int("add",bounded_u32(int("mul",ah,bl)),bounded_u32(int("mul",bh,al))));
 letv(&x,a,letv(&y,b,size_add(low,int("mul",cross,radix),&format!("{serial}_cross"))))
}
fn signed_checked(v:Value,n:&str)->Value{let x=var(n);letv(n,v,json!({"op":"assert","condition":logical("and",cmp("ge",x.clone(),constant(json!(i32::MIN))),cmp("le",x.clone(),constant(json!(i32::MAX)))),"value":x,"code":"C_SOURCE_UNDEFINED_SIGNED_INTEGER_OVERFLOW_OUTSIDE_QUALIFIED_DOMAIN"}))}
fn require(condition:Value,value:Value,code:&str)->Value{json!({"op":"assert","condition":condition,"value":value,"code":code})}
fn scalar_convert(v:Value,actual:&Ty,wanted:&Ty,serial:&str)->R<Value>{if actual==wanted{return Ok(v)}match(actual,wanted){(_,Ty::Bool)=>truth(v,actual),(Ty::Bool,Ty::I32|Ty::U32|Ty::Size)=>Ok(ifv(v,constant(json!(1)),constant(json!(0)))),(Ty::I32,Ty::U32)=>Ok(bounded_u32(v)),(Ty::U32,Ty::I32)=>Ok(signed_checked(v,serial)),(Ty::I32|Ty::U32|Ty::Size,Ty::Double)=>Ok(real("neg",vec![real("neg",vec![v])])),(Ty::Bool,Ty::Double)=>Ok(ifv(v,constant(json!(1.0)),constant(json!(0.0)))),(Ty::U32,Ty::Size)=>Ok(v),(Ty::I32,Ty::Size)=>{let item=var(serial);Ok(letv(serial,v,ifv(cmp("lt",item.clone(),constant(json!(0))),int("add",constant(json!(u64::MAX)),int("add",item.clone(),constant(json!(1)))),item)))},
 (Ty::Size,Ty::U32)=>Ok(bounded_u32(v)),(Ty::Size,Ty::I32)=>Ok(signed_checked(v,serial)),
 (Ty::String(_)|Ty::CStringLiteral,Ty::String(_))=>Ok(v),(Ty::Vector(a,_),Ty::Vector(b,_))if a==b=>Ok(v),
 (Ty::Record(name,a),Ty::RefRecord(wanted,b,false))if name==wanted&&a==b=>Ok(v),(Ty::RefRecord(name,a,false),Ty::Record(wanted,b))if name==wanted&&a==b=>Ok(v),(Ty::Record(name,a),Ty::RefRecord(wanted,b,true))if name==wanted&&a==b=>Err("E_SCOPE: original C pointer construction requires explicit source borrow".into()),_=>Err(format!("E_TYPE: C exact original value conversion {actual:?} to {wanted:?} is unqualified"))}}
fn common(a:&Ty,b:&Ty)->R<Ty>{if !a.numeric()&&a!=&Ty::Bool||!b.numeric()&&b!=&Ty::Bool{return Err("E_UNSUPPORTED: C operator requires original scalar types".into())}Ok(if a==&Ty::Double||b==&Ty::Double{Ty::Double}else if a==&Ty::Size||b==&Ty::Size{Ty::Size}else if a==&Ty::U32||b==&Ty::U32{Ty::U32}else{Ty::I32})}
fn same_type(a:&Ty,b:&Ty)->bool{a==b}
fn path_ok(p:&str)->bool{!p.starts_with('/')&&!p.contains('\\')&&p.split('/').all(|x|!matches!(x,""|"."|".."|".git"))}
fn header_path(from:&str,request:&str,sources:&BTreeMap<String,&str>)->R<String>{let mut parts=from.split('/').collect::<Vec<_>>();parts.pop();for p in request.split('/'){match p{"."=>{},".."=>{if parts.pop().is_none(){return Err("E_SCOPE: C include outside original source snapshot".into())}},""=>return Err("E_SCOPE: empty C include path segment".into()),x=>parts.push(x)}}let p=parts.join("/");if !sources.contains_key(&p){return Err(format!("E_DEPENDENCY: exact original C relative header {request} absent"))}Ok(p)}
fn c_module(path:&str,src:&str,cpp:bool,c:&AtomicBool)->R<Unit>{let header=path.ends_with(".h")||path.ends_with(".hpp");let(masked,headers,stdlib)=preprocessing(src,header,cpp)?;let parser=Parser{tokens:lex(&masked,if cpp{"cpp"}else{"c"},c)?,at:0,depth:0,cpp};let unit=Unit{headers,stdlib,..Unit::default()};parser.declaration(unit)}
fn id(path:&str,symbol:&str)->String{format!("_asterion_c_{}_{}",&sha(path)[..16],&sha(symbol)[..16])}
type Env=BTreeMap<String,(Value,Ty)>;
#[derive(Clone,Debug)]
struct InlineWitness{caller:String,source_sha:String,call_a:usize,call_b:usize,lambda_a:usize,lambda_b:usize,tokens:Vec<Token>}
fn original_header_reference(sources:&BTreeMap<String,&str>,caller:&str,source:&str,header:&str)->bool{
 for line in source.lines(){let t=line.trim();if let Some(rest)=t.strip_prefix("#include"){let rest=rest.trim();if rest.starts_with('"')&&rest.ends_with('"'){
  let request=&rest[1..rest.len()-1];
  if header_path(caller,request,sources).ok().as_deref()==Some(header){return true}
  // A unique retained exact header basename referenced by the original caller
  // is a source linkage candidate; independent host compiler include-route
  // qualification is separately necessary for the actual target.
  let suffix=format!("/{request}");let found=sources.keys().filter(|p|p.as_str()==request||p.ends_with(&suffix)).collect::<Vec<_>>();
  if found.len()==1&&found[0].as_str()==header{return true}
 }}}
 false
}
fn invocation_arguments(tokens:&[Token],start:usize)->Option<(Vec<Vec<Token>>,usize)>{
 if tokens.get(start)?.word!="("{return None}let mut stack=vec![")"];let mut args=vec![];let mut begin=start+1;
 for i in start+1..tokens.len(){match tokens[i].word.as_str(){
  "("=>stack.push(")"),"["=>stack.push("]"),"{"=>stack.push("}"),
  ")"|"]"|"}"=>{if stack.pop()?!=tokens[i].word{return None}if stack.is_empty(){if i>begin{args.push(tokens[begin..i].to_vec());}return Some((args,i));}},
  "," if stack.len()==1=>{args.push(tokens[begin..i].to_vec());begin=i+1;},_=>{}
 }if stack.len()>256{return None}}
 None
}
// A call-looking token sequence inside a macro or inactive branch cannot
// establish a real original callback. Qualify only translation units with
// unconditional literal includes, retaining byte coordinates. Unsupported
// preprocessing is a missing source fact, never evidence for a binding.
fn candidate_caller_tokens(source:&str,c:&AtomicBool)->R<Option<Vec<Token>>>{
 let mut bytes=source.as_bytes().to_vec();let mut offset=0usize;let mut in_code=false;
 for line in source.split_inclusive('\n'){let t=line.trim();
  if t.ends_with('\\')||t.contains("/*")||t.contains("*/"){return Ok(None);}
  if let Some(x)=t.strip_prefix('#'){if in_code{return Ok(None);}let Some(x)=x.trim_start().strip_prefix("include")else{return Ok(None)};let x=x.trim();
   if x.len()<3||!((x.starts_with('"')&&x.ends_with('"'))||(x.starts_with('<')&&x.ends_with('>'))){return Ok(None);}
   for b in &mut bytes[offset..offset+line.len()]{if *b!=b'\n'{*b=b' ';}}
  }else if !t.is_empty()&&!t.starts_with("//"){in_code=true;}offset+=line.len();
 }match lex(std::str::from_utf8(&bytes).map_err(|_|"E_SOURCE: original caller byte extent")?,"cpp",c){Ok(t)=>Ok(Some(t)),Err(e)if e.starts_with("E_CANCELLED")=>Err(e),Err(_)=>Ok(None)}
}
fn inline_witnesses(sources:&BTreeMap<String,&str>,header:&str,symbol:&str,index:usize,arity:usize,c:&AtomicBool)->R<Vec<InlineWitness>>{
 let mut result=vec![];
 for(caller,source)in sources{if c.load(Ordering::Acquire){return Err("E_CANCELLED: original C++ callback evidence scan".into())}if caller==header||!matches!(caller.rsplit('.').next(),Some("cpp"|"cc"|"cxx"))||!original_header_reference(sources,caller,source,header){continue}
  let Some(tokens)=candidate_caller_tokens(source,c)?else{continue};
  for i in 0..tokens.len(){if tokens[i].word!=symbol||i>0&&matches!(tokens[i-1].word.as_str(),"."|"->"|"::")||tokens.get(i+1).is_none_or(|t|t.word!="("){continue}
   let Some((args,end))=invocation_arguments(&tokens,i+1)else{continue};if args.len()!=arity{continue}
   let Some(lambda)=args.get(index)else{continue};if lambda.get(0).is_none_or(|t|t.word!="[")||lambda.get(1).is_none_or(|t|t.word!="]")||lambda.get(2).is_none_or(|t|t.word!="("){continue}
   let mut parser=Parser{tokens:lambda.clone(),at:0,depth:0,cpp:true};if parser.inline_lambda().is_err(){continue}
   let a=lambda.first().unwrap().byte;let b=lambda.last().unwrap().end;
   if !result.iter().any(|w:&InlineWitness|w.caller==*caller&&w.lambda_a==a&&w.lambda_b==b){result.push(InlineWitness{caller:caller.clone(),source_sha:sha(source),call_a:tokens[i].byte,call_b:tokens[end].end,lambda_a:a,lambda_b:b,tokens:lambda.clone()});}
  }
 }
 result.sort_by(|a,b|(&a.caller,a.lambda_a).cmp(&(&b.caller,b.lambda_a)));Ok(result)
}
struct Engine<'a>{sources:BTreeMap<String,&'a str>,modules:BTreeMap<String,Result<Unit,String>>,reached:BTreeSet<String>,functions:BTreeMap<String,Value>,pending:BTreeSet<(String,String)>,links:Vec<Value>,symbols:Vec<Value>,sites:Vec<Value>,loop_proofs:Vec<Value>,callback_bindings:BTreeMap<(String,String),BTreeMap<String,Ty>>,callback_evidence:Vec<Value>,current_outputs:BTreeMap<String,Ty>,serial:u64,memory:u64,cpp:bool,cancel:&'a AtomicBool}
impl<'a> Engine<'a>{
 fn check(&self)->R<()>{if self.cancel.load(Ordering::Acquire){Err("E_CANCELLED: native C source linking".into())}else if self.serial>1_000_000{Err("E_RESOURCE: native C expression expansion".into())}else{Ok(())}}
 fn fresh(&mut self)->R<String>{self.serial+=1;self.check()?;Ok(format!("_asterion_c_local{}",self.serial))}
 fn load(&mut self,path:&str)->R<()>{if !self.modules.contains_key(path){let src=*self.sources.get(path).ok_or("E_DEPENDENCY: original C source unit absent")?;self.memory=self.memory.checked_sub((src.len()as u64).saturating_mul(96).saturating_add(4096)).ok_or("E_RESOURCE: C source memory admission")?;self.modules.insert(path.into(),c_module(path,src,self.cpp,self.cancel));}self.modules[path].as_ref().map(|_|()).map_err(Clone::clone)}
 fn unit(&self,path:&str)->R<&Unit>{self.modules.get(path).ok_or("E_INVARIANT: C source unit not loaded")?.as_ref().map_err(Clone::clone)}
 fn closure(&mut self,path:&str,paths:&mut BTreeSet<String>)->R<()>{self.check()?;if !paths.insert(path.into()){return Ok(())}self.load(path)?;self.reached.insert(path.into());let headers=self.unit(path)?.headers.clone();for request in headers{let h=header_path(path,&request,&self.sources)?;self.closure(&h,paths)?;}Ok(())}
 fn standard_header(&mut self,path:&str,name:&str)->R<()>{if !self.cpp{return Err("E_SCOPE: standard C++ owned value requires C++ original source".into())}let mut paths=BTreeSet::new();self.closure(path,&mut paths)?;if paths.iter().any(|p|self.unit(p).is_ok_and(|u|u.stdlib.contains(name))){Ok(())}else{Err(format!("E_SCOPE: exact C++ standard header {name} is absent from original closure"))}}
 fn type_in(&mut self,path:&str,ty:&Ty,visiting:&mut BTreeSet<String>)->R<Ty>{Ok(match ty{Ty::Named(name)|Ty::Borrowed(name,_)|Ty::OutputNamed(name)=>{if !visiting.insert(name.clone()){return Err("E_UNSUPPORTED: recursive C record type or pointer alias".into())}let mut paths=BTreeSet::new();self.closure(path,&mut paths)?;let mut declarations=vec![];for p in &paths{if let Some(row)=self.unit(p)?.types.get(name){declarations.push((p.clone(),row.clone()));}}if declarations.len()!=1{return Err(format!("E_DEPENDENCY: C exact record declaration {name} absent or ambiguous"))}let(owner,fields)=declarations.remove(0);let fields=fields.iter().map(|(n,t)|Ok((n.clone(),self.type_in(&owner,t,visiting)?))).collect::<R<Vec<_>>>()?;visiting.remove(name);if let Ty::Borrowed(_,pointer)=ty{Ty::RefRecord(name.clone(),fields,*pointer)}else if matches!(ty,Ty::OutputNamed(_)){let inner=Ty::Record(name.clone(),fields);if !Self::owned_type(&inner){return Err("E_SCOPE: original mutable output reference must name an exact recursively owned record".into())}Ty::OutputSlot(Box::new(inner))}else{Ty::Record(name.clone(),fields)}},Ty::Array(inner,n)=>Ty::Array(Box::new(self.type_in(path,inner,visiting)?),*n),
 Ty::Vector(inner,reference)=>{self.standard_header(path,"vector")?;let item=self.type_in(path,inner,visiting)?;if matches!(item,Ty::RefRecord(..)|Ty::Vector(_,true)|Ty::String(true)|Ty::Auto(_)|Ty::CStringLiteral){return Err("E_UNSUPPORTED: C++ vector item must be an admitted owned standard value".into())}Ty::Vector(Box::new(item),*reference)},
 Ty::String(reference)=>{self.standard_header(path,"string")?;Ty::String(*reference)},
 Ty::Size=>{self.standard_header(path,"cstddef")?;Ty::Size},
 Ty::Auto(_)|Ty::CStringLiteral=>return Err("E_UNSUPPORTED: C++ auto or literal pointer requires original local context inference".into()),primitive=>primitive.clone()})}
 fn resolve(&mut self,path:&str,ty:&Ty)->R<Ty>{self.type_in(path,ty,&mut BTreeSet::new())}
 fn bind_original_callback(&mut self,path:&str,symbol:&str,entry:&Value)->R<()>{
  self.load(path)?;let f=self.unit(path)?.functions.get(symbol).cloned().ok_or("E_DEPENDENCY: C++ original generic declaration absent")?;
  let Some(parameter_type)=f.template.clone()else{return Ok(())};
  let callback_parameters=f.params.iter().enumerate().filter(|(_,(_,t))|*t==Ty::Named(parameter_type.clone())).collect::<Vec<_>>();
  if callback_parameters.len()!=1{return Err("E_UNSUPPORTED: original generic C++ source must have one exact by-value callable parameter".into())}
  let (index,(parameter_name,_))=callback_parameters[0];
  let mut witnesses=inline_witnesses(&self.sources,path,symbol,index,f.params.len(),self.cancel)?;
  if let Some(selected)=entry.get("originalInlineCallback").filter(|v|v.is_object()){witnesses.retain(|w|selected["sourcePath"]==w.caller&&selected["startByte"]==w.lambda_a)}
  if witnesses.len()!=1{return Err(format!("E_DEPENDENCY: C++ original inline callback specialization absent or ambiguous: {} exact no-capture witnesses",witnesses.len()))}
  let witness=witnesses.remove(0);let mut parser=Parser{tokens:witness.tokens.clone(),at:0,depth:0,cpp:true};let (params,value)=parser.inline_lambda()?;
  let key=format!("_asterion_cpp_lambda_{}_{}", &sha(&witness.caller)[..16],witness.lambda_a);
  let mut env=Env::new();let mut argument_names=vec![];let mut types=vec![];
  for(name,ty)in params{let ty=self.resolve(path,&ty)?;if matches!(ty,Ty::OutputSlot(_)|Ty::Callback(..)){return Err("E_UNSUPPORTED: original C++ callback requires exact read-only typed values".into())}
   let native=self.fresh()?;argument_names.push(native.clone());env.insert(name,(if ty==Ty::Double{double(var(&native))}else{var(&native)},ty.clone()));types.push(ty);}
  let seen=self.sites.len();let (body,result)=self.exp(path,&value,&env,0)?;self.sites.truncate(seen);
  if !Self::owned_type(&result){return Err("E_UNSUPPORTED: original C++ callback result must be exact owned value".into())}
  self.functions.insert(key.clone(),json!({"parameters":argument_names,"body":body}));
  self.reached.insert(witness.caller.clone());
  self.symbols.push(json!({"path":witness.caller,"sourceSha256":witness.source_sha,"module":witness.caller,"symbol":"original-inline-no-capture-lambda","qualifiedSymbol":key,"definitionStartByte":witness.lambda_a,"definitionEndByte":witness.lambda_b,"scope":"exact original C++ inline caller lambda value proof"}));
  let evidence=json!({"templatePath":path,"templateSymbol":symbol,"templateTypeParameter":parameter_type,"originalCallableParameter":parameter_name,"sourcePath":witness.caller,"sourceSha256":witness.source_sha,"startByte":witness.lambda_a,"endByte":witness.lambda_b,"invocationStartByte":witness.call_a,"invocationEndByte":witness.call_b,"sourceOriginalInlineArgument":true,"captureCount":0,"originalLambdaBodyRestrictedToExactReturn":true,"actualCompilerTemplateSpecializationPending":true,"sourceCallbackExecutionByAmbientHost":false});
  self.links.push(json!({"fromPath":path,"targetPath":witness.caller,"symbol":parameter_name,"qualifiedSymbol":key,"originalTemplateCallableSourceWitness":evidence}));
  self.callback_evidence.push(evidence);self.callback_bindings.insert((path.into(),symbol.into()),BTreeMap::from([(parameter_name.clone(),Ty::Callback(key,types,Box::new(result)))]));Ok(())
 }
 fn signature(&mut self,path:&str,name:&str)->R<(Function,Vec<(String,Ty)>,Ty)>{self.load(path)?;let f=self.unit(path)?.functions.get(name).cloned().ok_or("E_DEPENDENCY: C original function declaration absent")?;let mut closure=BTreeSet::new();self.closure(path,&mut closure)?;let standard=closure.iter().any(|p|self.unit(p).is_ok_and(|u|u.stdlib.contains("stdint.h")||u.stdlib.contains("cstdint")));let bool_header=self.cpp||closure.iter().any(|p|self.unit(p).is_ok_and(|u|u.stdlib.contains("stdbool.h")));let fixed_spelling=closure.iter().any(|p|self.sources[p].contains("uint32_t")||self.sources[p].contains("int32_t"));if (!self.cpp||fixed_spelling)&&!standard||!bool_header{return Err("E_SCOPE: C fixed-width and boolean standard declaration authority not established".into())}
 let bound=self.callback_bindings.get(&(path.into(),name.into())).cloned().unwrap_or_default();
 let args=f.params.iter().map(|(n,t)|Ok((n.clone(),if let Some(callback)=bound.get(n){callback.clone()}else{self.resolve(path,t)?}))).collect::<R<Vec<_>>>()?;let result=self.resolve(path,&f.result)?;if matches!(result,Ty::String(true)|Ty::Vector(_,true)){return Err("E_UNSUPPORTED: C++ returned standard reference identity is not a standalone owned value".into())}Ok((f,args,result))}
 fn callable(&mut self,path:&str,name:&str)->R<(String,Vec<(String,Ty)>,Ty)>{self.load(path)?;if self.unit(path)?.functions.get(name).is_some_and(|f|f.body.is_some()){let(_,args,result)=self.signature(path,name)?;if args.iter().any(|(_,t)|matches!(t,Ty::OutputSlot(_)|Ty::Callback(..))){return Err("E_UNSUPPORTED: nested C++ output/reference or generic callback function call requires exact call-site adaptation".into())}self.pending.insert((path.into(),name.into()));return Ok((path.into(),args,result))}
  let mut closure=BTreeSet::new();self.closure(path,&mut closure)?;let mut declarations=vec![];for p in &closure{if let Some(f)=self.unit(p)?.functions.get(name){if !f.internal{declarations.push((p.clone(),f.clone()));}}}if declarations.is_empty(){return Err(format!("E_DEPENDENCY: C callable {name} has no original visible prototype"))}let (header,expected)=declarations.remove(0);if declarations.iter().any(|(_,f)|f.params.iter().map(|(_,t)|t).ne(expected.params.iter().map(|(_,t)|t))||f.result!=expected.result){return Err("E_SCOPE: conflicting visible C prototypes".into())}let (_,target_args,target_result)=self.signature(&header,name)?;
  let paths=self.sources.keys().filter(|p|if self.cpp{p.ends_with(".cpp")||p.ends_with(".cc")||p.ends_with(".cxx")}else{p.ends_with(".c")}).cloned().collect::<Vec<_>>();let mut definitions=vec![];
  for p in paths{if let Err(e)=self.load(&p){if e.starts_with("E_RESOURCE")||e.starts_with("E_CANCELLED"){return Err(e)}if self.sources[&p].match_indices(name).any(|(i,_)|self.sources[&p][..i].chars().next_back().is_none_or(|c|!c.is_alphanumeric()&&c!='_')&&self.sources[&p][i+name.len()..].trim_start().starts_with('(')){return Err(format!("E_SCOPE: original unqualified C source {p} may contain a competing declaration of {name}"));}continue;}if self.unit(&p)?.functions.get(name).is_some_and(|f|!f.internal&&f.body.is_some()){definitions.push(p);}}
  if definitions.len()!=1{return Err(format!("E_DEPENDENCY: exact original external C definition {name} absent or ambiguous"))}let target=definitions.remove(0);let (_,args,result)=self.signature(&target,name)?;if args.iter().any(|(_,t)|matches!(t,Ty::OutputSlot(_)|Ty::Callback(..))){return Err("E_UNSUPPORTED: nested C++ external output/reference or generic callback call requires exact call-site adaptation".into())}if args.iter().map(|(_,t)|t).ne(target_args.iter().map(|(_,t)|t))||result!=target_result{return Err("E_TYPE: C function definition does not match exact original header declaration".into())}self.pending.insert((target.clone(),name.into()));self.links.push(json!({"fromPath":path,"visiblePrototypePath":header,"targetPath":target,"symbol":name,"qualifiedSymbol":id(&target,name)}));Ok((target,args,result))}
 fn convert(&mut self,v:Value,actual:&Ty,wanted:&Ty)->R<Value>{scalar_convert(v,actual,wanted,&self.fresh()?)}
 fn exp(&mut self,path:&str,e:&Expr,env:&Env,depth:usize)->R<(Value,Ty)>{self.check()?;if depth>128{return Err("E_RESOURCE: C semantic expression nesting".into())}let d=depth+1;Ok(match e{
   Expr::Var(n)=>{let value=env.get(n).cloned().ok_or_else(||format!("E_SCOPE: C original lexical value {n} is not admitted"))?;if matches!(value.1,Ty::OutputSlot(_)|Ty::Callback(..)){return Err("E_SCOPE: original C++ output slot or callback cannot be read as a value".into())}value},Expr::Const(v,t)=>(constant(v.clone()),t.clone()),
   Expr::Field(receiver,name,arrow)=>{let(v,t)=self.exp(path,receiver,env,d)?;let fields=match(&t,*arrow){(Ty::Record(_,fields),false)=>fields,(Ty::RefRecord(_,fields,pointer),access)if *pointer==access=>fields,_=>return Err("E_SCOPE: C original field receiver has no exact by-value or read-only borrow identity".into())};let ty=fields.iter().find(|(n,_)|n==name).map(|(_,t)|t.clone()).ok_or("E_TYPE: C exact original struct field unavailable")?;(if ty==Ty::Double{double(field(v,name))}else{field(v,name)},ty)},
   Expr::Index(array,index)=>{let(v,t)=self.exp(path,array,env,d)?;let(item,bound)=match t{Ty::Array(item,size)=>(item,constant(json!(size))),Ty::Vector(item,_) => (item,json!({"op":"length","value":v.clone()})),_=>return Err("E_UNSUPPORTED: C index requires exact original fixed array or C++ standard vector".into())};let(i,it)=self.exp(path,index,env,d)?;if !matches!(it,Ty::I32|Ty::U32|Ty::Size){return Err("E_TYPE: C original array index must be fixed-width integer".into())}let key=self.fresh()?;let iv=var(&key);(letv(&key,i,require(logical("and",cmp("ge",iv.clone(),constant(json!(0))),cmp("lt",iv.clone(),bound)),json!({"op":"at","value":v,"key":iv}),"C_SOURCE_UNDEFINED_ARRAY_INDEX_OUTSIDE_QUALIFIED_DOMAIN")),*item)},
   Expr::Record(name,values)=>{let ty=self.resolve(path,&Ty::Named(name.clone()))?;let Ty::Record(_,fields)=&ty else{return Err("E_TYPE: C original aggregate record expression".into())};if values.len()!=fields.len(){return Err("E_UNSUPPORTED: C aggregate initialization requires all exact original fields".into())}let mut native=serde_json::Map::new();for ((key,wanted),expr)in fields.iter().zip(values){let(v,t)=self.exp(path,expr,env,d)?;native.insert(key.clone(),self.convert(v,&t,wanted)?);} (json!({"op":"record","fields":native}),ty)},
   Expr::Call(name,args)=>{if self.cpp&&matches!(name.as_str(),"size_t"|"std::size_t"){self.standard_header(path,"cstddef")?;
    let [expr]=args.as_slice()else{return Err("E_TYPE: C++ size_t functional conversion arity".into())};let(v,t)=self.exp(path,expr,env,d)?;if !matches!(t,Ty::I32|Ty::U32|Ty::Size|Ty::Bool){return Err("E_UNSUPPORTED: C++ size_t conversion requires original exact integer value".into())}return Ok((self.convert(v,&t,&Ty::Size)?,Ty::Size))
   }if let Some((_,ty))=env.get(name){if let Ty::Callback(key,params,result)=ty{
    if params.len()!=args.len(){return Err("E_TYPE: specialized original C++ callback call arity mismatch".into())}
    let mut values=vec![];for (arg,t)in args.iter().zip(params){let(v,actual)=self.exp(path,arg,env,d)?;values.push(self.convert(v,&actual,t)?);}return Ok((json!({"op":"call","name":key,"args":values}),(**result).clone()))
   }return Err("E_SCOPE: C dynamic pointer/call through local binding".into())}let(target,params,result)=self.callable(path,name)?;if params.len()!=args.len(){return Err("E_TYPE: C original callable arity mismatch".into())}let mut values=vec![];for (e,(_,t))in args.iter().zip(params){let(v,actual)=self.exp(path,e,env,d)?;values.push(self.convert(v,&actual,&t)?);} (json!({"op":"call","name":id(&target,name),"args":values}),result)},
   Expr::Method(receiver,name,args)=>{
    let(v,t)=self.exp(path,receiver,env,d)?;if !args.is_empty(){return Err("E_UNSUPPORTED: C++ standard owned method requires exact no-argument signature".into())}
    let length=match t{Ty::Vector(..)=>json!({"op":"length","value":v}),Ty::String(_)=>json!({"op":"text.byte-length","value":v}),_=>return Err("E_UNSUPPORTED: C++ method receiver lacks exact standard value declaration".into())};
    match name.as_str(){"size"|"length" if name=="size"||matches!(t,Ty::String(_))=>(length,Ty::Size),"empty"=>(numeric_eq(length,constant(json!(0))),Ty::Bool),_=>return Err("E_UNSUPPORTED: C++ original standard method outside exact read-only profile".into())}
   },
   Expr::Move(value)=>{self.standard_header(path,"utility")?;let(v,t)=self.exp(path,value,env,d)?;if !Self::owned_type(&t){return Err("E_SCOPE: C++ move source is not an exact owned value".into())}(v,t)},
   Expr::Unary(op,arg)=>{let(v,t)=self.exp(path,arg,env,d)?;match op.as_str(){"!"=>(not(truth(v,&t)?),Ty::Bool),"+" if t.numeric()=>(v,t),"-" if t==Ty::U32=>(bounded_u32(int("sub",constant(json!(0)),v)),Ty::U32),"-" if t==Ty::I32=>(signed_checked(int("sub",constant(json!(0)),v),&self.fresh()?),Ty::I32),"-" if t==Ty::Double=>(real("neg",vec![v]),Ty::Double),"~" if t==Ty::U32=>(int("xor",v,constant(json!(u32::MAX))),Ty::U32),_=>return Err("E_UNSUPPORTED: C original unary operator outside exact scalar semantics".into())}},
   Expr::Binary(op,a,b,start,end)=>{let(l,lt)=self.exp(path,a,env,d)?;let(r,rt)=self.exp(path,b,env,d)?;let output=if string_ty(&lt)&&string_ty(&rt)&&(matches!(lt,Ty::String(_))||matches!(rt,Ty::String(_))){
      match op.as_str(){"=="|"!="=>{let equal=cpp_string_eq(l,r);(if op=="!="{not(equal)}else{equal},Ty::Bool)},"+"=>(json!({"op":"concat","args":[l,r]}),Ty::String(false)),_=>return Err("E_UNSUPPORTED: C++ string operator outside exact byte value semantics".into())}
    }else if matches!(op.as_str(),"&&"|"||"){(logical(if op=="&&"{"and"}else{"or"},truth(l,&lt)?,truth(r,&rt)?),Ty::Bool)}else{let t=common(&lt,&rt)?;let l=self.convert(l,&lt,&t)?;let r=self.convert(r,&rt,&t)?;
     match op.as_str(){"=="|"!="=>{let e=numeric_eq(l,r);(if op=="!="{not(e)}else{e},Ty::Bool)},"<"|"<="|">"|">="=>(cmp(match op.as_str(){"<"=>"lt","<="=>"le",">"=>"gt",_=>"ge"},l,r),Ty::Bool),
      "+"|"-"|"*"|"/" if t==Ty::Double=>(real(match op.as_str(){"+"=>"add","-"=>"sub","*"=>"mul",_=>"div"},vec![l,r]),Ty::Double),
      "+"|"-"|"*"|"/"|"%" if matches!(t,Ty::I32|Ty::U32)=>{let code=match op.as_str(){"+"=>"add","-"=>"sub","*"=>"mul","/"=>"div",_=>"rem"};let raw=if code=="rem"&&t==Ty::I32{let x=self.fresh()?;let y=self.fresh()?;let safe=logical("and",not(numeric_eq(var(&y),constant(json!(0)))),not(logical("and",numeric_eq(var(&x),constant(json!(i32::MIN))),numeric_eq(var(&y),constant(json!(-1))))));letv(&x,l,letv(&y,r,require(safe,int("sub",var(&x),int("mul",int("div",var(&x),var(&y)),var(&y))),"C_SOURCE_UNDEFINED_SIGNED_REMAINDER_OUTSIDE_QUALIFIED_DOMAIN")))}else{int(code,l,r)};(if t==Ty::U32{bounded_u32(raw)}else{signed_checked(raw,&self.fresh()?)},t)},
      "+"|"-"|"*"|"/"|"%" if t==Ty::Size=>{let serial=self.fresh()?;(match op.as_str(){"+"=>size_add(l,r,&serial),"-"=>size_sub(l,r,&serial),"*"=>size_mul(l,r,&serial),"/"=>int("div",l,r),_=>int("rem",l,r)},Ty::Size)},
      "&"|"|"|"^" if t==Ty::Size=>(int(match op.as_str(){"&"=>"and","|"=>"or",_=>"xor"},l,r),Ty::Size),
      "&"|"|"|"^" if t==Ty::U32=>(int(match op.as_str(){"&"=>"and","|"=>"or",_=>"xor"},l,r),Ty::U32),
      "<<"|">>" if lt==Ty::U32&&matches!(rt,Ty::I32|Ty::U32)=>{let shift=self.fresh()?;let n=var(&shift);(letv(&shift,r,require(cmp("lt",n.clone(),constant(json!(32))),bounded_u32(int(if op=="<<"{"shl"}else{"shr"},l,n)),"C_SOURCE_UNDEFINED_SHIFT_COUNT_OUTSIDE_QUALIFIED_DOMAIN")),Ty::U32)},
      _=>return Err("E_UNSUPPORTED: C original operator outside exact typed scalar semantics".into())}};
     if start<end{self.sites.push(json!({"sourcePath":path,"startByte":start,"endByte":end,"operator":op}));}output},
   Expr::Choice(condition,a,b)=>{let(v,t)=self.exp(path,condition,env,d)?;let(a,at)=self.exp(path,a,env,d)?;let(b,bt)=self.exp(path,b,env,d)?;let ty=if at==bt{at.clone()}else{common(&at,&bt)?};(ifv(truth(v,&t)?,self.convert(a,&at,&ty)?,self.convert(b,&bt,&ty)?),ty)}
 })}
 fn owned_type(t:&Ty)->bool{match t{Ty::Record(_,fields)=>fields.iter().all(|(_,t)|Self::owned_type(t)),Ty::Array(item,_)|Ty::Vector(item,false)=>Self::owned_type(item),Ty::String(false)|Ty::Bool|Ty::I32|Ty::U32|Ty::Size|Ty::Double=>true,_=>false}}
 fn path_type(t:&Ty,path:&[String])->R<Ty>{
  let Some((name,rest))=path.split_first()else{return Ok(t.clone())};
  let Ty::Record(_,fields)=t else{return Err("E_SCOPE: C/C++ field mutation requires an original owned record at every path segment".into())};
  let child=fields.iter().find(|(n,_)|n==name).map(|(_,t)|t).ok_or("E_TYPE: original C/C++ assigned field is absent")?;
  Self::path_type(child,rest)
 }
 fn merge_path(base:Value,path:&[String],value:Value)->R<Value>{
  let Some((name,rest))=path.split_first()else{return Ok(value)};
  let next=if rest.is_empty(){value}else{Self::merge_path(field(base.clone(),name),rest,value)?};
  let mut fields=serde_json::Map::new();fields.insert(name.clone(),next);Ok(json!({"op":"merge","replace":true,"args":[base,{"op":"record","fields":fields}]}))
 }
 fn local_field_assignment(&mut self,path:&str,name:&str,fields:&[String],expr:&Expr,env:&Env,depth:usize)->R<(Value,Ty)>{
  let (base,t)=env.get(name).ok_or("E_SCOPE: C/C++ assigned local aggregate does not exist")?.clone();
  if fields.is_empty()||!Self::owned_type(&t){return Err("E_SCOPE: C/C++ local aggregate update cannot mutate borrowed or reference-owned state".into())}
  let wanted=Self::path_type(&t,fields)?;
  if matches!(wanted,Ty::Array(..)){return Err("E_UNSUPPORTED: original C/C++ fixed array is not assignable as a value field".into())}
  let(value,observed)=self.exp(path,expr,env,depth+1)?;let value=self.convert(value,&observed,&wanted)?;
  Ok((Self::merge_path(base,fields,value)?,t))
 }
 fn has_field_mutation(stmts:&[Stmt])->bool{stmts.iter().any(|s|match s{Stmt::SetPath(..)=>true,Stmt::If(_,a,b)=>Self::has_field_mutation(a)||Self::has_field_mutation(b),Stmt::Block(v)|Stmt::For(_,_,_,_,v)|Stmt::ForEach(_,_,_,v)|Stmt::While(_,v)=>Self::has_field_mutation(v),_=>false})}
 fn contains_borrow(t:&Ty)->bool{match t{Ty::Borrowed(..)|Ty::RefRecord(..)|Ty::String(true)|Ty::Vector(_,true)|Ty::Auto(true)|Ty::OutputNamed(_)|Ty::OutputSlot(_)=>true,Ty::Record(_,fields)=>fields.iter().any(|(_,t)|Self::contains_borrow(t)),Ty::Array(item,_)|Ty::Vector(item,false)=>Self::contains_borrow(item),_=>false}}
 fn has_local_borrow(&mut self,path:&str,stmts:&[Stmt])->R<bool>{
  for s in stmts{match s{
   Stmt::Decl(_,t,_,_)=>{let resolved=self.resolve(path,t)?;if Self::contains_borrow(&resolved){return Ok(true)}},
   Stmt::If(_,a,b)=>{if self.has_local_borrow(path,a)?||self.has_local_borrow(path,b)?{return Ok(true)}},
   Stmt::Block(v)|Stmt::For(_,_,_,_,v)|Stmt::ForEach(_,_,_,v)|Stmt::While(_,v)=>{if self.has_local_borrow(path,v)?{return Ok(true)}},_=>{}
  }}Ok(false)
 }

 fn output_value(value:Option<Value>)->Value{let written=value.is_some();json!({"op":"record","fields":{"written":constant(json!(written)),"value":value.unwrap_or_else(||constant(Value::Null))}})}
 fn assignment_value(&mut self,path:&str,expr:&Expr,env:&Env,expected:&Ty,depth:usize)->R<Value>{
  let(v,ty)=self.exp(path,expr,env,depth)?;
  if let Ty::OutputSlot(inner)=expected{let converted=self.convert(v,&ty,inner)?;Ok(Self::output_value(Some(converted)))}else{self.convert(v,&ty,expected)}
 }
 fn projected_return(&self,env:&Env,result:Value)->R<Value>{
  if self.current_outputs.is_empty(){return Ok(result)}
  let outputs=self.current_outputs.keys().map(|name|Ok((name.clone(),env.get(name).ok_or("E_INVARIANT: original write-only C++ output slot missing")?.0.clone()))).collect::<R<serde_json::Map<String,Value>>>()?;
  Ok(json!({"op":"record","fields":{"return":result,"outputs":{"op":"record","fields":outputs}}}))
 }
 fn output_shape(params:&[(String,Ty)],result:&Ty)->R<Value>{
  let mut outputs=serde_json::Map::new();for(name,t)in params{if let Ty::OutputSlot(inner)=t{outputs.insert(name.clone(),json!({"kind":"record","additional":false,"fields":{"written":{"kind":"boolean"},"value":{"kind":"union","options":[{"kind":"null"},inner.shape()?]}}}));}}
  if outputs.is_empty(){return result.shape()}
  Ok(json!({"kind":"record","additional":false,"fields":{"return":result.shape()?,"outputs":{"kind":"record","additional":false,"fields":outputs}}}))
 }
 fn state_record(env:&Env,keys:&BTreeSet<String>)->R<Value>{let fields=keys.iter().map(|n|Ok((n.clone(),env.get(n).ok_or("E_SCOPE: C state local missing")?.0.clone()))).collect::<R<serde_json::Map<String,Value>>>()?;Ok(json!({"op":"record","fields":fields}))}
 fn state_env(env:&Env,keys:&BTreeSet<String>,state:&str)->R<Env>{let mut out=env.clone();for n in keys{let(_,ty)=out.get(n).cloned().ok_or("E_SCOPE: C original mutable local identity missing")?;out.insert(n.clone(),(field(var(state),n),ty));}Ok(out)}
 fn assigned(stmts:&[Stmt],result:&mut BTreeSet<String>){for s in stmts{match s{Stmt::Set(n,_)|Stmt::SetPath(n,_,_)=>{result.insert(n.clone());},Stmt::If(_,a,b)=>{Self::assigned(a,result);Self::assigned(b,result);},Stmt::Block(v)|Stmt::For(_,_,_,_,v)|Stmt::ForEach(_,_,_,v)|Stmt::While(_,v)=>Self::assigned(v,result),_=>{}}}}
 fn reads(expr:&Expr,out:&mut BTreeSet<String>){match expr{Expr::Var(n)=>{out.insert(n.clone());},Expr::Field(x,..)|Expr::Unary(_,x)|Expr::Move(x)=>Self::reads(x,out),Expr::Index(a,b)|Expr::Binary(_,a,b,..)=>{Self::reads(a,out);Self::reads(b,out);},Expr::Choice(a,b,c)=>{Self::reads(a,out);Self::reads(b,out);Self::reads(c,out);},Expr::Method(receiver,_,args)=>{Self::reads(receiver,out);for x in args{Self::reads(x,out);}},Expr::Call(_,args)|Expr::Record(_,args)=>for a in args{Self::reads(a,out)},_=>{}}}
 fn returns(stmts:&[Stmt])->bool{stmts.iter().any(|s|match s{Stmt::Return(_)=>true,Stmt::If(_,a,b)=>Self::returns(a)||Self::returns(b),Stmt::Block(v)|Stmt::For(_,_,_,_,v)|Stmt::ForEach(_,_,_,v)|Stmt::While(_,v)=>Self::returns(v),_=>false})}
 fn local_decls(stmts:&[Stmt])->bool{stmts.iter().any(|s|match s{Stmt::Decl(..)=>true,Stmt::If(_,a,b)=>Self::local_decls(a)||Self::local_decls(b),Stmt::Block(v)|Stmt::For(_,_,_,_,v)|Stmt::ForEach(_,_,_,v)|Stmt::While(_,v)=>Self::local_decls(v),_=>false})}
 fn current_continue(stmts:&[Stmt])->bool{stmts.iter().any(|s|match s{Stmt::Continue=>true,Stmt::If(_,a,b)=>Self::current_continue(a)||Self::current_continue(b),Stmt::Block(v)=>Self::current_continue(v),_=>false})}
 fn normalize_continue(stmts:&[Stmt])->R<Vec<Stmt>>{if !Self::current_continue(stmts){return Ok(stmts.to_vec())}Self::normalize_continue_inner(stmts,0)}
 fn normalize_continue_inner(stmts:&[Stmt],depth:usize)->R<Vec<Stmt>>{
  if depth>128{return Err("E_RESOURCE: original C++ continue lexical continuation expansion".into())}
  let Some((first,rest))=stmts.split_first()else{return Ok(vec![])};
  match first{
   Stmt::Continue=>Ok(vec![]),
   Stmt::If(c,a,b)if Self::current_continue(a)||Self::current_continue(b)=>{
    if Self::local_decls(a)||Self::local_decls(b){return Err("E_UNSUPPORTED: C++ continue branch with local declarations requires nested lexical continuation proof".into())}
    let mut yes=a.clone();yes.extend_from_slice(rest);let mut no=b.clone();no.extend_from_slice(rest);
    Ok(vec![Stmt::If(c.clone(),Self::normalize_continue_inner(&yes,depth+1)?,Self::normalize_continue_inner(&no,depth+1)?)])
   },
   Stmt::Block(v)if Self::current_continue(v)=>{
    if Self::local_decls(v){return Err("E_UNSUPPORTED: C++ continue in a block with lexical declarations requires nested continuation proof".into())}
    let mut combined=v.clone();combined.extend_from_slice(rest);Self::normalize_continue_inner(&combined,depth+1)
   },
   other=>{let mut result=vec![other.clone()];result.extend(Self::normalize_continue_inner(rest,depth+1)?);Ok(result)}
  }
 }
 fn loop_state(&mut self,path:&str,index:&str,ty:&Ty,start:&Expr,condition:&Expr,body:&[Stmt],env:&Env,depth:usize)->R<(Value,BTreeSet<String>)>{self.check()?;if depth>128||env.contains_key(index)||!matches!(ty,Ty::U32|Ty::I32)||Self::returns(body){return Err("E_UNSUPPORTED: C source loop requires finite monotone local non-returning body".into())}
  let Expr::Binary(op,left,right,..)=condition else{return Err("E_UNSUPPORTED: C original loop lacks exact monotone limit condition".into())};if op!="<"||!matches!(&**left,Expr::Var(name)if name==index){return Err("E_UNSUPPORTED: C original incremented local must have strict less-than bound".into())}
  let mut changed=BTreeSet::new();Self::assigned(body,&mut changed);if changed.contains(index){return Err("E_UNSUPPORTED: C loop body mutates monotone induction local".into())}let mut bounds=BTreeSet::new();Self::reads(right,&mut bounds);if bounds.iter().any(|n|changed.contains(n)||n==index){return Err("E_UNSUPPORTED: C original loop limit not invariant".into())}changed.retain(|n|env.contains_key(n));
  let(s,st)=self.exp(path,start,env,depth+1)?;let(b,bt)=self.exp(path,right,env,depth+1)?;if &st!=ty||&bt!=ty{return Err("E_UNSUPPORTED: C original loop bound type differs from induction local (implicit signed conversion not admitted for proof)".into())}
  let start_id=self.fresh()?;let bound_id=self.fresh()?;let start_var=var(&start_id);let bound_var=var(&bound_id);let source=ifv(cmp("lt",start_var.clone(),bound_var.clone()),json!({"op":"range","start":start_var,"end":bound_var}),constant(json!([])));
  let item=self.fresh()?;let ordinal=self.fresh()?;let accumulator=self.fresh()?;let mut local=Self::state_env(env,&changed,&accumulator)?;local.insert(index.into(),(var(&item),ty.clone()));let normalized=Self::normalize_continue(body)?;let program=self.transition(path,&normalized,&local,&changed,depth+1)?;
  self.loop_proofs.push(json!({"sourcePath":path,"originalContinueSkipsRemainingCurrentBody":Self::current_continue(body),"inductionLocal":index,"originalStrictLessThanBound":true,"originalUnitIncrement":true,"loopBoundUnchangedByBody":true,"originalMutableLocals":changed,"initialAndBoundComparedBeforeRange":true,"originalLoopCarriesOnlyOwnedLocalState":true}));
  Ok((letv(&start_id,s,letv(&bound_id,b,json!({"op":"fold","value":source,"initial":Self::state_record(env,&changed)?,"itemName":item,"indexName":ordinal,"accumulatorName":accumulator,"body":program}))),changed))
 }
 fn range_state(&mut self,path:&str,name:&str,declared:&Ty,iterator:&Expr,body:&[Stmt],env:&Env,depth:usize)->R<(Value,BTreeSet<String>)>{
  self.check()?;if depth>128||env.contains_key(name)||Self::returns(body){return Err("E_UNSUPPORTED: C++ range-for requires finite local non-returning body with unique iteration binding".into())}
  let(data,ty)=self.exp(path,iterator,env,depth+1)?;let item_ty=match ty{Ty::Vector(item,_)|Ty::Array(item,_)=>*item,_=>return Err("E_UNSUPPORTED: C++ original range-for requires exact original standard vector or fixed array".into())};
  let wanted=if let Ty::Auto(reference)=declared{
    if *reference{match &item_ty{Ty::Record(n,fields)=>Ty::RefRecord(n.clone(),fields.clone(),false),Ty::Vector(item,_)=>Ty::Vector(item.clone(),true),Ty::String(_)=>Ty::String(true),other=>other.clone()}}else{item_ty.clone()}
  }else{self.resolve(path,declared)?};
  let mut changed=BTreeSet::new();Self::assigned(body,&mut changed);if changed.contains(name){return Err("E_UNSUPPORTED: C++ original range iteration value cannot escape or be mutated".into())}
  let mut source_reads=BTreeSet::new();Self::reads(iterator,&mut source_reads);if source_reads.iter().any(|n|changed.contains(n)){return Err("E_UNSUPPORTED: C++ range-for original container/value modified during iteration".into())}
  changed.retain(|n|env.contains_key(n));let item=self.fresh()?;let ordinal=self.fresh()?;let accumulator=self.fresh()?;
  let mut local=Self::state_env(env,&changed,&accumulator)?;let payload=self.convert(var(&item),&item_ty,&wanted)?;local.insert(name.into(),(payload,wanted));let normalized=Self::normalize_continue(body)?;let program=self.transition(path,&normalized,&local,&changed,depth+1)?;
  self.loop_proofs.push(json!({"sourcePath":path,"originalContinueSkipsRemainingCurrentBody":Self::current_continue(body),"originalRangeForIteration":true,"originalIteratorValueReadOnly":true,"originalContainerUnchangedByBody":true,"originalMutableLocals":changed,"originalLoopCarriesOnlyOwnedLocalState":true}));
  Ok((json!({"op":"fold","value":data,"initial":Self::state_record(env,&changed)?,"itemName":item,"indexName":ordinal,"accumulatorName":accumulator,"body":program}),changed))
 }
 fn storage_path(expr:&Expr)->Option<(String,Vec<String>)>{match expr{Expr::Var(n)=>Some((n.clone(),vec![])),Expr::Field(parent,field,false)=>{let(n,mut path)=Self::storage_path(parent)?;path.push(field.clone());Some((n,path))},_=>None}}
 fn assigned_path(stmt:&Stmt)->Option<(String,Vec<String>,&Expr)>{match stmt{Stmt::Set(n,e)=>Some((n.clone(),vec![],e)),Stmt::SetPath(n,p,e)=>Some((n.clone(),p.clone(),e)),_=>None}}
 fn prefix_path(a:&[String],b:&[String])->bool{a.len()<=b.len()&&a.iter().zip(b).all(|(x,y)|x==y)}
 fn overlapping_writes(stmts:&[Stmt],root:&str,fields:&[String])->usize{
  let mut count=0usize;for stmt in stmts{
   if let Some((name,path,_))=Self::assigned_path(stmt){if name==root&&(Self::prefix_path(&path,fields)||Self::prefix_path(fields,&path)){count=count.saturating_add(1);}}
   match stmt{Stmt::If(_,a,b)=>{count=count.saturating_add(Self::overlapping_writes(a,root,fields)).saturating_add(Self::overlapping_writes(b,root,fields));},
    Stmt::Block(v)|Stmt::For(_,_,_,_,v)|Stmt::ForEach(_,_,_,v)|Stmt::While(_,v)=>count=count.saturating_add(Self::overlapping_writes(v,root,fields)),_=>{}}
  }count
 }
 fn integer_literal(expr:&Expr)->Option<(i128,Ty)>{
  match expr{Expr::Const(v,t)if matches!(t,Ty::I32|Ty::U32|Ty::Size)=>Some((v.as_i64().map(i128::from).or_else(||v.as_u64().map(i128::from))?,t.clone())),
   Expr::Unary(op,e)if op=="-"=>{let(n,t)=Self::integer_literal(e)?;if t!=Ty::I32{return None}let v=-n;if v>=i32::MIN as i128&&v<=i32::MAX as i128{Some((v,t))}else{None}},
   _=>None}
 }
 fn relational_bound(condition:&Expr,target:&(String,Vec<String>),direction:&str)->Option<(i128,Ty,bool)>{
  let Expr::Binary(op,left,right,..)=condition else{return None};
  // The invariant guard must be the first evaluated conjunct: skipping it when false may not hide a preceding original failure.
  if op=="&&"{return Self::relational_bound(left,target,direction)}
  let effective=if Self::storage_path(left).as_ref()==Some(target){op.as_str()}else if Self::storage_path(right).as_ref()==Some(target){match op.as_str(){"<"=>">",">"=>"<","<="=>">=",">="=>"<=",_=>return None}}else{return None};
  let bound=if Self::storage_path(left).as_ref()==Some(target){right}else{left};let(n,t)=Self::integer_literal(bound)?;
  match(direction,effective){("+","<")|("-" ,">")=>Some((n,t,false)),("+","<=")|("-",">=")=>Some((n,t,true)),_=>None}
 }
 fn storage_value(&self,env:&Env,root:&str,fields:&[String])->R<(Value,Ty)>{
  let(v,t)=env.get(root).ok_or("E_SCOPE: original while induction storage is not a local owned value")?.clone();
  if !Self::owned_type(&t){return Err("E_SCOPE: original while progress field has unresolved reference ownership".into())}
  let ty=Self::path_type(&t,fields)?;
  Ok((fields.iter().fold(v,|base,name|field(base,name)),ty))
 }
 fn while_state(&mut self,path:&str,condition:&Expr,body:&[Stmt],env:&Env,depth:usize)->R<(Value,BTreeSet<String>)>{
  self.check()?;if depth>128||Self::returns(body)||Self::current_continue(body){return Err("E_UNSUPPORTED: original while requires non-returning body with provable finite local progress".into())}
  // Only an unconditional exact top-level update in the actual body counts
  // as progress. Conflicting writes to the storage or a containing aggregate
  // are excluded even when they occur on only one nested source branch.
  let mut proof=None;
  for stmt in body{
   let Some((root,fields,update))=Self::assigned_path(stmt)else{continue};
   let Expr::Binary(op,left,right,..)=update else{continue};if !matches!(op.as_str(),"+"|"-"){continue}
   let identity=(root.clone(),fields.clone());if Self::storage_path(left).as_ref()!=Some(&identity){continue}
   let Some((step,step_ty))=Self::integer_literal(right)else{continue};if step<=0||step>i32::MAX as i128{continue}
   let Some((bound,bound_ty,inclusive))=Self::relational_bound(condition,&identity,op)else{continue};
   if Self::overlapping_writes(body,&root,&fields)!=1{continue}
   let(initial,ty)=self.storage_value(env,&root,&fields)?;
   // Exact original source usual arithmetic conversion must not change the
   // meaning of the progress comparison or update.
   if !matches!(ty,Ty::I32|Ty::U32|Ty::Size){continue}
   let(minimum,maximum)=match ty{Ty::I32=>(i32::MIN as i128,i32::MAX as i128),Ty::U32=>(0,u32::MAX as i128),Ty::Size=>(0,u64::MAX as i128),_=>unreachable!()};
   if bound<minimum||bound>maximum||step>maximum{continue}
   if common(&ty,&bound_ty)?!=ty||common(&ty,&step_ty)?!=ty{continue}
   if op=="+"&&bound+step-if inclusive{0}else{1}>maximum||op=="-"&&bound-step+if inclusive{0}else{1}<minimum{continue}
   if proof.is_some(){return Err("E_UNSUPPORTED: original while has multiple competing finite induction proofs".into())}
   proof=Some((root,fields,initial,ty,op.clone(),step,bound,inclusive));
  }
  let(root,fields,initial,ty,direction,step,bound,inclusive)=proof.ok_or("E_UNSUPPORTED: original while has no exact invariant bound and unconditional nonwrapping local progress proof")?;
  let mut changed=BTreeSet::new();Self::assigned(body,&mut changed);changed.retain(|n|env.contains_key(n));
  let start=self.fresh()?;let item=self.fresh()?;let accumulator=self.fresh()?;
  let initial_var=var(&start);let literal=|n:i128|if n<0{constant(json!(n as i64))}else{constant(json!(n as u64))};
  let bound_expr=literal(bound);let step_expr=literal(step);
  let relation=if direction=="+"{if inclusive{"le"}else{"lt"}}else if inclusive{"ge"}else{"gt"};
  let difference=if direction=="+"{int("sub",bound_expr.clone(),initial_var.clone())}else{int("sub",initial_var.clone(),bound_expr.clone())};
  let distance=if inclusive{difference}else{int("sub",difference,constant(json!(1)))};
  let quotient=int("div",distance,step_expr);let iterations=int("add",quotient,constant(json!(1)));
  // A range consumes actual native resources; very large size_t bounds
  // remain explicitly outside this finite materialized iteration extent.
  let count=self.fresh()?;let safe_count=require(cmp("le",var(&count),constant(json!(i64::MAX))),json!({"op":"range","start":constant(json!(0)),"end":var(&count)}),"C_SOURCE_WHILE_RESOURCE_RANGE_EXTENT");
  let source=ifv(cmp(relation,initial_var,bound_expr),letv(&count,iterations,safe_count),constant(json!([])));
  let state=Self::state_record(env,&changed)?;
  let acc_var=var(&accumulator);let state_id=self.fresh()?;let local=Self::state_env(env,&changed,&state_id)?;
  let(test,t)=self.exp(path,condition,&local,depth+1)?;let test=truth(test,&t)?;
  let body_result=self.transition(path,body,&local,&changed,depth+1)?;
  let active=json!({"op":"record","fields":{"state":body_result,"active":constant(json!(true))}});
  let stopped=json!({"op":"record","fields":{"state":var(&state_id),"active":constant(json!(false))}});
  let transition=ifv(field(acc_var.clone(),"active"),letv(&state_id,field(acc_var.clone(),"state"),ifv(test,active,stopped)),acc_var.clone());
  let folded=json!({"op":"fold","value":source,"initial":{"op":"record","fields":{"state":state,"active":constant(json!(true))}},"itemName":item,"accumulatorName":accumulator,"body":transition});
  self.loop_proofs.push(json!({"sourcePath":path,"originalWhile":true,"originalProgressLocal":root,"originalProgressFields":fields,"originalProgressType":format!("{ty:?}"),"originalDirection":direction,"originalPositiveStep":step as u64,"originalInvariantBound":if bound<0{json!(bound as i64)}else{json!(bound as u64)},"originalInclusiveBound":inclusive,"originalSingleUnconditionalProgressWrite":true,"conflictingStorageOrAncestorWritesExcluded":true,"originalNonWrappingProgressBound":true,"firstFalseTestDisablesLaterIterations":true,"maximumDerivedFromOriginalInitialValueAndBound":true,"arbitraryIterationLimit":false}));
  Ok((letv(&start,initial,field(folded,"state")),changed))
 }
 fn transition(&mut self,path:&str,stmts:&[Stmt],env:&Env,keys:&BTreeSet<String>,depth:usize)->R<Value>{self.check()?;if depth>128{return Err("E_RESOURCE: C owned local transition source nesting".into())}let Some((first,rest))=stmts.split_first()else{return Self::state_record(env,keys)};let d=depth+1;match first{
  Stmt::Decl(n,t,x,_)=>{if env.contains_key(n){return Err("E_UNSUPPORTED: C local shadow outside immutable source proof".into())}let ty=self.resolve(path,t)?;let(v,actual)=self.exp(path,x,env,d)?;let v=self.convert(v,&actual,&ty)?;let name=self.fresh()?;let mut local=env.clone();local.insert(n.clone(),(var(&name),ty));Ok(letv(&name,v,self.transition(path,rest,&local,keys,d)?))},
  Stmt::Set(n,x)=>{let expected=env.get(n).ok_or("E_SCOPE: C assignment to non-owned local or global state")?.1.clone();if matches!(expected,Ty::Record(..)|Ty::RefRecord(..)|Ty::Array(..)|Ty::Vector(..)|Ty::String(true)){return Err("E_UNSUPPORTED: C aggregate alias mutation outside local scalar state profile".into())}let v=self.assignment_value(path,x,env,&expected,d)?;let new=self.fresh()?;let mut local=env.clone();local.insert(n.clone(),(var(&new),expected));Ok(letv(&new,v,self.transition(path,rest,&local,keys,d)?))},
  Stmt::SetPath(n,fields,x)=>{let(v,t)=self.local_field_assignment(path,n,fields,x,env,d)?;let id=self.fresh()?;let mut local=env.clone();local.insert(n.clone(),(var(&id),t));Ok(letv(&id,v,self.transition(path,rest,&local,keys,d)?))},
  Stmt::If(c,a,b)=>{let(v,t)=self.exp(path,c,env,d)?;let c=truth(v,&t)?;let mut changed=BTreeSet::new();Self::assigned(a,&mut changed);Self::assigned(b,&mut changed);changed.retain(|n|env.contains_key(n));let state=ifv(c,self.transition(path,a,env,&changed,d)?,self.transition(path,b,env,&changed,d)?);let id=self.fresh()?;let local=Self::state_env(env,&changed,&id)?;Ok(letv(&id,state,self.transition(path,rest,&local,keys,d)?))},
  Stmt::Block(v)=>{let mut changed=BTreeSet::new();Self::assigned(v,&mut changed);changed.retain(|n|env.contains_key(n));let state=self.transition(path,v,env,&changed,d)?;let id=self.fresh()?;let local=Self::state_env(env,&changed,&id)?;Ok(letv(&id,state,self.transition(path,rest,&local,keys,d)?))},
  Stmt::For(n,t,a,b,v)=>{let (state,changed)=self.loop_state(path,n,t,a,b,v,env,d)?;let id=self.fresh()?;let local=Self::state_env(env,&changed,&id)?;Ok(letv(&id,state,self.transition(path,rest,&local,keys,d)?))},Stmt::ForEach(n,t,a,v)=>{let(state,changed)=self.range_state(path,n,t,a,v,env,d)?;let id=self.fresh()?;let local=Self::state_env(env,&changed,&id)?;Ok(letv(&id,state,self.transition(path,rest,&local,keys,d)?))},Stmt::While(c,v)=>{let(state,changed)=self.while_state(path,c,v,env,d)?;let id=self.fresh()?;let local=Self::state_env(env,&changed,&id)?;Ok(letv(&id,state,self.transition(path,rest,&local,keys,d)?))},Stmt::Continue=>Err("E_INVARIANT: original continue escaped finite loop normalization".into()),Stmt::Return(_)=>Err("E_UNSUPPORTED: C return inside local transition requires independent control-flow state".into())}}
 fn statements(&mut self,path:&str,stmts:&[Stmt],env:&Env,result:&Ty,depth:usize)->R<Value>{self.check()?;if depth>128{return Err("E_RESOURCE: C source statement expansion".into())}let Some((first,rest))=stmts.split_first()else{return Err("E_UNSUPPORTED: C original callable does not return on every admitted path".into())};let d=depth+1;match first{
   Stmt::Continue=>Err("E_SOURCE: original continue outside an admitted finite loop".into()),
   Stmt::Return(x)=>{let(v,t)=self.exp(path,x,env,d)?;let value=self.convert(v,&t,result)?;self.projected_return(env,value)},
   Stmt::Decl(n,t,x,_)=>{if env.contains_key(n){return Err("E_UNSUPPORTED: C local lexical shadow".into())}let ty=self.resolve(path,t)?;let(v,actual)=self.exp(path,x,env,d)?;let v=self.convert(v,&actual,&ty)?;let id=self.fresh()?;let mut local=env.clone();local.insert(n.clone(),(var(&id),ty));Ok(letv(&id,v,self.statements(path,rest,&local,result,d)?))},
   Stmt::Set(n,x)=>{let expected=env.get(n).ok_or("E_SCOPE: C assignment to global or not-owned local")?.1.clone();if matches!(expected,Ty::Record(..)|Ty::RefRecord(..)|Ty::Array(..)|Ty::Vector(..)|Ty::String(true)){return Err("E_UNSUPPORTED: C original aggregate mutation outside owned scalar profile".into())}let v=self.assignment_value(path,x,env,&expected,d)?;let id=self.fresh()?;let mut local=env.clone();local.insert(n.clone(),(var(&id),expected));Ok(letv(&id,v,self.statements(path,rest,&local,result,d)?))},
   Stmt::SetPath(n,fields,x)=>{let(v,t)=self.local_field_assignment(path,n,fields,x,env,d)?;let id=self.fresh()?;let mut local=env.clone();local.insert(n.clone(),(var(&id),t));Ok(letv(&id,v,self.statements(path,rest,&local,result,d)?))},
   Stmt::If(c,a,b)=>{let(v,t)=self.exp(path,c,env,d)?;let c=truth(v,&t)?;if Self::returns(a)||Self::returns(b){if !rest.is_empty()&&(Self::local_decls(a)||Self::local_decls(b)){return Err("E_UNSUPPORTED: C early-return branch with scoped local declarations requires nested control-flow projection".into())}let mut yes=a.clone();yes.extend_from_slice(rest);let mut no=b.clone();no.extend_from_slice(rest);Ok(ifv(c,self.statements(path,&yes,env,result,d)?,self.statements(path,&no,env,result,d)?))}else{let mut changed=BTreeSet::new();Self::assigned(a,&mut changed);Self::assigned(b,&mut changed);changed.retain(|n|env.contains_key(n));let state=ifv(c,self.transition(path,a,env,&changed,d)?,self.transition(path,b,env,&changed,d)?);let id=self.fresh()?;let local=Self::state_env(env,&changed,&id)?;Ok(letv(&id,state,self.statements(path,rest,&local,result,d)?))}},
   Stmt::For(n,t,a,b,v)=>{let(state,changed)=self.loop_state(path,n,t,a,b,v,env,d)?;let id=self.fresh()?;let local=Self::state_env(env,&changed,&id)?;Ok(letv(&id,state,self.statements(path,rest,&local,result,d)?))},
   Stmt::ForEach(n,t,a,v)=>{let(state,changed)=self.range_state(path,n,t,a,v,env,d)?;let id=self.fresh()?;let local=Self::state_env(env,&changed,&id)?;Ok(letv(&id,state,self.statements(path,rest,&local,result,d)?))},
   Stmt::While(c,v)=>{let(state,changed)=self.while_state(path,c,v,env,d)?;let id=self.fresh()?;let local=Self::state_env(env,&changed,&id)?;Ok(letv(&id,state,self.statements(path,rest,&local,result,d)?))},
   Stmt::Block(v)=>{if Self::returns(v){if !rest.is_empty()&&Self::local_decls(v){return Err("E_UNSUPPORTED: C scoped returning block and continuation".into())}let mut combined=v.clone();combined.extend_from_slice(rest);self.statements(path,&combined,env,result,d)}else{let mut changed=BTreeSet::new();Self::assigned(v,&mut changed);changed.retain(|n|env.contains_key(n));let state=self.transition(path,v,env,&changed,d)?;let id=self.fresh()?;let local=Self::state_env(env,&changed,&id)?;Ok(letv(&id,state,self.statements(path,rest,&local,result,d)?))}}
  }
 }
 fn expr_moves(expr:&Expr)->bool{match expr{Expr::Move(_)=>true,Expr::Field(x,..)|Expr::Unary(_,x)=>Self::expr_moves(x),Expr::Index(a,b)|Expr::Binary(_,a,b,..)=>Self::expr_moves(a)||Self::expr_moves(b),Expr::Choice(a,b,c)=>Self::expr_moves(a)||Self::expr_moves(b)||Self::expr_moves(c),Expr::Method(r,_,args)=>Self::expr_moves(r)||args.iter().any(Self::expr_moves),Expr::Call(_,args)|Expr::Record(_,args)=>args.iter().any(Self::expr_moves),_=>false}}
 fn usage(stmts:&[Stmt],result:&mut BTreeSet<String>){for s in stmts{match s{
  Stmt::Return(e)=>Self::reads(e,result),Stmt::Decl(n,_,e,_)=>{result.insert(n.clone());Self::reads(e,result);},Stmt::Set(n,e)|Stmt::SetPath(n,_,e)=>{result.insert(n.clone());Self::reads(e,result);},
  Stmt::If(e,a,b)=>{Self::reads(e,result);Self::usage(a,result);Self::usage(b,result)},Stmt::For(n,_,a,b,v)=>{result.insert(n.clone());Self::reads(a,result);Self::reads(b,result);Self::usage(v,result)},Stmt::ForEach(n,_,e,v)=>{result.insert(n.clone());Self::reads(e,result);Self::usage(v,result)},Stmt::While(e,v)=>{Self::reads(e,result);Self::usage(v,result)},Stmt::Block(v)=>Self::usage(v,result),Stmt::Continue=>{}
 }}}
 fn contains_move(stmts:&[Stmt])->bool{stmts.iter().any(|s|match s{Stmt::Return(e)|Stmt::Decl(_,_,e,_)|Stmt::Set(_,e)|Stmt::SetPath(_,_,e)=>Self::expr_moves(e),Stmt::If(e,a,b)=>Self::expr_moves(e)||Self::contains_move(a)||Self::contains_move(b),Stmt::For(_,_,a,b,v)=>Self::expr_moves(a)||Self::expr_moves(b)||Self::contains_move(v),Stmt::ForEach(_,_,e,v)|Stmt::While(e,v)=>Self::expr_moves(e)||Self::contains_move(v),Stmt::Block(v)=>Self::contains_move(v),Stmt::Continue=>false})}
 fn check_move_value(&mut self,path:&str,e:&Expr,locals:&BTreeMap<String,Ty>,after:&BTreeSet<String>,iteration_locals:&Option<BTreeSet<String>>)->R<()>{
  if !Self::expr_moves(e){return Ok(())}let Expr::Move(value)=e else{return Err("E_UNSUPPORTED: C++ move nested in another expression requires independent evaluation-order proof".into())};
  let Expr::Var(name)=&**value else{return Err("E_UNSUPPORTED: C++ move source must be a directly owned lexical value".into())};
  let ty=locals.get(name).ok_or("E_SCOPE: C++ move source is not an original owned local declaration")?;
  if !Self::owned_type(&self.resolve(path,ty)?)||after.contains(name)||iteration_locals.as_ref().is_some_and(|names|!names.contains(name)){
   return Err("E_UNSUPPORTED: original C++ move source could be observed after ownership transfer or across an iteration".into())
  }Ok(())
 }
 fn verify_moves(&mut self,path:&str,stmts:&[Stmt],mut locals:BTreeMap<String,Ty>,after:&BTreeSet<String>,mut iteration_locals:Option<BTreeSet<String>>)->R<()>{
  for (i,s)in stmts.iter().enumerate(){let mut continuation=after.clone();Self::usage(&stmts[i+1..],&mut continuation);
   match s{
    Stmt::Return(e)|Stmt::Set(_,e)|Stmt::SetPath(_,_,e)=>self.check_move_value(path,e,&locals,&continuation,&iteration_locals)?,
    Stmt::Decl(n,t,e,_)=>{self.check_move_value(path,e,&locals,&continuation,&iteration_locals)?;locals.insert(n.clone(),t.clone());if let Some(names)=&mut iteration_locals{names.insert(n.clone());}},
    Stmt::If(e,a,b)=>{if Self::expr_moves(e){return Err("E_UNSUPPORTED: C++ move inside condition outside lexical ownership proof".into())}self.verify_moves(path,a,locals.clone(),&continuation,iteration_locals.clone())?;self.verify_moves(path,b,locals.clone(),&continuation,iteration_locals.clone())?;},
    Stmt::For(_,_,a,b,v)=>{if Self::expr_moves(a)||Self::expr_moves(b){return Err("E_UNSUPPORTED: original move in loop bounds".into())}self.verify_moves(path,v,locals.clone(),&continuation,Some(BTreeSet::new()))?;},
    Stmt::ForEach(_,_,e,v)|Stmt::While(e,v)=>{if Self::expr_moves(e){return Err("E_UNSUPPORTED: original move in loop condition/iterator".into())}self.verify_moves(path,v,locals.clone(),&continuation,Some(BTreeSet::new()))?;},
    Stmt::Block(v)=>self.verify_moves(path,v,locals.clone(),&continuation,iteration_locals.clone())?,Stmt::Continue=>{}
   }
  }Ok(())
 }
 fn validate_mutation(stmts:&[Stmt],mutable:&BTreeSet<String>)->R<()>{let mut local=mutable.clone();for s in stmts{match s{Stmt::Decl(n,_,_,readonly)=>{if !*readonly{local.insert(n.clone());}else{local.remove(n);}},Stmt::Set(n,_)|Stmt::SetPath(n,_,_)if !local.contains(n)=>return Err("E_SCOPE: C assignment requires original owned non-const scalar local declaration".into()),Stmt::If(_,a,b)=>{Self::validate_mutation(a,&local)?;Self::validate_mutation(b,&local)?;},Stmt::For(index,_,_,_,body)|Stmt::ForEach(index,_,_,body)=>{let mut nested=local.clone();nested.remove(index);Self::validate_mutation(body,&nested)?;},Stmt::Block(v)|Stmt::While(_,v)=>Self::validate_mutation(v,&local)?,_=>{}}}Ok(())}
 fn compile(&mut self,path:&str,name:&str)->R<()>{self.check()?;let key=id(path,name);if self.functions.contains_key(&key){return Ok(())}let(f,params,result)=self.signature(path,name)?;let tokens=f.body.ok_or("E_DEPENDENCY: C original function definition absent")?;let mut parser=Parser{tokens,at:0,depth:0,cpp:self.cpp};let stmts=parser.block()?;let outputs=params.iter().filter_map(|(n,t)|if matches!(t,Ty::OutputSlot(_)){Some((n.clone(),t.clone()))}else{None}).collect::<BTreeMap<_,_>>();Self::validate_mutation(&stmts,&outputs.keys().cloned().collect())?;if Self::contains_move(&stmts){if self.has_local_borrow(path,&stmts)?{return Err("E_UNSUPPORTED: C++ move with retained local aliases requires independent alias proof".into())}self.verify_moves(path,&stmts,BTreeMap::new(),&BTreeSet::new(),None)?;}if Self::has_field_mutation(&stmts)&&(Self::contains_borrow(&result)||self.has_local_borrow(path,&stmts)?){return Err("E_UNSUPPORTED: C/C++ local aggregate mutation and escaping local borrow require a separate alias proof".into())}let mut env=Env::new();let mut argnames=vec![];for (n,t)in params{match t{Ty::OutputSlot(_)=>{env.insert(n,(Self::output_value(None),t));},Ty::Callback(..)=>{env.insert(n,(constant(Value::Null),t));},_=>{let id=self.fresh()?;argnames.push(id.clone());env.insert(n,(if t==Ty::Double{double(var(&id))}else{var(&id)},t));}}}self.current_outputs=outputs;let body=self.statements(path,&stmts,&env,&result,0)?;self.current_outputs.clear();self.functions.insert(key.clone(),json!({"parameters":argnames,"body":body}));self.symbols.push(json!({"path":path,"module":path,"symbol":name,"qualifiedSymbol":key,"sourceSha256":sha(self.sources[path]),"definitionStartByte":f.a,"definitionEndByte":f.b,"scope":"exact original C/C++ owned pure function"}));Ok(())}
}
pub fn declarations(path:&str,source:&str,language:&str,c:&AtomicBool)->R<Value>{let (unit,declared_language)=match c_module(path,source,language=="cpp",c){Ok(unit)=>(unit,language),Err(original)if language=="c"&&path.ends_with(".h")&&(source.contains("std::")||source.contains("template<")||source.contains("template <"))=>(c_module(path,source,true,c).map_err(|_|original)?,"cpp"),Err(e)=>return Err(e)};let mut symbols=vec![];for (name,f)in unit.functions{if f.body.is_some(){symbols.push(json!({"id":format!("c-family:{path}:{name}:{}",f.a),"name":name,"kind":"function","has_body":true,"parent":Value::Null,"byte_start":f.a,"byte_end":f.b,"cValueSignature":{"exactTypedDeclaration":true,"requiresExactOriginalHeaderAndAbiLinkage":true,"originalTemplateParameter":f.template,"parameterNames":f.params.iter().map(|(n,_)|n.clone()).collect::<Vec<_>>(),"internalLinkage":f.internal}}));}}symbols.sort_by_key(|s|s["byte_start"].as_u64().unwrap_or(0));Ok(json!({"path":path,"source_sha256":sha(source),"cValueProfile":3,"declaredSourceLanguage":declared_language,"symbols":symbols}))}
/// Resolve an original C-family declaration through the same actual header,
/// namespace and fixed-width ABI type machinery as execution, without
/// lowering or assuming the implementation. This is necessary when the
/// original typed source body is explicitly missing or currently unlinked.
pub fn signature_only(host:&dyn HostSemantics,q:&Value,c:&AtomicBool)->R<Value>{
 let snapshot=&q["snapshot"];let entry=&q["entry"];let path=nonempty(entry,"path")?;let symbol=nonempty(entry,"symbol")?;let language=entry["language"].as_str().filter(|v|matches!(*v,"c"|"cpp")).ok_or("E_SCOPE: exact C/C++ original source declaration")?;let cpp=language=="cpp";
 if !path_ok(&path)||if cpp{!matches!(path.rsplit('.').next(),Some("cpp"|"cc"|"cxx"|"h"|"hpp"|"hh"|"hxx"))}else{!path.ends_with(".c")&&!path.ends_with(".h")}{return Err("E_SCOPE: exact C/C++ declaration translation unit extension".into())}
 let files=snapshot["files"].as_array().filter(|v|!v.is_empty()).ok_or("E_SOURCE: supplied original C source units required")?;let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(256<<20).checked_sub(host.resident_bytes(snapshot)?.saturating_mul(4)).filter(|n|*n>0).ok_or("E_RESOURCE: native C repository exact declaration extent")?;let mut sources=BTreeMap::new();
 for row in files{let name=nonempty(row,"path")?;if !path_ok(&name){return Err("E_SCOPE: C original canonical path required".into())}let original=row["source"].as_str().ok_or("E_SOURCE: exact original C declaration bytes")?;let source_sha=sha(original);if row.get("sha256").is_some_and(|pin|pin!=&json!(source_sha)){return Err("E_REVISION: original C declaration source changed".into())}if sources.insert(name,original).is_some(){return Err("E_SCOPE: duplicate original C declaration source unit".into())}}
 let mut engine=Engine{sources,modules:BTreeMap::new(),reached:BTreeSet::new(),functions:BTreeMap::new(),pending:BTreeSet::new(),links:vec![],symbols:vec![],sites:vec![],loop_proofs:vec![],callback_bindings:BTreeMap::new(),callback_evidence:vec![],current_outputs:BTreeMap::new(),serial:0,memory,cpp,cancel:c};let(root,args,result)=engine.signature(&path,&symbol)?;
 if root.template.is_some()||args.iter().any(|(_,t)|matches!(t,Ty::OutputSlot(_)|Ty::Callback(..))){return Err("E_UNSUPPORTED: original C-family declaration needs actual template, callback or output-slot specialization".into());}
 let projection=json!({"schema":"asterion.control.source-input-projection/1","sourceLanguage":language,"shape":{"kind":"record","additional":false,"fields":args.iter().map(|(n,t)|Ok((n.clone(),t.shape()?))).collect::<R<serde_json::Map<String,Value>>>()?}});let output=json!({"shape":Engine::output_shape(&args,&result)?});let signature=json!({"inputProjection":projection,"returnProjection":output,"parameters":args.iter().map(|(n,t)|Ok(json!({"name":n,"shape":t.shape()?}))).collect::<R<Vec<_>>>()?});let source=engine.sources[&path];let body=root.body.as_ref().and_then(|tokens|tokens.first().zip(tokens.last())).map(|(a,z)|(a.byte,z.end));let original_body=body.and_then(|(a,z)|source.get(a..z));
 Ok(json!({"state":"original-typed-declaration-observed","entry":entry,"sourceSha256":sha(source),"definitionStartByte":root.a,"definitionEndByte":root.b,"bodyStartByte":body.map(|r|r.0),"bodyEndByte":body.map(|r|r.1),"originalBody":original_body,"originalDeclaredValueSignature":signature,"actualOriginalBodyBehaviorEstablished":false,"actualOriginalHostCodeExecuted":false,"actualExactOriginalHeaderAndAbiTypeResolution":true}))
}
/// Reify a newly constructed call only when the original caller translation
/// unit already has the exact visible prototype and unique original
/// definition selected by the real native header/type resolver.
pub fn callable_route(host:&dyn HostSemantics,q:&Value,c:&AtomicBool)->R<Value>{let snapshot=&q["snapshot"];let caller=&q["entry"];let target=&q["target"];let path=nonempty(caller,"path")?;let target_path=nonempty(target,"path")?;let symbol=nonempty(target,"symbol")?;let language=caller["language"].as_str().filter(|v|matches!(*v,"c"|"cpp")).ok_or("E_SCOPE: original C-family caller route")?;if target["language"]!=language||!path_ok(&path)||!path_ok(&target_path){return Err("E_SCOPE: original C-family route identity".into());}let cpp=language=="cpp";let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(128<<20).checked_sub(host.resident_bytes(snapshot)?.saturating_mul(4)).filter(|n|*n>0).ok_or("E_RESOURCE: native C-family original route extent")?;let mut sources=BTreeMap::new();for row in snapshot["files"].as_array().ok_or("E_SOURCE: supplied original C source inventory")?{let name=nonempty(row,"path")?;let source=row["source"].as_str().ok_or("E_SOURCE: exact original C source bytes")?;if !path_ok(&name)||row.get("sha256").is_some_and(|pin|pin!=&json!(sha(source)))||sources.insert(name,source).is_some(){return Err("E_REVISION: original C-family source route manifest changed".into());}}
 let mut engine=Engine{sources,modules:BTreeMap::new(),reached:BTreeSet::new(),functions:BTreeMap::new(),pending:BTreeSet::new(),links:vec![],symbols:vec![],sites:vec![],loop_proofs:vec![],callback_bindings:BTreeMap::new(),callback_evidence:vec![],current_outputs:BTreeMap::new(),serial:0,memory,cpp,cancel:c};let(resolved,args,result)=engine.callable(&path,&symbol)?;if resolved!=target_path||args.iter().any(|(_,t)|matches!(t,Ty::OutputSlot(_)|Ty::Callback(..))){return Err("E_SCOPE: original C-family actual visible route does not establish requested owned value callable".into());}let signature=json!({"inputProjection":{"schema":"asterion.control.source-input-projection/1","sourceLanguage":language,"shape":{"kind":"record","additional":false,"fields":args.iter().map(|(n,t)|Ok((n.clone(),t.shape()?))).collect::<R<serde_json::Map<String,Value>>>()?}},"returnProjection":{"shape":Engine::output_shape(&args,&result)?}});Ok(json!({"state":"original-visible-callable-route-observed","actualOriginalCallerEntry":caller,"actualOriginalTargetEntry":target,"actualOriginalDefinitionSourceSha256":sha(engine.sources[&resolved]),"actualOriginalHeaderAndAbiResolution":true,"actualOriginalTypedCallableSignature":signature,"actualOriginalBodyBehaviorEstablished":false}))}
pub fn import(host:&dyn HostSemantics,q:&Value,c:&AtomicBool)->R<Value>{let snapshot=&q["snapshot"];let repo=nonempty(snapshot,"repositoryId")?;let revision=nonempty(snapshot,"revision")?;let entry=&q["entry"];let path=nonempty(entry,"path")?;let symbol=nonempty(entry,"symbol")?;let language=entry["language"].as_str().filter(|v|matches!(*v,"c"|"cpp")).ok_or("E_SCOPE: exact C/C++ original source entry")?;let cpp=language=="cpp";if !path_ok(&path)||if cpp{!matches!(path.rsplit('.').next(),Some("cpp"|"cc"|"cxx"|"h"|"hpp"|"hh"|"hxx"))}else{!path.ends_with(".c")&&!path.ends_with(".h")}{return Err("E_SCOPE: exact C/C++ translation unit extension required".into())}
 let files=snapshot["files"].as_array().filter(|v|!v.is_empty()).ok_or("E_SOURCE: supplied original C source units required")?;let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(256<<20).checked_sub(host.resident_bytes(snapshot)?.saturating_mul(4)).filter(|n|*n>0).ok_or("E_RESOURCE: native C repository exact input extent")?;let mut sources=BTreeMap::new();let mut manifest=BTreeMap::new();for row in files{let name=nonempty(row,"path")?;if !path_ok(&name){return Err("E_SCOPE: C original canonical path required".into())}let original=row["source"].as_str().ok_or("E_SOURCE: original source bytes")?;let source_sha=sha(original);if row.get("sha256").is_some_and(|pin|pin!=&json!(source_sha)){return Err("E_REVISION: original C source changed".into())}if sources.insert(name.clone(),original).is_some(){return Err("E_SCOPE: duplicate original C source unit".into())}manifest.insert(name.clone(),json!({"path":name,"sourceSha256":source_sha,"module":row["module"]}));}
 let mut engine=Engine{sources,modules:BTreeMap::new(),reached:BTreeSet::new(),functions:BTreeMap::new(),pending:BTreeSet::new(),links:vec![],symbols:vec![],sites:vec![],loop_proofs:vec![],callback_bindings:BTreeMap::new(),callback_evidence:vec![],current_outputs:BTreeMap::new(),serial:0,memory,cpp,cancel:c};engine.bind_original_callback(&path,&symbol,entry)?;let(root,args,result)=engine.signature(&path,&symbol)?;engine.pending.insert((path.clone(),symbol.clone()));while let Some((p,s))=engine.pending.pop_first(){engine.compile(&p,&s)?;}let program=json!({"schema":"asterion.program/1","numericPolicy":"strict-reference-v1","functions":engine.functions,"body":{"op":"call","name":id(&path,&symbol),"args":args.iter().filter(|(_,t)|!matches!(t,Ty::OutputSlot(_)|Ty::Callback(..))).map(|(n,t)|{let input=json!({"op":"input","path":format!("/{n}")});if *t==Ty::Double{double(input)}else{input}}).collect::<Vec<_>>()}});if host.resident_bytes(&program)?.saturating_mul(4)>engine.memory{return Err("E_RESOURCE: native C semantic program extent".into())}
 let projection=json!({"schema":"asterion.control.source-input-projection/1","sourceLanguage":language,"shape":{"kind":"record","additional":false,"fields":args.iter().filter(|(_,t)|!matches!(t,Ty::OutputSlot(_)|Ty::Callback(..))).map(|(n,t)|Ok((n.clone(),t.shape()?))).collect::<R<serde_json::Map<String,Value>>>()?}});let output=json!({"shape":Engine::output_shape(&args,&result)?});let signature=json!({"inputProjection":projection,"returnProjection":output,"originalDeclarationAuthority":"exact original C/C++ fixed width, named struct, standard owned value and visible header declarations; target profile requires 32-bit int, IEEE binary64 double, and 64-bit C++ size_t where used; std::string is exact JSON-compatible UTF-8 bytes"});let units=manifest.into_values().collect::<Vec<_>>();let source_closure=engine.reached.iter().map(|p|json!({"path":p,"sourceSha256":sha(engine.sources[p]),"language":language})).collect::<Vec<_>>();let identity=json!({"repositoryId":repo,"revision":revision,"sourceUnits":units,"entry":entry});let closure_identity=json!({"repositoryId":repo,"revision":revision,"sourceClosure":source_closure,"entry":entry});let program_digest=host.digest("control.engineering.source",&program)?;
 let semantics=host.analyze_program(&program)?;if semantics["pure"]!=true||semantics["lexicallyClosed"]!=true||semantics["callsWellBound"]!=true{return Err("E_SCOPE: C native source program does not establish a closed pure lexical callable".into())}
 Ok(json!({"schema":"asterion.control.repository-semantics/1","state":"linked","repositoryId":repo,"revision":revision,"entry":entry,"sourceUnits":units,"sourceClosure":source_closure,"snapshotDigest":host.digest("control.engineering.c-family-snapshot",&identity)?,"closureDigest":host.digest("control.engineering.c-family-source-closure",&closure_identity)?,"providedSourceUnits":units.len(),"semanticallyReachedSourceUnits":source_closure.len(),"identityOnlySourceUnits":units.len().saturating_sub(source_closure.len()),"singleModuleProfile":source_closure.len()==1,
 "originalEntryBinding":{"schema":"asterion.control.c-family-value-binding/1","sourcePath":path,"sourceSha256":sha(engine.sources[&path]),"entry":symbol,"definitionStartByte":root.a,"definitionEndByte":root.b,"inputProjection":projection,"returnProjection":output,"originalDeclaredValueSignature":signature,"programDigest":program_digest,"sourceTokenSites":engine.sites,"originalFiniteLoopProofs":engine.loop_proofs,"originalInlineCallbackSpecializations":engine.callback_evidence,"writeOnlyOriginalOutputReferences":args.iter().filter_map(|(n,t)|matches!(t,Ty::OutputSlot(_)).then_some(n)).collect::<Vec<_>>(),"originalOutputReferenceProjection":"write-only full owned record assignment; unchanged output expressed as written:false and null value, no input reference identity fabricated"},"program":program,"programDigest":program_digest,"semantics":semantics,"resolvedSymbols":engine.symbols,"dependencyRoutes":engine.links,"parserAuthority":"native exact original C/C++ lexical parser, fixed-width scalar and struct/value compiler, local header provenance; target compiler, preprocessing and linker not executed by native","ambientModuleCodeExecuted":false,"repositoryIdentityAuthenticatedByThisOperation":false,"generalRepositoryComprehension":false,"publicationAuthorized":false,"externalEffectsAuthorized":false,"limitations":["32-bit int and uint32_t target profile, finite binary64, qualified C++ 64-bit size_t with exact unsigned wrap","C signed overflow/out-of-bounds/shift UB outside original admitted semantics; no fabricated result","closed original declarations and exact relative headers; admitted standard C++ vectors and JSON-compatible UTF-8 strings only; no conditional preprocessing, dynamic linking, pointer identity, mutable references or ambient code","actual independent host compiler/runtime not established by native import"]}))
}

#[path="c_authored.rs"] mod c_authored;
pub use c_authored::{assess_authored_cpp,discover_authored,cpp_constraints_conflict};
