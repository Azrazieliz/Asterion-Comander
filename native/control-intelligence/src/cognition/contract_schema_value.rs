//! Exact source-declared JSON value validation. Every predicate is either
//! established, refuted or unresolved; partial schema interpretation never
//! becomes compatibility evidence. No external $ref or host execution.
use num_bigint::BigInt;
use num_rational::BigRational;
use num_traits::{Zero,One};
use serde_json::Value;
use std::{collections::BTreeSet,sync::atomic::{AtomicBool,Ordering}};
#[path="contract_schema_pattern.rs"]mod pattern;
type R<T>=Result<T,String>;
#[derive(Clone,Copy,PartialEq,Eq)]enum Verdict{Yes,No,Unknown}
impl Verdict{
 fn and(self,r:Self)->Self{if self==Self::No||r==Self::No{Self::No}else if self==Self::Unknown||r==Self::Unknown{Self::Unknown}else{Self::Yes}}
 fn not(self)->Self{match self{Self::Yes=>Self::No,Self::No=>Self::Yes,Self::Unknown=>Self::Unknown}}
 fn from(v:bool)->Self{if v{Self::Yes}else{Self::No}}
 fn from_option(v:Option<bool>)->Self{v.map(Self::from).unwrap_or(Self::Unknown)}
 fn value(self)->Option<bool>{match self{Self::Yes=>Some(true),Self::No=>Some(false),Self::Unknown=>None}}
}
fn charge(work:&mut u64,n:u64)->bool{if *work<n{return false;}*work-=n;true}
fn stopped(c:&AtomicBool)->R<()>{if c.load(Ordering::Acquire){Err("E_CANCELLED: native source-declared value validation".into())}else{Ok(())}}
fn decimal(v:&Value,work:&mut u64)->Option<BigRational>{
 let raw=v.as_number()?.to_string();let (mantissa,exponent)=if let Some((a,b))=raw.split_once(['e','E']){(a,b.parse::<i64>().ok()?)}else{(raw.as_str(),0)};
 let negative=mantissa.starts_with('-');let mantissa=mantissa.trim_start_matches('-');let (a,b)=mantissa.split_once('.').unwrap_or((mantissa,""));
 let digits=format!("{a}{b}");let power=exponent.checked_sub(i64::try_from(b.len()).ok()?)?;let magnitude=power.unsigned_abs();
 if !charge(work,(digits.len()as u64).saturating_add(magnitude.saturating_mul(2)).saturating_add(32))||magnitude>u32::MAX as u64{return None;}
 let mut n=BigInt::parse_bytes(digits.as_bytes(),10)?;if negative{n=-n;}let ten=BigInt::from(10u8).pow(magnitude as u32);
 Some(if power>=0{BigRational::from_integer(n*ten)}else{BigRational::new(n,ten)})
}
fn equal(a:&Value,b:&Value,work:&mut u64)->Verdict{
 let mut stack=vec![(a,b)];let mut r=Verdict::Yes;
 while let Some((a,b))=stack.pop(){if !charge(work,1){return r.and(Verdict::Unknown);}
 match(a,b){
  (Value::Number(_),Value::Number(_))=>r=r.and(Verdict::from_option(decimal(a,work).zip(decimal(b,work)).map(|(x,y)|x==y))),
  (Value::Array(a),Value::Array(b))=>{if a.len()!=b.len(){return Verdict::No;}stack.extend(a.iter().zip(b));},
  (Value::Object(a),Value::Object(b))=>{if a.len()!=b.len()||a.keys().any(|k|!b.contains_key(k)){return Verdict::No;}for(k,v)in a{stack.push((v,&b[k]));}},
  _=>if a!=b{return Verdict::No}
 }if r==Verdict::No{return r;}
 }r
}
fn count_range(value:usize,s:&Value,min:&str,max:&str)->Verdict{let mut out=Verdict::Yes;for(k,lower)in [(min,true),(max,false)]{if let Some(v)=s.get(k){out=out.and(Verdict::from_option(v.as_u64().map(|n|if lower{value as u64>=n}else{value as u64<=n})));}}out}
fn type_check(v:&Value,kind:&str,work:&mut u64)->Verdict{match kind{
 "string"=>Verdict::from(v.is_string()),"object"=>Verdict::from(v.is_object()),"array"=>Verdict::from(v.is_array()),"boolean"=>Verdict::from(v.is_boolean()),"null"=>Verdict::from(v.is_null()),"number"=>Verdict::from(v.is_number()),"integer"=>if !v.is_number(){Verdict::No}else{Verdict::from_option(decimal(v,work).map(|r|r.denom().is_one()))},_=>Verdict::Unknown}}
