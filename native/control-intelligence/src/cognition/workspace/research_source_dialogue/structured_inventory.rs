//! Renewable traversal of actual selected structured source fields. A
//! previous response's first N rows, array elements or arbitrary nesting
//! depth cannot establish coverage of the original evidence universe.
use super::*;
#[derive(Clone,Debug,Serialize,Deserialize)]
struct Frame{path:String,entered:bool,next_child:usize}
#[derive(Clone,Debug,Default,Serialize,Deserialize)]
#[serde(rename_all="camelCase")]
pub(super) struct Cursor{
    source_index:usize,stack:Vec<Frame>,pub(super) fields:Vec<Value>,inspected_nodes:u64,
    selected_leaves:u64,relevant_leaves:u64,decoded_source_work:u64,retained_extent:u64,
}
impl Cursor{
    pub(super) fn complete(&self,source_count:usize)->bool{self.source_index==source_count&&self.stack.is_empty()}
    pub(super) fn retained_extent(&self)->u64{self.retained_extent}
    pub(super) fn report(&self,source_count:usize,blocker:Value)->Value{json!({"schema":"asterion.control.original-structured-source-inventory/1",
        "actualOriginalSourceCount":source_count,"actualCompletedSourceCount":self.source_index,"actualSelectedOriginalLeavesInspected":self.selected_leaves,
        "actualOriginalNodesInspected":self.inspected_nodes,"actualRelevantFieldWitnesses":self.relevant_leaves,"actualRawSourceDecodeWork":self.decoded_source_work,
        "actualInventoryComplete":self.complete(source_count),"actualNextOriginalPointer":self.stack.last().map(|f|&f.path),"actualPhysicalGrantBlocker":blocker,
        "intrinsicPermanentSourceCountDepthOrRowLimit":false,"externalEffectsAuthorized":false})}
}
fn parse_extent(raw:&str)->u64{
    let mut quoted=false;let mut escaped=false;let mut units=1u64;
    for b in raw.bytes(){
        if quoted{if escaped{escaped=false;}else if b==b'\\'{escaped=true;}else if b==b'"'{quoted=false;}}
        else if b==b'"'{quoted=true;}else if matches!(b,b'['|b'{'|b','|b':'){units=units.saturating_add(1);}
    }
    (raw.len()as u64).saturating_mul(2).saturating_add(units.saturating_mul(112))
}
fn is_selected(path:&str,pointers:Option<&[Value]>)->bool{pointers.is_none_or(|p|p.iter().filter_map(Value::as_str).any(|root|root.is_empty()||path==root||path.strip_prefix(root).is_some_and(|x|x.starts_with('/'))))}
fn intersects(path:&str,pointers:Option<&[Value]>)->bool{is_selected(path,pointers)||pointers.is_some_and(|p|p.iter().filter_map(Value::as_str).any(|root|path.is_empty()||root.strip_prefix(path).is_some_and(|x|x.starts_with('/'))))}
fn charge(work:&mut u64,n:u64)->bool{if *work<n{false}else{*work-=n;true}}
fn memory_block(need:u64)->Value{json!({"kind":"memory","minimumMemoryBytes":need,"actualStructuredSourceInventoryRetained":true})}
fn work_block(need:u64)->Value{json!({"kind":"renewable-work-grant","minimumWork":need,"actualStructuredSourceInventoryRetained":true})}
pub(super) fn advance(cursor:&mut Cursor,original:&[Value],facets:&[Facet],hints:&BTreeSet<String>,memory:u64,work:&mut u64,c:&AtomicBool)->R<Option<Value>>{
    if cursor.source_index>original.len(){return Err("E_INTEGRITY: original structured source position".into());}
    while cursor.source_index<original.len(){
        stop(c)?;let source=&original[cursor.source_index];let raw=source["sourceJson"].as_str().ok_or("E_EVIDENCE: exact original structured source bytes")?;
        if source["sourceSha256"]!=sha(raw)||source["originalSourceSelected"]!=true||source["externalEffectsAuthorized"]!=false{return Err("E_SCOPE: original structured inventory source changed".into());}
        let decode_extent=parse_extent(raw);let held=cursor.retained_extent.saturating_add(cursor.stack.iter().map(|f|f.path.len()as u64+160).fold(0,u64::saturating_add));let decode_work=raw.len()as u64;
        if held.saturating_add(decode_extent)>memory{return Ok(Some(memory_block(held.saturating_add(decode_extent))));}
        if *work<=decode_work{return Ok(Some(work_block(decode_work.saturating_add(1))));}
        *work-=decode_work;cursor.decoded_source_work=cursor.decoded_source_work.saturating_add(decode_work);
        let document:Value=serde_json::from_str(raw).map_err(|e|format!("E_EVIDENCE: original selected structured JSON: {e}"))?;
        let pointers=source.get("selectedPointers").map(|v|v.as_array().map(Vec::as_slice).ok_or("E_SCOPE: exact selected source pointers")).transpose()?;
        if pointers.is_some_and(|ps|ps.is_empty()||ps.iter().any(|p|p.as_str().is_none_or(|p|document.pointer(p).is_none()))){return Err("E_SCOPE: selected original structured field missing".into());}
        let scope=json!({"sourceId":source["sourceId"],"sourceKind":source["sourceKind"],"sourceSha256":source["sourceSha256"],"sourceScopeDigest":source["sourceScopeDigest"],"originalIndependentWitnessSha256s":source["originalIndependentWitnessSha256s"]});
        if cursor.stack.is_empty(){cursor.stack.push(Frame{path:String::new(),entered:false,next_child:0});}
        while !cursor.stack.is_empty(){
            stop(c)?;let frame=cursor.stack.last_mut().unwrap();let path=&frame.path;
            if !charge(work,path.len()as u64+1){return Ok(Some(work_block(decode_work.saturating_add(path.len()as u64+1))));}
            let node=document.pointer(path).ok_or("E_INTEGRITY: exact original pointer missing while resuming")?;
            if !frame.entered{
                if !intersects(path,pointers){cursor.stack.pop();continue;}
                match node{
                    Value::Object(_)|Value::Array(_)=>{frame.entered=true;cursor.inspected_nodes=cursor.inspected_nodes.saturating_add(1);}
                    _=>{
                        if is_selected(path,pointers)&&!node.is_null(){
                            let value_work=if let Some(t)=node.as_str(){t.len()as u64}else{16};
                            if !charge(work,value_work){return Ok(Some(work_block(decode_work.saturating_add(value_work).saturating_add(path.len()as u64+1))));}
                            let mut terms=words(path);if let Some(t)=node.as_str(){terms.extend(words(t));}let coverage=matching(facets,&terms);
                            if !coverage.is_empty(){
                                let value_extent=super::super::serialized_extent(node)?.saturating_mul(8).saturating_add(super::super::serialized_extent(&scope)?.saturating_mul(8)).saturating_add(path.len()as u64*8).saturating_add(1024);
                                let need=cursor.retained_extent.saturating_add(decode_extent).saturating_add(value_extent);
                                if need>memory{return Ok(Some(memory_block(need)));}
                                let row=json!({"kind":"selected-original-structured-field","source":scope,"fieldPath":path,"fieldRole":leaf_name(path),"actualObservedValue":node,
                                    "valueDigest":sha(&node.to_string()),"candidateObjectiveFacets":coverage,"actualTransferredRoleHintMatchCount":hints.intersection(&terms).count(),
                                    "fieldInSelectedOriginalBytesEstablished":true,"physicalOrDocumentClaimTruthEstablished":false,"sameEntityOrUnitAcrossSourcesEstablished":false});
                                let actual=super::super::serialized_extent(&row)?.saturating_mul(8);let exact_need=cursor.retained_extent.saturating_add(decode_extent).saturating_add(actual);if exact_need>memory{return Ok(Some(memory_block(exact_need)));}
                                cursor.retained_extent=cursor.retained_extent.saturating_add(actual);cursor.fields.push(row);
                                cursor.relevant_leaves=cursor.relevant_leaves.saturating_add(1);
                            }
                            cursor.selected_leaves=cursor.selected_leaves.saturating_add(1);
                        }
                        cursor.inspected_nodes=cursor.inspected_nodes.saturating_add(1);cursor.stack.pop();continue;
                    }
                }
            }
            let child=match node{
                Value::Array(values)=>if frame.next_child<values.len(){Some(format!("{path}/{}",frame.next_child))}else{None},
                Value::Object(values)=>{
                    // A plain JSON map's ordered nth lookup may require a
                    // linear key traversal; charge the actual worst prefix
                    // rather than fix a permanent number of admitted fields.
                    if frame.next_child>=values.len(){None}else{
                        let key_cost=frame.next_child.saturating_add(1)as u64;if !charge(work,key_cost){return Ok(Some(work_block(decode_work.saturating_add(key_cost))));}
                        values.keys().nth(frame.next_child).map(|key|format!("{path}/{}",escape(key)))
                    }
                }
                _=>return Err("E_INTEGRITY: original structured container cursor".into()),
            };
            if let Some(path)=child{frame.next_child=frame.next_child.saturating_add(1);cursor.stack.push(Frame{path,entered:false,next_child:0});}
            else{cursor.stack.pop();}
        }
        cursor.source_index+=1;
    }
    Ok(None)
}
