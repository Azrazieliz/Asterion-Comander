//! Exact source-owned TypeScript module and value semantics. No npm, JavaScript
//! runtime, model or ambient module execution participates in native linkage.
//! Admits closed finite typed functions, structural records/arrays, lexical
//! const bindings, branches and finite higher-order collection calls. The
//! lexical parser deliberately rejects unresolved ECMAScript coercion, aliases,
//! prototype mutation, general dynamic dispatch and unqualified syntax.
use super::{HostSemantics,nonempty,raw_digest};
use serde_json::{json,Value};
use std::{collections::{BTreeMap,BTreeSet},sync::atomic::{AtomicBool,Ordering}};

type R<T>=Result<T,String>;
#[derive(Clone,Debug)] pub struct Token {pub text:String,pub a:usize,pub b:usize}
pub fn lex(source:&str,c:&AtomicBool)->R<Vec<Token>>{
 let bytes=source.as_bytes();let mut at=0;let mut out=vec![];
 while at<bytes.len(){if c.load(Ordering::Acquire){return Err("E_CANCELLED: TypeScript exact lexical source".into());}let a=at;let ch=bytes[at];
  if ch.is_ascii_whitespace(){at+=1;continue}
  if bytes[a..].starts_with(b"//"){while at<bytes.len()&&bytes[at]!=b'\n'{at+=1;}continue}
  if bytes[a..].starts_with(b"/*"){at=source[a+2..].find("*/").map(|v|a+v+4).ok_or("E_SOURCE: unterminated TypeScript comment")?;continue}
  if ch==b'\''||ch==b'"'{at+=1;let mut closed=false;while at<bytes.len(){if bytes[at]==ch{at+=1;closed=true;break;}if bytes[at]==b'\\'{at+=2;}else{if matches!(bytes[at],b'\n'|b'\r'){return Err("E_SOURCE: multiline TypeScript string".into());}at+=1;}}if !closed{return Err("E_SOURCE: unterminated TypeScript string".into())}}
  else if ch.is_ascii_alphabetic()||ch==b'_'||ch==b'$'{at+=1;while at<bytes.len()&&(bytes[at].is_ascii_alphanumeric()||matches!(bytes[at],b'_'|b'$')){at+=1;}}
  else if ch.is_ascii_digit(){at+=1;while at<bytes.len()&&bytes[at].is_ascii_digit(){at+=1;}if bytes.get(at)==Some(&b'.')&&bytes.get(at+1).is_some_and(u8::is_ascii_digit){at+=1;while at<bytes.len()&&bytes[at].is_ascii_digit(){at+=1;}}if matches!(bytes.get(at),Some(b'e'|b'E')){at+=1;if matches!(bytes.get(at),Some(b'+'|b'-')){at+=1;}while at<bytes.len()&&bytes[at].is_ascii_digit(){at+=1;}}}
  else if let Some(op)=["===","!==","=>","&&","||","<=",">=","==","!=","?.","??","...","++","--","+=","-=","*="].into_iter().find(|op|source[a..].starts_with(op)){at+=op.len();}
  else if ch.is_ascii(){at+=1;}else{return Err("E_UNSUPPORTED: TypeScript non-ASCII identifier/syntax outside exact profile".into());}
  out.push(Token{text:source.get(a..at).ok_or("E_SOURCE: TypeScript token boundary")?.into(),a,b:at});
 }Ok(out)
}
pub fn literal_string(text:&str)->R<String>{
 if text.starts_with('"'){return serde_json::from_str(text).map_err(|_|"E_UNSUPPORTED: TypeScript string escape outside JSON-compatible profile".into());}
 if !text.starts_with('\'')||!text.ends_with('\''){return Err("E_SOURCE: TypeScript string expected".into())}
 let inner=&text[1..text.len()-1];let mut normalized=String::from("\"");let mut chars=inner.chars();while let Some(ch)=chars.next(){if ch=='\\'{let next=chars.next().ok_or("E_SOURCE: TypeScript source escape")?;if next=='\''{normalized.push('\'');}else{normalized.push('\\');normalized.push(next);}}else if ch=='"'{normalized.push_str("\\\"");}else{normalized.push(ch);}}normalized.push('"');serde_json::from_str(&normalized).map_err(|_|"E_UNSUPPORTED: TypeScript string escape outside JSON-compatible profile".into())
}
#[derive(Clone,Debug,PartialEq)] enum Type{Bool,Str,Num,Null,Record(BTreeMap<String,Type>),OwnedRecord(BTreeMap<String,Type>),Array(Box<Type>),Optional(Box<Type>),Named(String),Opaque(String)}
impl Type{fn shape(&self)->R<Value>{Ok(match self{Self::Bool=>json!({"kind":"boolean"}),Self::Str=>json!({"kind":"string"}),Self::Num=>json!({"kind":"number"}),Self::Null=>json!({"kind":"null"}),Self::Array(v)=>json!({"kind":"array","items":v.shape()?}),Self::Record(fields)|Self::OwnedRecord(fields)=>{let mut shape=json!({"kind":"record","additional":matches!(self,Self::Record(_)),"fields":fields.iter().map(|(k,v)|Ok((k.clone(),if let Self::Optional(inner)=v{inner.shape()?}else{v.shape()?}))).collect::<R<serde_json::Map<String,Value>>>()?});let optional=fields.iter().filter_map(|(k,v)|matches!(v,Self::Optional(_)).then_some(k)).collect::<Vec<_>>();if !optional.is_empty(){shape["optionalFields"]=json!(optional);}shape},Self::Optional(_)=>return Err("E_UNSUPPORTED: TypeScript optional value requires explicit presence or nullish fallback".into()),Self::Named(_)=>return Err("E_DEPENDENCY: unresolved TypeScript named record".into()),Self::Opaque(reason)=>return Err(format!("E_UNSUPPORTED: TypeScript opaque source declaration {reason}"))})}}
#[derive(Clone,Debug)] enum RecordItem{Field(String,Expr),Spread(Expr)}
#[derive(Clone,Debug)] enum Expr{Var(String),Const(Value),Undefined,Record(Vec<RecordItem>),Array(Vec<Expr>),Field(Box<Expr>,String),Call(Box<Expr>,Vec<Expr>),Arrow(Vec<(String,Option<Type>)>,Box<Expr>),Unary(String,Box<Expr>),Binary(String,Box<Expr>,Box<Expr>,usize,usize),Choice(Box<Expr>,Box<Expr>,Box<Expr>)}
#[derive(Clone,Debug)] enum Stmt{Return(Expr),Break,Continue,Const(String,Option<Type>,Expr),Let(String,Option<Type>,Expr),Assign(String,String,Expr),ForOf(String,Expr,Vec<Stmt>),If(Expr,Vec<Stmt>,Vec<Stmt>),Block(Vec<Stmt>)}
#[derive(Clone,Debug)] struct Function{args:Vec<(String,Type)>,result:Type,body_tokens:Vec<Token>,signature_error:Option<String>,a:usize,b:usize,exported:bool}
#[derive(Clone,Debug,Default)] struct Module{imports:BTreeMap<String,(String,String,bool)>,types:BTreeMap<String,(Type,bool)>,functions:BTreeMap<String,Function>,ambient:Vec<String>}
struct Parser{tokens:Vec<Token>,at:usize,depth:usize}
impl Parser{
 fn word(&self)->&str{self.tokens.get(self.at).map(|t|t.text.as_str()).unwrap_or("")}
 fn next(&mut self)->R<Token>{let t=self.tokens.get(self.at).cloned().ok_or("E_SOURCE: truncated TypeScript syntax")?;self.at+=1;Ok(t)}
 fn take(&mut self,x:&str)->bool{if self.word()==x{self.at+=1;true}else{false}}
 fn expect(&mut self,x:&str)->R<()>{if self.take(x){Ok(())}else{Err(format!("E_SOURCE: expected TypeScript {x}, observed {}",self.word()))}}
 fn identifier(&mut self)->R<String>{let t=self.next()?;if t.text.bytes().next().is_some_and(|b|b.is_ascii_alphabetic()||matches!(b,b'_'|b'$'))&&t.text.bytes().all(|b|b.is_ascii_alphanumeric()||matches!(b,b'_'|b'$')){Ok(t.text)}else{Err("E_SOURCE: TypeScript identifier expected".into())}}
 fn binding(&mut self)->R<String>{let name=self.identifier()?;if matches!(name.as_str(),"undefined"|"NaN"|"Infinity"|"arguments"|"this"|"super"|"return"|"if"|"else"|"const"|"let"|"var"|"import"|"export"|"function"|"class"|"new"|"await"|"yield"|"true"|"false"|"null"|"delete"|"typeof"|"void"|"with"|"switch"|"case"|"break"|"continue"|"while"|"for"|"do"|"throw"|"try"|"catch"|"finally"){return Err("E_SCOPE: reserved or shadowed ECMAScript lexical binding".into());}Ok(name)}
 fn enter(&mut self)->R<()>{self.depth+=1;if self.depth>128{Err("E_RESOURCE: TypeScript syntax nesting".into())}else{Ok(())}}
 fn group(&mut self,open:&str,close:&str)->R<Vec<Token>>{let begin=self.at;self.expect(open)?;let mut level=1usize;while level>0{let t=self.next()?;if t.text==open{level+=1;if level>256{return Err("E_RESOURCE: TypeScript opaque source nesting".into())}}else if t.text==close{level-=1;}}Ok(self.tokens[begin..self.at].to_vec())}
 fn skip_ambient_statement(&mut self)->R<()>{let mut depths=Vec::<String>::new();while self.at<self.tokens.len(){let t=self.next()?;match t.text.as_str(){"("=>depths.push(")".into()),"["=>depths.push("]".into()),"{"=>depths.push("}".into()),")"|"]"|"}"=>{if depths.pop().as_deref()!=Some(t.text.as_str()){return Err("E_SOURCE: malformed ambient TypeScript source extent".into())}},";" if depths.is_empty()=>return Ok(()),_=>{}}if depths.len()>256{return Err("E_RESOURCE: ambient TypeScript source extent nesting".into())}}if depths.is_empty(){Ok(())}else{Err("E_SOURCE: incomplete ambient TypeScript source extent".into())}}

