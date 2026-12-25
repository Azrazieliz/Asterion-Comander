//! A source narrative is inert evidence, not an executable specification.
use serde_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet};
use std::sync::atomic::{AtomicBool,Ordering};
fn participant(s:&str)->Option<(String,String)>{
 let s=s.trim().trim_matches('"').trim();let s=if s.get(..4).is_some_and(|p|p.eq_ignore_ascii_case("the ")){s[4..].trim()}else{s};
 if s.is_empty()||s.len()>90||s.split_whitespace().count()>5||!s.chars().all(|c|c.is_alphanumeric()||matches!(c,' '|'-'|'’'|'\''|'&')){return None;}
 let k=s.to_lowercase();if k.split_whitespace().any(|w|w.ends_with("ly")&&w.len()>6||matches!(w,"and"|"or"|"if"|"not"|"never"|"in"|"on"|"at"|"after"|"before"|"when"|"while"|"from"|"to"|"with"|"then"|"by"|"does"|"do"|"is"|"was"|"has"|"it"|"they"|"he"|"she"|"them"|"him"|"her"|"someone"|"something"|"that"|"this"|"there"|"therefore"|"could"|"may"|"might"|"must"|"will"|"would"|"we"|"you"|"i"|"also"|"perhaps"|"probably")){return None;}
 Some((k,s.to_owned()))
}
#[derive(Clone)]struct Transfer{from:(String,String),to:(String,String),payload:String,word:String,negative:bool}
fn transfer(text:&str)->Option<Transfer>{
 let lower=text.to_ascii_lowercase();let split=|s:&str,needle:&str|s.to_ascii_lowercase().find(needle);
 for marker in [" is sent to "," was sent to "," is delivered to "," was delivered to "," is forwarded to "," was forwarded to "]{
  if let Some(i)=lower.find(marker){let rest=&text[i+marker.len()..];let j=split(rest," by ")?;
   return Some(Transfer{from:participant(&rest[j+4..])?,to:participant(&rest[..j])?,payload:text[..i].trim().into(),word:marker.trim().into(),negative:false});}
 }
 let verbs=[("send","sends","sent",true),("give","gives","gave",true),("forward","forwards","forwarded",true),("pass","passes","passed",true),("hand","hands","handed",true),("deliver","delivers","delivered",true),("return","returns","returned",true),("transfer","transfers","transferred",true),("submit","submits","submitted",true),("receive","receives","received",false),("obtain","obtains","obtained",false),("collect","collects","collected",false),("request","requests","requested",false)];
 for(base,present,past,forward)in verbs{
  for (m,neg)in [(format!(" does not {base} "),true),(format!(" did not {base} "),true),(format!(" never {present} "),true),(format!(" {present} "),false),(format!(" {past} "),false),(format!(" {base} "),false)]{
   let Some(i)=lower.find(&m)else{continue};let who=participant(&text[..i])?;let tail=&text[i+m.len()..];let prep=if forward{" to "}else{" from "};let j=split(tail,prep)?;
   let object=tail[..j].trim();if object.is_empty()||object.len()>190||object.contains(',')||object.to_ascii_lowercase().contains(" and then "){return None;}let other=participant(&tail[j+prep.len()..])?;
   let route_out=forward||base=="request";let (from,to)=if route_out{(who,other)}else{(other,who)};
   return Some(Transfer{from,to,payload:object.into(),word:if neg{format!("not {base}")}else{base.into()},negative:neg});
  }
 }None
}
fn trimmed_span(raw:&str,l:usize,r:usize)->Option<(usize,usize)>{let s=&raw[l..r];let a=l+s.len()-s.trim_start().len();let b=l+s.trim_end().len();(a<b).then_some((a,b))}
struct Clause<'a>{lo:usize,hi:usize,body:&'a str,guard:Option<String>,alternative:bool,group:Option<usize>,alone:bool}
fn fragments(raw:&str)->Result<Vec<Clause<'_>>,String>{
 let mut spans=vec![];let mut pos=0;let mut quote=false;
 for (i,c) in raw.char_indices(){if c=='"'{quote=!quote;}if !quote&&matches!(c,'.'|';'|'?'|'!'|'\n'){let end=if c=='\n'{i}else{i+c.len_utf8()};if let Some(sp)=trimmed_span(raw,pos,end){spans.push(sp);}pos=i+c.len_utf8();}}
 if let Some(sp)=trimmed_span(raw,pos,raw.len()){spans.push(sp);}
 if quote||spans.len()<2||spans.len()>72{return Err("E_INPUT: visual narrative requires 2–72 complete source clauses without unmatched quotes".into());}
 let mut out=vec![];let mut active:Option<(usize,String)>=None;
 for (i,(lo,hi))in spans.into_iter().enumerate(){let orig=&raw[lo..hi];let mut text=orig.trim_end_matches(['.',';','!','?']).trim();let low=text.to_ascii_lowercase();let mut guard=None;let mut alternative=false;let mut group=None;let mut alone=orig.ends_with('?')||orig.ends_with('!');
  if low.starts_with("if ")||low.starts_with("when ")||low.starts_with("unless "){if let Some(j)=text.find(','){let g=text[..j].trim();if g.len()>180{alone=true;}else{guard=Some(g.into());group=Some(i);active=Some((i,g.into()));text=text[j+1..].trim();}}else{alone=true;active=None;}}
  else if low.starts_with("otherwise, ")||low.starts_with("else, "){if let Some((id,g))=active.take(){group=Some(id);guard=Some(g);alternative=true;text=text[text.find(',').unwrap()+1..].trim();}else{alone=true;}}
  else{active=None;if low.starts_with("then, "){text=text[6..].trim();}else if low.starts_with("then "){text=text[5..].trim();}else if low.starts_with("meanwhile, "){text=text[11..].trim();}}
  out.push(Clause{lo,hi,body:text,guard,alternative,group,alone});
 }Ok(out)
}
pub(super) fn project(source:&Value,cancel:&AtomicBool)->Result<Value,String>{
 let raw=source["prose"].as_str().ok_or("E_INPUT: original narrative missing")?;let parts=fragments(raw)?;if raw.len()>16_384{return Err("E_INPUT: bounded narrative required".into());}
 let mut actors=BTreeMap::new();let mut found=vec![];for c in &parts{if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: narrative extraction".into());}let t=if c.alone{None}else{transfer(c.body)};if let Some(v)=&t{actors.entry(v.from.0.clone()).or_insert_with(||v.from.1.clone());actors.entry(v.to.0.clone()).or_insert_with(||v.to.1.clone());}found.push(t);}
 if actors.len()<2||actors.len()>18{return Err("E_INPUT: no bounded, explicitly identified multi-participant transfers in this description".into());}
 let mut names=actors.keys().collect::<Vec<_>>();names.sort_by_key(|s|std::cmp::Reverse(s.len()));let mut events=vec![];let mut unknown=vec![];let mut qualified_groups=BTreeSet::new();
 for(i,(c,t))in parts.iter().zip(found).enumerate(){
  let mut event=if let Some(v)=t {json!({"kind":if v.word=="not request"{"negated-request"}else if v.negative{"negated"}else if v.word=="request"{"request"}else{"transfer"},"from":v.from.0,"to":v.to.0,"label":v.payload,"predicate":v.word})}
   else{let low=c.body.to_lowercase();let single=(!c.alone).then(||names.iter().filter_map(|k|{let a=actors.get(*k)?;let mut sp=low.find(' ')?;if low.starts_with("the "){sp+=1;}else{sp=0;}let rest=&low[sp..];let content=rest.strip_prefix(k.as_str())?.strip_prefix(' ')?;
       if content.is_empty()||content.len()>200||!content.chars().next()?.is_alphabetic()||content.split_whitespace().any(|w|matches!(w,"to"|"from"|"by"|"and"|"or"|"might"|"may"|"will"|"would"|"must"|"could"|"cannot"|"not"|"never"|"unless"|"if"|"when"|"after"|"before"|"except"|"that"|"is"|"was"|"can"|"should"|"shall")){return None;}
       let words=c.body.split_whitespace().skip(a.split_whitespace().count()+(sp>0)as usize).collect::<Vec<_>>().join(" ");Some(json!({"kind":"local","from":k,"to":k,"label":words,"predicate":"described action"}))}).next()).flatten();
    if let Some(x)=single{x}else{unknown.push(json!({"clause":i+1,"byteRange":[c.lo,c.hi],"quote":&raw[c.lo..c.hi]}));continue;}};
  if c.alternative&&!c.group.is_some_and(|g|qualified_groups.contains(&g)){unknown.push(json!({"clause":i+1,"byteRange":[c.lo,c.hi],"quote":&raw[c.lo..c.hi]}));continue;}
  if let Some(g)=c.group{qualified_groups.insert(g);event["guard"]=json!(c.guard);event["alternative"]=json!(c.alternative);event["branchId"]=json!(g+1);}
  event["clause"]=json!(i+1);event["byteRange"]=json!([c.lo,c.hi]);event["quote"]=json!(&raw[c.lo..c.hi]);events.push(event);
 }
 if events.len()<2{return Err("E_INPUT: the source did not establish two depictable actions".into());}
 Ok(json!({"kind":"narrative-figure","title":source["title"],"prose":raw,"participants":actors,"events":events,"unresolved":unknown,"originalClauseCount":parts.len(),"scope":"stated narrative only","actualExecutionEstablished":false,"temporalOrderInferred":false}))
}
