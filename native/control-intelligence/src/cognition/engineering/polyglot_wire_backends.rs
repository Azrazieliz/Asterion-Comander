//! One exact transport representation for actual native component interfaces.
//! Language wrappers only convert this value algebra to the existing native
//! source compiler's runtime ABI. No task-specific code is generated here.
use super::*;
#[path="polyglot_nested_worker_lowering.rs"] mod nested_worker;
pub(super) fn lower_nested(p:&Value,language:&str,ports:&BTreeMap<String,String>,caller:&str,coordinator:&str)->Result<(Vec<Value>,Value),String>{nested_worker::lower(p,language,ports,caller,coordinator)}
const MAX:usize=16*1024*1024;const DEPTH:usize=96;const ITEMS:usize=1_000_000;
pub(super) fn abi()->Value{json!({"schema":"asterion.control.canonical-component-wire/2","valueProfile":"exact signed i64, negotiated unsigned u64 and finite binary64, Boolean, null, strict UTF-8 strings, arrays, string-key records","unsignedInteger":"tag 7, canonical values above signed i64 maximum, unsigned 64-bit big-endian","finiteFloat":"tag 8, finite IEEE-754 binary64 bits, canonical positive zero","integer":"tag 3, signed two's-complement 64-bit big-endian","nullTag":0,"falseTag":1,"trueTag":2,"stringTag":4,"arrayTag":5,"recordTag":6,"length":"unsigned 32-bit big-endian","recordOrder":"ascending UTF-8 key bytes; duplicate keys rejected","request":"one complete encoded value on stdin","response":"single status byte (0 success, 1 component failure) followed by one complete encoded value","actualMaximumFrameBytes":MAX,"actualMaximumDepth":DEPTH,"actualMaximumCollectionItems":ITEMS,"floatingPointCrossRuntimeAbiEstablished":false,"actualHostCodecExecutionEstablished":false})}
fn n(out:&mut Vec<u8>,n:usize)->Result<(),String>{let n=u32::try_from(n).map_err(|_|"E_RESOURCE: native component wire extent")?;out.extend(n.to_be_bytes());Ok(())}
fn bytes(out:&mut Vec<u8>,s:&str)->Result<(),String>{n(out,s.len())?;out.extend(s.as_bytes());Ok(())}
fn encode(v:&Value,out:&mut Vec<u8>,d:usize)->Result<(),String>{if d>DEPTH||out.len()>MAX{return Err("E_RESOURCE: exact component wire frame extent".into());}match v{Value::Null=>out.push(0),Value::Bool(false)=>out.push(1),Value::Bool(true)=>out.push(2),Value::Number(x)=>{if let Some(n)=x.as_i64(){out.push(3);out.extend(n.to_be_bytes());}else if let Some(n)=x.as_u64(){out.push(7);out.extend(n.to_be_bytes());}else{let n=x.as_f64().filter(|v|v.is_finite()).ok_or("E_TYPE: exact finite binary64 wire data")?;out.push(8);out.extend((if n==0.0{0u64}else{n.to_bits()}).to_be_bytes());}},Value::String(s)=>{out.push(4);bytes(out,s)?;},Value::Array(a)=>{if a.len()>ITEMS{return Err("E_RESOURCE: wire array extent".into());}out.push(5);n(out,a.len())?;for v in a{encode(v,out,d+1)?;}},Value::Object(o)=>{if o.len()>ITEMS{return Err("E_RESOURCE: wire record extent".into());}out.push(6);n(out,o.len())?;let mut keys=o.keys().collect::<Vec<_>>();keys.sort();for k in keys{bytes(out,k)?;encode(&o[k],out,d+1)?;}}}if out.len()>MAX{return Err("E_RESOURCE: exact component wire frame extent".into());}Ok(())}
struct Read<'a>{bytes:&'a[u8],at:usize}
impl Read<'_>{fn take(&mut self,n:usize)->Result<&[u8],String>{let end=self.at.checked_add(n).ok_or("E_RESOURCE: wire extent")?;let data=self.bytes.get(self.at..end).ok_or("E_TYPE: truncated component wire")?;self.at=end;Ok(data)}fn u32(&mut self)->Result<usize,String>{Ok(u32::from_be_bytes(self.take(4)?.try_into().unwrap())as usize)}fn string(&mut self)->Result<String,String>{let n=self.u32()?;String::from_utf8(self.take(n)?.to_vec()).map_err(|_|"E_TYPE: strict component wire UTF-8".into())}fn value(&mut self,d:usize)->Result<Value,String>{if d>DEPTH{return Err("E_RESOURCE: component wire depth".into());}Ok(match self.take(1)?[0]{0=>Value::Null,1=>json!(false),2=>json!(true),3=>json!(i64::from_be_bytes(self.take(8)?.try_into().unwrap())),7=>{let n=u64::from_be_bytes(self.take(8)?.try_into().unwrap());if n<=i64::MAX as u64{return Err("E_TYPE: noncanonical unsigned component wire".into());}json!(n)},8=>{let bits=u64::from_be_bytes(self.take(8)?.try_into().unwrap());let n=f64::from_bits(bits);if !n.is_finite()||bits==(-0.0f64).to_bits(){return Err("E_TYPE: noncanonical finite component wire".into());}json!(n)},4=>json!(self.string()?),5=>{let n=self.u32()?;if n>ITEMS||n>self.bytes.len()-self.at{return Err("E_RESOURCE: component wire array count".into());}Value::Array((0..n).map(|_|self.value(d+1)).collect::<Result<Vec<_>,_>>()?)},6=>{let n=self.u32()?;if n>ITEMS||n>self.bytes.len().saturating_sub(self.at)/5{return Err("E_RESOURCE: component wire record count".into());}let mut rows=serde_json::Map::new();let mut prior=None::<String>;for _ in 0..n{let k=self.string()?;if prior.as_ref().is_some_and(|p|p.as_bytes()>=k.as_bytes()){return Err("E_TYPE: noncanonical or duplicate component record key".into());}prior=Some(k.clone());rows.insert(k,self.value(d+1)?);}Value::Object(rows)},_=>return Err("E_TYPE: unknown component wire tag".into())})}}
pub(super) fn roundtrip(value:&Value)->Result<Value,String>{let mut frame=vec![];encode(value,&mut frame,0)?;let mut read=Read{bytes:&frame,at:0};let decoded=read.value(0)?;if read.at!=frame.len()||decoded!=*value{return Err("E_INTEGRITY: native component wire changed value".into());}Ok(json!({"exactValueRoundtrip":true,"canonicalFrameBytes":frame.len(),"nativeFrameSha256":asterion_store::persistence::hash(&frame)}))}
pub(super) fn accepts_shape(t:&Value,d:usize)->bool{if d>256{return false;}match t["kind"].as_str(){Some("integer"|"unsignedInteger"|"number"|"boolean"|"string"|"null"|"any")=>true,Some("array")=>accepts_shape(&t["items"],d+1),Some("record")=>t["fields"].as_object().is_some_and(|f|f.values().all(|v|accepts_shape(v,d+1))),Some("union")=>t["options"].as_array().is_some_and(|a|a.iter().all(|v|accepts_shape(v,d+1))),_=>false}}
pub(super) fn extended_numeric(language:&str)->bool{matches!(language,"python"|"javascript"|"typescript"|"rust"|"java"|"kotlin")}
pub(super) fn accepts_language_shape(language:&str,t:&Value)->bool{if extended_numeric(language){return accepts_shape(t,0);}match t["kind"].as_str(){Some("unsignedInteger")=>t["maximum"].as_u64().is_some_and(|n|n<=i64::MAX as u64),Some("number")=>false,Some("array")=>accepts_language_shape(language,&t["items"]),Some("record")=>t["fields"].as_object().is_some_and(|f|f.values().all(|v|accepts_language_shape(language,v))),Some("union")=>t["options"].as_array().is_some_and(|a|a.iter().all(|v|accepts_language_shape(language,v))),_=>accepts_shape(t,0)}}
pub(super) fn accepts_language_value(language:&str,t:&Value)->bool{if extended_numeric(language){return true;}match t{Value::Number(n)=>n.as_i64().is_some(),Value::Array(a)=>a.iter().all(|v|accepts_language_value(language,v)),Value::Object(o)=>o.values().all(|v|accepts_language_value(language,v)),_=>true}}
pub(super) const PY_WIRE:&str=r#"import struct, math
MAX=16*1024*1024; DEPTH=96; ITEMS=1000000