 fn ty(&mut self)->R<Type>{self.enter()?;let mut v=if self.take("readonly"){let t=self.ty()?;if !matches!(t,Type::Array(_)){return Err("E_UNSUPPORTED: TypeScript readonly modifier requires array type".into())}t}else if self.take("{"){Type::Record(self.fields()?)}else if self.take("Array")||self.take("ReadonlyArray"){self.expect("<")?;let inner=self.ty()?;self.expect(">")?;Type::Array(Box::new(inner))}else{match self.identifier()?.as_str(){"boolean"=>Type::Bool,"number"=>Type::Num,"string"=>Type::Str,"null"=>Type::Null,"any"|"unknown"|"void"|"undefined"|"never"=>Type::Opaque("nonconcrete primitive declaration".into()),x=>{if self.word()=="<"{self.group("<",">")?;Type::Opaque(format!("generic named type {x}"))}else{Type::Named(x.into())}}}};while self.take("["){self.expect("]")?;v=Type::Array(Box::new(v));}if self.take("|"){let _=self.ty()?;v=Type::Opaque("union declaration".into());}self.depth-=1;Ok(v)}
 fn fields(&mut self)->R<BTreeMap<String,Type>>{let mut fields=BTreeMap::new();while !self.take("}"){self.take("readonly");let name=self.identifier()?;let optional=self.take("?");self.expect(":")?;let mut ty=self.ty()?;if optional{ty=Type::Optional(Box::new(ty));}if fields.insert(name,ty).is_some(){return Err("E_SOURCE: duplicate TypeScript record member".into())}if !matches!(self.word(),"}"){if !self.take(";")&&!self.take(","){return Err("E_UNSUPPORTED: explicit TypeScript record member separator required".into())}}}Ok(fields)}
 fn parameters(&mut self)->R<Vec<(String,Type)>>{self.expect("(")?;let mut args=vec![];let mut seen=BTreeSet::new();if self.take(")"){return Ok(args)}loop{let name=self.binding()?;if !seen.insert(name.clone()){return Err("E_SOURCE: duplicate TypeScript parameter".into())}self.expect(":")?;args.push((name,self.ty()?));if self.take(")"){break;}self.expect(",")?;}Ok(args)}
 fn module(mut self)->R<Module>{let mut module=Module::default();while self.at<self.tokens.len(){if self.take(";"){continue}let start=self.tokens[self.at].a;let export=self.take("export");
  if self.take("import"){if export{return Err("E_UNSUPPORTED: TypeScript re-export syntax".into());}let all_type=self.take("type");self.expect("{")?;let mut names=vec![];while !self.take("}"){let type_only=self.take("type")||all_type;let original=self.identifier()?;let alias=if self.take("as"){self.identifier()?}else{original.clone()};names.push((original,alias,type_only));if !self.take(","){self.expect("}")?;break;}}self.expect("from")?;let path=literal_string(&self.next()?.text)?;self.take(";");for(original,alias,type_only)in names{if module.imports.insert(alias,(path.clone(),original,type_only)).is_some(){return Err("E_SOURCE: duplicate TypeScript import alias".into());}}}
  else if self.take("interface"){let name=self.identifier()?;self.expect("{")?;let ty=Type::Record(self.fields()?);self.take(";");if module.types.insert(name,(ty,export)).is_some(){return Err("E_SOURCE: duplicate TypeScript record declaration".into());}}
  else if self.take("type"){let name=self.identifier()?;self.expect("=")?;let ty=self.ty()?;self.take(";");if module.types.insert(name,(ty,export)).is_some(){return Err("E_SOURCE: duplicate TypeScript type declaration".into());}}
  else if matches!(self.word(),"function"|"async"){
   let asynchronous=self.take("async");self.expect("function")?;let name=self.binding()?;let generic=self.word()=="<";if generic{self.group("<",">")?;}
   let tokens=self.group("(",")")?;let mut header=Parser{tokens,at:0,depth:0};let (args,header_error)=match header.parameters(){Ok(v)=>(v,None),Err(e)=>(vec![],Some(e))};
   let result=if self.take(":"){self.ty()?}else{Type::Opaque("inferred return annotation".into())};let body_tokens=self.group("{","}")?;let b=self.tokens[self.at-1].b;
   let signature_error=if asynchronous{Some("asynchronous original TypeScript callable".into())}else if generic{Some("generic original TypeScript callable".into())}else{header_error};
   if module.functions.insert(name,Function{args,result,body_tokens,signature_error,a:start,b,exported:export}).is_some(){return Err("E_SOURCE: duplicate TypeScript function declaration".into());}
  }else if matches!(self.word(),"const"|"let"|"var"|"class"|"enum"|"namespace"){
   let kind=self.next()?.text;module.ambient.push(kind.clone());
   if matches!(kind.as_str(),"class"|"enum"|"namespace"){while self.word()!="{"{self.next()?;}self.group("{","}")?;self.take(";");}else{self.skip_ambient_statement()?;}
  }else{return Err(format!("E_UNSUPPORTED: original TypeScript top-level syntax {} outside structural source declaration scan",self.word()));}
 }
 for n in module.imports.keys(){if module.functions.contains_key(n)||module.types.contains_key(n){return Err("E_SCOPE: TypeScript shadowed import identity".into());}}
 if ["Array","ReadonlyArray"].iter().any(|n|module.imports.contains_key(*n)||module.types.contains_key(*n)){return Err("E_SCOPE: TypeScript standard array type shadowed".into());}
 Ok(module)}
 fn block(&mut self)->R<Vec<Stmt>>{self.enter()?;self.expect("{")?;let mut stmts=vec![];while !self.take("}"){if self.take(";"){continue;}stmts.push(self.statement()?);}self.depth-=1;Ok(stmts)}
 fn statement(&mut self)->R<Stmt>{
  if self.take("return"){let expr=self.expr(0)?;if !self.take(";")&&self.word()!="}"{return Err("E_UNSUPPORTED: TypeScript return requires exact statement delimiter".into())}Ok(Stmt::Return(expr))}
  else if self.take("break"){self.expect(";")?;Ok(Stmt::Break)}
  else if self.take("continue"){self.expect(";")?;Ok(Stmt::Continue)}
  else if matches!(self.word(),"const"|"let"){let mutable=self.next()?.text=="let";let name=self.binding()?;let ty=if self.take(":"){Some(self.ty()?)}else{None};self.expect("=")?;let value=self.expr(0)?;self.expect(";")?;Ok(if mutable{Stmt::Let(name,ty,value)}else{Stmt::Const(name,ty,value)})}
  else if self.take("for"){self.expect("(")?;self.expect("const")?;let name=self.binding()?;self.expect("of")?;let iterator=self.expr(0)?;self.expect(")")?;let body=self.block()?;Ok(Stmt::ForOf(name,iterator,body))}
  else if self.take("if"){self.expect("(")?;let predicate=self.expr(0)?;self.expect(")")?;let yes=if self.word()=="{"{self.block()?}else{vec![self.statement()?]};let no=if self.take("else"){if self.word()=="{"{self.block()?}else{vec![self.statement()?]}}else{vec![]};Ok(Stmt::If(predicate,yes,no))}
  else if self.word()=="{"{Ok(Stmt::Block(self.block()?))}
  else if self.tokens.get(self.at+1).is_some_and(|t|matches!(t.text.as_str(),"="|"+="|"-="|"*="|"++"|"--")){let name=self.binding()?;let operator=self.next()?.text;let value=if matches!(operator.as_str(),"++"|"--"){Expr::Const(json!(1))}else{self.expr(0)?};self.expect(";")?;Ok(Stmt::Assign(name,operator,value))}
  else{Err(format!("E_UNSUPPORTED: TypeScript statement {} outside exact local owned profile",self.word()))}
 }

