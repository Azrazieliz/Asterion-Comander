//! Native versioned memo data structure derived for arbitrary source
//! callable identities. Lookup is confined to the source procedure bucket;
//! a logically advancing FIFO head avoids full queue rebuild on every
//! insertion. Exact global extent is shared across all source procedures.
use super::*;
pub(super) fn empty_data()->Value{json!({"buckets":{},"order":[],"head":0,"size":0,"serial":0})}
fn dynamic_get(value:Value,key:Value)->Value{json!({"op":"get","value":value,"path":cat(val(json!("/")),key),"default":arr(vec![])})}
fn update_bucket(buckets:Value,key:Value,entries:Value)->Value{json!({"op":"merge","replace":true,"args":[buckets,{"op":"object","entries":arr(vec![arr(vec![key,entries])])}]})}
fn bucket(cache:Value,id:&str)->Value{json!({"op":"get","value":field(cache,"buckets"),"path":format!("/{id}"),"default":arr(vec![])})}
pub(super) fn lookup(cache:Value,id:&str,key:Value,nonce:&str)->Value{let item=format!("{nonce}_item");let index=format!("{nonce}_index");json!({"op":"filter","value":bucket(cache,id),"itemName":item,"indexName":index,"body":eq(field(var(&item),"key"),key)})}
fn storage(buckets:Value,order:Value,head:Value,size:Value,serial:Value)->Value{rec(vec![("buckets",buckets),("order",order),("head",head),("size",size),("serial",serial)])}
pub(super) fn insert(cache:Value,id:&str,key:Value,value:Value,nonce:&str)->Value{
 let serial=format!("{nonce}_serial");let order=format!("{nonce}_order");let buckets=format!("{nonce}_buckets");let size=format!("{nonce}_size");let oldest=format!("{nonce}_oldest");let evicted=format!("{nonce}_evicted");let compact=format!("{nonce}_compact");let item=format!("{nonce}_filter_item");let index=format!("{nonce}_filter_index");let ordinal=format!("{nonce}_ordinal");let row=format!("{nonce}_row");
 let next_serial=var(&serial);let new_order=var(&order);let new_buckets=var(&buckets);let new_size=var(&size);let old=var(&oldest);let previous_head=field(cache.clone(),"head");
 let entry=rec(vec![("key",key),("value",value),("generation",input("/generation")),("serial",next_serial.clone())]);let appended=append(bucket(cache.clone(),id),entry);
 let old_bucket=field(old.clone(),"bucket");let old_serial=field(old.clone(),"serial");let remaining=json!({"op":"filter","value":dynamic_get(new_buckets.clone(),old_bucket.clone()),"itemName":item,"indexName":index,"body":cmp("ne",field(var(&item),"serial"),old_serial)});
 let next_head=int("add",previous_head.clone(),val(json!(1)));let clipped_size=int("sub",new_size.clone(),val(json!(1)));
 let clipped=bind(vec![(oldest,at(new_order.clone(),previous_head.clone()))],storage(update_bucket(new_buckets.clone(),old_bucket,remaining),new_order.clone(),next_head,clipped_size,next_serial.clone()));
 let untrimmed=storage(new_buckets.clone(),new_order.clone(),previous_head,new_size.clone(),next_serial.clone());
 let candidate=var(&evicted);let current_head=field(candidate.clone(),"head");let current_order=field(candidate.clone(),"order");let current_size=field(candidate.clone(),"size");
 let should_compact=and(vec![cmp("gt",current_head.clone(),val(json!(0))),cmp("ge",current_head.clone(),current_size.clone())]);
 let compacted=json!({"op":"filter","value":current_order,"itemName":row,"indexName":ordinal,"body":cmp("ge",var(&ordinal),current_head)});
 let final_storage=iff(should_compact,bind(vec![(compact,compacted)],storage(field(candidate.clone(),"buckets"),var(&format!("{nonce}_compact")),val(json!(0)),current_size,field(candidate.clone(),"serial"))),candidate);
 bind(vec![(serial,int("add",field(cache.clone(),"serial"),val(json!(1)))),(order,append(field(cache.clone(),"order"),rec(vec![("bucket",val(json!(id))),("serial",next_serial.clone())]))),(buckets,update_bucket(field(cache.clone(),"buckets"),val(json!(id)),appended)),(size,int("add",field(cache,"size"),val(json!(1)))),(evicted,iff(cmp("gt",new_size,input("/maxEntries")),clipped,untrimmed))],final_storage)
}
/// Independent structural witness for the generated native index. No cache
/// output is reused in source qualification until the FIFO/bucket relation
/// is closed and its exact owner-selected extent is preserved.
pub(super) fn validate(cache:&Value,extent:u64)->Result<(),String>{
 let head=cache["head"].as_u64().ok_or("E_INTEGRITY: source memo head")?;let size=cache["size"].as_u64().ok_or("E_INTEGRITY: source memo extent")?;let serial=cache["serial"].as_u64().ok_or("E_INTEGRITY: source memo serial")?;let order=cache["order"].as_array().ok_or("E_INTEGRITY: source memo order")?;let buckets=cache["buckets"].as_object().ok_or("E_INTEGRITY: source memo procedure index")?;
 if head>order.len()as u64||size>extent||size!=order.len()as u64-head{return Err("E_INTEGRITY: native source memo logical FIFO extent differs".into());}let mut rows=BTreeSet::new();for(bucket,entries)in buckets{for entry in entries.as_array().ok_or("E_INTEGRITY: source memo procedure bucket")?{let token=entry["serial"].as_u64().filter(|n|*n>0&&*n<=serial).ok_or("E_INTEGRITY: source memo entry serial")?;if entry["generation"].as_u64().is_none_or(|n|n==0)||!rows.insert((bucket.clone(),token)){return Err("E_INTEGRITY: source memo duplicate or unversioned entry".into());}}}
 let mut previous=0u64;for row in &order[head as usize..]{let token=row["serial"].as_u64().filter(|n|*n>previous&&*n<=serial).ok_or("E_INTEGRITY: source memo FIFO serial")?;let bucket=nonempty(row,"bucket")?;if !rows.remove(&(bucket,token)){return Err("E_INTEGRITY: source memo FIFO references absent procedure result".into());}previous=token;}if !rows.is_empty(){return Err("E_INTEGRITY: source memo bucket has an unindexed result".into());}Ok(())
}