def encode(value):
    out=bytearray()
    def u32(n): out.extend(struct.pack('>I',n))
    def text(s):
        raw=s.encode('utf-8','strict');u32(len(raw));out.extend(raw)
    def put(v,d):
        if d>DEPTH or len(out)>MAX: raise ValueError('wire extent')
        if v is None: out.append(0)
        elif type(v) is bool: out.append(2 if v else 1)
        elif type(v) is int:
            if -(1<<63)<=v<(1<<63):out.append(3);out.extend(struct.pack('>q',v))
            elif (1<<63)<=v<(1<<64):out.append(7);out.extend(struct.pack('>Q',v))
            else:raise ValueError('wire integer extent')
        elif type(v) is float:
            if not math.isfinite(v):raise ValueError('wire finite binary64 required')
            out.append(8);out.extend(struct.pack('>d',0.0 if v==0.0 else v))
        elif type(v) is str: out.append(4);text(v)
        elif type(v) is list:
            if len(v)>ITEMS: raise ValueError('wire array count')
            out.append(5);u32(len(v))
            for x in v: put(x,d+1)
        elif type(v) is dict:
            if len(v)>ITEMS or not all(type(k) is str for k in v): raise ValueError('wire record keys')
            out.append(6);u32(len(v))
            for k in sorted(v,key=lambda x:x.encode('utf-8','strict')): text(k);put(v[k],d+1)
        else: raise ValueError('unsupported exact wire value')
        if len(out)>MAX: raise ValueError('wire frame extent')
    put(value,0);return bytes(out)

def decode(raw):
    if len(raw)>MAX: raise ValueError('wire frame extent')
    at=0
    def take(n):
        nonlocal at
        if n<0 or at+n>len(raw): raise ValueError('truncated wire frame')
        v=raw[at:at+n];at+=n;return v
    def u32(): return struct.unpack('>I',take(4))[0]
    def text(): return take(u32()).decode('utf-8','strict')
    def get(d):
        if d>DEPTH: raise ValueError('wire depth')
        tag=take(1)[0]
        if tag==0:return None
        if tag==1:return False
        if tag==2:return True
        if tag==3:return struct.unpack('>q',take(8))[0]
        if tag==7:
            n=struct.unpack('>Q',take(8))[0]
            if n<(1<<63):raise ValueError('noncanonical unsigned wire')
            return n
        if tag==8:
            data=take(8);n=struct.unpack('>d',data)[0]
            if not math.isfinite(n) or data==struct.pack('>d',-0.0):raise ValueError('noncanonical finite binary64 wire')
            return n
        if tag==4:return text()
        if tag==5:
            n=u32()
            if n>ITEMS or n>len(raw)-at: raise ValueError('wire array count')
            return [get(d+1) for _ in range(n)]
        if tag==6:
            n=u32();r={};prior=None
            if n>ITEMS or n>(len(raw)-at)//5: raise ValueError('wire record count')
            for _ in range(n):
                k=text();kb=k.encode('utf-8','strict')
                if prior is not None and prior>=kb: raise ValueError('noncanonical wire record key')
                prior=kb;r[k]=get(d+1)
            return r
        raise ValueError('unknown wire tag')
    v=get(0)
    if at!=len(raw): raise ValueError('trailing component wire bytes')
    return v