 fn arrow_body(&mut self)->R<Expr>{if self.take("{"){self.expect("return")?;let v=self.expr(0)?;self.take(";");self.expect("}")?;Ok(v)}else{self.expr(0)}}
 fn expr(&mut self,min:u8)->R<Expr>{self.enter()?;let mut x=self.atom()?;loop{
  if self.take("."){x=Expr::Field(Box::new(x),self.identifier()?);continue}
  if self.take("("){let mut args=vec![];if !self.take(")"){loop{args.push(self.expr(0)?);if self.take(")"){break;}self.expect(",")?;}}x=Expr::Call(Box::new(x),args);continue}
  let p=match self.word(){"||"|"??"=>1,"&&"=>2,"==="|"!=="=>3,"<"|"<="|">"|">="=>4,"+"|"-"=>5,"*"=>6,_=>0};if p==0||p<min{break;}let t=self.next()?;let b=self.expr(p+1)?;x=Expr::Binary(t.text,Box::new(x),Box::new(b),t.a,t.b);
 }
 if min==0&&self.take("?"){let yes=self.expr(0)?;self.expect(":")?;let no=self.expr(0)?;x=Expr::Choice(Box::new(x),Box::new(yes),Box::new(no));}self.depth-=1;Ok(x)}
 fn atom(&mut self)->R<Expr>{if self.take("!"){return Ok(Expr::Unary("!".into(),Box::new(self.expr(7)?)))}if self.take("-"){return Ok(Expr::Unary("-".into(),Box::new(self.expr(7)?)))}
  if self.word()=="("{let at=self.at;let tokens=self.group("(",")")?;if self.take("=>"){
   let mut args_parser=Parser{tokens,at:0,depth:0};args_parser.expect("(")?;let mut args=vec![];let mut seen=BTreeSet::new();while !args_parser.take(")"){let name=args_parser.binding()?;if !seen.insert(name.clone()){return Err("E_SOURCE: duplicate TypeScript callback parameter".into());}let annotation=if args_parser.take(":"){Some(args_parser.ty()?)}else{None};args.push((name,annotation));if !args_parser.take(","){args_parser.expect(")")?;break;}}
   if args.is_empty(){return Err("E_UNSUPPORTED: TypeScript callback requires explicit lexical parameter".into())}return Ok(Expr::Arrow(args,Box::new(self.arrow_body()?)))}self.at=at+1;let x=self.expr(0)?;self.expect(")")?;return Ok(x)}
  if self.take("{"){let mut items=vec![];let mut explicit=BTreeSet::new();while !self.take("}"){
   if self.take("..."){items.push(RecordItem::Spread(self.expr(0)?));}else{let key=self.identifier()?;let val=if self.take(":"){self.expr(0)?}else{Expr::Var(key.clone())};if !explicit.insert(key.clone()){return Err("E_SOURCE: duplicate explicit TypeScript record literal field".into())}items.push(RecordItem::Field(key,val));}
   if !self.take(","){self.expect("}")?;break;}}
   return Ok(Expr::Record(items))}
  if self.take("["){let mut rows=vec![];while !self.take("]"){rows.push(self.expr(0)?);if !self.take(","){self.expect("]")?;break;}}return Ok(Expr::Array(rows))}
  let t=self.next()?;Ok(match t.text.as_str(){"true"=>Expr::Const(json!(true)),"false"=>Expr::Const(json!(false)),"null"=>Expr::Const(Value::Null),"undefined"=>Expr::Undefined,"NaN"|"Infinity"=>return Err("E_UNSUPPORTED: non-JSON ECMAScript value".into()),name if name.starts_with('"')||name.starts_with('\'')=>Expr::Const(json!(literal_string(name)?)),name if name.bytes().next().is_some_and(|b|b.is_ascii_digit())=>{let num:Value=serde_json::from_str(name).map_err(|_|"E_UNSUPPORTED: TypeScript numeric literal spelling")?;if !num.is_number(){return Err("E_UNSUPPORTED: TypeScript numeric literal".into())}Expr::Const(num)},name if name.bytes().next().is_some_and(|b|b.is_ascii_alphabetic()||matches!(b,b'_'|b'$'))=>{if self.take("=>"){Expr::Arrow(vec![(name.into(),None)],Box::new(self.arrow_body()?))}else{Expr::Var(name.into())}},_=>return Err("E_UNSUPPORTED: TypeScript expression atom".into())})
 }
}
fn parse(source:&str,c:&AtomicBool)->R<Module>{Parser{tokens:lex(source,c)?,at:0,depth:0}.module()}
fn constant(v:Value)->Value{json!({"op":"const","value":v})}
fn variable(n:&str)->Value{json!({"op":"var","name":n})}
fn arithmetic(op:&str,args:Vec<Value>)->Value{json!({"op":"arithmetic","operator":op,"args":args})}
fn number(v:Value)->Value{arithmetic("neg",vec![arithmetic("neg",vec![v])])}
fn numeric(op:&str,a:Value,b:Value)->Value{json!({"op":"compare","operator":op,"numeric":"exact-real","args":[a,b]})}
fn bool_not(v:Value)->Value{json!({"op":"not","value":v})}
fn field_value(v:Value,name:&str)->Value{json!({"op":"get","value":v,"path":format!("/{}",name.replace('~',"~0").replace('/',"~1"))})}
fn optional_presence(v:Value,name:&str)->Value{json!({"op":"compare","operator":"in","args":[constant(json!(name)),{"op":"keys","value":v}]})}

