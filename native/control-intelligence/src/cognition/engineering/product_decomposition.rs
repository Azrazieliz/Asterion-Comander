//! Discover independently admissible feature objectives in a single product
//! description without requiring user-supplied component names or boundaries.
//! Candidate spans are compared by actual native contract admission, then a
//! unique full-cover partition is selected. Unknown clauses cannot be dropped.
use super::digest;
use serde_json::{json,Value};use std::collections::{BTreeMap,BTreeSet};use std::sync::atomic::{AtomicBool,Ordering};
fn request_head(s:&str)->bool{
 let s=s.trim().trim_start_matches(['-','*','•']).trim().to_ascii_lowercase();
 ["build ","create ","construct ","design ","implement ","include ","i need ","we need ","also build ","also create ","add "].iter().any(|head|s.starts_with(head))
}
/// Preserve source meaning, with only an explicitly indicated engineering
/// request verb normalized to a native admission-compatible verb.
fn normalize(original:&str)->String{
 let original=original.trim().trim_start_matches(['-','*','•']).trim();let lower=original.to_ascii_lowercase();
 for prefix in ["i need ","we need ","include ","add ","also build ","also create "]{if lower.starts_with(prefix){return format!("Build {}",&original[prefix.len()..]);}}
 original.to_owned()
}
fn name(original:&str,position:usize)->String{
 let words=normalize(original).split(['.',';','\n']).next().unwrap_or("").split(|c:char|!c.is_ascii_alphanumeric()&&c!='_').map(str::to_ascii_lowercase).filter(|w|!w.is_empty()&&!matches!(w.as_str(),"build"|"create"|"construct"|"design"|"implement"|"a"|"an"|"the"|"system"|"application"|"service"|"product")).take(5).collect::<Vec<_>>();
 let mut out=words.join("_");if out.len()>40{out.truncate(40);}if out.is_empty()||!out.bytes().next().is_some_and(|b|b.is_ascii_alphabetic()){out=format!("feature_{position}");}out
}
fn boundaries(text:&str)->Vec<usize>{
 let mut out=vec![0usize];for(i,c)in text.char_indices(){if matches!(c,'.'|';'|'\n'|'!'|'?'){let at=i+c.len_utf8();let tail=&text[at..];let trim=tail.trim_start();let start=at+tail.len()-trim.len();if start<text.len()&&request_head(trim)&&out.last()!=Some(&start){out.push(start);}}}
 if out.last()!=Some(&text.len()){out.push(text.len());}out
}
fn source_name(base:&str,position:usize,seen:&mut BTreeSet<String>)->String{
 let mut value=base.to_owned();if !seen.insert(value.clone()){value=format!("{base}_{position}");seen.insert(value.clone());}value
}
pub(super) fn discover(body:&str,root:&str,memory:u64,cancel:&AtomicBool)->Result<Option<Vec<Value>>,String>{
 if body.trim().is_empty()||body.len()>64*1024{return Ok(None);}let boundaries=boundaries(body);if !(3..=17).contains(&boundaries.len()){return Ok(None);}
 let total=boundaries.len()-1;let mut candidates=BTreeMap::<(usize,usize),Value>::new();let mut seen=BTreeSet::new();let names=(0..total).map(|i|source_name(&name(&body[boundaries[i]..],i+1),i+1,&mut seen)).collect::<Vec<_>>();
 for from in 0..total{for to in from+1..=total{
  if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: feature decomposition".into());}
  let raw=body[boundaries[from]..boundaries[to]].trim();if !request_head(raw){continue;}let objective=normalize(raw);
  if objective.to_ascii_lowercase().starts_with("build an integrated ")||objective.to_ascii_lowercase().starts_with("create an integrated "){continue;}
  let source=format!("component:{}",digest("control.integrated-product.discovered-component",&json!({"source":root,"name":names[from],"originalSpan":[boundaries[from],boundaries[to]],"originalText":raw,"objective":objective}))?);
  let Some(admission)=super::probe_original_construction(&objective,&source,memory,cancel)?else{continue};if admission["contract"]["complete"]!=true{continue;}
  candidates.insert((from,to),json!({"name":names[from],"originalFeatureSource":raw,"sourceSpan":[boundaries[from],boundaries[to]],"originalObjective":objective,"sourceRoot":source,"operation":admission["operation"],"contract":admission["contract"],"boundaryInferred":true,"requestVerbNormalized":objective!=raw}));
 }}
 // Every source byte belongs to a contiguous exact fragment. Maximize the
 // number of independently admissible features, then require a unique
 // partition at that cardinality rather than choosing an arbitrary split.
 let mut dp=vec![None::<(usize,u8,Vec<(usize,usize)>)>;total+1];dp[total]=Some((0,1,vec![]));
 for from in (0..total).rev(){for to in from+1..=total{if !candidates.contains_key(&(from,to)){continue;}let Some((count,ways,path))=dp[to].clone()else{continue};
  let next=count+1;if next>8{continue;}let mut path=path;path.insert(0,(from,to));
  match &mut dp[from]{None=>dp[from]=Some((next,ways,path)),Some((best,old_ways,old_path))if next>*best=>{*best=next;*old_ways=ways;*old_path=path;},Some((best,old_ways,_))if next==*best=>{*old_ways=old_ways.saturating_add(ways).min(2);},_=>{}}
 }}
 let Some((count,ways,partition))=dp[0].take()else{return Ok(None)};if count<2||ways!=1{return Ok(None);}Ok(Some(partition.into_iter().map(|edge|candidates.remove(&edge).unwrap()).collect()))
}
