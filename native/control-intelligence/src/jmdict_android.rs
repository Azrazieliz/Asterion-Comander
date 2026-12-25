//! The Java supplier has no path or network capability. Only approved
//! immutable APK-asset identifiers and bounded byte counts cross the JNI.
use control_language_structure::jmdict_asset_lookup::{self,Piece};
use jni::{JNIEnv,objects::{JClass,JObject,JString,JByteArray,JValue},sys::{jint,jlong,jstring}};
use serde_json::json;use std::{io,sync::atomic::AtomicBool};
#[no_mangle]pub extern "system" fn Java_com_asterion_control_NativeDictionaryAssets_lookupNative(mut env:JNIEnv,_:JClass,supplier:JObject,pin:JString,language:JString,word:JString,memory:jlong,limit:jint)->jstring{
 let work=std::panic::catch_unwind(std::panic::AssertUnwindSafe(||->Result<serde_json::Value,String>{
 let pin:String=env.get_string(&pin).map_err(|e|e.to_string())?.into();let lang:String=env.get_string(&language).map_err(|e|e.to_string())?.into();let word:String=env.get_string(&word).map_err(|e|e.to_string())?.into();
 jmdict_asset_lookup::lookup(|piece,bound|{
 let fail=|_|io::Error::new(io::ErrorKind::InvalidData,"E_SOURCE: unavailable or cancelled authorized dictionary asset");let (kind,index)=match piece{Piece::Manifest=>(0,0),Piece::Index(i)=>(1,i as i32),Piece::Records(i)=>(2,i as i32)};
 let cap=i32::try_from(bound).map_err(|_|io::Error::new(io::ErrorKind::InvalidData,"dictionary shard size"))?;
 let obj=env.call_method(&supplier,"read","(III)[B",&[JValue::Int(kind),JValue::Int(index),JValue::Int(cap)]).and_then(|v|v.l());
 let obj=match obj{Ok(o)=>o,Err(e)=>{let _=env.exception_clear();return Err(fail(e));}};let bytes=JByteArray::from(obj);
 if bytes.is_null()||env.get_array_length(&bytes).map_err(fail)? as u64>bound{return Err(io::Error::new(io::ErrorKind::InvalidData,"dictionary resource unavailable or exceeds grant"));}
 let out=env.convert_byte_array(&bytes).map_err(fail);env.delete_local_ref(bytes).map_err(fail)?;out
 },&pin,&lang,&word,u64::try_from(memory).map_err(|_|"invalid grant")?,usize::try_from(limit).map_err(|_|"invalid limit")?,&AtomicBool::new(false))
 }));let envelope=match work{Ok(Ok(v))=>json!({"ok":true,"result":v}),Ok(Err(e))=>json!({"ok":false,"error":e}),Err(_)=>json!({"ok":false,"error":"E_INTERNAL: contained dictionary resource failure"})};
 env.new_string(envelope.to_string()).map(|r|r.into_raw()).unwrap_or(std::ptr::null_mut())
}
