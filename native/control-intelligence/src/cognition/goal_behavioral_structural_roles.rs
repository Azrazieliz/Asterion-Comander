//! Reversible source-role cuts for cross-family computational acquisition.
//! Exact original record shape determines candidate paths; neither foreign
//! labels nor held outputs can select the role assignment. Whole records
//! and nested structural cuts remain competing hypotheses. Distinct slots
//! never alias, and a projected source must reconstruct its original fit
//! input byte-for-byte as canonical structured data before replay.
use super::{engineering,native_skill,R,esc,stop,possible,canon};
use serde_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet};
use std::sync::atomic::AtomicBool;

fn decode(s:&str)->Option<Vec<String>>{let p=s.strip_prefix('/')?;let mut result=Vec::new();for raw in p.split('/'){let mut part=String::new();let mut chars=raw.chars();while let Some(c)=chars.next(){if c!='~'{part.push(c);continue;}match chars.next(){Some('0')=>part.push('~'),Some('1')=>part.push('/'),_=>return None,}}result.push(part);}Some(result)}
fn path_depth(path:&str)->usize{path.bytes().filter(|x|*x==b'/').count()}
fn overlaps(a:&str,b:&str)->bool{a==b||a.strip_prefix(b).is_some_and(|s|s.starts_with('/'))||b.strip_prefix(a).is_some_and(|s|s.starts_with('/'))}
fn children<'a>(path:&str,shape:&'a Value)->Option<Vec<(String,&'a Value)>>{
 if shape["kind"]!="record"||shape["nullable"]==true||shape["optional"]==true{return None;}
 let fields=shape["fields"].as_object()?.iter().collect::<Vec<_>>();if fields.is_empty()||fields.iter().any(|(_,v)|v["optional"]==true){return None;}
 Some(fields.into_iter().map(|(key,value)|(format!("{path}/{}",esc(key)),value)).collect())
}
fn projected_fields<'a>(mapping:&'a Value)->Vec<(String,&'a Value)>{
 let mut all=Vec::new();let mut pending=mapping["inputRoles"].as_array().into_iter().flatten().filter(|r|r["shape"]["optional"]!=true).filter_map(|r|Some((format!("/{}",esc(r["role"].as_str()?)),&r["shape"]))).collect::<Vec<_>>();
 while let Some((path,shape))=pending.pop(){if let Some(extra)=children(&path,shape){pending.extend(extra);}all.push((path,shape));}all.sort_by(|a,b|a.0.cmp(&b.0));all
}
fn role_rank(a:&str,b:&str)->u64{let left=decode(a).unwrap_or_default();let right=decode(b).unwrap_or_default();if left==right{return 24;}let tail=left.last().zip(right.last()).is_some_and(|(x,y)|canon(x)==canon(y));if tail{16}else{0}}
/// A persistent source-shape cut frontier. One solution is yielded at a
/// time, so a large set of compatible fields never has to be materialized
/// before the first cross-family executable can actually be considered.
#[derive(Clone,serde::Serialize,serde::Deserialize)]
struct State{pending:Vec<String>,slots:BTreeMap<String,String>,score:u64}
#[derive(serde::Serialize,serde::Deserialize)]
struct Cursor{basis:String,agenda:Vec<State>,complete:bool}
pub(super) struct Batch{pub assignment:Option<(BTreeMap<String,String>,u64)>,pub cursor:Value,pub complete:bool,pub used:u64,pub blocker:Value}
pub(super) fn next_assignment(source_shape:&Value,mapping:&Value,restrict:Option<&BTreeSet<String>>,prior:&Value,work:u64,memory:u64,c:&AtomicBool)->R<Batch>{
 let Some(fields)=source_shape["fields"].as_object().filter(|f|!f.is_empty()&&f.values().all(|v|v["optional"]!=true))else{return Ok(Batch{assignment:None,cursor:Value::Null,complete:true,used:0,blocker:Value::Null});};
 let available=projected_fields(mapping).into_iter().filter(|(p,_)|restrict.is_none_or(|r|r.contains(p))).collect::<Vec<_>>();if available.is_empty(){return Ok(Batch{assignment:None,cursor:Value::Null,complete:true,used:0,blocker:Value::Null});}
 let basis=super::sha(&json!([source_shape,mapping["inputRoles"],restrict]).to_string());let paths=fields.keys().map(|k|format!("/{}",esc(k))).collect::<Vec<_>>();
 let mut state=if prior.is_null(){Cursor{basis:basis.clone(),agenda:vec![State{pending:paths,slots:BTreeMap::new(),score:0}],complete:false}}else{serde_json::from_value::<Cursor>(prior.clone()).map_err(|_|"E_INTEGRITY: structural source role cut continuation".to_owned())?};
 if state.basis!=basis{return Err("E_INTEGRITY: structural source role cut immutable shape changed".into());}
 let extent=|s:&State|->u64{(s.pending.iter().map(|p|p.len()+64).sum::<usize>()+s.slots.iter().map(|(a,b)|a.len()+b.len()+96).sum::<usize>()+128)as u64*3};
 let mut frontier=state.agenda.iter().map(extent).fold(0u64,u64::saturating_add);let mut used=0;let mut result=None;let mut blocker=Value::Null;
 while !state.complete&&used<work{stop(c)?;let Some(mut item)=state.agenda.pop()else{state.complete=true;break;};let before=extent(&item);frontier=frontier.saturating_sub(before);used+=1;
  if item.pending.is_empty(){if restrict.is_none_or(|r|item.slots.keys().cloned().collect::<BTreeSet<_>>()==*r){result=Some((item.slots,item.score));break;}continue;}
  // Reopen only actual original required paths from the current immutable
  // source shape. No reconstructed sample or previously selected values.
  let mut shapes=BTreeMap::new();for path in &item.pending{let Some(shape)=observed_shape(source_shape,path)else{return Err("E_INTEGRITY: structural source role path no longer resolves".into());};shapes.insert(path.clone(),shape);}
  item.pending.sort_by_key(|p|{let s=&shapes[p];(available.iter().filter(|(candidate,shape)|!item.slots.keys().any(|key|overlaps(key,candidate))&&possible(shape,s)).count()+usize::from(children(p,s).is_some()),p.clone())});
  let path=item.pending.remove(0);let shape=&shapes[&path];let mut next=Vec::<State>::new();
  if let Some(extra)=children(&path,shape){let mut pending=item.pending.clone();pending.extend(extra.into_iter().map(|(path,_)|path));if restrict.is_none_or(|r|pending.len().saturating_add(item.slots.len())<=r.len()){next.push(State{pending,slots:item.slots.clone(),score:item.score});}}
  let mut options=available.iter().filter(|(current,current_shape)|!item.slots.keys().any(|key|overlaps(key,current))&&possible(current_shape,shape)).map(|(p,_)|(p.clone(),role_rank(p,&path))).collect::<Vec<_>>();options.sort_by_key(|(p,rank)|(*rank,std::cmp::Reverse(path_depth(p)),p.clone()));
  for(current,rank)in options{let mut map=item.slots.clone();map.insert(current,path.clone());next.push(State{pending:item.pending.clone(),slots:map,score:item.score.saturating_add(rank)});}
  let needed=frontier.saturating_add(next.iter().map(extent).fold(0u64,u64::saturating_add));if needed>memory{item.pending.push(path);state.agenda.push(item);blocker=json!({"kind":"memory","minimumMemoryBytes":needed});break;}frontier=needed;state.agenda.extend(next);
 }
 if state.agenda.is_empty(){state.complete=true;}if result.is_none()&&!state.complete&&blocker.is_null(){blocker=json!({"kind":"work-grant"});}
 Ok(Batch{assignment:result,cursor:json!(state),complete:state.complete,used,blocker})
}
/// Reassemble every donor input path from anonymous role expression
/// operands. Path choices form a proper tree cut, not an overlapping field
/// merge that might overwrite an independently observed source value.
fn build(rows:&[(Vec<String>,Value)])->Option<Value>{
 if rows.is_empty(){return None;}
 if rows.len()==1&&rows[0].0.is_empty(){return Some(rows[0].1.clone());}
 if rows.iter().any(|(p,_)|p.is_empty()){return None;}
 let mut fields=BTreeMap::<String,Vec<(Vec<String>,Value)>>::new();for(path,expression)in rows{fields.entry(path[0].clone()).or_default().push((path[1..].to_vec(),expression.clone()));}
 let values=fields.into_iter().map(|(key,parts)|Some((key,build(&parts)?))).collect::<Option<BTreeMap<_,_>>>()?;Some(json!({"op":"record","fields":values}))
}
fn raw(rows:&[(Vec<String>,Value)])->Option<Value>{if rows.is_empty(){return None;}if rows.len()==1&&rows[0].0.is_empty(){return Some(rows[0].1.clone());}if rows.iter().any(|(p,_)|p.is_empty()){return None;}let mut fields=BTreeMap::<String,Vec<(Vec<String>,Value)>>::new();for(path,value)in rows{fields.entry(path[0].clone()).or_default().push((path[1..].to_vec(),value.clone()));}Some(json!(fields.into_iter().map(|(k,parts)|Some((k,raw(&parts)?))).collect::<Option<BTreeMap<_,_>>>()?))}
pub(super) fn projected_input(value:&Value,slots:&BTreeMap<String,String>,historical:bool)->Option<Value>{let mut projected=BTreeMap::new();let mut original=Vec::new();for(i,(current,donor))in slots.iter().enumerate(){let path=if historical{donor}else{current};let v=value.pointer(path)?.clone();projected.insert(format!("p{i}"),v.clone());if historical{original.push((decode(path)?,v));}}
 // This is an exact structured reconstruction against the actual source
 // row; an omitted unknown field, reordered array, optional member or
 // overlapping path cannot silently change behavioral evidence.
 if historical&&raw(&original)?!=*value{return None;}Some(json!(projected))}