fn alternatives(rows:&[Verdict],exact:bool)->Verdict{let yes=rows.iter().filter(|v|**v==Verdict::Yes).count();let unknown=rows.iter().filter(|v|**v==Verdict::Unknown).count();if exact{if yes>1||yes+unknown==0{Verdict::No}else if yes==1&&unknown==0{Verdict::Yes}else{Verdict::Unknown}}else if yes>0{Verdict::Yes}else if unknown>0{Verdict::Unknown}else{Verdict::No}}
fn date(v:&str)->Verdict{let p=v.as_bytes();if p.len()!=10||p[4]!=b'-'||p[7]!=b'-'||p.iter().enumerate().any(|(i,b)|!matches!(i,4|7)&&!b.is_ascii_digit()){return Verdict::No;}let y=v[..4].parse::<u64>().unwrap_or(0);let m=v[5..7].parse::<usize>().unwrap_or(0);let d=v[8..].parse::<u64>().unwrap_or(0);let mut days=[31,28,31,30,31,30,31,31,30,31,30,31];if y%4==0&&(y%100!=0||y%400==0){days[1]=29;}Verdict::from((1..=12).contains(&m)&&d>0&&d<=days.get(m.saturating_sub(1)).copied().unwrap_or(0))}
fn time(v:&str)->Verdict{
 if !v.is_ascii(){return Verdict::No;}let p=v.as_bytes();if p.len()<9||p[2]!=b':'||p[5]!=b':'||![0,1,3,4,6,7].iter().all(|i|p[*i].is_ascii_digit()){return Verdict::No;}
 let h=v[..2].parse::<u8>().unwrap_or(255);let m=v[3..5].parse::<u8>().unwrap_or(255);let s=v[6..8].parse::<u8>().unwrap_or(255);if h>23||m>59||s>60{return Verdict::No;}
 let mut i=8;if p[i]==b'.'{i+=1;let start=i;while i<p.len()&&p[i].is_ascii_digit(){i+=1;}if i==start{return Verdict::No;}}
 let zone=&v[i..];let valid=if zone.eq_ignore_ascii_case("z"){true}else{let b=zone.as_bytes();b.len()==6&&matches!(b[0],b'+'|b'-')&&b[3]==b':'&&b[1..3].iter().chain(&b[4..]).all(|x|x.is_ascii_digit())&&zone[1..3].parse::<u8>().is_ok_and(|n|n<24)&&zone[4..].parse::<u8>().is_ok_and(|n|n<60)};
 if !valid{Verdict::No}else if s==60{Verdict::Unknown}else{Verdict::Yes}
}
fn hostname(v:&str)->Verdict{if !v.is_ascii(){return Verdict::Unknown;}let v=v.strip_suffix('.').unwrap_or(v);Verdict::from(!v.is_empty()&&v.len()<=253&&v.split('.').all(|label|!label.is_empty()&&label.len()<=63&&!label.starts_with('-')&&!label.ends_with('-')&&label.bytes().all(|b|b.is_ascii_alphanumeric()||b==b'-')))}
fn uri(v:&str,absolute:bool)->Verdict{
 if !v.is_ascii(){return Verdict::Unknown;}let bytes=v.as_bytes();let mut i=0;while i<bytes.len(){let b=bytes[i];if b==b'%' {if i+2>=bytes.len()||!bytes[i+1].is_ascii_hexdigit()||!bytes[i+2].is_ascii_hexdigit(){return Verdict::No;}i+=3;continue;}if !(b.is_ascii_alphanumeric()||b"-._~:/?#[]@!$&'()*+,;=".contains(&b)){return Verdict::No;}i+=1;}
 let scalar_scheme=v.find(':').filter(|&i|!v[..i].contains(['/','?','#']));if absolute&&scalar_scheme.is_none(){return Verdict::No;}if let Some(i)=scalar_scheme{let scheme=&v[..i];if scheme.is_empty()||!scheme.as_bytes()[0].is_ascii_alphabetic()||!scheme.bytes().all(|b|b.is_ascii_alphanumeric()||matches!(b,b'+'|b'-'|b'.')){return Verdict::No;}}
 // Bracketed hosts, escaping, and relative syntax are still source
 // strings. This validator has no transport or origin authority.
 let rest=scalar_scheme.map_or(v,|i|&v[i+1..]);if let Some(authority)=rest.strip_prefix("//").map(|r|r.split(['/','?','#']).next().unwrap_or("")){let host=authority.rsplit('@').next().unwrap_or("");if host.starts_with('['){let Some(end)=host.find(']')else{return Verdict::No;};if host[1..end].parse::<std::net::Ipv6Addr>().is_err(){return Verdict::Unknown;}let port=&host[end+1..];if !port.is_empty()&&(!port.starts_with(':')||!port[1..].bytes().all(|b|b.is_ascii_digit())){return Verdict::No;}}else if host.contains(['[',']'])||host.matches(':').count()>1{return Verdict::No;}}
 if v.matches('#').count()>1{Verdict::No}else{Verdict::Yes}
}
fn format(v:&str,name:&str)->Verdict{match name{
 "uuid"=>Verdict::from(v.len()==36&&v.bytes().enumerate().all(|(i,b)|if matches!(i,8|13|18|23){b==b'-'}else{b.is_ascii_hexdigit()})),
 "ipv4"=>Verdict::from(v.parse::<std::net::Ipv4Addr>().is_ok()),"ipv6"=>Verdict::from(v.parse::<std::net::Ipv6Addr>().is_ok()),
 "date"=>date(v),"time"=>time(v),"date-time"=>if let Some((a,b))=v.split_once(['T','t']){date(a).and(time(b))}else{Verdict::No},
 "hostname"=>hostname(v),"uri"=>uri(v,true),"uri-reference"=>uri(v,false),
 "email"=>{if !v.is_ascii()||v.contains(['"','(',')','[',']']){return Verdict::Unknown;}let Some((local,domain))=v.rsplit_once('@')else{return Verdict::No;};if local.is_empty()||local.len()>64||local.starts_with('.')||local.ends_with('.')||local.contains("..")||!local.bytes().all(|b|b.is_ascii_alphanumeric()||b"!#$%&'*+-/=?^_`{|}~.".contains(&b)){Verdict::No}else{hostname(domain)}},
 // Unknown formats can have implementation-specific assertion vocabularies.
 _=>Verdict::Unknown}}
