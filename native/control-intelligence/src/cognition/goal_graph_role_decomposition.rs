//! Source-derived external record role alternatives for native graph transfer.
//! The original graph fixes its interface and internal dataflow, not the
//! destination's field representation. Enumerate whole bindings, assembled
//! child records and original optional omission as competing pure hypotheses.
//! No destination values or independent outcomes enter this structural tree.
use super::{native_skill,esc,st,exact_rank,Port,R};
use serde_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet};

/// One compact tree for all structurally possible decompositions, rather
/// than materializing a Cartesian product of required source role lists.
pub(super) fn tree(shape:&Value,path:&str,current:&[Port],depth:u8)->R<Option<Value>>{
 if depth>64{return Err("E_RESOURCE: original graph structural role nesting".into());}
 let mut choices=vec![];
 if shape["kind"]=="supplied-by-upstream"{
  choices.push(json!({"kind":"linked-only","literalRoleScore":0}));
 }else{
  for port in current.iter().filter(|p|native_skill::compatible(&p.shape,shape)){
   let mut choice=json!({"kind":"binding","path":port.path,"literalRoleScore":exact_rank(path,&port.path)});
   if port.shape["optional"]==true{
    // Stage root absence has link-dependent native semantics. Only bind
    // observed optional record fields through exact conditional insertion.
    if shape["optional"]!=true||path.matches('/').count()<2{continue;}
    choice["actualCurrentRoleMayBeAbsent"]=json!(true);
   }
   choices.push(choice);
  }
  let records=if shape["kind"]=="record"{vec![(Value::Null,shape)]}else if shape["kind"]=="union"{shape["variants"].as_array().into_iter().flatten().enumerate().filter(|(_,r)|r["kind"]=="record").map(|(i,r)|(json!(i),r)).collect::<Vec<_>>()}else{vec![]};
  for (variant,record) in records{
   let fields=record["fields"].as_object().ok_or("E_INTEGRITY: exact original graph external record shape")?;
   let mut complete=true;let mut children=vec![];
   for(key,field)in fields{
    let Some(node)=tree(field,&format!("{path}/{}",esc(key)),current,depth+1)?else{complete=false;break;};
    children.push(node);
   }
   if complete{
    children.sort_by_key(|row|(row["choices"].as_array().map_or(usize::MAX,Vec::len),row["path"].as_str().unwrap_or("").to_owned()));
    let best=children.iter().map(upper).fold(0u64,u64::saturating_add);
    choices.push(json!({"kind":"assemble","originalRecordVariant":variant,"children":children,"literalRoleScore":0,"upper":best}));
   }
  }
  if shape["optional"]==true{choices.push(json!({"kind":"omit","literalRoleScore":0}));}
 }
 if choices.is_empty(){return Ok(None);}
 choices.sort_by_key(|row|{let kind=row["kind"].as_str().unwrap_or("");let score=row["upper"].as_u64().unwrap_or(row["literalRoleScore"].as_u64().unwrap_or(0));(match kind{"binding" if score>0=>0,"assemble" if score>0=>1,"binding"=>2,"assemble"=>3,"linked-only"=>4,_=>5},std::cmp::Reverse(score),row["path"].as_str().unwrap_or("").to_owned())});
 Ok(Some(json!({"path":path,"choices":choices})))
}
pub(super) fn upper(node:&Value)->u64{node["choices"].as_array().into_iter().flatten().map(|r|r["upper"].as_u64().unwrap_or(r["literalRoleScore"].as_u64().unwrap_or(0))).max().unwrap_or(0)}
/// Reconstruct exactly the selected prefix on each renewal. A tree node's
/// children enter the pending frontier only when assembly was selected.
fn prefix<'a>(roots:&'a[Value],choices:&[usize])->R<(Vec<&'a Value>,Value)>{
 let mut pending=roots.iter().rev().collect::<Vec<_>>();let mut bindings=BTreeMap::new();let mut assembled=BTreeMap::new();let mut omitted=BTreeSet::new();let mut optional=BTreeSet::new();let mut score=0u64;
 for &at in choices{
  let node=pending.pop().ok_or("E_INTEGRITY: structural role prefix exceeded exact original obligations")?;
  let path=st(node,"path")?;let alt=node["choices"].as_array().and_then(|a|a.get(at)).ok_or("E_INTEGRITY: exact original structural role choice index")?;
  match st(alt,"kind")?{
   "binding"=>{if bindings.insert(path.to_owned(),st(alt,"path")?.to_owned()).is_some(){return Err("E_INTEGRITY: original native role duplicated".into());}score=score.saturating_add(alt["literalRoleScore"].as_u64().unwrap_or(0));if alt["actualCurrentRoleMayBeAbsent"]==true{optional.insert(path.to_owned());}},
   "assemble"=>{assembled.insert(path.to_owned(),alt["originalRecordVariant"].clone());pending.extend(alt["children"].as_array().ok_or("E_INTEGRITY: original record child role obligations")?.iter().rev());},
   "omit"=>{omitted.insert(path.to_owned());},
   "linked-only"=>{},
   _=>return Err("E_INTEGRITY: unknown original graph structural role mode".into())
  }
 }
 let mut assignment=json!({"bindings":bindings,"assembled":assembled,"omitted":omitted,"literalRoleScore":score,"actualRoleDecompositionDecisions":choices});if !optional.is_empty(){assignment["actualOptionalCurrentRoleBindings"]=json!(optional);}Ok((pending,assignment))
}
fn indices(value:&Value)->R<Vec<usize>>{value.as_array().ok_or("E_INTEGRITY: original structural role frontier")?.iter().map(|v|v.as_u64().and_then(|n|usize::try_from(n).ok()).ok_or_else(||"E_INTEGRITY: exact structural role choice index".to_owned())).collect()}
pub(super) fn next(roots:&[Value],cursor:&mut Value,work:&mut u64)->R<Option<Value>>{
 let mut selected=indices(&cursor["selected"])?;let mut next=indices(&cursor["next"])?;let mut done=cursor["done"]==true;let mut answer=None;
 if !done&&next.len()!=selected.len()+1{return Err("E_INTEGRITY: original structural graph frontier position".into());}
 // Validate the actual active prefix even if this renewal has no work.
 let _=prefix(roots,&selected)?;
 while !done&&*work>0{
  *work-=1;let (pending,assignment)=prefix(roots,&selected)?;let depth=selected.len();
  let Some(node)=pending.last()else{answer=Some(assignment);next.pop();if selected.pop().is_none(){done=true;}break;};
  let extent=node["choices"].as_array().ok_or("E_INTEGRITY: original structural role alternatives")?.len();
  let at=next[depth];if at>=extent{next.pop();if selected.pop().is_none(){done=true;}continue;}
  next[depth]+=1;selected.push(at);next.push(0);
 }
 *cursor=json!({"selected":selected,"next":next,"done":done});Ok(answer)
}
pub(super) fn validate(roots:&[Value],assignment:&Value)->R<()>{
 let decisions=indices(&assignment["actualRoleDecompositionDecisions"])?;let (pending,replayed)=prefix(roots,&decisions)?;
 if !pending.is_empty()||&replayed!=assignment{return Err("E_INTEGRITY: original structural role assignment or decisions changed".into());}Ok(())
}
