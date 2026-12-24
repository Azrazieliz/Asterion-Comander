//! Materialize a qualified source-derived callable as an actual WP09 native
//! portable executable body. The canonical immutable program dispatch ABI
//! is compiled/executed by the existing Wasm sandbox; its only native request
//! is bound to the exact qualified program semantic ID. Independent retained
//! qualification regressions are replayed through that portable body before
//! returning a typed native package construction delta. No signing key,
//! package path, production activation or publication is requested here.
use super::{analysis,digest,nonempty,resident_bytes,source_projection,source_successor};
use asterion_store::{native_program,native_session,neutral::{cbor,identity::{Digest,NamespaceId,SemanticId},ChunkKind},operative::{self,sandbox::{self,NativeCalls,Policy}}};
use serde_json::{json,Value};
use std::{collections::BTreeMap,str::FromStr,sync::{Arc,atomic::{AtomicBool,Ordering}},time::Duration};
fn uleb(mut n:usize)->Vec<u8>{let mut out=vec![];loop{let v=(n&127)as u8;n>>=7;out.push(if n==0{v}else{v|128});if n==0{return out;}}}
fn sleb(mut n:i64)->Vec<u8>{let mut out=vec![];loop{let v=(n&127)as u8;n>>=7;let done=(n==0&&v&64==0)||(n== -1&&v&64!=0);out.push(if done{v}else{v|128});if done{return out;}}}
fn name(v:&str)->Vec<u8>{let mut out=uleb(v.len());out.extend(v.as_bytes());out}
fn cnst(op:u8,n:i64)->Vec<u8>{let mut v=vec![op];v.extend(sleb(n));v}
fn unary(op:u8,n:usize)->Vec<u8>{let mut v=vec![op];v.extend(uleb(n));v}
fn section(module:&mut Vec<u8>,kind:u8,payload:Vec<u8>){module.push(kind);module.extend(uleb(payload.len()));module.extend(payload);}
fn function_type(parameters:&[u8],results:&[u8])->Vec<u8>{let mut out=vec![0x60];out.extend(uleb(parameters.len()));out.extend(parameters);out.extend(uleb(results.len()));out.extend(results);out}
fn text(v:&str)->Vec<u8>{let mut head=if v.len()<24{vec![0x60+v.len()as u8]}else if v.len()<=255{vec![0x78,v.len()as u8]}else{let mut b=vec![0x79];b.extend((v.len()as u16).to_be_bytes());b};head.extend(v.as_bytes());head}
/// Native Rust implementation of the original WP09 immutable native.program
/// dispatcher layout (canonical CBOR envelope, bounded memory grow, pure
/// finite host ABI). The caller must validate semantic ID ownership first.
fn dispatcher(program:&str,maximum:usize)->Result<Vec<u8>,String>{
 if maximum==0||maximum>=i32::MAX as usize-1024{return Err("E_RESOURCE: native portable input extent".into());}
 let mut prefix=vec![0xa3];prefix.extend(text("inputs"));let mut suffix=text("kernel");suffix.extend(text("native.program"));suffix.extend(text("program"));suffix.extend(text(program));let size=prefix.len()+suffix.len();let initial=(size+65535)/65536;let pages=(size+maximum+65535)/65536;let mut module=b"\0asm\x01\0\0\0".to_vec();
 let x=0x7f;let y=0x7e;let types=[function_type(&[x],&[y]),function_type(&[x,y,x,x],&[x]),function_type(&[y],&[x]),function_type(&[x,x],&[x]),function_type(&[x],&[x])];let mut payload=uleb(types.len());for t in types{payload.extend(t);}section(&mut module,1,payload);
 let mut imports=uleb(5);for (i,signature) in [("length",0),("read",1),("allocate",2),("write",1),("request",3)]{imports.extend(name(sandbox::ABI));imports.extend(name(i));imports.push(0);imports.extend(uleb(signature));}section(&mut module,2,imports);section(&mut module,3,vec![1,4]);let mut memory=vec![1,1];memory.extend(uleb(initial));memory.extend(uleb(pages));section(&mut module,5,memory);
 let mut exports=vec![2];exports.extend(name("memory"));exports.extend([2,0]);exports.extend(name("run"));exports.extend([0,5]);section(&mut module,7,exports);
 let c=|v:i64|cnst(0x41,v);let i=|v:usize|cnst(0x41,v as i64);let l=|v:usize|cnst(0x42,v as i64);let call=|v|unary(0x10,v);let get=|v|unary(0x20,v);let set=|v|unary(0x21,v);
 let mut code=vec![1,2,0x7f];macro_rules! add{($($bytes:expr),+)=>{$(code.extend($bytes);)+};}
 add!(i(1),call(0),l(maximum),[0x56,0x04,0x40],c(-1),[0x0f,0x0b]);
 add!(i(1),call(0),[0xa7],set(1));add!(get(1),i(size+65535),[0x6a],i(16),[0x76],set(2));
 add!(get(2),[0x3f,0,0x4b,0x04,0x40]);add!(get(2),[0x3f,0,0x6b,0x40,0],c(-1),[0x46,0x04,0x40],c(-1),[0x0f,0x0b,0x0b]);
 add!(i(prefix.len()),get(1),[0x6a],i(prefix.len()),i(suffix.len()),[0xfc,0x0a,0,0]);
 add!(i(1),l(0),i(prefix.len()),get(1),call(1),[0x1a]);
 add!(get(1),i(size),[0x6a,0xad],call(2),set(2));add!(get(2),l(0),i(0),get(1),i(size),[0x6a],call(3),[0x1a]);add!(i(2),get(2),call(4),[0x0b]);
 let mut body=vec![1];body.extend(uleb(code.len()));body.extend(code);section(&mut module,10,body);
 let mut data=vec![2,0];data.extend(i(0));data.push(0x0b);data.extend(uleb(prefix.len()));data.extend(&prefix);data.push(0);data.extend(i(prefix.len()));data.push(0x0b);data.extend(uleb(suffix.len()));data.extend(suffix);section(&mut module,11,data);Ok(module)
}
struct BoundProgram{identity:String,program:Arc<Value>}
impl NativeCalls for BoundProgram{
 fn call(&mut self,_:u32,_:&[u8],_:u64,_:&AtomicBool)->asterion_store::Result<(Vec<u8>,u64)>{Err("E_PERMISSION: bounded owned portable program request required".into())}
 fn call_bounded(&mut self,kind:u32,input:&[u8],maximum_work:u64,maximum_memory:u64,cancel:&AtomicBool)->asterion_store::Result<(Vec<u8>,u64)>{
  if kind!=2{return Err("E_PERMISSION: isolated portable component may only execute its immutable owned native program".into());}let mut b=operative::Budget::new(operative::Limits{work:maximum_work,memory_bytes:maximum_memory,output_bytes:maximum_memory/4,read_bytes:maximum_memory,depth:128,branches:maximum_work},cancel);
  b.charge(input.len()as u64/16+1,0)?;let decoded=cbor::decode_bounded(input,Default::default(),usize::try_from(maximum_memory/4)?)?;let q=native_session::projection(&decoded)?;
  if q.as_object().is_none_or(|o|o.len()!=3)||q["kernel"]!="native.program"||q["program"]!=self.identity||q.get("inputs").is_none(){return Err("E_PERMISSION: portable immutable source program identity substitution".into());}
  let value=native_program::execute(&self.program,&q["inputs"],&mut b,&mut |_,_,_,_|Err("E_PERMISSION: isolated qualified portable program has no ambient native effect authority".into()))?;
  let encoded=cbor::encode(&native_session::native_value(&value)?,Default::default())?;b.charge(encoded.len()as u64/16+1,0)?;Ok((encoded,b.work))
 }
}
struct Done(Arc<AtomicBool>);impl Drop for Done{fn drop(&mut self){self.0.store(true,Ordering::Release);}}
fn portable_replays(wasm:&[u8],hash:&str,program_id:&str,program:&Value,cases:&[Value],maximum:usize,memory:u64,mut steps:u64,mut work:u64,parent:&AtomicBool)->Result<Vec<Value>,String>{
 let program=Arc::new(program.clone());let signal=Arc::new(AtomicBool::new(parent.load(Ordering::Acquire)));let done=Arc::new(AtomicBool::new(false));let waiter=signal.clone();let finished=done.clone();
 std::thread::scope(|scope|{let _done=Done(done.clone());scope.spawn(move||while !finished.load(Ordering::Acquire){if parent.load(Ordering::Acquire){waiter.store(true,Ordering::Release);break;}std::thread::sleep(Duration::from_millis(2));});let result=(||->Result<Vec<Value>,String>{let mut out=vec![];for row in cases{if signal.load(Ordering::Acquire){return Err("E_CANCELLED: native portable source qualification replay".into());}if steps==0||work<2048{return Err("E_RESOURCE: native portable source regression work grant exhausted".into());}
   let input=cbor::encode(&native_session::native_value(&row["input"]).map_err(|e|e.to_string())?,Default::default()).map_err(|e|e.to_string())?;if input.len()>maximum{return Err("E_RESOURCE: actual independently qualified source input exceeds portable signed input extent".into());}
   let policy=Policy{module_bytes:wasm.len(),wasm_memory:((maximum+1024+65535)/65536)*65536,handle_bytes:(memory/8)as usize,handles:16,output_bytes:(memory/16)as usize,fuel:steps,host_work:work,request_work:work.saturating_sub(1024),allowed_imports:["length","read","allocate","write","request"].into_iter().map(str::to_owned).collect(),seed:[0;32],total_memory:(memory/2)as usize,runtime_reservation:8<<20};
   let actual=sandbox::invoke(wasm,hash,"run",vec![input],policy,Box::new(BoundProgram{identity:program_id.to_owned(),program:program.clone()}),signal.clone()).map_err(|e|e.to_string())?;
   steps=steps.checked_sub(actual.receipt["fuel"].as_u64().ok_or("E_EVIDENCE: actual portable Wasm fuel receipt")?.max(1)).ok_or("E_RESOURCE: native portable fuel settlement")?;work=work.checked_sub(actual.receipt["hostWork"].as_u64().ok_or("E_EVIDENCE: actual portable native work receipt")?).ok_or("E_RESOURCE: native portable work settlement")?;
   let output=native_session::projection(&cbor::decode_bounded(&actual.bytes,Default::default(),(memory/8)as usize).map_err(|e|e.to_string())?).map_err(|e|e.to_string())?;out.push(json!({"sourceRoot":row["sourceRoot"],"expectedIndependent":row["expected"],"actualPortableExecutableOutput":output["result"],"actualWasmNativeDispatchReceipt":actual.receipt,"matched":output==json!({"result":row["expected"]})}));
  }Ok(out)})();done.store(true,Ordering::Release);result})
}
fn role(domain:&str,name:&str,schema:&str,kind:&str)->Value{json!({"semantic_id":format!("asterion:control/{domain}/{name}"),"native_type":format!("asterion:source-component/{kind}"),"schema_revision":schema,"shape":[],"unit":null,"frame":null,"orientation":null,"range":{"lower":null,"upper":null},"statuses":["known"]})}
pub(super) fn construct(q:&Value,cancel:&AtomicBool)->Result<Value,String>{
 let component=nonempty(q,"componentId")?;let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(128<<20);if memory<64<<20||resident_bytes(q)?.saturating_mul(2)>memory{return Err("E_RESOURCE: native portable component qualification workspace".into());}
 let namespace=NamespaceId::from_str(&nonempty(q,"namespace")?).map_err(|e|e.to_string())?;let program_id=SemanticId::from_str(&nonempty(q,"programId")?).map_err(|e|e.to_string())?;let mechanism=SemanticId::from_str(&nonempty(q,"mechanismId")?).map_err(|e|e.to_string())?;if program_id.namespace!=namespace||mechanism.namespace!=namespace||program_id==mechanism{return Err("E_SCOPE: native portable candidate semantic identities must be distinct in exact owner namespace".into());}
 let operation=nonempty(q,"exportOperation")?;if operation=="asterion.profile"||operation.len()>128||!operation.bytes().all(|v|v.is_ascii_alphanumeric()||matches!(v,b'.'|b'-'|b'_')){return Err("E_SCOPE: isolated native source component export identity".into());}
 let maximum=q["maximumInputBytes"].as_u64().filter(|v|*v>0&&*v<=memory/16).ok_or("E_RESOURCE: owner-granted portable input extent")? as usize;
 // Use the ordinary source succession verifier to check exact sealed source,
 // verifier revision and all independent retained qualification observations.
 // Do not duplicate or bypass the trusted qualification implementation.
 let mut check=q.clone();check["operation"]=json!("cognition.engineering.source_successor.verify");let prior=source_successor::execute(&check,cancel)?;if prior["allPassed"]!=true{return Ok(json!({"state":"portable-source-component-prior-qualification-rejected","actualOriginalQualificationReplay":prior,"activationAuthorized":false,"publicationAuthorized":false}));}
 let qualified=&q["qualifiedComponent"]["body"];let mut program=qualified["program"].clone();program["body"]=json!({"op":"record","fields":{"result":program["body"].clone()}});analysis::pure_closed(&program)?;let portable_digest=digest("control.engineering.source",&program)?;let pid=program_id.to_string();let mid=mechanism.to_string();let bytes=dispatcher(&pid,maximum)?;let wasm_hash=asterion_store::persistence::hash(&bytes);let native_chunk=Digest::chunk(ChunkKind::NATIVE,&bytes).to_string();let cases=qualified["regressionCases"].as_array().ok_or("E_EVIDENCE: portable component retained independent regressions")?;
 let step=q["grant"]["steps"].as_u64().unwrap_or(100000).checked_sub(prior["receipt"]["nativeSteps"].as_u64().ok_or("E_EVIDENCE: original qualified component replay steps")?).ok_or("E_RESOURCE: portable component verification step grant")?;let work=q["grant"]["primitiveWork"].as_u64().unwrap_or(10000000).checked_sub(prior["receipt"]["nativePrimitiveWork"].as_u64().ok_or("E_EVIDENCE: original qualified component replay work")?).ok_or("E_RESOURCE: portable component verification work grant")?;
 let observed=portable_replays(&bytes,&wasm_hash,&pid,&program,cases,maximum,memory,step,work,cancel)?;if observed.iter().any(|r|r["matched"]!=true){return Ok(json!({"state":"portable-source-component-regression-observed","actualPortableExecutableReplay":observed,"activationAuthorized":false,"publicationAuthorized":false}));}
 let projection=&qualified["latestIndependentReferenceIdentity"]["inputProjection"];source_projection::validate(projection)?;let shape=&projection["shape"];let fields=shape["fields"].as_object().ok_or("E_SCOPE: native portable source component named input representation")?;let schema=digest("control.engineering.portable-source-input-contract",projection)?;let inputs=fields.iter().map(|(name,shape)|(name.clone(),role("source-input",name,&schema,shape["kind"].as_str().unwrap_or("native")))).collect::<BTreeMap<_,_>>();let pre=fields.keys().filter(|k|!source_projection::record_field_optional(shape,k)).map(|k|json!({"op":"present","value":{"path":format!("/{}",analysis::escape(k))}})).collect::<Vec<_>>();
 let contract=json!({"id":format!("asterion.control.qualified-source.{operation}/1"),"version":1,"owner_revision":"self","inputs":inputs,"outputs":{"result":role("source-output","result",&portable_digest,"native")},"effects":[],"preconditions":pre,"postconditions":[],"numeric_policy":"strict-reference-v1","fidelity":{},"reference_checks":[q["qualifiedComponent"]["digest"]],"applicability":format!("owner-qualified-isolated-source-component:{component}")});let _:operative::contracts::Contract=serde_json::from_value(contract.clone()).map_err(|e|e.to_string())?;
 let program_record=json!({"id":pid,"kind":"Object","type":"owned:native-program","payload":program});let mechanism_record=json!({"id":mid,"kind":"Mechanism","type":"owned:program-closure","payload":{"contract":contract,"entry":"run","body":{"chunk":native_chunk,"bytes":bytes.len(),"kind":6},"bodySha256":wasm_hash,"abi":sandbox::ABI,"imports":["length","read","allocate","write","request"],"program":pid,"numericalPolicy":"strict-reference-v1","mode":"deterministic","origin":"asterion-developed","effects":[],"sourceQualificationDigest":q["qualifiedComponent"]["digest"],"sourceInputProjection":projection}});
 let delta=json!({"namespace":namespace.to_string(),"records":{"objects":{(pid.clone()):program_record},"mechanisms":{(mid.clone()):mechanism_record}},"chunks":[{"kind":6,"bytes":bytes,"expectedSha256":wasm_hash,"expectedDigest":native_chunk}],"exports":{(operation):{"object":mid,"contract":contract,"policy":{"purpose":"owner-qualified-isolated-source-component","delegable":false,"productionActivationAuthorized":false}}}});
 Ok(json!({"schema":"asterion.control.portable-qualified-source-component/1","state":"native-portable-source-component-body-qualified","componentId":component,"sourceQualificationDigest":q["qualifiedComponent"]["digest"],"originalQualifiedSourceProgramDigest":qualified["programDigest"],"portableWrappedProgramDigest":portable_digest,"actualWasmBodyCompiledAndInvoked":true,"actualOriginalQualificationReplay":prior,"actualIndependentPortableExecutableReplay":observed,"nativePackageConstructionDelta":delta,"existingOwnerAuthorizedNativeMaterializerRequired":true,"signedPackageActuallyConstructed":false,"signingAuthorityUsed":false,"publicationAuthorized":false,"activationAuthorized":false,"productionKernelActivated":false}))
}
