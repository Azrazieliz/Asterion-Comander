use serde::Serialize;
use serde_json::Value;
/// Exact serialized extent without allocating a speculative full checkpoint
/// byte vector for each admission/phase transition.
pub fn serialized_extent<T:Serialize>(value:&T)->Result<u64,String>{
    struct Counter(u64);
    impl std::io::Write for Counter{
        fn write(&mut self,bytes:&[u8])->std::io::Result<usize>{self.0=self.0.checked_add(bytes.len()as u64).ok_or_else(||std::io::Error::other("serialized extent overflow"))?;Ok(bytes.len())}
        fn flush(&mut self)->std::io::Result<()>{Ok(())}
    }
    let mut counter=Counter(0);serde_json::to_writer(&mut counter,value).map_err(|e|e.to_string())?;Ok(counter.0)
}
/// JSON Values already have their full in-memory typed representation.
/// Count their compact wire extent without invoking a serializer for every
/// string, punctuation mark and repeated proof node. Traversal stores one
/// iterator per nesting level (not each child of a large source array).
fn json_string_extent(text:&str)->u64{
 let extra=text.as_bytes().iter().map(|b|match *b{b'"'|b'\\'|8|9|10|12|13=>1u64,0..=31=>5,_=>0}).fold(0u64,u64::saturating_add);
 (text.len()as u64).saturating_add(2).saturating_add(extra)
}
pub fn json_wire_extent(value:&Value)->u64{
 enum Frame<'a>{Value(&'a Value),Array(std::slice::Iter<'a,Value>),Object(serde_json::map::Iter<'a>)}
 let mut total=0u64;let mut agenda=vec![Frame::Value(value)];
 let digits=|n:u64|if n==0{1}else{u64::from(n.ilog10())+1};
 while let Some(frame)=agenda.pop(){
    match frame{
      Frame::Value(Value::Null)=>total=total.saturating_add(4),
      Frame::Value(Value::Bool(v))=>total=total.saturating_add(if *v{4}else{5}),
      Frame::Value(Value::Number(n))=>{let extent=if let Some(v)=n.as_i64(){digits(v.unsigned_abs())+u64::from(v<0)}else if let Some(v)=n.as_u64(){digits(v)}else{n.to_string().len()as u64};total=total.saturating_add(extent);},
      Frame::Value(Value::String(v))=>total=total.saturating_add(json_string_extent(v)),
      Frame::Value(Value::Array(v))=>{total=total.saturating_add(2).saturating_add(v.len().saturating_sub(1)as u64);agenda.push(Frame::Array(v.iter()));},
      Frame::Value(Value::Object(v))=>{total=total.saturating_add(2).saturating_add(v.len().saturating_sub(1)as u64).saturating_add(v.len()as u64);agenda.push(Frame::Object(v.iter()));},
      Frame::Array(mut v)=>if let Some(next)=v.next(){agenda.push(Frame::Array(v));agenda.push(Frame::Value(next));},
      Frame::Object(mut v)=>if let Some((key,next))=v.next(){total=total.saturating_add(json_string_extent(key));agenda.push(Frame::Object(v));agenda.push(Frame::Value(next));},
    }
 }
 total
}
pub fn json_rows_wire_extent(rows:&[Value])->u64{
 rows.iter().map(json_wire_extent).fold(2u64.saturating_add(rows.len().saturating_sub(1)as u64),u64::saturating_add)
}