"#;
pub(super) const JS_WIRE:&str=r#"
const WMAX=16*1024*1024,WDEPTH=96,WITEMS=1000000;
const strictText=new TextDecoder('utf-8',{fatal:true,ignoreBOM:true});
function wireText(s){const b=Buffer.from(s,'utf8');if(strictText.decode(b)!==s)throw Error('strict wire UTF-8');return b;}
function wireEncode(value){const chunks=[];let total=0;const push=b=>{total+=b.length;if(total>WMAX)throw Error('wire frame extent');chunks.push(b);};const tag=n=>push(Buffer.from([n]));const size=n=>{const b=Buffer.alloc(4);b.writeUInt32BE(n);push(b);};const text=s=>{const b=wireText(s);size(b.length);push(b);};
 function put(v,d){if(d>WDEPTH)throw Error('wire depth');if(v===null){tag(0);return;}if(v===false){tag(1);return;}if(v===true){tag(2);return;}if(typeof v==='bigint'){const b=Buffer.alloc(8);if(v>=-(1n<<63n)&&v<(1n<<63n)){tag(3);b.writeBigInt64BE(v);}else if(v>=(1n<<63n)&&v<(1n<<64n)){tag(7);b.writeBigUInt64BE(v);}else throw Error('wire integer extent');push(b);return;}if(typeof v==='number'){if(!Number.isFinite(v))throw Error('wire finite binary64 required');tag(8);const b=Buffer.alloc(8);b.writeDoubleBE(v===0?0:v);push(b);return;}if(typeof v==='string'){tag(4);text(v);return;}if(Array.isArray(v)){if(v.length>WITEMS)throw Error('wire array count');tag(5);size(v.length);for(const x of v)put(x,d+1);return;}if(typeof v==='object'&&v!==null){const keys=Object.keys(v).sort((a,b)=>Buffer.compare(wireText(a),wireText(b)));if(keys.length>WITEMS)throw Error('wire record count');tag(6);size(keys.length);for(const k of keys){text(k);put(v[k],d+1);}return;}throw Error('unsupported exact wire value');}
 put(value,0);return Buffer.concat(chunks,total);}
function wireDecode(raw){if(raw.length>WMAX)throw Error('wire frame extent');let at=0;const take=n=>{if(n<0||at+n>raw.length)throw Error('truncated wire frame');const b=raw.subarray(at,at+n);at+=n;return b;};const size=()=>take(4).readUInt32BE();const text=()=>strictText.decode(take(size()));function get(d){if(d>WDEPTH)throw Error('wire depth');switch(take(1)[0]){case 0:return null;case 1:return false;case 2:return true;case 3:return take(8).readBigInt64BE();case 7:{const n=take(8).readBigUInt64BE();if(n<(1n<<63n))throw Error('noncanonical unsigned wire');return n;}case 8:{const n=take(8).readDoubleBE();if(!Number.isFinite(n)||Object.is(n,-0))throw Error('noncanonical finite binary64 wire');return n;}case 4:return text();case 5:{const n=size();if(n>WITEMS||n>raw.length-at)throw Error('wire array count');const a=[];for(let i=0;i<n;i++)a.push(get(d+1));return a;}case 6:{const n=size();if(n>WITEMS||n>Math.floor((raw.length-at)/5))throw Error('wire record count');const r=Object.create(null);let prior=null;for(let i=0;i<n;i++){const k=text(),kb=wireText(k);if(prior!==null&&Buffer.compare(prior,kb)>=0)throw Error('noncanonical wire record key');prior=kb;r[k]=get(d+1);}return r;}default:throw Error('unknown wire tag');}}
 const v=get(0);if(at!==raw.length)throw Error('trailing wire bytes');return v;}
