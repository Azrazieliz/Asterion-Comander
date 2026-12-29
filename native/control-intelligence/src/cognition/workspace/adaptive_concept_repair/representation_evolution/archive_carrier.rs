//! Reversible current-source relational views over previously unfamiliar
//! structured storage. These are input-only coordinate transformations;
//! exact original keys and cell pointers are preserved. No positional
//! alignment of independent arrays and no inferred new data is permitted.
use super::{Source,hash,stop};
use serde_json::{json,Map,Value};
use std::collections::{BTreeMap,BTreeSet};
use std::sync::atomic::AtomicBool;
#[derive(Clone,Debug,serde::Serialize,serde::Deserialize)]
pub(super) struct Axis{
 mode:String,keys:Vec<String>,
 #[serde(default,skip_serializing_if="Vec::is_empty")] columns:Vec<String>,
}
pub(super) struct View{pub rows:Vec<Value>,pub axis:Option<Axis>}
fn esc(s:&str)->String{s.replace('~',"~0").replace('/',"~1")}
fn join(base:&str,part:&str)->String{format!("{base}/{}",esc(part))}
fn extent(v:&impl serde::Serialize)->Result<u64,String>{super::super::super::super::serialized_extent(v)}
fn valid_columns(rows:&Map<String,Value>)->bool{
 // An exact shared original key must recur in more than one field
 // collection. Merely having equal array lengths never establishes a row.
 let mut shared=BTreeMap::<&str,usize>::new();for row in rows.values().filter_map(Value::as_object){for key in row.keys(){*shared.entry(key.as_str()).or_default()+=1;}}
 shared.values().filter(|n|**n>=2).take(2).count()==2
}
/// Return all lossless views of an owner-selected original container.
/// Keyed row and keyed column readings remain distinct where both are
/// structurally possible. No observed outcome chooses the orientation.
pub(super) fn views(node:&Value,record_relevant:bool,column_relevant:bool,memory:u64,c:&AtomicBool)->Result<Vec<View>,String>{
 stop(c)?;
 if let Some(rows)=node.as_array(){
  if !record_relevant||rows.is_empty()||!rows.iter().all(Value::is_object){return Ok(vec![]);}
  if extent(rows)?.saturating_mul(2)>memory{return Err("E_RESOURCE: native direct source carrier extent".into());}
  return Ok(vec![View{rows:rows.clone(),axis:None}]);
 }
 let Some(object)=node.as_object()else{return Ok(vec![]);};if !record_relevant&&!column_relevant||object.len()<2||!object.values().all(Value::is_object)||!valid_columns(object){return Ok(vec![]);}
 let need=extent(node)?.saturating_mul(8);if need>memory{return Err("E_RESOURCE: keyed native current source carrier extent".into());}
 let keys=object.keys().cloned().collect::<BTreeSet<_>>().into_iter().collect::<Vec<_>>();let mut result=Vec::new();if record_relevant{result.push(View{rows:keys.iter().filter_map(|k|object.get(k).cloned()).collect(),axis:Some(Axis{mode:"keyed-record-axis".into(),keys:keys.clone(),columns:vec![]})});}
 if column_relevant{
  let row_keys=object.values().filter_map(Value::as_object).flat_map(|row|row.keys()).cloned().collect::<BTreeSet<_>>().into_iter().collect::<Vec<_>>();
  let mut rows=Vec::with_capacity(row_keys.len());
  for key in &row_keys{stop(c)?;let mut row=Map::new();for column in &keys{if let Some(value)=object.get(column).and_then(Value::as_object).and_then(|v|v.get(key)){row.insert(column.clone(),value.clone());}}rows.push(Value::Object(row));}
  result.push(View{rows,axis:Some(Axis{mode:"keyed-column-axis".into(),keys:row_keys,columns:keys})});
 }
 if result.iter().try_fold(0u64,|size,view|Ok::<u64,String>(size.saturating_add(extent(&view.rows)?.saturating_mul(2)).saturating_add(extent(&view.axis)?.saturating_mul(2))))?>memory{return Err("E_RESOURCE: all current keyed source carrier alternatives".into());}
 Ok(result)
}
impl Axis{
 pub(super) fn key(&self,ordinal:usize)->Option<&str>{self.keys.get(ordinal).map(String::as_str)}
 pub(super) fn identity(&self)->String{hash(&json!(self).to_string())}
 fn pointer(&self,collection:&str,ordinal:usize,role:&str)->Option<String>{
  let key=self.keys.get(ordinal)?;if !role.starts_with('/'){return None;}
  match self.mode.as_str(){
   "keyed-record-axis"=>Some(format!("{}{}",join(collection,key),role)),
   "keyed-column-axis"=>{
    let rest=role.strip_prefix('/')?;let (head,tail)=rest.split_once('/').map_or((rest,None),|(a,b)|(a,Some(b)));
    // A role is already a canonical JSON pointer. Decode its first
    // segment and re-encode before joining the real original row key.
    let column=head.replace("~1","/").replace("~0","~");
    if !self.columns.contains(&column)||esc(&column)!=head{return None;}
    Some(format!("{}{}",join(&join(collection,&column),key),tail.map(|x|format!("/{x}")).unwrap_or_default()))
   },_=>None,
  }
 }
}
fn value_hash(v:&Value)->String{hash(&json!({"value":v}).to_string())}
/// The exact current row/role proof travels with the ordinary answer.
/// It names every target and observed peer cell by actual original JSON
/// pointer, never treating a normalized ordinal as an original row index.
pub(super) fn receipt(axis:&Axis,src:&Source,inference:&Value,original:&Value,container:&Value)->Result<Option<Value>,String>{
 let raw=original["sourceJson"].as_str().ok_or("E_SCOPE: original keyed carrier bytes")?;
 let pin=original["sourceSha256"].as_str().ok_or("E_SCOPE: original keyed carrier pin")?;
 if hash(raw)!=pin||original["sourceId"]!=src.id||original["sourceScopeDigest"]!=src.scope||axis.keys.len()!=src.rows.len()||!axis.keys.windows(2).all(|p|p[0]<p[1]){return Ok(None);}
 let Some(target)=inference["targetOriginalRowOrdinal"].as_u64().and_then(|n|usize::try_from(n).ok())else{return Ok(None);};
 let Some(outcome)=inference["inferredMissingOutcomeRolePointer"].as_str()else{return Ok(None);};
 let Some(roles)=inference["currentContextRolePointers"].as_array().and_then(|v|v.iter().map(Value::as_str).collect::<Option<Vec<_>>>())else{return Ok(None);};
 let Some(peers)=inference["actualIndependentCurrentPeerRows"].as_array().and_then(|v|v.iter().map(|n|usize::try_from(n.as_u64()?).ok()).collect::<Option<Vec<_>>>())else{return Ok(None);};
 if peers.len()<2||peers.contains(&target)||peers.iter().copied().collect::<BTreeSet<_>>().len()!=peers.len(){return Ok(None);}
 let mut witnesses=Vec::new();
 for ordinal in std::iter::once(target).chain(peers){
  let Some(row)=src.rows.get(ordinal)else{return Ok(None);};let Some(key)=axis.keys.get(ordinal)else{return Ok(None);};let mut cells=Vec::new();
  for role in roles.iter().copied().chain(std::iter::once(outcome)){
   let Some(pointer)=axis.pointer(&src.path,ordinal,role)else{return Ok(None);};let normalized=row.pointer(role).filter(|v|!v.is_null());let Some(relative)=pointer.strip_prefix(src.path.as_str())else{return Ok(None);};let actual=container.pointer(relative).filter(|v|!v.is_null());
   if actual!=normalized{return Ok(None);}
   if role==outcome{
    if ordinal==target&&actual.is_some()||ordinal!=target&&actual!=Some(&inference["conditionalInferredOutcomeValue"]){return Ok(None);}
   }else if actual.is_none(){return Ok(None);}
   cells.push(json!({"actualNormalizedRolePointer":role,"actualOriginalCellPointer":pointer,"actualOriginalValueObserved":actual.is_some(),"actualOriginalValueSha256":actual.map(value_hash)}));
  }
  witnesses.push(json!({"actualCurrentNormalizedRowOrdinal":ordinal,"actualExactOriginalAxisKey":key,"actualCurrentTargetRow":ordinal==target,"actualOriginalCellWitnesses":cells}));
 }
 let body=json!({"schema":"asterion.control.lossless-current-source-carrier/1","actualOriginalSourceId":src.id,"actualOriginalSourceSha256":pin,"actualOriginalSourceScopeDigest":src.scope,"actualOriginalCollectionPointer":src.path,"actualNativeCarrierAxis":axis,"actualNativeCarrierAxisDigest":axis.identity(),"actualExactOriginalRowsAndCellWitnesses":witnesses,"actualOriginalPointersReopenedAgainstExactCurrentSourceBytes":true,"actualOriginalOrderOrKeyIdentityPreserved":true,"actualOutcomeLabelsNotUsedToChooseCarrierAxes":true,"actualCurrentCarrierNotIndependentQualification":true,"externalEffectsAuthorized":false});
 Ok(Some(json!({"digest":hash(&body.to_string()),"body":body})))
}