pub(super) fn donor_program(program:&Value,slots:&BTreeMap<String,String>,output:&str)->R<Value>{let mut original=program.clone();original["body"]=original["body"]["fields"].get(output).cloned().ok_or("E_SCOPE: original structural behavioral output role")?;bind_original(&original,slots)}
/// Rebind a source's full original program (including an exact result-role
/// projection) to the same reversible anonymous input cut. Existing whole
/// output lowering retains its original namespace and program identity.
pub(super) fn bind_original(original:&Value,slots:&BTreeMap<String,String>)->R<Value>{
 let rows=slots.values().enumerate().map(|(i,path)|Some((decode(path)?,json!({"op":"input","path":format!("/p{i}")})))).collect::<Option<Vec<_>>>().ok_or("E_SCOPE: original structural behavioral role path")?;
 let argument=build(&rows).ok_or("E_SCOPE: non-reversible original structural role cut")?;let identity=super::sha(&json!([original,slots]).to_string());let (functions,entry)=engineering::link_pure_mechanism(original,&format!("behavioral-structural-carrier:{identity}"))?;
 let result=engineering::program(json!({"op":"call","name":entry,"args":[argument]}),&functions);engineering::validate_owned_execution(&result)?;Ok(result)}
pub(super) fn observed_shape(shape:&Value,path:&str)->Option<Value>{native_skill::total_port_shape(shape,&decode(path)?)}
pub(super) fn valid_map(map:&BTreeMap<String,String>)->bool{!map.is_empty()&&map.iter().all(|(a,b)|decode(a).is_some()&&decode(b).is_some())&&map.keys().enumerate().all(|(i,a)|map.keys().skip(i+1).all(|b|!overlaps(a,b)))&&map.values().enumerate().all(|(i,a)|map.values().skip(i+1).all(|b|!overlaps(a,b)))}

/// Validate the exact immutable structural role cut against a whole or
/// dependency-reduced input shape. The cut may select a total ancestor
/// or all of its children, never omit a mandatory branch.
pub(super) fn cut_covers(shape:&Value,paths:&BTreeSet<String>)->bool{
 if paths.is_empty()||paths.iter().any(|p|observed_shape(shape,p).is_none()){return false;}
 let Some(fields)=shape["fields"].as_object()else{return false;};let mut pending=fields.iter().map(|(name,s)|(format!("/{}",esc(name)),s)).collect::<Vec<_>>();let mut reached=BTreeSet::new();
 while let Some((path,node))=pending.pop(){if paths.contains(&path){reached.insert(path);continue;}let Some(next)=children(&path,node)else{return false;};pending.extend(next);}
 reached==*paths
}
