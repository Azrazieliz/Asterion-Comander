//! Source-ground an explicit user completion clause. Closed Boolean structure
//! and typed state evidence, not a per-application phrase/operation table.
use serde_json::{json,Value};use std::collections::{BTreeMap,BTreeSet};
#[derive(Clone,Debug)]struct Tok{word:String,raw:String,l:usize,r:usize,quoted:bool}
fn lex(s:&str)->Result<Vec<Tok>,String>{
 let mut t=vec![];let mut iter=s.char_indices().peekable();
 while let Some((l,c))=iter.next(){if c.is_whitespace(){continue;}
  let mut raw=String::new();let mut end=l+c.len_utf8();let quoted=c=='"'||c=='\'';
  if quoted{let mut done=false;while let Some((i,d))=iter.next(){end=i+d.len_utf8();if d==c{done=true;break;}if d=='\\'{let Some((j,x))=iter.next()else{break};if x!=c&&x!='\\'{return Err("unsupported quoted escape".into())}end=j+x.len_utf8();raw.push(x);}else{raw.push(d)}}if !done{return Err("unclosed quoted literal".into())}}
  else if c.is_alphanumeric()||c=='_'||(c=='-'&&iter.peek().is_some_and(|(_,d)|d.is_ascii_digit())){raw.push(c);while let Some(&(i,d))=iter.peek(){if !d.is_alphanumeric()&&d!='_'{break}iter.next();raw.push(d);end=i+d.len_utf8();}}
  else{raw.push(c);if matches!(c,'<'|'>'|'!'|'=')&&iter.peek().is_some_and(|(_,v)|*v=='='){let(i,d)=iter.next().unwrap();raw.push(d);end=i+1;}}
  t.push(Tok{word:raw.to_lowercase(),raw,l,r:end,quoted});if t.len()>256{return Err("objective too long for bounded state-goal interpretation".into())}
 }Ok(t)
}
fn aliases(name:&str)->BTreeSet<Vec<String>>{
 let mut pieces=vec![];let mut part=String::new();let mut lower=false;
 for c in name.chars(){if !c.is_alphanumeric()||(lower&&c.is_uppercase()){if !part.is_empty(){pieces.push(std::mem::take(&mut part));}if !c.is_alphanumeric(){lower=false;continue;}}
  part.extend(c.to_lowercase());lower=c.is_lowercase();}
 if !part.is_empty(){pieces.push(part);}let mut a=BTreeSet::from([vec![name.to_lowercase()]]);if !pieces.is_empty(){a.insert(pieces);}a
}
fn kind(v:&Value)->&'static str{if v.is_i64(){"integer"}else if v.is_boolean(){"boolean"}else if v.is_string(){"text"}else{"unsupported"}}
fn path(k:&str)->String{format!("/state/{}",k.replace("~","~0").replace("/","~1"))}
fn cmp(k:&str,op:&str,v:&Value)->Value{json!({"op":"compare","operator":op,"args":[{"op":"input","path":path(k)},{"op":"const","value":v}]})}
struct Parser<'a>{s:&'a[Tok],at:usize,fields:&'a BTreeMap<String,(&'static str,BTreeSet<String>)>,grounded:Vec<Value>,depth:usize}
impl Parser<'_>{
 fn take(&mut self,pattern:&[&str])->bool{if self.s.get(self.at..self.at+pattern.len()).is_some_and(|v|v.iter().zip(pattern).all(|(a,b)|!a.quoted&&a.word==*b)){self.at+=pattern.len();true}else{false}}
 fn or(&mut self)->Result<Value,String>{let mut a=vec![self.and()?];while self.take(&["or"]){a.push(self.and()?)}Ok(if a.len()==1{a.pop().unwrap()}else{json!({"op":"or","items":a})})}
 fn and(&mut self)->Result<Value,String>{let mut a=vec![self.unary()?];while self.take(&["and"]){a.push(self.unary()?)}Ok(if a.len()==1{a.pop().unwrap()}else{json!({"op":"and","items":a})})}
 fn unary(&mut self)->Result<Value,String>{self.depth+=1;if self.depth>12{return Err("goal grouping exceeds supported depth".into());}
  let out=if self.take(&["not"]){let v=self.unary()?;json!({"op":"not","value":v})}else if self.take(&["("]){let v=self.or()?;if !self.take(&[")"]){return Err("unclosed logical group".into())}v}else{self.predicate()?};self.depth-=1;Ok(out)}
 fn predicate(&mut self)->Result<Value,String>{
  self.take(&["the"]);let start=self.at;let Some(first)=self.s.get(start)else{return Err("missing state goal".into())};
  let mut matches=vec![];for(k,_)in self.fields{for alias in aliases(k){if self.s.get(start..start+alias.len()).is_some_and(|rows|rows.iter().zip(&alias).all(|(t,w)|!t.quoted&&t.word==*w)){matches.push((alias.len(),k.clone()));}}}
  matches.sort();let span=|a:&Tok,b:&Tok|json!({"startByte":a.l,"endByte":b.r});
  let Some((size,_))=matches.last()else{
   // A lone observed discrete value can name a state if and only if a
   // single field and a single exact spelling explain it.
   let meaning=self.fields.iter().filter(|(_, (k,_))|*k=="text").flat_map(|(name,(_,vals))|vals.iter().filter(|v|if first.quoted{*v==&first.raw}else{v.to_lowercase()==first.word}).map(move|v|(name.clone(),v.clone()))).collect::<Vec<_>>();
   let[(k,val)]=meaning.as_slice()else{return Err(format!("'{}' does not uniquely identify an observed state property or category",first.raw))};
   self.at+=1;self.grounded.push(json!({"field":k,"basis":"unique exact observed categorical value","value":val,"sourceSpan":span(first,first)}));return Ok(cmp(k,"eq",&json!(val)));
  };
  let best=matches.iter().filter(|(l,_)|l==size).map(|(_,n)|n).collect::<BTreeSet<_>>();if best.len()!=1{return Err("ambiguous original state property".into());}
  let name=(*best.into_iter().next().unwrap()).clone();self.at+=*size;let(ty,known)=&self.fields[&name];
  let is=self.take(&["is"]);let op=if self.take(&["at","least"])||self.take(&[">="])||self.take(&["no","less","than"]){"ge"}
   else if self.take(&["at","most"])||self.take(&["<="])||self.take(&["no","more","than"]){"le"}
   else if self.take(&["greater","than"])||self.take(&["above"])||self.take(&["exceeds"])||self.take(&[">"]){"gt"}
   else if self.take(&["less","than"])||self.take(&["below"])||self.take(&["<"]){"lt"}
   else if self.take(&["not","equal","to"])||self.take(&["differs","from"])||self.take(&["!="])||(is&&self.take(&["not"])){"ne"}
   else if self.take(&["equal","to"])||self.take(&["equals"])||self.take(&["becomes"])||self.take(&["=="])||self.take(&["="])||is{"eq"}
   else if *ty=="boolean"{self.grounded.push(json!({"field":name,"basis":"named Boolean state","value":true,"sourceSpan":span(first,&self.s[self.at-1])}));return Ok(cmp(&name,"eq",&json!(true)));}
   else{return Err(format!("comparison for '{name}' is not explicit"))};
  if !matches!(op,"eq"|"ne")&&*ty!="integer"{return Err("ordered comparison requires an observed integer state".into())}
  let t=self.s.get(self.at).ok_or("missing value for named state property")?;let value=match *ty{
   "integer"=>{if t.quoted{return Err("quoted value is not an integer".into())}json!(t.raw.parse::<i64>().map_err(|_|format!("expected integer for '{name}'"))?)},
   "boolean"=>match t.word.as_str(){"true" if !t.quoted=>json!(true),"false" if !t.quoted=>json!(false),_=>return Err(format!("expected Boolean for '{name}'"))},
   "text"=>{if t.quoted{json!(t.raw)}else{let found=known.iter().filter(|v|v.to_lowercase()==t.word).collect::<Vec<_>>();let [v]=found.as_slice()else{return Err("non-observed or ambiguous text value requires explicit quotation".into())};json!(v)}},
   _=>return Err(format!("unsupported original field shape '{name}'"))
  };self.at+=1;self.grounded.push(json!({"field":name,"operator":op,"value":value,"typeFromObservedState":ty,"sourceSpan":span(first,t)}));Ok(cmp(&name,op,&value))
 }
}
pub(super) fn bind(objective:&str,states:&[&Value])->Result<(Value,Value),String>{
 let tokens=lex(objective)?;let mut marks=vec![];for(i,t)in tokens.iter().enumerate(){if t.quoted{continue}
  if matches!(t.word.as_str(),"when"|"once"|"until"){marks.push(i+1)}else if t.word=="goal"&&tokens.get(i+1).is_some_and(|v|!v.quoted&&matches!(v.word.as_str(),":"|"is")){marks.push(i+2)}}
 let [start]=marks.as_slice()else{return Err("one explicit completion clause is needed; no goal was guessed".into())};let mut end=tokens.len();if end>*start&&!tokens[end-1].quoted&&matches!(tokens[end-1].word.as_str(),"."|"!"){end-=1}
 let tail=tokens.get(*start..end).filter(|v|!v.is_empty()).ok_or("empty completion clause")?;
 let first=states.first().and_then(|v|v.as_object()).ok_or("observed state shape required")?;let mut fields=BTreeMap::new();
 for(k,v)in first{let ty=kind(v);if ty=="unsupported"||!states.iter().all(|s|s.get(k).is_some_and(|v|kind(v)==ty)){continue}let values=states.iter().filter_map(|s|s[k].as_str().map(str::to_owned)).collect::<BTreeSet<_>>();fields.insert(k.clone(),(ty,values));}
 let mut p=Parser{s:tail,at:0,depth:0,fields:&fields,grounded:vec![]};let ast=p.or()?;if p.at!=tail.len(){return Err(format!("unresolved condition near '{}'; no partial goal accepted",tail[p.at].raw))}
 let info=json!({"kind":"original-objective-state-goal","exactOriginalText":objective,"clauseStartByte":tail[0].l,"clauseEndByte":tail.last().unwrap().r,"groundedPredicates":p.grounded,"allClauseTokensConsumed":true,"sourceTypedStateEvidenceUsed":true,"unrestrictedNaturalLanguageUnderstandingClaimed":false});Ok((ast,info))
}
