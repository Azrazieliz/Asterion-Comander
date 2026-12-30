//! Estimate the live JSON projection of a serializable native state without
//! allocating that projection. The accounting matches the existing resource
//! model's object/child costs and conservatively includes array growth.
use serde::{Serialize,Serializer,ser::{self,SerializeSeq,SerializeTuple,SerializeTupleStruct,SerializeTupleVariant,SerializeMap,SerializeStruct,SerializeStructVariant}};
use std::fmt;
#[derive(Debug)]
struct ExtentError(String);
impl fmt::Display for ExtentError{fn fmt(&self,f:&mut fmt::Formatter<'_>)->fmt::Result{f.write_str(&self.0)}}
impl std::error::Error for ExtentError{}
impl ser::Error for ExtentError{fn custom<T:fmt::Display>(msg:T)->Self{Self(msg.to_string())}}
type R<T>=Result<T,ExtentError>;
fn add(a:u64,b:u64)->R<u64>{a.checked_add(b).ok_or_else(||ExtentError("E_RESOURCE: native serialized resident extent overflow".into()))}
fn mul(a:u64,b:u64)->R<u64>{a.checked_mul(b).ok_or_else(||ExtentError("E_RESOURCE: native serialized resident extent overflow".into()))}
fn string(s:&str)->R<u64>{add(64,s.len() as u64)}
fn object_field(bytes:u64,key:u64,value:u64)->R<u64>{add(add(add(bytes,256)?,key)?,value)}
#[derive(Clone,Copy)]
struct Measure{depth:u64}
impl Measure{
 fn child(self)->R<Self>{let depth=add(self.depth,1)?;if depth>256{return Err(ExtentError("E_RESOURCE: engineering JSON stack admission".into()));}Ok(Self{depth})}
 fn array(self,variant:Option<&'static str>,declared:Option<usize>)->R<Array>{let depth=if variant.is_some(){self.child()?}else{self};Ok(Array{child:depth.child()?,bytes:64,count:0,variant,declared})}
 fn object(self,variant:Option<&'static str>)->R<Object>{let depth=if variant.is_some(){self.child()?}else{self};Ok(Object{child:depth.child()?,bytes:1088,pending_key:None,variant})}
}
struct Array{child:Measure,bytes:u64,count:u64,variant:Option<&'static str>,declared:Option<usize>}
impl Array{
 fn item<T:Serialize+?Sized>(&mut self,value:&T)->R<()>{self.count=add(self.count,1)?;self.bytes=add(self.bytes,value.serialize(self.child)?)?;Ok(())}
 fn finish(self)->R<u64>{
  // Vec growth may reserve more slots than the exact element count;
  // no reservation is charged for an actually empty array.
  let slots=if self.declared.is_some_and(|n|n as u64==self.count){self.count}else if self.count==0{0}else{mul(self.count,2)?.max(4)};
  let total=add(self.bytes,mul(slots,64)?)?;
  if let Some(key)=self.variant{object_field(1088,key.len()as u64,total)}else{Ok(total)}
 }
}
impl SerializeSeq for Array{type Ok=u64;type Error=ExtentError;fn serialize_element<T:Serialize+?Sized>(&mut self,value:&T)->R<()>{self.item(value)}fn end(self)->R<u64>{self.finish()}}
impl SerializeTuple for Array{type Ok=u64;type Error=ExtentError;fn serialize_element<T:Serialize+?Sized>(&mut self,value:&T)->R<()>{self.item(value)}fn end(self)->R<u64>{self.finish()}}
impl SerializeTupleStruct for Array{type Ok=u64;type Error=ExtentError;fn serialize_field<T:Serialize+?Sized>(&mut self,value:&T)->R<()>{self.item(value)}fn end(self)->R<u64>{self.finish()}}
impl SerializeTupleVariant for Array{type Ok=u64;type Error=ExtentError;fn serialize_field<T:Serialize+?Sized>(&mut self,value:&T)->R<()>{self.item(value)}fn end(self)->R<u64>{self.finish()}}
struct Object{child:Measure,bytes:u64,pending_key:Option<u64>,variant:Option<&'static str>}
impl Object{
 fn field<T:Serialize+?Sized>(&mut self,key:&str,value:&T)->R<()>{self.bytes=object_field(self.bytes,key.len()as u64,value.serialize(self.child)?)?;Ok(())}
 fn finish(self)->R<u64>{if self.pending_key.is_some(){return Err(ExtentError("E_RESOURCE: incomplete serialized map".into()));}if let Some(key)=self.variant{object_field(1088,key.len()as u64,self.bytes)}else{Ok(self.bytes)}}
}
impl SerializeMap for Object{
 type Ok=u64;type Error=ExtentError;
 fn serialize_key<T:Serialize+?Sized>(&mut self,key:&T)->R<()>{if self.pending_key.is_some(){return Err(ExtentError("E_RESOURCE: incomplete serialized map".into()));}self.pending_key=Some(key.serialize(self.child)?);Ok(())}
 fn serialize_value<T:Serialize+?Sized>(&mut self,value:&T)->R<()>{let key=self.pending_key.take().ok_or_else(||ExtentError("E_RESOURCE: serialized map key missing".into()))?;self.bytes=object_field(self.bytes,key,value.serialize(self.child)?)?;Ok(())}
 fn end(self)->R<u64>{self.finish()}
}
impl SerializeStruct for Object{type Ok=u64;type Error=ExtentError;fn serialize_field<T:Serialize+?Sized>(&mut self,key:&'static str,value:&T)->R<()>{self.field(key,value)}fn end(self)->R<u64>{self.finish()}}
impl SerializeStructVariant for Object{type Ok=u64;type Error=ExtentError;fn serialize_field<T:Serialize+?Sized>(&mut self,key:&'static str,value:&T)->R<()>{self.field(key,value)}fn end(self)->R<u64>{self.finish()}}
impl Serializer for Measure{
 type Ok=u64;type Error=ExtentError;type SerializeSeq=Array;type SerializeTuple=Array;type SerializeTupleStruct=Array;type SerializeTupleVariant=Array;type SerializeMap=Object;type SerializeStruct=Object;type SerializeStructVariant=Object;
 fn serialize_bool(self,_:bool)->R<u64>{Ok(64)}
 fn serialize_i8(self,_:i8)->R<u64>{Ok(64)}fn serialize_i16(self,_:i16)->R<u64>{Ok(64)}fn serialize_i32(self,_:i32)->R<u64>{Ok(64)}fn serialize_i64(self,_:i64)->R<u64>{Ok(64)}fn serialize_i128(self,_:i128)->R<u64>{Ok(64)}
 fn serialize_u8(self,_:u8)->R<u64>{Ok(64)}fn serialize_u16(self,_:u16)->R<u64>{Ok(64)}fn serialize_u32(self,_:u32)->R<u64>{Ok(64)}fn serialize_u64(self,_:u64)->R<u64>{Ok(64)}fn serialize_u128(self,_:u128)->R<u64>{Ok(64)}
 fn serialize_f32(self,_:f32)->R<u64>{Ok(64)}fn serialize_f64(self,_:f64)->R<u64>{Ok(64)}
 fn serialize_char(self,v:char)->R<u64>{add(64,v.len_utf8()as u64)}
 fn serialize_str(self,v:&str)->R<u64>{string(v)}
 fn serialize_bytes(self,v:&[u8])->R<u64>{let _=self.child()?;let n=v.len()as u64;let slots=if n==0{0}else{mul(n,2)?.max(4)};add(add(64,mul(n,64)?)?,mul(slots,64)?)}
 fn serialize_none(self)->R<u64>{Ok(64)}fn serialize_some<T:Serialize+?Sized>(self,v:&T)->R<u64>{v.serialize(self)}
 fn serialize_unit(self)->R<u64>{Ok(64)}fn serialize_unit_struct(self,_:&'static str)->R<u64>{Ok(64)}
 fn serialize_unit_variant(self,_:&'static str,_:u32,v:&'static str)->R<u64>{string(v)}
 fn serialize_newtype_struct<T:Serialize+?Sized>(self,_:&'static str,v:&T)->R<u64>{v.serialize(self)}
 fn serialize_newtype_variant<T:Serialize+?Sized>(self,_:&'static str,_:u32,key:&'static str,v:&T)->R<u64>{object_field(1088,key.len()as u64,v.serialize(self.child()?)?)}
 fn serialize_seq(self,len:Option<usize>)->R<Array>{self.array(None,len)}
 fn serialize_tuple(self,len:usize)->R<Array>{self.array(None,Some(len))}
 fn serialize_tuple_struct(self,_:&'static str,len:usize)->R<Array>{self.array(None,Some(len))}
 fn serialize_tuple_variant(self,_:&'static str,_:u32,key:&'static str,len:usize)->R<Array>{self.array(Some(key),Some(len))}
 fn serialize_map(self,_:Option<usize>)->R<Object>{self.object(None)}
 fn serialize_struct(self,_:&'static str,_:usize)->R<Object>{self.object(None)}
 fn serialize_struct_variant(self,_:&'static str,_:u32,key:&'static str,_:usize)->R<Object>{self.object(Some(key))}
 fn collect_str<T:fmt::Display+?Sized>(self,v:&T)->R<u64>{
  struct Counter(u64);
  impl fmt::Write for Counter{fn write_str(&mut self,s:&str)->fmt::Result{self.0=self.0.checked_add(s.len()as u64).ok_or(fmt::Error)?;Ok(())}}
  let mut count=Counter(0);fmt::write(&mut count,format_args!("{v}")).map_err(|_|ExtentError("E_RESOURCE: native display extent".into()))?;add(64,count.0)
 }
}
pub(super) fn estimate<T:Serialize+?Sized>(value:&T)->Result<u64,String>{value.serialize(Measure{depth:0}).map_err(|e|e.to_string())}