fn conditional(c:Value,yes:Value,no:Value)->Value{json!({"op":"if","condition":c,"then":yes,"else":no})}
fn boolean(v:&Type)->R<()>{if v==&Type::Bool{Ok(())}else{Err("E_UNSUPPORTED: TypeScript truthiness/coercion is outside typed boolean source profile".into())}}
fn same(expected:&Type,observed:&Type)->R<()>{if expected==observed{Ok(())}else{Err(format!("E_TYPE: TypeScript exact value projection mismatch {expected:?} versus {observed:?}"))}}
fn assignable(expected:&Type,observed:&Type)->bool{match(expected,observed){(Type::Record(a),Type::Record(b)|Type::OwnedRecord(b))=>a.iter().all(|(k,v)|match(v,b.get(k)){(Type::Optional(inner),None)=>{let _=inner;true},(Type::Optional(inner),Some(Type::Optional(actual)))=>assignable(inner,actual),(Type::Optional(inner),Some(actual))=>assignable(inner,actual),(_,Some(actual))=>assignable(v,actual),_=>false}),(Type::Array(a),Type::Array(b))=>assignable(a,b),_=>expected==observed}}
fn compatible(expected:&Type,observed:&Type)->R<()>{if assignable(expected,observed){Ok(())}else{same(expected,observed)}}
pub fn path_to(source_path:&str,request:&str,files:&BTreeMap<String,&str>)->R<String>{
 if !request.starts_with("./")&&!request.starts_with("../"){return Err("E_DEPENDENCY: TypeScript package or absolute module import outside original supplied source closure".into())}
 let mut parts=source_path.split('/').collect::<Vec<_>>();parts.pop();for p in request.split('/'){match p{"."=>{},".."=>{if parts.pop().is_none(){return Err("E_SCOPE: TypeScript module path escapes original repository".into())}},""=>return Err("E_SCOPE: empty TypeScript module path segment".into()),x=>parts.push(x)}}let base=parts.join("/");
 let proposals=if base.ends_with(".ts")||base.ends_with(".mts"){vec![base]}else if base.ends_with(".js")||base.ends_with(".mjs"){vec![format!("{}ts",&base[..base.len()-2])]}else{vec![format!("{base}.ts"),format!("{base}/index.ts"),format!("{base}.mts")]};
 let paths=proposals.into_iter().filter(|p|files.contains_key(p)).collect::<Vec<_>>();if paths.len()!=1{return Err(format!("E_DEPENDENCY: TypeScript relative source import {request} is missing or ambiguous"))}Ok(paths[0].clone())
}
fn id(path:&str,name:&str)->String{format!("_asterion_ts_{}_{}",&raw_digest(path)[..16],&raw_digest(name)[..16])}
fn pin(path:&str,source:&str)->Value{json!({"path":path,"sourceSha256":raw_digest(source),"language":"typescript"})}
fn projection(host:&dyn HostSemantics,params:&[(String,Type)])->R<Value>{let fields=params.iter().map(|(n,t)|Ok((n.clone(),t.shape()?))).collect::<R<serde_json::Map<String,Value>>>()?;let p=json!({"schema":"asterion.control.source-input-projection/1","sourceLanguage":"typescript","shape":{"kind":"record","additional":false,"fields":fields}});host.validate_projection(&p)?;Ok(p)}
struct Engine<'a>{sources:BTreeMap<String,&'a str>,modules:BTreeMap<String,Module>,reached:BTreeSet<String>,functions:BTreeMap<String,Value>,pending:BTreeSet<(String,String)>,links:Vec<Value>,symbols:Vec<Value>,token_sites:Vec<Value>,serial:u64,memory:u64,cancel:&'a AtomicBool}
// Mutable lexical bindings are local values, never reference-mutated. Frames
// restore block visibility; a finite original for-of array carries only local
// mutable bindings through a native state fold.
fn local_state(stmts:&[Stmt])->bool{stmts.iter().any(|s|match s{Stmt::Let(..)|Stmt::Assign(..)|Stmt::ForOf(..)|Stmt::Break|Stmt::Continue=>true,Stmt::If(_,a,b)=>local_state(a)||local_state(b),Stmt::Block(a)=>local_state(a),_=>false})}
struct Frame<'a>{remaining:&'a[Stmt],visible:BTreeSet<String>,mutable:BTreeSet<String>}
enum Finish<'a>{Function(&'a Type),Loop{names:&'a BTreeSet<String>,result:&'a Type,controlled:bool}}
impl<'a> Finish<'a>{fn result(&self)->&'a Type{match self{Self::Function(t)=>t,Self::Loop{result,..}=>result}}}
fn loop_escapes(stmts:&[Stmt])->bool{stmts.iter().any(|s|match s{Stmt::Return(..)|Stmt::Break|Stmt::Continue=>true,Stmt::If(_,a,b)=>loop_escapes(a)||loop_escapes(b),Stmt::Block(a)|Stmt::ForOf(_,_,a)=>loop_escapes(a),_=>false})}
fn loop_state(env:&Env,names:&BTreeSet<String>,controlled:bool,control:&str,result:Value)->R<Value>{
 let state=json!({"op":"record","fields":names.iter().map(|name|Ok((name.clone(),env.get(name).ok_or("E_INVARIANT: local TypeScript iteration state binding missing")?.0.clone()))).collect::<R<serde_json::Map<String,Value>>>()?});
 if controlled{Ok(json!({"op":"record","fields":{"state":state,"control":constant(json!(control)),"value":result}}))}
 else if control=="run"{Ok(state)}else{Err("E_INVARIANT: original loop exit not represented by local state".into())}
}
fn control_is(value:Value,tag:&str)->Value{json!({"op":"compare","operator":"in","args":[field_value(value,"control"),{"op":"array","items":[constant(json!(tag))]}]})}

type Env=BTreeMap<String,(Value,Type)>;
impl<'a> Engine<'a>{
 fn check(&self)->R<()>{if self.cancel.load(Ordering::Acquire){Err("E_CANCELLED: native TypeScript source compiler".into())}else if self.serial>1_000_000{Err("E_RESOURCE: TypeScript lexical expression expansion".into())}else{Ok(())}}
 fn fresh(&mut self)->R<String>{self.serial+=1;self.check()?;Ok(format!("_asterion_ts_local{}",self.serial))}
 fn load(&mut self,path:&str)->R<()>{if self.modules.contains_key(path){return Ok(())}self.check()?;let source=*self.sources.get(path).ok_or("E_DEPENDENCY: original TypeScript source unit missing")?;let charge=(source.len()as u64).saturating_mul(96).saturating_add(4096);self.memory=self.memory.checked_sub(charge).ok_or("E_RESOURCE: native TypeScript source lexical memory admission")?;let parsed=parse(source,self.cancel)?;self.modules.insert(path.into(),parsed);Ok(())}
 fn imported(&mut self,path:&str,name:&str)->R<Option<(String,String,bool)>>{self.load(path)?;if let Some((request,symbol,type_only))=self.modules[path].imports.get(name).cloned(){let target=path_to(path,&request,&self.sources)?;self.load(&target)?;self.reached.insert(path.into());self.reached.insert(target.clone());Ok(Some((target,symbol,type_only)))}else{Ok(None)}}
 fn ty(&mut self,path:&str,ty:&Type,visiting:&mut BTreeSet<(String,String)>)->R<Type>{self.check()?;Ok(match ty{Type::Array(t)=>Type::Array(Box::new(self.ty(path,t,visiting)?)),Type::Optional(t)=>Type::Optional(Box::new(self.ty(path,t,visiting)?)),Type::Record(fields)=>Type::Record(fields.iter().map(|(n,v)|Ok((n.clone(),self.ty(path,v,visiting)?))).collect::<R<BTreeMap<_,_>>>()?),Type::OwnedRecord(fields)=>Type::OwnedRecord(fields.iter().map(|(n,v)|Ok((n.clone(),self.ty(path,v,visiting)?))).collect::<R<BTreeMap<_,_>>>()?),Type::Named(n)=>{
  self.load(path)?;let(local,original,imported)=if let Some((target,name,_))=self.imported(path,n)?{(target,name,true)}else{(path.into(),n.clone(),false)};
  if !visiting.insert((local.clone(),original.clone())){return Err("E_UNSUPPORTED: recursive TypeScript structural type".into())}
  let (t,export)=self.modules[&local].types.get(&original).cloned().ok_or("E_DEPENDENCY: original TypeScript named type unavailable")?;if imported&&!export{return Err("E_DEPENDENCY: original TypeScript named type not exported".into())}self.reached.insert(local.clone());let value=self.ty(&local,&t,visiting)?;visiting.remove(&(local,original));value},Type::Opaque(reason)=>return Err(format!("E_UNSUPPORTED: original TypeScript declaration {reason}")),primitive=>primitive.clone()})}
 fn resolve_type(&mut self,path:&str,ty:&Type)->R<Type>{self.ty(path,ty,&mut BTreeSet::new())}
 fn signature(&mut self,path:&str,name:&str)->R<(Function,Vec<(String,Type)>,Type)>{self.load(path)?;let unit=&self.modules[path];if !unit.ambient.is_empty(){return Err(format!("E_UNSUPPORTED: original TypeScript module contains unqualified ambient initialization {:?}",unit.ambient));}let f=unit.functions.get(name).cloned().ok_or("E_DEPENDENCY: original TypeScript named function unavailable")?;if let Some(error)=&f.signature_error{return Err(format!("E_UNSUPPORTED: original TypeScript callable signature {error}"));}let params=f.args.iter().map(|(n,t)|Ok((n.clone(),self.resolve_type(path,t)?))).collect::<R<Vec<_>>>()?;let result=self.resolve_type(path,&f.result)?;Ok((f,params,result))}
 fn owned_call(&mut self,path:&str,name:&str)->R<(String,String,Vec<(String,Type)>,Type)>{let (target,symbol,is_imported)=if let Some((target,symbol,type_only))=self.imported(path,name)?{if type_only{return Err("E_SCOPE: original TypeScript type-only import cannot be called".into())}(target,symbol,true)}else{(path.into(),name.into(),false)};let (def,args,result)=self.signature(&target,&symbol)?;if is_imported&&!def.exported{return Err("E_DEPENDENCY: original TypeScript named function not exported".into())}self.reached.insert(target.clone());self.pending.insert((target.clone(),symbol.clone()));self.links.push(json!({"fromPath":path,"originalCall":name,"targetPath":target,"targetSymbol":symbol,"qualifiedSymbol":id(&target,&symbol)}));Ok((target,symbol,args,result))}
 fn exp(&mut self,path:&str,e:&Expr,env:&Env,depth:usize)->R<(Value,Type)>{self.check()?;if depth>128{return Err("E_RESOURCE: TypeScript semantic expression nesting".into())}let d=depth+1;Ok(match e{
   Expr::Var(n)=>env.get(n).cloned().ok_or_else(||format!("E_SCOPE: unbound TypeScript lexical value {n}"))?,
   Expr::Undefined=>return Err("E_UNSUPPORTED: undefined TypeScript value requires explicit optional presence comparison".into()),
   Expr::Const(v)=>{let ty=if v.is_string(){Type::Str}else if v.is_boolean(){Type::Bool}else if v.is_number(){Type::Num}else if v.is_null(){Type::Null}else{return Err("E_UNSUPPORTED: TypeScript source scalar literal".into())};(if ty==Type::Num{number(constant(v.clone()))}else{constant(v.clone())},ty)},
   Expr::Record(items)=>{let mut segments=vec![];let mut types=BTreeMap::new();let mut fields=serde_json::Map::new();for item in items{match item{
    RecordItem::Field(n,e)=>{if n=="__proto__"{return Err("E_UNSUPPORTED: ECMAScript prototype record literal".into())}let(v,t)=self.exp(path,e,env,d)?;if matches!(t,Type::Optional(_)){return Err("E_UNSUPPORTED: TypeScript record literal optional undefined serialization".into())}fields.insert(n.clone(),v);types.insert(n.clone(),t);},
    RecordItem::Spread(e)=>{if !fields.is_empty(){segments.push(json!({"op":"record","fields":std::mem::take(&mut fields)}));}let(v,t)=self.exp(path,e,env,d)?;let Type::OwnedRecord(spread)=t else{return Err("E_UNSUPPORTED: TypeScript object spread requires exact locally constructed record with no ambient extra fields".into())};
     for (key,value)in spread{if matches!(value,Type::Optional(_))&&types.contains_key(&key){return Err("E_UNSUPPORTED: optional spread replacement requires source presence refinement".into());}types.insert(key,value);}segments.push(v);}
   }}if !fields.is_empty()||segments.is_empty(){segments.push(json!({"op":"record","fields":fields}));}let value=if segments.len()==1{segments.pop().unwrap()}else{json!({"op":"merge","replace":true,"args":segments})};(value,Type::OwnedRecord(types))},
   Expr::Array(items)=>{let mut result=vec![];let mut ty=None;for e in items{let (v,t)=self.exp(path,e,env,d)?;if matches!(t,Type::Optional(_)){return Err("E_UNSUPPORTED: TypeScript array literal optional undefined serialization".into())}if let Some(prior)=&ty{same(prior,&t)?;}else{ty=Some(t);}result.push(v);} (json!({"op":"array","items":result}),Type::Array(Box::new(ty.ok_or("E_UNSUPPORTED: empty TypeScript literal array requires contextual type")?)))},
   Expr::Field(receiver,name)=>{let (v,t)=self.exp(path,receiver,env,d)?;match t{Type::Record(ref fields)|Type::OwnedRecord(ref fields)=>{let ty=fields.get(name).cloned().ok_or("E_TYPE: original TypeScript record member unavailable")?;let result=field_value(v.clone(),name);if let Type::Optional(inner)=&ty{
  let present=optional_presence(v,name);let payload=if **inner==Type::Num{number(result)}else{result};
  (json!({"op":"record","fields":{"present":present,"value":conditional(present.clone(),payload,constant(Value::Null))}}),ty)
 }else{(if ty==Type::Num{number(result)}else{result},ty)}},Type::Array(_) if name=="length"=>(number(json!({"op":"length","value":v})),Type::Num),_=>return Err("E_UNSUPPORTED: TypeScript dynamic or string UTF-16 property behavior outside profile".into())}},
   Expr::Unary(op,value)=>{let (v,t)=self.exp(path,value,env,d)?;match op.as_str(){"!"=>{boolean(&t)?;(bool_not(v),Type::Bool)},"-" if t==Type::Num=>(arithmetic("neg",vec![v]),Type::Num),_=>return Err("E_UNSUPPORTED: typed TypeScript unary expression".into())}},
   Expr::Binary(op,left,right,a,b)=>{
    if matches!(op.as_str(),"==="|"!==")&&(matches!(&**left,Expr::Undefined)||matches!(&**right,Expr::Undefined)){
     let other=if matches!(&**left,Expr::Undefined){right}else{left};let(v,t)=self.exp(path,other,env,d)?;if !matches!(t,Type::Optional(_)){return Err("E_UNSUPPORTED: TypeScript undefined comparison without original optional data member".into())}let present=field_value(v,"present");return Ok((if op=="==="{bool_not(present)}else{present},Type::Bool));}
    let combines=|expr:&Expr,options:&[&str]|matches!(expr,Expr::Binary(operator,..)if options.contains(&operator.as_str()));
    if op=="??"&&(combines(left,&["&&","||"])||combines(right,&["&&","||"]))||matches!(op.as_str(),"&&"|"||")&&(combines(left,&["??"])||combines(right,&["??"])){return Err("E_UNSUPPORTED: mixed TypeScript nullish/logical precedence outside exact source profile".into());}
    let (l,lt)=self.exp(path,left,env,d)?;let(r,rt)=self.exp(path,right,env,d)?;
    if op=="??"{let Type::Optional(inner)=lt else{return Err("E_UNSUPPORTED: TypeScript nullish fallback requires explicit optional source data".into())};if *inner==Type::Null{return Err("E_UNSUPPORTED: TypeScript nullable optional fallback requires union refinement".into())}compatible(&inner,&rt)?;return Ok((conditional(field_value(l.clone(),"present"),field_value(l,"value"),r),*inner));}
    same(&lt,&rt)?;let out=match op.as_str(){"&&"|"||"=>{boolean(&lt)?;(json!({"op":if op=="&&"{"and"}else{"or"},"items":[l,r]}),Type::Bool)},"==="|"!=="=>{if !matches!(lt,Type::Bool|Type::Str|Type::Num|Type::Null){return Err("E_UNSUPPORTED: TypeScript reference identity is not structural equality".into())}let eq=if lt==Type::Num{json!({"op":"and","items":[numeric("le",l.clone(),r.clone()),numeric("ge",l,r)]})}else{json!({"op":"compare","operator":"in","args":[l,{"op":"array","items":[r]}]})};(if op=="!=="{bool_not(eq)}else{eq},Type::Bool)},"<"|"<="|">"|">=" if lt==Type::Num=>(numeric(match op.as_str(){"<"=>"lt","<="=>"le",">"=>"gt",_=>"ge"},l,r),Type::Bool),"+"|"-"|"*" if lt==Type::Num=>(arithmetic(match op.as_str(){"+"=>"add","-"=>"sub",_=>"mul"},vec![l,r]),Type::Num),_=>return Err("E_UNSUPPORTED: TypeScript operator requires exact closed scalar semantics".into())};
    self.token_sites.push(json!({"sourcePath":path,"startByte":a,"endByte":b,"operator":op,"operandShape":lt.shape()?}));out},
   Expr::Choice(pred,yes,no)=>{let(c,ct)=self.exp(path,pred,env,d)?;boolean(&ct)?;let(a,at)=self.exp(path,yes,env,d)?;let(b,bt)=self.exp(path,no,env,d)?;same(&at,&bt)?;(conditional(c,a,b),at)},
   Expr::Call(callee,args)=>{match &**callee{
    Expr::Var(name)=>{if env.contains_key(name){return Err("E_UNSUPPORTED: TypeScript first-class lexical callable".into())}let (target,symbol,parameters,result)=self.owned_call(path,name)?;if parameters.len()!=args.len(){return Err("E_TYPE: original TypeScript callable arity mismatch".into())}let inputs=args.iter().zip(parameters).map(|(a,(_,wanted))|{let(v,t)=self.exp(path,a,env,d)?;compatible(&wanted,&t)?;Ok(v)}).collect::<R<Vec<_>>>()?;(json!({"op":"call","name":id(&target,&symbol),"args":inputs}),result)},
    Expr::Field(receiver,method)=>{let(v,t)=self.exp(path,receiver,env,d)?;let Type::Array(item_ty)=t else{return Err("E_UNSUPPORTED: TypeScript original collection receiver must be an admitted typed array".into())};
      let (arrow,initial)=if method=="reduce"{let [arrow,initial]=args.as_slice()else{return Err("E_UNSUPPORTED: TypeScript reduce requires explicit original accumulator initial value".into())};(arrow,Some(initial))}else{let [arrow]=args.as_slice()else{return Err("E_UNSUPPORTED: TypeScript array method requires exact finite lexical arrow parameter".into())};(arrow,None)};
      let Expr::Arrow(parameters,body)=arrow else{return Err("E_UNSUPPORTED: TypeScript higher-order method requires an original lexical arrow".into())};
      let item=self.fresh()?;let index=self.fresh()?;let acc=self.fresh()?;let mut locals=env.clone();let mut available=vec![];let initial=if let Some(initial)=initial{let(value,ty)=self.exp(path,initial,env,d)?;available.push((variable(&acc),ty.clone()));Some((value,ty))}else{None};available.push((if *item_ty==Type::Num{number(variable(&item))}else{variable(&item)},(*item_ty).clone()));available.push((number(variable(&index)),Type::Num));
      let minimum=if method=="reduce"{2}else{1};if parameters.len()<minimum||parameters.len()>available.len(){return Err("E_UNSUPPORTED: TypeScript finite callback parameter extent".into())};
      for ((arg,annotation),(value,ty))in parameters.iter().zip(available){if let Some(annotation)=annotation{same(&ty,&self.resolve_type(path,annotation)?)?;}locals.insert(arg.clone(),(value,ty));}
      let(body,output)=self.exp(path,body,&locals,d)?;
      match method.as_str(){"reduce"=>{let(initial,ty)=initial.ok_or("E_INVARIANT: TypeScript original fold accumulator")?;same(&ty,&output)?;(json!({"op":"fold","value":v,"initial":initial,"itemName":item,"indexName":index,"accumulatorName":acc,"body":body}),ty)},"map"=>(json!({"op":"map","value":v,"itemName":item,"indexName":index,"body":body}),Type::Array(Box::new(output))),"filter"=>{boolean(&output)?;(json!({"op":"filter","value":v,"itemName":item,"indexName":index,"body":body}),Type::Array(item_ty))},"some"|"every"=>{boolean(&output)?;let any=method=="some";let carried=if any{conditional(variable(&acc),constant(json!(true)),body)}else{conditional(variable(&acc),body,constant(json!(false)))};(json!({"op":"fold","value":v,"initial":constant(json!(!any)),"itemName":item,"indexName":index,"accumulatorName":acc,"body":carried}),Type::Bool)},_=>return Err("E_UNSUPPORTED: TypeScript original collection method outside finite owned profile".into())}},_=>return Err("E_UNSUPPORTED: TypeScript dynamic call target".into())}},
   Expr::Arrow(..)=>return Err("E_UNSUPPORTED: TypeScript first-class value outside finite owned iteration".into()),
 })}
 fn local_initializer(&mut self,path:&str,expr:&Expr,annotation:&Option<Type>,env:&Env,d:usize)->R<(Value,Type)>{
  let declared=annotation.as_ref().map(|t|self.resolve_type(path,t)).transpose()?;
  if matches!(expr,Expr::Array(v)if v.is_empty()){if let Some(t@Type::Array(_))=declared{return Ok((json!({"op":"array","items":[]}),t))}return Err("E_UNSUPPORTED: empty local TypeScript array requires exact original annotation".into())}
  let(value,inferred)=self.exp(path,expr,env,d)?;
  if let Some(t)=declared{compatible(&t,&inferred)?;Ok((value,t))}else{Ok((value,inferred))}
 }
 fn local_flow(&mut self,path:&str,stmts:&[Stmt],env:&Env,mutable:&BTreeSet<String>,frames:&[Frame<'_>],finish:&Finish<'_>,depth:usize)->R<Value>{
  self.check()?;if depth>128{return Err("E_RESOURCE: TypeScript local state source expansion".into())}
  let d=depth+1;let Some((first,rest))=stmts.split_first()else{
   if let Some((frame,previous))=frames.split_last(){let scoped=env.iter().filter(|(k,_)|frame.visible.contains(*k)).map(|(k,v)|(k.clone(),v.clone())).collect();return self.local_flow(path,frame.remaining,&scoped,&frame.mutable,previous,finish,d)}
   return match finish{Finish::Function(_)=>Err("E_UNSUPPORTED: TypeScript function does not return on every admitted branch".into()),Finish::Loop{names,controlled,..}=>loop_state(env,names,*controlled,"run",constant(Value::Null))}
  };
  match first{
   Stmt::Return(expr)=>{let(v,t)=self.exp(path,expr,env,d)?;compatible(finish.result(),&t)?;match finish{Finish::Function(_)=>Ok(v),Finish::Loop{names,controlled,..}=>loop_state(env,names,*controlled,"return",v)}},
   Stmt::Break|Stmt::Continue=>{let Finish::Loop{names,controlled,..}=finish else{return Err("E_SOURCE: TypeScript break/continue is not inside an admitted original for-of".into())};loop_state(env,names,*controlled,if matches!(first,Stmt::Break){"break"}else{"run"},constant(Value::Null))},
   Stmt::Const(name,annotation,value)|Stmt::Let(name,annotation,value)=>{
    if env.contains_key(name){return Err("E_UNSUPPORTED: TypeScript local lexical shadowing outside exact profile".into())}
    let(v,t)=self.local_initializer(path,value,annotation,env,d)?;if matches!(t,Type::Optional(_)){return Err("E_UNSUPPORTED: mutable or immutable local undefined value requires exact presence projection".into())}
    let n=self.fresh()?;let mut next=env.clone();next.insert(name.clone(),(variable(&n),t));let mut owned=mutable.clone();if matches!(first,Stmt::Let(..)){owned.insert(name.clone());}
    let body=self.local_flow(path,rest,&next,&owned,frames,finish,d)?;Ok(json!({"op":"let","bindings":[{"name":n,"value":v}],"body":body}))
   },
   Stmt::Assign(name,operator,value)=>{
    if !mutable.contains(name){return Err("E_SCOPE: TypeScript assignment target is not an owned local let".into())}
    let(prior,wanted)=env.get(name).ok_or("E_INVARIANT: TypeScript assigned local is missing")?.clone();
    let(v,t)=self.exp(path,value,env,d)?;
    let v=if operator=="="{compatible(&wanted,&t)?;v}else{if wanted!=Type::Num||t!=Type::Num{return Err("E_UNSUPPORTED: TypeScript compound assignment outside exact numeric local state".into())}arithmetic(match operator.as_str(){"+="|"++"=>"add","-="|"--"=>"sub","*="=>"mul",_=>return Err("E_INVARIANT: TypeScript local assignment operator".into())},vec![prior,v])};
    let n=self.fresh()?;let mut next=env.clone();next.insert(name.clone(),(variable(&n),wanted));let body=self.local_flow(path,rest,&next,mutable,frames,finish,d)?;Ok(json!({"op":"let","bindings":[{"name":n,"value":v}],"body":body}))
   },
   Stmt::If(pred,yes,no)=>{
    let(v,t)=self.exp(path,pred,env,d)?;boolean(&t)?;
    let mut next=frames.iter().map(|f|Frame{remaining:f.remaining,visible:f.visible.clone(),mutable:f.mutable.clone()}).collect::<Vec<_>>();next.push(Frame{remaining:rest,visible:env.keys().cloned().collect(),mutable:mutable.clone()});
    let a=self.local_flow(path,yes,env,mutable,&next,finish,d)?;let b=self.local_flow(path,no,env,mutable,&next,finish,d)?;Ok(conditional(v,a,b))
   },
   Stmt::Block(block)=>{
    let mut next=frames.iter().map(|f|Frame{remaining:f.remaining,visible:f.visible.clone(),mutable:f.mutable.clone()}).collect::<Vec<_>>();next.push(Frame{remaining:rest,visible:env.keys().cloned().collect(),mutable:mutable.clone()});
    self.local_flow(path,block,env,mutable,&next,finish,d)
   },
   Stmt::ForOf(name,iterator,body)=>{
    if env.contains_key(name){return Err("E_UNSUPPORTED: TypeScript for-of local shadowing outside exact profile".into())}
    let(values,ty)=self.exp(path,iterator,env,d)?;let Type::Array(item_ty)=ty else{return Err("E_UNSUPPORTED: exact TypeScript for-of requires original typed finite array".into())};
    let controlled=loop_escapes(body);let accumulator=self.fresh()?;let item=self.fresh()?;
    let initial=loop_state(env,mutable,controlled,"run",constant(Value::Null))?;
    let carried=if controlled{field_value(variable(&accumulator),"state")}else{variable(&accumulator)};
    let mut current=env.clone();for n in mutable{let(_,t)=current.get(n).ok_or("E_INVARIANT: TypeScript local loop state")?.clone();current.insert(n.clone(),(field_value(carried.clone(),n),t));}
    current.insert(name.clone(),(if *item_ty==Type::Num{number(variable(&item))}else{variable(&item)},*item_ty));
    let transition=self.local_flow(path,body,&current,mutable,&[],&Finish::Loop{names:mutable,result:finish.result(),controlled},d)?;
    // The fold still iterates the original finite array internally, but no
    // admitted source statement, call or assignment runs after break/return.
    let transition=if controlled{conditional(control_is(variable(&accumulator),"run"),transition,variable(&accumulator))}else{transition};
    let folded=json!({"op":"fold","value":values,"initial":initial,"itemName":item,"accumulatorName":accumulator,"body":transition});
    let result=self.fresh()?;let carried=if controlled{field_value(variable(&result),"state")}else{variable(&result)};
    let mut next=env.clone();for n in mutable{let(_,t)=next.get(n).ok_or("E_INVARIANT: TypeScript local final iteration state")?.clone();next.insert(n.clone(),(field_value(carried.clone(),n),t));}
    let continuation=self.local_flow(path,rest,&next,mutable,frames,finish,d)?;
    let continuation=if controlled{
     let returned=field_value(variable(&result),"value");
     let escaped=match finish{Finish::Function(_)=>returned,Finish::Loop{names,controlled,..}=>loop_state(&next,names,*controlled,"return",returned)?};
     conditional(control_is(variable(&result),"return"),escaped,continuation)
    }else{continuation};
    Ok(json!({"op":"let","bindings":[{"name":result,"value":folded}],"body":continuation}))
   }
  }
 }
 fn statements(&mut self,path:&str,stmts:&[Stmt],env:&Env,result:&Type,tail:Option<Value>,depth:usize)->R<Value>{self.check()?;if depth>128{return Err("E_RESOURCE: TypeScript branch source expansion".into())}let Some((first,rest))=stmts.split_first()else{return tail.ok_or("E_UNSUPPORTED: TypeScript function does not return on every admitted branch".into())};let d=depth+1;
  match first{Stmt::Return(e)=>{let(v,t)=self.exp(path,e,env,d)?;compatible(result,&t)?;Ok(v)},Stmt::Const(name,annotation,e)=>{let(v,t)=self.exp(path,e,env,d)?;if let Some(ty)=annotation{compatible(&self.resolve_type(path,ty)?,&t)?;}if env.contains_key(name){return Err("E_UNSUPPORTED: TypeScript lexical shadowing outside exact immutable binding profile".into())}let local=self.fresh()?;let mut context=env.clone();context.insert(name.clone(),(variable(&local),t));let body=self.statements(path,rest,&context,result,tail,d)?;Ok(json!({"op":"let","bindings":[{"name":local,"value":v}],"body":body}))},
   Stmt::If(cond,yes,no)=>{let(v,t)=self.exp(path,cond,env,d)?;boolean(&t)?;let continuation=if rest.is_empty(){tail}else{Some(self.statements(path,rest,env,result,tail,d)?)};let a=self.statements(path,yes,env,result,continuation.clone(),d)?;let b=self.statements(path,no,env,result,continuation,d)?;Ok(conditional(v,a,b))},Stmt::Block(stmts)=>{let continuation=if rest.is_empty(){tail}else{Some(self.statements(path,rest,env,result,tail,d)?)};self.statements(path,stmts,env,result,continuation,d)},_=>Err("E_INVARIANT: TypeScript local state not routed to owned state lowering".into())
  }
 }
 fn compile_function(&mut self,path:&str,name:&str)->R<()> {self.check()?;let key=id(path,name);if self.functions.contains_key(&key){return Ok(())}let (def,params,result)=self.signature(path,name)?;let mut var_names=vec![];let mut env=Env::new();for (source,ty)in &params{let local=self.fresh()?;var_names.push(local.clone());env.insert(source.clone(),(if *ty==Type::Num{number(variable(&local))}else{variable(&local)},ty.clone()));}
  self.reached.insert(path.into());let mut parser=Parser{tokens:def.body_tokens.clone(),at:0,depth:0};let statements=parser.block()?;if parser.at!=parser.tokens.len(){return Err("E_SOURCE: exact TypeScript source function body extent changed".into())}let body=if local_state(&statements){self.local_flow(path,&statements,&env,&BTreeSet::new(),&[],&Finish::Function(&result),0)?}else{self.statements(path,&statements,&env,&result,None,0)?};self.functions.insert(key.clone(),json!({"parameters":var_names,"body":body}));self.symbols.push(json!({"path":path,"sourceSha256":raw_digest(self.sources[path]),"module":path,"symbol":name,"qualifiedSymbol":key,"definitionStartByte":def.a,"definitionEndByte":def.b,"scope":"exact TypeScript owned function"}));Ok(())
 }
}
/// The exact native declaration scan is deliberately independent of the
/// caller's requested role; imported named declarations must be linked before
/// any typed claim. A malformed/unsupported module is not silently projected.
pub fn declarations(path:&str,source:&str,c:&AtomicBool)->R<Value>{let module=parse(source,c)?;let mut symbols=vec![];for (name,f)in module.functions{symbols.push(json!({"id":format!("typescript:{path}:{name}:{}",f.a),"name":name,"kind":"function","has_body":true,"parent":Value::Null,"byte_start":f.a,"byte_end":f.b,"typescriptValueSignature":{"exactTypedDeclaration":f.signature_error.is_none(),"parameterNames":f.args.iter().map(|(n,_)|n.clone()).collect::<Vec<_>>(),"requiresOriginalTypeLinkage":true,"bodySemanticsDeferredUntilReached":true,"signatureBlocker":f.signature_error,"exported":f.exported}}));}symbols.sort_by_key(|s|s["byte_start"].as_u64().unwrap_or(0));Ok(json!({"path":path,"source_sha256":raw_digest(source),"typescriptValueProfile":2,"symbols":symbols}))}
/// Recover original typed callable interface and exact body byte extent
/// independently of implementation lowering. This also admits a visibly
/// declared unimplemented body as a source declaration, never as behavior.
pub fn signature_only(host:&dyn HostSemantics,q:&Value,c:&AtomicBool)->R<Value>{let snapshot=&q["snapshot"];let entry=&q["entry"];let path=nonempty(entry,"path")?;let symbol=nonempty(entry,"symbol")?;if entry["language"]!="typescript"||!path_ok(&path){return Err("E_SCOPE: original TypeScript declaration identity".into());}let files=snapshot["files"].as_array().ok_or("E_SOURCE: exact original declaration source units")?;let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(128<<20).checked_sub(host.resident_bytes(snapshot)?.saturating_mul(4)).filter(|n|*n>0).ok_or("E_RESOURCE: TypeScript original declaration memory")?;let mut sources=BTreeMap::new();for row in files{let name=nonempty(row,"path")?;let source=row["source"].as_str().ok_or("E_SOURCE: exact original declaration bytes")?;if !path_ok(&name)||row.get("sha256").is_some_and(|p|p!=&json!(raw_digest(source)))||sources.insert(name,source).is_some(){return Err("E_REVISION: original TypeScript declaration source identity changed".into());}}let mut engine=Engine{sources,modules:BTreeMap::new(),reached:BTreeSet::new(),functions:BTreeMap::new(),pending:BTreeSet::new(),links:vec![],symbols:vec![],token_sites:vec![],serial:0,memory,cancel:c};let (root,params,result)=engine.signature(&path,&symbol)?;let source=engine.sources[&path];let start=root.body_tokens.first().ok_or("E_SOURCE: original function body source start")?.a;let end=root.body_tokens.last().ok_or("E_SOURCE: original function body source end")?.b;let original=source.get(start..end).ok_or("E_SOURCE: exact original function source body")?;let tokens=root.body_tokens.iter().map(|t|t.text.as_str()).collect::<Vec<_>>();let explicit_placeholder=tokens.len()>=8&&tokens[0]=="{"&&tokens[1]=="throw"&&tokens[2]=="new"&&tokens[3]=="Error"&&tokens[4]=="("&&tokens[6]==")"&&tokens.last()==Some(&"}")&&tokens[7..tokens.len()-1].iter().all(|t|*t==";")&&literal_string(tokens[5]).ok().is_some_and(|s|{let s=s.to_ascii_lowercase();s=="todo"||s=="not implemented"||s=="unimplemented"});let input=projection(host,&params)?;let output=json!({"shape":result.shape()?});let signature=json!({"inputProjection":input,"returnProjection":output,"parameters":params.iter().map(|(name,ty)|Ok(json!({"name":name,"shape":ty.shape()?}))).collect::<R<Vec<_>>>()?});Ok(json!({"state":"original-typed-declaration-observed","entry":entry,"sourceSha256":raw_digest(source),"definitionStartByte":root.a,"definitionEndByte":root.b,"bodyStartByte":start,"bodyEndByte":end,"originalBody":original,"actualExplicitUnimplementedPlaceholder":explicit_placeholder,"originalDeclaredValueSignature":signature,"actualOriginalBodyBehaviorEstablished":false,"actualOriginalHostCodeExecuted":false}))}
pub fn import(host:&dyn HostSemantics,q:&Value,c:&AtomicBool)->R<Value>{let snapshot=&q["snapshot"];let repo=nonempty(snapshot,"repositoryId")?;let revision=nonempty(snapshot,"revision")?;let entry=&q["entry"];let path=nonempty(entry,"path")?;let symbol=nonempty(entry,"symbol")?;if entry["language"]!="typescript"||!matches!(path.rsplit('.').next(),Some("ts"|"mts"))||!path_ok(&path){return Err("E_SCOPE: exact source-owned TypeScript path and callable required".into())}
 let files=snapshot["files"].as_array().filter(|v|!v.is_empty()).ok_or("E_SOURCE: supplied repository source units required")?;let total_memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(256<<20);let memory=total_memory.checked_sub(host.resident_bytes(snapshot)?.saturating_mul(4)).filter(|n|*n>0).ok_or("E_RESOURCE: TypeScript exact repository admission")?;
 let mut sources=BTreeMap::new();let mut manifest=BTreeMap::new();for row in files{let name=nonempty(row,"path")?;if !path_ok(&name){return Err("E_SCOPE: original TypeScript repository canonical path required".into());}let source=row["source"].as_str().ok_or("E_SOURCE: original source bytes")?;let sha=raw_digest(source);if row.get("sha256").is_some_and(|pin|pin!=&json!(sha)){return Err("E_REVISION: original TypeScript repository source changed".into())}if sources.insert(name.clone(),source).is_some(){return Err("E_SCOPE: duplicate original TypeScript source path".into())}manifest.insert(name.clone(),json!({"path":name,"sourceSha256":sha,"module":row["module"]}));}
 let mut engine=Engine{sources,modules:BTreeMap::new(),reached:BTreeSet::new(),functions:BTreeMap::new(),pending:BTreeSet::new(),links:vec![],symbols:vec![],token_sites:vec![],serial:0,memory,cancel:c};let (root,params,result)=engine.signature(&path,&symbol)?;engine.pending.insert((path.clone(),symbol.clone()));while let Some((p,s))=engine.pending.pop_first(){engine.compile_function(&p,&s)?;}let program=json!({"schema":"asterion.program/1","numericPolicy":"strict-reference-v1","functions":engine.functions,"body":{"op":"call","name":id(&path,&symbol),"args":params.iter().map(|(name,ty)|{let v=json!({"op":"input","path":format!("/{}",name.replace('~',"~0").replace('/',"~1"))});if *ty==Type::Num{number(v)}else{v}}).collect::<Vec<_>>()}});if host.resident_bytes(&program)?.saturating_mul(4)>engine.memory{return Err("E_RESOURCE: TypeScript native semantic program admission".into())}host.pure_closed(&program)?;
 let input=projection(host,&params)?;let output=json!({"shape":result.shape()?});let source=engine.sources[&path];let units=manifest.into_values().collect::<Vec<_>>();let source_closure=engine.reached.iter().map(|p|pin(p,engine.sources[p])).collect::<Vec<_>>();let signature=json!({"inputProjection":input,"returnProjection":output,"parameters":params.iter().map(|(name,ty)|Ok(json!({"name":name,"shape":ty.shape()?}))).collect::<R<Vec<_>>>()?,"originalDeclarationAuthority":"exact TypeScript nominal names and structural member syntax plus reached original named imports; no external type checker invoked"});
 let program_digest=host.digest("control.engineering.source",&program)?;let identity=json!({"repositoryId":repo,"revision":revision,"sourceUnits":units,"entry":entry});let closure_identity=json!({"repositoryId":repo,"revision":revision,"sourceClosure":source_closure,"entry":entry});
 Ok(json!({"schema":"asterion.control.repository-semantics/1","state":"linked","repositoryId":repo,"revision":revision,"entry":entry,
 "sourceUnits":units,"snapshotDigest":host.digest("control.engineering.typescript-repository-snapshot",&identity)?,"closureDigest":host.digest("control.engineering.typescript-repository-closure",&closure_identity)?,"sourceClosure":source_closure,"providedSourceUnits":units.len(),"semanticallyReachedSourceUnits":source_closure.len(),"identityOnlySourceUnits":units.len().saturating_sub(source_closure.len()),"singleModuleProfile":source_closure.len()==1,
 "originalEntryBinding":{"schema":"asterion.control.typescript-source-binding/1","sourcePath":path,"sourceSha256":raw_digest(source),"entry":symbol,"definitionStartByte":root.a,"definitionEndByte":root.b,"inputProjection":input,"returnProjection":output,"originalDeclaredValueSignature":signature,"programDigest":program_digest,"sourceTokenSites":engine.token_sites},
 "program":program,"programDigest":program_digest,"semantics":host.analyze_program(&program)?,"resolvedSymbols":engine.symbols,"dependencyRoutes":engine.links,"parserAuthority":"native original TypeScript lexical parser, exact relative module/type linkage and structural scalar/record/array type verifier; no compiler or ambient JavaScript executed by this operation","ambientModuleCodeExecuted":false,"repositoryIdentityAuthenticatedByThisOperation":false,"generalRepositoryComprehension":false,"publicationAuthorized":false,"externalEffectsAuthorized":false,"limitations":["closed exact relative named imports and pure finite typed functions","finite JSON-compatible ECMAScript number results only; nonfinite outputs outside native profile","nominal structural records; no prototype identity, dynamic module initialization, package resolution or asynchronous behavior","actual independent host compiler/runtime not established by native import"]}))
}

fn path_ok(path:&str)->bool{
    !path.is_empty() && !path.starts_with('/') && !path.contains('\\')
        && !path.chars().any(char::is_control)
        && path.split('/').all(|p|!p.is_empty()&&p!="."&&p!="..")
}
