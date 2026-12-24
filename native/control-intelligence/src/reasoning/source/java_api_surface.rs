//! General source-only JVM declaration surface, deliberately independent of
//! the pure-value lowering whitelist. A generic class, constructor or
//! instance method can be investigated without claiming runtime dispatch,
//! executable purity, or a compiled signature. Exact source type spellings
//! and erasures are retained for separately authorized host observations.
use super::{Symbol,Token};
use serde_json::{json,Value};
use std::collections::BTreeMap;
fn span(t:&[Token])->Option<Value>{Some(json!([t.first()?.byte,t.last()?.end]))}
fn spelling(t:&[Token])->String{t.iter().map(|x|x.word.as_str()).collect()}
fn angle_end(t:&[Token],start:usize)->Option<usize>{let mut level=0i32;for(i,x)in t.iter().enumerate().skip(start){match x.word.as_str(){"<"=>level+=1,">"=>level-=1,">>"=>level-=2,">>>"=>level-=3,_=>{}}if level==0{return Some(i);}if level<0{return None;}}None}
fn erase(t:&[Token])->Option<String>{let mut out=String::new();let mut i=0;while i<t.len(){if t[i].word=="<"{i=angle_end(t,i)?+1;continue;}out.push_str(&t[i].word);i+=1;}Some(out.replace("...","[]"))}
fn strip_decorations(t:&[Token],mut i:usize,modifiers:&mut Vec<String>)->Option<usize>{
 loop{let Some(token)=t.get(i)else{return Some(i);};if matches!(token.word.as_str(),"public"|"private"|"protected"|"static"|"final"|"synchronized"|"abstract"|"native"|"default"|"strictfp"|"transient"|"volatile"){
  modifiers.push(token.word.clone());i+=1;continue;
 }if token.word=="@"{i+=1;if !t.get(i)?.identifier{return None;}i+=1;while t.get(i).is_some_and(|x|x.word=="."){if !t.get(i+1)?.identifier{return None;}i+=2;}
  if t.get(i).is_some_and(|x|x.word=="("){let mut balance=0i32;while i<t.len(){match t[i].word.as_str(){"("=>balance+=1,")"=>balance-=1,_=>{}}i+=1;if balance==0{break;}}if balance!=0{return None;}}
  continue;
 }return Some(i);}
}
fn parameter(t:&[Token])->Option<Value>{let mut modifiers=vec![];let start=strip_decorations(t,0,&mut modifiers)?;let t0=t.get(start..)?;if t0.len()<2{return None;}
 let mut end=t0.len();while end>=2&&t0[end-2].word=="["&&t0[end-1].word=="]"{end-=2;}
 let name=t0.get(end.checked_sub(1)?)?;if !name.identifier||end<2{return None;}
 let mut written=spelling(&t0[..end-1]);let mut erased=erase(&t0[..end-1])?;
 let tail=spelling(&t0[end..]);written.push_str(&tail);erased.push_str(&tail);if written.is_empty()||erased.is_empty(){return None;}
 Some(json!({"name":name.word,"writtenType":written,"erasedType":erased,"sourceSpan":span(t)?,"modifiers":modifiers,"variadic":written.contains("...")}))
}
fn parameters(t:&[Token])->Option<Vec<Value>>{if t.is_empty(){return Some(vec![]);}let mut rows=vec![];let mut level=0i32;let mut parens=0i32;let mut square=0i32;let mut from=0;
 for(i,x)in t.iter().enumerate(){match x.word.as_str(){"<"=>level+=1,">"=>level-=1,">>"=>level-=2,">>>"=>level-=3,"("=>parens+=1,")"=>parens-=1,"["=>square+=1,"]"=>square-=1,"," if level==0&&parens==0&&square==0=>{rows.push(parameter(&t[from..i])?);from=i+1;},_=>{}}if level<0||parens<0||square<0{return None;}}
 if level!=0||parens!=0||square!=0{return None;}rows.push(parameter(&t[from..])?);Some(rows)
}
pub(super) fn surface(t:&[Token],pairs:&BTreeMap<usize,usize>,s:&Symbol,owner:&str)->Option<Value>{
 if s.kind!="function"||t.get(s.index+1)?.word!="("{return None;}let body=s.body?;let close=*pairs.get(&(s.index+1))?;if close>=body{return None;}
 let mut prefix=s.index;while prefix>0&&!matches!(t[prefix-1].word.as_str(),"{"|"}"|";"){prefix-=1;}
 let head=&t[prefix..s.index];let mut modifiers=vec![];let mut at=strip_decorations(head,0,&mut modifiers)?;let mut generic=String::new();
 if head.get(at).is_some_and(|x|x.word=="<"){let end=angle_end(head,at)?;generic=spelling(&head[at..=end]);at=end+1;}
 let result=head.get(at..)?;let constructor=s.name==owner.rsplit('.').next().unwrap_or(owner)&&result.is_empty();
 if !constructor&&result.is_empty(){return None;}
 let params=parameters(&t[s.index+2..close])?;let suffix=&t[close+1..body];let throws=if suffix.is_empty(){Value::Null}else if suffix.first()?.word=="throws"{json!(spelling(&suffix[1..]))}else{return None;};
 let visibility=if modifiers.iter().any(|m|m=="public"){"public"}else if modifiers.iter().any(|m|m=="protected"){"protected"}else if modifiers.iter().any(|m|m=="private"){"private"}else{"package"};
 Some(json!({"owner":owner,"declarationName":s.name,"constructor":constructor,"visibility":visibility,"static":modifiers.iter().any(|m|m=="static"),"typeParameters":generic,"parameters":params,
 "returnWrittenType":if constructor{Value::Null}else{json!(spelling(result))},"returnErasedType":if constructor{Value::Null}else{json!(erase(result)?)},"throwsWritten":throws,"headerSourceSpan":[t.get(prefix)?.byte,t.get(body)?.byte],"bodySourceSpan":[t.get(body)?.byte,t.get(s.end)?.end],"sourceDeclarationOnly":true,"runtimeBindingEstablished":false,"bodyLowered":false}))
}