function wireMain(fs,solve){try{const input=fs.readFileSync(0);const answer=solve(wireDecode(input));fs.writeFileSync(1,Buffer.concat([Buffer.from([0]),wireEncode(answer)]));}catch(e){try{fs.writeFileSync(1,Buffer.concat([Buffer.from([1]),wireEncode(String(e).slice(0,4096))]));}catch(_){process.exitCode=2;}}}
"#;
const RUST_WIRE:&str=r#"mod source_program;
use source_program::V;use std::{collections::BTreeMap,io::{self,Read,Write}};
const MAX:usize=16*1024*1024;const DEPTH:usize=96;const ITEMS:usize=1_000_000;
type R<T>=Result<T,String>;
fn put_size(out:&mut Vec<u8>,n:usize)->R<()>{out.extend(u32::try_from(n).map_err(|_|"wire size")?.to_be_bytes());Ok(())}
fn put_text(out:&mut Vec<u8>,s:&str)->R<()>{put_size(out,s.len())?;out.extend(s.as_bytes());Ok(())}
fn put(out:&mut Vec<u8>,v:&V,d:usize)->R<()>{if d>DEPTH||out.len()>MAX{return Err("wire extent".into());}match v{V::Null=>out.push(0),V::Bool(false)=>out.push(1),V::Bool(true)=>out.push(2),V::Int(n)=>{out.push(3);out.extend(n.to_be_bytes());},V::UInt(n)=>{if *n<=i64::MAX as u64{out.push(3);out.extend((*n as i64).to_be_bytes());}else{out.push(7);out.extend(n.to_be_bytes());}},V::Float(bits)=>{let n=f64::from_bits(*bits);if !n.is_finite(){return Err("wire finite binary64 required".into());}out.push(8);out.extend((if n==0.0{0u64}else{*bits}).to_be_bytes());},V::Text(s)=>{out.push(4);put_text(out,s)?;},V::List(a)=>{if a.len()>ITEMS{return Err("wire array count".into());}out.push(5);put_size(out,a.len())?;for x in a{put(out,x,d+1)?;}},V::Record(r)=>{if r.len()>ITEMS{return Err("wire record count".into());}out.push(6);put_size(out,r.len())?;for(k,x)in r{put_text(out,k)?;put(out,x,d+1)?;}}}if out.len()>MAX{return Err("wire frame extent".into());}Ok(())}
struct Reader<'a>{b:&'a[u8],at:usize}impl Reader<'_>{fn take(&mut self,n:usize)->R<&[u8]>{let end=self.at.checked_add(n).ok_or("wire extent")?;let v=self.b.get(self.at..end).ok_or("truncated wire frame")?;self.at=end;Ok(v)}fn size(&mut self)->R<usize>{Ok(u32::from_be_bytes(self.take(4)?.try_into().unwrap())as usize)}fn text(&mut self)->R<String>{let n=self.size()?;String::from_utf8(self.take(n)?.to_vec()).map_err(|_|"strict wire UTF-8".into())}fn value(&mut self,d:usize)->R<V>{if d>DEPTH{return Err("wire depth".into());}Ok(match self.take(1)?[0]{0=>V::Null,1=>V::Bool(false),2=>V::Bool(true),3=>V::Int(i64::from_be_bytes(self.take(8)?.try_into().unwrap())),7=>{let n=u64::from_be_bytes(self.take(8)?.try_into().unwrap());if n<=i64::MAX as u64{return Err("noncanonical unsigned wire".into());}V::UInt(n)},8=>{let bits=u64::from_be_bytes(self.take(8)?.try_into().unwrap());if !f64::from_bits(bits).is_finite()||bits==(-0.0f64).to_bits(){return Err("noncanonical finite binary64 wire".into());}V::Float(bits)},4=>V::Text(self.text()?),5=>{let n=self.size()?;if n>ITEMS||n>self.b.len()-self.at{return Err("wire array count".into());}V::List((0..n).map(|_|self.value(d+1)).collect::<R<Vec<_>>>()?)},6=>{let n=self.size()?;if n>ITEMS||n>(self.b.len()-self.at)/5{return Err("wire record count".into());}let mut r=BTreeMap::new();let mut p=None::<String>;for _ in 0..n{let k=self.text()?;if p.as_ref().is_some_and(|x|x.as_bytes()>=k.as_bytes()){return Err("noncanonical wire record key".into());}p=Some(k.clone());r.insert(k,self.value(d+1)?);}V::Record(r)},_=>return Err("unknown wire tag".into())})}}
fn run()->R<V>{let mut raw=vec![];io::stdin().take((MAX+1)as u64).read_to_end(&mut raw).map_err(|e|e.to_string())?;if raw.len()>MAX{return Err("wire frame extent".into());}let mut r=Reader{b:&raw,at:0};let v=r.value(0)?;if r.at!=raw.len(){return Err("trailing wire bytes".into());}source_program::solve(&v)}
fn main(){let mut out=vec![];match run(){Ok(v)=>{out.push(0);if let Err(e)=put(&mut out,&v,0){out.clear();out.push(1);let _=put(&mut out,&V::Text(e),0);}},Err(e)=>{out.push(1);let _=put(&mut out,&V::Text(e.chars().take(4096).collect()),0);}}if io::stdout().write_all(&out).is_err(){std::process::exit(2);}}
"#;
const GO_WIRE:&str=r#"package main
import("bytes";"encoding/binary";"fmt";"io";"os";"sort";"unicode/utf8")
const wireMax=16*1024*1024;const wireDepth=96;const wireItems=1000000
func wireTake(r *bytes.Reader,n int)[]byte{if n<0||n>r.Len(){panic("truncated wire frame")};b:=make([]byte,n);if _,e:=io.ReadFull(r,b);e!=nil{panic(e)};return b}
func wireSize(r *bytes.Reader)int{return int(binary.BigEndian.Uint32(wireTake(r,4)))}
func wireText(r *bytes.Reader)string{b:=wireTake(r,wireSize(r));if !utf8.Valid(b){panic("strict wire UTF-8")};return string(b)}
func wireRead(r *bytes.Reader,d int)V{if d>wireDepth{panic("wire depth")};switch wireTake(r,1)[0]{case 0:return nil;case 1:return false;case 2:return true;case 3:return int64(binary.BigEndian.Uint64(wireTake(r,8)));case 4:return wireText(r);case 5:n:=wireSize(r);if n>wireItems||n>r.Len(){panic("wire array count")};a:=make([]V,n);for i:=range a{a[i]=wireRead(r,d+1)};return a;case 6:n:=wireSize(r);if n>wireItems||n>r.Len()/5{panic("wire record count")};m:=map[string]V{};var prior string;for i:=0;i<n;i++{key:=wireText(r);if i>0&&prior>=key{panic("noncanonical wire record key")};prior=key;m[key]=wireRead(r,d+1)};return m};panic("unknown wire tag")}
func wirePutSize(w *bytes.Buffer,n int){if n<0||uint64(n)>0xffffffff{panic("wire extent")};var b [4]byte;binary.BigEndian.PutUint32(b[:],uint32(n));w.Write(b[:])}
func wirePutText(w *bytes.Buffer,s string){if !utf8.ValidString(s){panic("strict wire UTF-8")};wirePutSize(w,len(s));w.WriteString(s)}
func wireWrite(w *bytes.Buffer,v V,d int){if d>wireDepth||w.Len()>wireMax{panic("wire extent")};switch x:=v.(type){case nil:w.WriteByte(0);case bool:if x{w.WriteByte(2)}else{w.WriteByte(1)};case int64:w.WriteByte(3);var b [8]byte;binary.BigEndian.PutUint64(b[:],uint64(x));w.Write(b[:]);case int:wireWrite(w,int64(x),d);case string:w.WriteByte(4);wirePutText(w,x);case []V:if len(x)>wireItems{panic("wire array count")};w.WriteByte(5);wirePutSize(w,len(x));for _,a:=range x{wireWrite(w,a,d+1)};case map[string]V:if len(x)>wireItems{panic("wire record count")};w.WriteByte(6);wirePutSize(w,len(x));keys:=make([]string,0,len(x));for k:=range x{keys=append(keys,k)};sort.Strings(keys);for _,k:=range keys{wirePutText(w,k);wireWrite(w,x[k],d+1)};default:panic("unsupported exact wire value")};if w.Len()>wireMax{panic("wire extent")}}
func wireRun()(out []byte){defer func(){if r:=recover();r!=nil{w:=&bytes.Buffer{};w.WriteByte(1);msg:=fmt.Sprint(r);if len(msg)>4096{msg="component failure"};wireWrite(w,msg,0);out=w.Bytes()}}();raw,e:=io.ReadAll(io.LimitReader(os.Stdin,wireMax+1));if e!=nil||len(raw)>wireMax{panic("wire frame extent")};r:=bytes.NewReader(raw);v:=wireRead(r,0);if r.Len()!=0{panic("trailing wire bytes")};a,e:=Solve(v);if e!=nil{panic(e)};w:=&bytes.Buffer{};w.WriteByte(0);wireWrite(w,a,0);return w.Bytes()}
func main(){if _,e:=os.Stdout.Write(wireRun());e!=nil{os.Exit(2)}}
"#;
const JVM_WIRE:&str=r#"import java.io.*;import java.nio.*;import java.nio.charset.*;import java.util.*;
public final class WireWorker {
 static final int MAX=16*1024*1024, DEPTH=96, ITEMS=1000000;
 static byte[] utf8(String s)throws CharacterCodingException{ByteBuffer b=StandardCharsets.UTF_8.newEncoder().onMalformedInput(CodingErrorAction.REPORT).onUnmappableCharacter(CodingErrorAction.REPORT).encode(CharBuffer.wrap(s));byte[] a=new byte[b.remaining()];b.get(a);return a;}
 static String text(DataInputStream r)throws IOException{int n=r.readInt();if(n<0||n>r.available())throw new IOException("wire string extent");byte[] b=r.readNBytes(n);return StandardCharsets.UTF_8.newDecoder().onMalformedInput(CodingErrorAction.REPORT).onUnmappableCharacter(CodingErrorAction.REPORT).decode(ByteBuffer.wrap(b)).toString();}
 static int order(String a,String b){try{return Arrays.compareUnsigned(utf8(a),utf8(b));}catch(CharacterCodingException e){throw new IllegalArgumentException(e);}}
 static Object read(DataInputStream r,int d)throws IOException{if(d>DEPTH)throw new IOException("wire depth");return switch(r.readUnsignedByte()){case 0->null;case 1->false;case 2->true;case 3->r.readLong();case 7->{long bits=r.readLong();if(bits>=0)throw new IOException("noncanonical unsigned wire");yield java.math.BigInteger.valueOf(bits & Long.MAX_VALUE).setBit(63);}case 8->{long bits=r.readLong();double n=Double.longBitsToDouble(bits);if(!Double.isFinite(n)||bits==Long.MIN_VALUE)throw new IOException("noncanonical finite binary64 wire");yield n;}case 4->text(r);case 5->{int n=r.readInt();if(n<0||n>ITEMS||n>r.available())throw new IOException("wire array count");List<Object>a=new ArrayList<>(n);for(int i=0;i<n;i++)a.add(read(r,d+1));yield a;}case 6->{int n=r.readInt();if(n<0||n>ITEMS||n>r.available()/5)throw new IOException("wire record count");Map<String,Object>m=new LinkedHashMap<>();String prior=null;for(int i=0;i<n;i++){String key=text(r);if(prior!=null&&order(prior,key)>=0)throw new IOException("noncanonical wire record key");prior=key;m.put(key,read(r,d+1));}yield m;}default->throw new IOException("unknown wire tag");};}
 static void text(DataOutputStream w,String s)throws IOException{byte[] b=utf8(s);w.writeInt(b.length);w.write(b);}
 static void write(DataOutputStream w,Object x,int d)throws IOException{if(d>DEPTH||w.size()>MAX)throw new IOException("wire extent");if(x==null)w.writeByte(0);else if(x instanceof Boolean b)w.writeByte(b?2:1);else if(x instanceof Long||x instanceof Integer||x instanceof Short||x instanceof Byte){w.writeByte(3);w.writeLong(((Number)x).longValue());}else if(x instanceof java.math.BigInteger n){if(n.bitLength()>64||n.compareTo(java.math.BigInteger.valueOf(Long.MIN_VALUE))<0)throw new IOException("wire integer extent");if(n.compareTo(java.math.BigInteger.valueOf(Long.MAX_VALUE))<=0){w.writeByte(3);w.writeLong(n.longValueExact());}else{w.writeByte(7);w.writeLong(n.longValue());}}else if(x instanceof Float||x instanceof Double){double n=((Number)x).doubleValue();if(!Double.isFinite(n))throw new IOException("wire finite binary64 required");w.writeByte(8);w.writeLong(Double.doubleToRawLongBits(n==0?0.0:n));}else if(x instanceof String s){w.writeByte(4);text(w,s);}else if(x instanceof List<?>a){if(a.size()>ITEMS)throw new IOException("wire array count");w.writeByte(5);w.writeInt(a.size());for(Object v:a)write(w,v,d+1);}else if(x instanceof Map<?,?> m){if(m.size()>ITEMS)throw new IOException("wire record count");List<String>keys=new ArrayList<>();for(Object k:m.keySet()){if(!(k instanceof String s))throw new IOException("wire record key");keys.add(s);}keys.sort(WireWorker::order);w.writeByte(6);w.writeInt(keys.size());for(String k:keys){text(w,k);write(w,m.get(k),d+1);}}else throw new IOException("unsupported exact wire value");if(w.size()>MAX)throw new IOException("wire frame extent");}
 static byte[] response(int status,Object value)throws IOException{ByteArrayOutputStream o=new ByteArrayOutputStream();DataOutputStream w=new DataOutputStream(o);w.writeByte(status);write(w,value,0);return o.toByteArray();}
 public static void main(String[] args)throws Exception{byte[] result;try{byte[] raw=System.in.readNBytes(MAX+1);if(raw.length>MAX)throw new IOException("wire frame extent");DataInputStream r=new DataInputStream(new ByteArrayInputStream(raw));Object in=read(r,0);if(r.available()!=0)throw new IOException("trailing wire bytes");result=response(0,WORKER_CLASS.solve(in));}catch(Throwable e){result=response(1,"component execution failure: "+e.getClass().getSimpleName());}System.out.write(result);System.out.flush();}
}
"#;
// C-family workers share strict UTF-8 byte validation, but use their exact
// existing native V representations and ownership model.
const UTF8_C:&str=r#"
static int wire_utf8(const unsigned char*p,size_t n){size_t i=0;while(i<n){unsigned a=p[i++];if(a<=0x7f)continue;unsigned need=0,cp=0,min=0;if(a>=0xc2&&a<=0xdf){need=1;cp=a&31;min=0x80;}else if(a>=0xe0&&a<=0xef){need=2;cp=a&15;min=0x800;}else if(a>=0xf0&&a<=0xf4){need=3;cp=a&7;min=0x10000;}else return 0;if(need>n-i)return 0;for(unsigned j=0;j<need;j++){unsigned b=p[i++];if((b&0xc0)!=0x80)return 0;cp=(cp<<6)|(b&63);}if(cp<min||cp>0x10ffff||(cp>=0xd800&&cp<=0xdfff))return 0;}return 1;}
"#;
const CPP_WIRE:&str=r#"
#include <iostream>
#include <iterator>
#include <cstring>
#ifdef _WIN32
#include <fcntl.h>
#include <io.h>
#endif
static constexpr size_t wire_max=16*1024*1024,wire_depth=96,wire_items=1000000;
static uint64_t wire_read_num(const std::vector<unsigned char>& b,size_t& at,unsigned n){if(n>b.size()-at)throw std::runtime_error("truncated wire frame");uint64_t x=0;while(n--){x=(x<<8)|b[at++];}return x;}
static std::string wire_read_text(const std::vector<unsigned char>& b,size_t& at){size_t n=wire_read_num(b,at,4);if(n>b.size()-at||!wire_utf8(b.data()+at,n))throw std::runtime_error("wire text extent or UTF-8");std::string s(reinterpret_cast<const char*>(b.data()+at),n);at+=n;return s;}
static bool wire_less(const std::string&a,const std::string&b){return std::lexicographical_compare(a.begin(),a.end(),b.begin(),b.end(),[](unsigned char x,unsigned char y){return x<y;});}
static V wire_read(const std::vector<unsigned char>&b,size_t&at,size_t d){if(d>wire_depth)throw std::runtime_error("wire depth");switch(wire_read_num(b,at,1)){case 0:return V();case 1:return V(false);case 2:return V(true);case 3:{uint64_t u=wire_read_num(b,at,8);return V(u<=uint64_t(INT64_MAX)?int64_t(u):-1-int64_t(~u));}case 4:return V(wire_read_text(b,at));case 5:{size_t n=wire_read_num(b,at,4);if(n>wire_items||n>b.size()-at)throw std::runtime_error("wire array count");V::A a;a.reserve(n);for(size_t i=0;i<n;i++)a.push_back(wire_read(b,at,d+1));return V(std::move(a));}case 6:{size_t n=wire_read_num(b,at,4);if(n>wire_items||n>(b.size()-at)/5)throw std::runtime_error("wire record count");V::O r;std::string prior;for(size_t i=0;i<n;i++){auto k=wire_read_text(b,at);if(i&&!wire_less(prior,k))throw std::runtime_error("noncanonical wire record key");prior=k;r.emplace(std::move(k),wire_read(b,at,d+1));}return V(std::move(r));}default:throw std::runtime_error("unknown wire tag");}}
static void wire_num(std::vector<unsigned char>&b,uint64_t n,unsigned count){if(count>wire_max-b.size())throw std::runtime_error("wire frame extent");for(unsigned i=count;i>0;i--)b.push_back(static_cast<unsigned char>(n>>((i-1)*8)));}
static void wire_text(std::vector<unsigned char>&b,const std::string&s){if(s.size()>UINT32_MAX||!wire_utf8(reinterpret_cast<const unsigned char*>(s.data()),s.size()))throw std::runtime_error("strict wire UTF-8");wire_num(b,s.size(),4);if(s.size()>wire_max-b.size())throw std::runtime_error("wire frame extent");b.insert(b.end(),s.begin(),s.end());}
static void wire_write(std::vector<unsigned char>&b,const V&v,size_t d){if(d>wire_depth)throw std::runtime_error("wire depth");switch(v.value.index()){case 0:wire_num(b,0,1);break;case 1:wire_num(b,std::get<bool>(v.value)?2:1,1);break;case 2:wire_num(b,3,1);wire_num(b,uint64_t(std::get<int64_t>(v.value)),8);break;case 3:wire_num(b,4,1);wire_text(b,std::get<std::string>(v.value));break;case 4:{const auto&a=std::get<V::A>(v.value);if(a.size()>wire_items)throw std::runtime_error("wire array count");wire_num(b,5,1);wire_num(b,a.size(),4);for(auto&x:a)wire_write(b,x,d+1);break;}case 5:{const auto&r=std::get<V::O>(v.value);if(r.size()>wire_items)throw std::runtime_error("wire record count");std::vector<std::string>keys;for(auto&row:r)keys.push_back(row.first);std::sort(keys.begin(),keys.end(),wire_less);wire_num(b,6,1);wire_num(b,keys.size(),4);for(auto&k:keys){wire_text(b,k);wire_write(b,r.at(k),d+1);}break;}default:throw std::runtime_error("unsupported exact wire value");}}
int main(){
#ifdef _WIN32
_setmode(_fileno(stdin),_O_BINARY);_setmode(_fileno(stdout),_O_BINARY);
#endif
std::vector<unsigned char> out;try{std::vector<unsigned char> in;char ch;while(std::cin.get(ch)){if(in.size()>=wire_max)throw std::runtime_error("wire frame extent");in.push_back(static_cast<unsigned char>(ch));}size_t at=0;V value=wire_read(in,at,0);if(at!=in.size())throw std::runtime_error("trailing wire bytes");V result=solve(value);out.push_back(0);wire_write(out,result,0);}catch(...){out.clear();out.push_back(1);wire_write(out,V(std::string("component execution failure")),0);}std::cout.write(reinterpret_cast<const char*>(out.data()),out.size());return std::cout?0:2;}
"#;
const C_WIRE:&str=r#"
#include <stdio.h>
#ifdef _WIN32
#include <fcntl.h>
#include <io.h>
#endif
#define W_MAX ((size_t)16*1024*1024)
#define W_DEPTH 96u
#define W_ITEMS 1000000u
typedef struct{const unsigned char*p;size_t n,at;Ctx*c;} WireIn;
typedef struct{unsigned char*p;size_t n;int error;} WireOut;
static uint64_t wire_num_read(WireIn*r,unsigned n){if(r->c->error||n>r->n-r->at){fail(r->c,"truncated wire frame");return 0;}uint64_t x=0;while(n--)x=(x<<8)|r->p[r->at++];return x;}
static S wire_text_read(WireIn*r){size_t n=(size_t)wire_num_read(r,4);if(r->c->error||n>r->n-r->at||!wire_utf8(r->p+r->at,n)){fail(r->c,"wire text extent or UTF-8");return str("",0);}S value=str((const char*)(r->p+r->at),n);r->at+=n;return value;}
static int wire_key_cmp(S a,S b){size_t n=a.n<b.n?a.n:b.n;int x=n?memcmp(a.p,b.p,n):0;return x?x:(a.n<b.n?-1:a.n>b.n?1:0);}
static V wire_read(WireIn*r,unsigned d){Ctx*c=r->c;if(d>W_DEPTH)return fail(c,"wire depth");unsigned tag=(unsigned)wire_num_read(r,1);if(c->error)return nil();switch(tag){case 0:return nil();case 1:return vb(false);case 2:return vb(true);case 3:{uint64_t u=wire_num_read(r,8);return vi(u<=INT64_MAX?(int64_t)u:-1-(int64_t)(~u));}case 4:return vs(wire_text_read(r));case 5:{size_t n=(size_t)wire_num_read(r,4);if(c->error||n>W_ITEMS||n>r->n-r->at)return fail(c,"wire array count");V a=array(c,n,NULL);if(c->error)return nil();for(size_t i=0;i<n&&!c->error;i++)a.u.a.p[i]=wire_read(r,d+1);return c->error?nil():a;}case 6:{size_t n=(size_t)wire_num_read(r,4);if(c->error||n>W_ITEMS||n>(r->n-r->at)/5)return fail(c,"wire record count");V o=object(c,n,NULL);if(c->error)return nil();for(size_t i=0;i<n&&!c->error;i++){S key=wire_text_read(r);if(i&&wire_key_cmp(o.u.o.p[i-1].key,key)>=0)return fail(c,"noncanonical wire record key");o.u.o.p[i].key=key;o.u.o.p[i].value=wire_read(r,d+1);}return c->error?nil():o;}default:return fail(c,"unknown wire tag");}}
static void wire_num_write(WireOut*w,uint64_t n,unsigned count){if(w->error||count>W_MAX-w->n){w->error=1;return;}for(unsigned i=count;i>0;i--)w->p[w->n++]=(unsigned char)(n>>((i-1)*8));}
static void wire_text_write(WireOut*w,S s){if(w->error||s.n>UINT32_MAX||!wire_utf8((const unsigned char*)s.p,s.n)){w->error=1;return;}wire_num_write(w,s.n,4);if(w->error||s.n>W_MAX-w->n){w->error=1;return;}if(s.n)memcpy(w->p+w->n,s.p,s.n);w->n+=s.n;}
static int wire_entry_compare(const void*a,const void*b){Entry*const*x=a;Entry*const*y=b;return wire_key_cmp((*x)->key,(*y)->key);}
static void wire_write(WireOut*w,V v,unsigned d){if(w->error||d>W_DEPTH){w->error=1;return;}switch(v.tag){case NIL:wire_num_write(w,0,1);break;case BOOL:wire_num_write(w,v.u.b?2:1,1);break;case INT:wire_num_write(w,3,1);wire_num_write(w,(uint64_t)v.u.i,8);break;case STR:wire_num_write(w,4,1);wire_text_write(w,v.u.s);break;case ARRAY:if(v.u.a.n>W_ITEMS){w->error=1;break;}wire_num_write(w,5,1);wire_num_write(w,v.u.a.n,4);for(size_t i=0;i<v.u.a.n&&!w->error;i++)wire_write(w,v.u.a.p[i],d+1);break;case OBJECT:{size_t n=v.u.o.n;if(n>W_ITEMS){w->error=1;break;}Entry**rows=malloc((n?n:1)*sizeof(*rows));if(!rows){w->error=1;break;}for(size_t i=0;i<n;i++)rows[i]=&v.u.o.p[i];qsort(rows,n,sizeof(*rows),wire_entry_compare);wire_num_write(w,6,1);wire_num_write(w,n,4);for(size_t i=0;i<n&&!w->error;i++){if(i&&wire_key_cmp(rows[i-1]->key,rows[i]->key)>=0){w->error=1;break;}wire_text_write(w,rows[i]->key);wire_write(w,rows[i]->value,d+1);}free(rows);break;}default:w->error=1;}}
int main(void){
#ifdef _WIN32
_setmode(_fileno(stdin),_O_BINARY);_setmode(_fileno(stdout),_O_BINARY);
#endif
unsigned char*raw=malloc(W_MAX+1),*data=malloc(W_MAX);if(!raw||!data){free(raw);free(data);return 2;}size_t n=fread(raw,1,W_MAX+1,stdin);Ctx c={0};WireIn r={raw,n,0,&c};WireOut w={data,0,0};if(n>W_MAX||ferror(stdin))fail(&c,"wire frame extent");V in=wire_read(&r,0);if(!c.error&&r.at!=n)fail(&c,"trailing wire bytes");V result=c.error?nil():solve(&c,in);if(!c.error){wire_num_write(&w,0,1);wire_write(&w,result,0);}if(c.error||w.error){w.n=0;w.error=0;wire_num_write(&w,1,1);const char*message="component execution failure";wire_write(&w,vs(str(message,strlen(message))),0);}int status=w.error||fwrite(data,1,w.n,stdout)!=w.n?2:0;release(&c);free(raw);free(data);return status;}
"#;
fn descriptor(exec:&str,args:Vec<String>)->Value{json!({"executable":exec,"argv":args,"workingDirectory":".","networkRequired":false,"actualExecutionAuthorized":false,"actualCompilerAvailabilityEstablished":false})}
fn worker_file(path:&str,source:String)->Value{json!({"path":path,"sha256":asterion_store::persistence::hash(source.as_bytes()),"source":source})}
pub(super) fn supported(language:&str)->bool{matches!(language,"python"|"javascript"|"typescript"|"rust"|"go"|"java"|"kotlin"|"c"|"cpp")}
pub(super) fn lower(p:&Value,language:&str)->Result<(Vec<Value>,Value),String>{if !supported(language){return Err("E_UNSUPPORTED: exact canonical component worker transport for original language unresolved".into());}let emitted=super::super::source_backends::emit(&json!({"program":p,"language":language}))?;let mut files=emitted["generatedFiles"].as_array().cloned().ok_or("E_INTEGRITY: actual target compiler source missing")?;let source_path=nonempty(&files[0],"path")?;let mut commands=vec![];let(executable,args)=match language{
 "python"=>{let arg=match emitted["pythonInputAbi"].as_str(){Some("exact complete native input value")=>"value",Some("historical logical problem payload")=>"value['problem']",_=>return Err("E_SCOPE: exact Python component ABI unresolved".into())};files.push(worker_file("wire.py",PY_WIRE.into()));files.push(worker_file("worker.py",format!("import sys\nfrom wire import encode,decode,MAX\nfrom source_program import solve\ntry:\n    raw=sys.stdin.buffer.read(MAX+1)\n    value=decode(raw)\n    answer=solve({arg})\n    result=bytes([0])+encode(answer)\nexcept Exception as error:\n    result=bytes([1])+encode(str(error)[:4096])\nsys.stdout.buffer.write(result)\n")));commands.push(descriptor("python3",vec!["-m".into(),"py_compile".into(),"source_program.py".into(),"worker.py".into(),"wire.py".into()]));("python3",vec!["worker.py".into()])},
 "javascript"=>{let source=nonempty(&files[0],"source")?+JS_WIRE+"\nwireMain(require('node:fs'),solve);\n";files[0]=worker_file(&source_path,source);commands.push(descriptor("node",vec!["--check".into(),source_path.clone()]));("node",vec![source_path.clone()])},
 "typescript"=>{files.push(worker_file("package.json",json!({"private":true,"type":"module"}).to_string()));files.push(worker_file("worker.mjs",format!("import fs from 'node:fs';\nimport {{solve}} from './build/source_program.js';\n{JS_WIRE}\nwireMain(fs,solve);\n")));commands.push(descriptor("tsc",vec!["--target".into(),"ES2022".into(),"--module".into(),"ES2022".into(),"--outDir".into(),"build".into(),source_path.clone()]));("node",vec!["worker.mjs".into()])},
 "rust"=>{files.push(worker_file("worker.rs",RUST_WIRE.into()));commands.push(descriptor("rustc",vec!["--edition=2021".into(),"worker.rs".into(),"-o".into(),"worker".into()]));("./worker",vec![])},
 "go"=>{files.push(worker_file("worker.go",GO_WIRE.into()));commands.push(descriptor("go",vec!["build".into(),"-o".into(),"worker".into(),source_path.clone(),"worker.go".into()]));("./worker",vec![])},
 "java"=>{let class=source_path.strip_suffix(".java").ok_or("E_INTEGRITY: actual Java source class path")?;files.push(worker_file("WireWorker.java",JVM_WIRE.replace("WORKER_CLASS",class)));commands.push(descriptor("javac",vec![source_path.clone(),"WireWorker.java".into()]));("java",vec!["-cp".into(),".".into(),"WireWorker".into()])},
 "cpp"=>{files.push(worker_file("worker.cpp",format!("#include \"{source_path}\"\n{UTF8_C}\n{CPP_WIRE}\n")));commands.push(descriptor("c++",vec!["-std=c++17".into(),"-O2".into(),"worker.cpp".into(),"-o".into(),"worker".into()]));("./worker",vec![])},
 "c"=>{files.push(worker_file("worker.c",format!("#include \"{source_path}\"\n{UTF8_C}\n{C_WIRE}\n")));commands.push(descriptor("cc",vec!["-std=c11".into(),"-O2".into(),"worker.c".into(),"-o".into(),"worker".into()]));("./worker",vec![])},
 "kotlin"=>{let class=source_path.strip_suffix(".kt").ok_or("E_INTEGRITY: actual Kotlin source class path")?;files.push(worker_file("WireWorker.java",JVM_WIRE.replace("WORKER_CLASS",class)));commands.push(descriptor("kotlinc",vec![source_path.clone(),"-include-runtime".into(),"-d".into(),"mechanism.jar".into()]));commands.push(descriptor("javac",vec!["-cp".into(),"mechanism.jar".into(),"WireWorker.java".into()]));("java",vec!["-cp".into(),".:mechanism.jar".into(),"WireWorker".into()])},_=>return Err("E_UNSUPPORTED: original component worker language".into())};Ok((files,json!({"language":language,"actualSourceBackendProgramDigest":emitted["programDigest"],"actualBuildCommands":commands,"runtimeExecutable":executable,"runtimeArgv":args,"exactCanonicalWire":abi(),"actualExtendedNumericWireSupported":extended_numeric(language),"actualHostCompilerExecuted":false,"actualHostWorkerExecuted":false,"networkRequired":false})))}