#[derive(Clone,Copy)]enum Group{All(usize),Any(usize),One(usize),Not,Conditional,Contains(usize,u64,Option<u64>)}
enum Task<'a>{Enter(&'a Value,&'a Value),Constant(Verdict),Finish((usize,usize),Verdict,Vec<Group>)}
fn finish(g:Group,rows:&[Verdict])->Verdict{match g{
 Group::All(_)=>rows.iter().fold(Verdict::Yes,|a,b|a.and(*b)),Group::Any(_)=>alternatives(rows,false),Group::One(_)=>alternatives(rows,true),Group::Not=>rows[0].not(),
 Group::Conditional=>match rows[0]{Verdict::Yes=>rows[1],Verdict::No=>rows[2],Verdict::Unknown=>if rows[1]==rows[2]{rows[1]}else{Verdict::Unknown}},
 Group::Contains(_,min,max)=>{let yes=rows.iter().filter(|r|**r==Verdict::Yes).count()as u64;let unknown=rows.iter().filter(|r|**r==Verdict::Unknown).count()as u64;if yes+unknown<min||max.is_some_and(|m|yes>m){Verdict::No}else if yes>=min&&max.is_none_or(|m|yes+unknown<=m){Verdict::Yes}else{Verdict::Unknown}}
}}
fn size(g:Group)->usize{match g{Group::All(n)|Group::Any(n)|Group::One(n)|Group::Contains(n,..)=>n,Group::Not=>1,Group::Conditional=>3}}
/// Validate a source value against the exact original schema graph. The
/// iterative evaluation agenda permits recursive source-local schemas for
/// finite nested actual values, but recognizes a same-schema/same-value
/// cycle as unresolved rather than recursing forever.
pub(super) fn validate(doc:&Value,schema:&Value,value:&Value,work:&mut u64,c:&AtomicBool)->R<Option<bool>>{
 let mut tasks=vec![Task::Enter(value,schema)];let mut values=Vec::<Verdict>::new();let mut active=BTreeSet::<(usize,usize)>::new();
 while let Some(task)=tasks.pop(){stopped(c)?;if !charge(work,1){return Ok(None);}
 match task{
  Task::Constant(v)=>values.push(v),
  Task::Finish(pair,mut r,groups)=>{let count=groups.iter().map(|g|size(*g)).sum::<usize>();if values.len()<count{return Err("E_INTEGRITY: native source schema evaluation agenda".into());}let rows=values.split_off(values.len()-count);let mut at=0;for g in groups{let n=size(g);r=r.and(finish(g,&rows[at..at+n]));at+=n;}active.remove(&pair);values.push(r);},
  Task::Enter(v,s)=>{
   if let Some(b)=s.as_bool(){values.push(Verdict::from(b));continue;}
   let Some(obj)=s.as_object()else{values.push(Verdict::Unknown);continue;};
   let pair=(v as *const Value as usize,s as *const Value as usize);if !active.insert(pair){values.push(Verdict::Unknown);continue;}
   let mut r=if s.get("$id").is_some()&&!std::ptr::eq(doc,s){Verdict::Unknown}else{Verdict::Yes};let mut groups=Vec::new();let mut children=Vec::<Task>::new();let mut all=Vec::<Task>::new();
   if let Some(t)=s.get("type"){let types=if let Some(t)=t.as_str(){vec![type_check(v,t,work)]}else if let Some(rows)=t.as_array(){rows.iter().map(|t|t.as_str().map(|t|type_check(v,t,work)).unwrap_or(Verdict::Unknown)).collect()}else{vec![Verdict::Unknown]};r=r.and(if v.is_null()&&s["nullable"]==true{Verdict::Yes}else{alternatives(&types,false)});}
   if let Some(expected)=s.get("const"){r=r.and(equal(v,expected,work));}
   if let Some(e)=s.get("enum"){r=r.and(e.as_array().map(|rows|alternatives(&rows.iter().map(|a|equal(v,a,work)).collect::<Vec<_>>(),false)).unwrap_or(Verdict::Unknown));}
   if let Some(reference)=s.get("$ref"){if let Some(p)=reference.as_str().and_then(|r|r.strip_prefix('#')){if p.is_empty(){all.push(Task::Enter(v,doc));}else if p.starts_with('/'){if let Some(target)=doc.pointer(p){all.push(Task::Enter(v,target));}else{r=r.and(Verdict::Unknown);}}else{r=r.and(Verdict::Unknown);}}else{r=r.and(Verdict::Unknown);}}
   if let Some(n)=decimal(v,work){if let Some(kind)=s["format"].as_str(){r=r.and(match kind{"int32"=>Verdict::from(n.denom().is_one()&&n>=BigRational::from_integer(i32::MIN.into())&&n<=BigRational::from_integer(i32::MAX.into())),"int64"=>Verdict::from(n.denom().is_one()&&n>=BigRational::from_integer(i64::MIN.into())&&n<=BigRational::from_integer(i64::MAX.into())),"float"=>Verdict::from(v.as_f64().is_some_and(|x|(x as f32).is_finite())),"double"=>Verdict::from(v.as_f64().is_some_and(f64::is_finite)),_=>Verdict::Unknown});}for(k,relation)in [("minimum",0),("maximum",1),("exclusiveMinimum",2),("exclusiveMaximum",3),("multipleOf",4)]{if let Some(bound)=s.get(k){let exact=if let Some(b)=bound.as_bool(){if relation==2||relation==3{if !b{Verdict::Yes}else{Verdict::from_option(decimal(&s[if relation==2{"minimum"}else{"maximum"}],work).map(|x|if relation==2{n>x}else{n<x}))}}else{Verdict::Unknown}}else{Verdict::from_option(decimal(bound,work).map(|x|match relation{0=>n>=x,1=>n<=x,2=>n>x,3=>n<x,_=>x>BigRational::zero()&&(&n/&x).denom().is_one()}))};r=r.and(exact);}}}else if v.is_number()&&["minimum","maximum","exclusiveMinimum","exclusiveMaximum","multipleOf"].iter().any(|k|s.get(*k).is_some()){r=r.and(Verdict::Unknown);}
   if let Some(text)=v.as_str(){r=r.and(count_range(text.chars().count(),s,"minLength","maxLength"));if let Some(p)=s.get("pattern"){r=r.and(Verdict::from_option(p.as_str().and_then(|p|pattern::matches(p,text,work))));}if let Some(f)=s.get("format"){r=r.and(f.as_str().map(|f|format(text,f)).unwrap_or(Verdict::Unknown));}}
   if let Some(a)=v.as_array(){
    r=r.and(count_range(a.len(),s,"minItems","maxItems"));
    if s["uniqueItems"]==true{'pairs:for i in 0..a.len(){for j in 0..i{if *work==0{return Ok(None);}let same=equal(&a[i],&a[j],work);if same==Verdict::Yes{r=Verdict::No;break 'pairs;}if same==Verdict::Unknown{r=r.and(Verdict::Unknown);}}}}
    let prefix=s["prefixItems"].as_array();let tuple=s["items"].as_array();if prefix.is_some()&&tuple.is_some(){r=r.and(Verdict::Unknown);}
    let heads=prefix.or(tuple);for(i,x)in a.iter().enumerate(){if !charge(work,1){return Ok(None);}let declared=if let Some(head)=heads{head.get(i).or_else(||if prefix.is_some(){s.get("items")}else{s.get("additionalItems")})}else{s.get("items")};if let Some(item)=declared{all.push(Task::Enter(x,item));}}
    if let Some(contains)=s.get("contains"){let min=s["minContains"].as_u64().unwrap_or(1);let max=s["maxContains"].as_u64();groups.push(Group::Contains(a.len(),min,max));for x in a{children.push(Task::Enter(x,contains));}}
   }
   if let Some(m)=v.as_object(){
    r=r.and(count_range(m.len(),s,"minProperties","maxProperties"));
    if let Some(required)=s.get("required"){if let Some(names)=required.as_array(){for name in names{r=r.and(Verdict::from_option(name.as_str().map(|k|m.contains_key(k))));}}else{r=r.and(Verdict::Unknown);}}
    for(k,x)in m{if !charge(work,1){return Ok(None);}let mut matched=false;let mut uncertain=false;
     if let Some(p)=s["properties"].get(k){matched=true;all.push(Task::Enter(x,p));}
     if let Some(patterns)=s["patternProperties"].as_object(){for(p,declared)in patterns{match pattern::matches(p,k,work){Some(true)=>{matched=true;all.push(Task::Enter(x,declared));},Some(false)=>{},None=>uncertain=true}}}
     if uncertain{r=r.and(Verdict::Unknown);}if !matched&&!uncertain{if let Some(p)=s.get("additionalProperties"){all.push(Task::Enter(x,p));}}
     // Property name schemas apply to an independently allocated name
     // scalar. Preserve exact supported string checks and unresolved nested
     // property-name schemas rather than fabricating a borrowed JSON node.
     if let Some(p)=s.get("propertyNames"){if let Some(b)=p.as_bool(){r=r.and(Verdict::from(b));continue;}if let Some(pat)=p["pattern"].as_str(){r=r.and(Verdict::from_option(pattern::matches(pat,k,work)));}r=r.and(count_range(k.chars().count(),p,"minLength","maxLength"));if p.as_object().is_none_or(|o|o.keys().any(|k|!matches!(k.as_str(),"type"|"pattern"|"minLength"|"maxLength"|"title"|"description"))){r=r.and(Verdict::Unknown);}if p.get("type").is_some()&&p["type"]!="string"{r=r.and(Verdict::Unknown);}}
    }
    for field in ["dependentRequired","dependencies"]{if let Some(deps)=s[field].as_object(){for(k,dep)in deps{if !m.contains_key(k){continue;}if let Some(names)=dep.as_array(){for n in names{r=r.and(Verdict::from_option(n.as_str().map(|n|m.contains_key(n))));}}else if field=="dependencies"{all.push(Task::Enter(v,dep));}else{r=r.and(Verdict::Unknown);}}}}
    if let Some(deps)=s["dependentSchemas"].as_object(){for(k,dep)in deps{if m.contains_key(k){all.push(Task::Enter(v,dep));}}}
   }
   for key in ["allOf","anyOf","oneOf"]{if let Some(branches)=s.get(key){if let Some(rows)=branches.as_array().filter(|v|!v.is_empty()){groups.push(match key{"allOf"=>Group::All(rows.len()),"anyOf"=>Group::Any(rows.len()),_=>Group::One(rows.len())});for sub in rows{children.push(Task::Enter(v,sub));}}else{r=r.and(Verdict::Unknown);}}}
   if let Some(sub)=s.get("not"){groups.push(Group::Not);children.push(Task::Enter(v,sub));}
   if let Some(condition)=s.get("if"){groups.push(Group::Conditional);children.push(Task::Enter(v,condition));for branch in ["then","else"]{children.push(s.get(branch).map(|v2|Task::Enter(v,v2)).unwrap_or(Task::Constant(Verdict::Yes)));}}
   // Unknown assertion vocabularies must remain explicitly unresolved.
   for key in obj.keys(){if !matches!(key.as_str(),"$schema"|"$id"|"$defs"|"definitions"|"$anchor"|"$ref"|"$comment"|"title"|"description"|"default"|"examples"|"example"|"deprecated"|"readOnly"|"writeOnly"|"nullable"|"type"|"const"|"enum"|"minimum"|"maximum"|"exclusiveMinimum"|"exclusiveMaximum"|"multipleOf"|"minLength"|"maxLength"|"pattern"|"format"|"items"|"additionalItems"|"prefixItems"|"minItems"|"maxItems"|"uniqueItems"|"contains"|"minContains"|"maxContains"|"properties"|"additionalProperties"|"patternProperties"|"minProperties"|"maxProperties"|"required"|"propertyNames"|"dependentRequired"|"dependentSchemas"|"dependencies"|"allOf"|"anyOf"|"oneOf"|"not"|"if"|"then"|"else"){if !key.starts_with("x-"){r=r.and(Verdict::Unknown);}}}
   if !all.is_empty(){groups.push(Group::All(all.len()));children.extend(all);}
   if !charge(work,children.len()as u64){return Ok(None);}
   tasks.push(Task::Finish(pair,r,groups));tasks.extend(children.into_iter().rev());
  }
 }}
 if values.len()!=1{return Err("E_INTEGRITY: original native schema result extent".into());}Ok(values[0].value())
}
