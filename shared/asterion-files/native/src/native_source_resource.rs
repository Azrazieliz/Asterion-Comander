//! Pure value transitions for source-derived text resources. There is deliberately
//! no host path conversion, file handle, IO syscall, network or process access.
//! The calling source program owns the entire virtual namespace and supplies it
//! as an ordinary value. Every successful operation returns its updated value.
use crate::owned_inference::Budget;
use serde::{Deserialize,Serialize};
use serde_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet};
use std::sync::atomic::AtomicBool;

type R<T>=Result<T,Box<dyn std::error::Error>>;
const SCHEMA:&str="asterion.source-text-store/1";
#[derive(Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
struct Store {
    schema:String,
    files:BTreeMap<String,String>,
    directories:BTreeSet<String>,
    handles:BTreeMap<String,Handle>,
    next:u64,
}
#[derive(Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
struct Handle {
    path:String,
    display_path:String,
    mode:String,
    position:usize,
    universal_newlines:bool,
    readable:bool,
    writable:bool,
    append:bool,
}
impl Default for Store {
    fn default()->Self {Self{schema:SCHEMA.into(),files:BTreeMap::new(),directories:BTreeSet::from(["/".into()]),handles:BTreeMap::new(),next:0}}
}
fn err<T>(category:&str,message:&str)->R<T>{Err(format!("E_SOURCE_RESOURCE: {category}: {message}").into())}
fn string<'a>(v:&'a Value,what:&str)->R<&'a str>{v.as_str().ok_or_else(||format!("E_SOURCE_RESOURCE: TypeError: {what} must be a text value").into())}
fn integer(v:&Value,what:&str)->R<i64>{v.as_i64().ok_or_else(||format!("E_SOURCE_RESOURCE: TypeError: {what} must be an integer").into())}
fn boolean(v:&Value,what:&str)->R<bool>{v.as_bool().ok_or_else(||format!("E_SOURCE_RESOURCE: TypeError: {what} must be a boolean").into())}
fn count(v:&Value)->R<Option<usize>>{if v.is_null(){return Ok(None);}let n=integer(v,"read size")?;if n<0{Ok(None)}else{Ok(Some(usize::try_from(n)?))}}
fn check_args(args:&[Value],n:usize)->R<()> {if args.len()!=n{err("TypeError","exact source resource operand count")}else{Ok(())}}
fn encoding(v:&Value)->R<()> {
    if v.is_null(){return Ok(());}
    let s=string(v,"encoding")?.to_ascii_lowercase().replace('_',"-");
    if matches!(s.as_str(),"utf-8"|"utf8"){Ok(())}else{err("LookupError","source resource supports UTF-8 text only")}
}
// Paths are POSIX lexical names within a fresh virtual root; no connection
// exists between these names and any host filesystem.
fn lexical(raw:&str)->R<String>{
    if raw.contains('\0'){return err("ValueError","embedded null character in path");}
    let absolute=raw.starts_with('/');
    let joined=raw.split('/').filter(|p|!p.is_empty()&&*p!=".").collect::<Vec<_>>().join("/");
    Ok(if absolute{format!("/{joined}")}else if joined.is_empty(){".".into()}else{joined})
}
fn key(raw:&str)->R<String>{
    if raw.is_empty(){return err("FileNotFoundError","empty file path");}
    let normalized=lexical(raw)?;let mut stack=Vec::new();
    for p in normalized.split('/'){match p{""|"."=>{},".."=>{stack.pop();},_=>stack.push(p)}}
    Ok(format!("/{}",stack.join("/")))
}
fn parent(p:&str)->&str{match p.rsplit_once('/'){Some(("",_))|None=>"/",Some((x,_))=>x}}
fn join(base:&str,part:&str)->R<String>{
    if part.starts_with('/') {lexical(part)} else {lexical(&format!("{base}/{part}"))}
}
fn require_parent(store:&Store,p:&str)->R<()>{
    if store.directories.contains(parent(p)){Ok(())}
    else if store.files.contains_key(parent(p)){err("NotADirectoryError","parent is a regular file")}
    else{err("FileNotFoundError","virtual parent directory does not exist")}
}
fn read_store(value:Value)->R<Store>{
    if value.is_null(){return Ok(Store::default());}
    let s:Store=serde_json::from_value(value)?;
    if s.schema!=SCHEMA||!s.directories.contains("/")||s.files.keys().any(|p|s.directories.contains(p)||key(p).as_ref().ok()!=Some(p)||!s.directories.contains(parent(p)))||
        s.directories.iter().any(|p|key(p).as_ref().ok()!=Some(p)||p!="/"&&!s.directories.contains(parent(p)))||
        s.handles.iter().any(|(id,h)|id.parse::<u64>().ok().is_none_or(|n|n>=s.next)||!s.files.contains_key(&h.path))
    {return err("ValueError","malformed isolated virtual source store");}
    Ok(s)
}
fn handle<'a>(store:&'a Store,id:&Value)->R<&'a Handle>{
    let id=string(id,"file handle")?;
    store.handles.get(id).ok_or_else(||"E_SOURCE_RESOURCE: ValueError: I/O operation on closed file".into())
}
fn handle_mut<'a>(store:&'a mut Store,id:&Value)->R<&'a mut Handle>{
    let id=string(id,"file handle")?;
    store.handles.get_mut(id).ok_or_else(||"E_SOURCE_RESOURCE: ValueError: I/O operation on closed file".into())
}
fn open(store:&mut Store,path:&Value,mode:&Value,enc:&Value,newline:&Value)->R<Value>{
    let p=key(string(path,"file path")?)?;let mode=string(mode,"mode")?;
    encoding(enc)?;
    // Universal newline decoding is the ordinary Python text-file default.
    // Explicit empty newline preserves input terminators; other newline
    // conversion contracts are outside this UTF-8 POSIX interpretation.
    let universal=if newline.is_null(){true}else{match string(newline,"newline")?{""=>false,"\n"=>false,_=>return err("ValueError","unsupported explicit newline translation")}};
    let mut access=None;let mut plus=false;let mut text=false;
    for c in mode.chars(){match c{
        'r'|'w'|'a'|'x' if access.is_none()=>access=Some(c),
        '+' if !plus=>plus=true,
        't' if !text=>text=true,
        'b'=>return err("ValueError","binary stream requires byte semantics"),
        _=>return err("ValueError","invalid text file mode"),
    }}
    let access=access.ok_or("E_SOURCE_RESOURCE: ValueError: exactly one file access mode required")?;
    if store.directories.contains(&p){return err("IsADirectoryError","virtual path names a directory");}
    require_parent(store,&p)?;
    match access{
        'r' if !store.files.contains_key(&p)=>return err("FileNotFoundError","virtual file does not exist"),
        'x' if store.files.contains_key(&p)=>return err("FileExistsError","virtual file already exists"),
        'w'|'x'=>{store.files.insert(p.clone(),String::new());},
        'a'=>{store.files.entry(p.clone()).or_default();},
        _=>{},
    }
    let position=if access=='a'{store.files[&p].len()}else{0};
    let id=store.next.to_string();store.next=store.next.checked_add(1).ok_or("E_LIMIT: virtual handle identity")?;
    store.handles.insert(id.clone(),Handle{path:p,display_path:string(path,"file path")?.into(),mode:mode.into(),position,universal_newlines:universal,readable:access=='r'||plus,writable:access!='r'||plus,append:access=='a'});
    Ok(json!(id))
}
fn read_chunk(store:&mut Store,id:&Value,maximum:Option<usize>,line:bool,b:&mut Budget,c:&AtomicBool)->R<String>{
    let h=handle(store,id)?;
    if !h.readable{return err("UnsupportedOperation","file is not open for reading");}
    let text=&store.files[&h.path];let start=h.position;
    if start>=text.len(){return Ok(String::new());}
    if !text.is_char_boundary(start){return err("UnicodeDecodeError","text stream offset is not a UTF-8 boundary");}
    let rest=&text[start..];let universal=h.universal_newlines;
    let mut input=rest.char_indices().peekable();let mut result=String::new();let mut consumed=0usize;let mut n=0usize;
    while maximum.is_none_or(|m|n<m){
        let Some((i,ch))=input.next()else{break;};
        if n%1024==0{b.charge(1,c)?;}
        let mut ch_out=ch;consumed=i+ch.len_utf8();
        if universal&&ch=='\r' {
            ch_out='\n';
            if input.peek().is_some_and(|(_,next)|*next=='\n'){let(i,next)=input.next().unwrap();consumed=i+next.len_utf8();}
        }
        result.push(ch_out);n+=1;
        if line&&ch_out=='\n'{break;}
    }
    handle_mut(store,id)?.position=start+consumed;
    Ok(result)
}
fn write_chunk(store:&mut Store,id:&Value,text:&str)->R<Value>{
    let h=handle(store,id)?;
    if !h.writable{return err("UnsupportedOperation","file is not open for writing");}
    let path=h.path.clone();let existing=&store.files[&path];
    let start=if h.append{existing.len()}else{h.position};
    let end=start.checked_add(text.len()).ok_or("E_LIMIT: virtual text write")?;
    if start>existing.len(){return err("ValueError","sparse text writes beyond end are outside this UTF-8 store profile");}
    let stop=end.min(existing.len());
    if !existing.is_char_boundary(start)||!existing.is_char_boundary(stop){return err("UnicodeDecodeError","write would destroy a UTF-8 character boundary");}
    store.files.get_mut(&path).ok_or("E_INTEGRITY: virtual file identity")?.replace_range(start..stop,text);
    handle_mut(store,id)?.position=end;
    Ok(json!(text.chars().count()))
}
fn close(store:&mut Store,id:&Value)->R<Value>{let id=string(id,"file handle")?;store.handles.remove(id);Ok(Value::Null)}
fn path_name(path:&str)->&str{path.trim_end_matches('/').rsplit('/').next().unwrap_or("")}
fn json_quote(text:&str,ascii:bool,out:&mut String){
    use std::fmt::Write;
    out.push('"');
    for c in text.chars(){match c {
        '"'=>out.push_str("\\\""),'\\'=>out.push_str("\\\\"),'\n'=>out.push_str("\\n"),'\r'=>out.push_str("\\r"),'\t'=>out.push_str("\\t"),
        '\u{8}'=>out.push_str("\\b"),'\u{c}'=>out.push_str("\\f"),
        c if (c as u32)<32||ascii&&(c as u32)>126=>{
            let mut units=[0u16;2];for u in c.encode_utf16(&mut units){let _=write!(out,"\\u{u:04x}");}
        },
        _=>out.push(c),
    }}
    out.push('"');
}
struct JsonFormat{ascii:bool,indent:Option<String>,item:String,key:String}
fn format_from(options:&Value)->R<JsonFormat>{
    let obj=options.as_object().ok_or("E_SOURCE_RESOURCE: TypeError: JSON options record")?;
    if obj.keys().any(|k|!matches!(k.as_str(),"ensure_ascii"|"indent"|"sort_keys"|"separators"|"allow_nan"|"skipkeys")) {
        return err("TypeError","unqualified JSON codec option");
    }
    if let Some(v)=obj.get("sort_keys"){boolean(v,"sort_keys")?;}
    if let Some(v)=obj.get("allow_nan"){boolean(v,"allow_nan")?;}
    if let Some(v)=obj.get("skipkeys"){boolean(v,"skipkeys")?;}
    let ascii=obj.get("ensure_ascii").map(|v|boolean(v,"ensure_ascii")).transpose()?.unwrap_or(true);
    let indent=match obj.get("indent"){
        None|Some(Value::Null)=>None,
        Some(Value::String(s))=>Some(s.clone()),
        Some(v)=>{let n=integer(v,"indent")?.max(0)as u64;if n>u32::MAX as u64{return err("OverflowError","JSON indentation extent");}Some(" ".repeat(n as usize))},
    };
    let(item,key)=if let Some(v)=obj.get("separators").filter(|v|!v.is_null()){
        let a=v.as_array().filter(|a|a.len()==2).ok_or("E_SOURCE_RESOURCE: TypeError: JSON separators pair")?;
        (string(&a[0],"item separator")?.to_owned(),string(&a[1],"key separator")?.to_owned())
    }else{(if indent.is_some(){",".into()}else{", ".into()},": ".into())};
    Ok(JsonFormat{ascii,indent,item,key})
}
fn encode(v:&Value,f:&JsonFormat,out:&mut String,depth:usize,b:&mut Budget,c:&AtomicBool)->R<()>{
    b.charge(1,c)?;
    if depth>128{return err("RecursionError","JSON value depth");}
    let pad=|out:&mut String,level:usize|{if let Some(s)=&f.indent{out.push('\n');for _ in 0..level{out.push_str(s);}}};
    match v{
        Value::String(s)=>json_quote(s,f.ascii,out),
        Value::Array(a)=>{
            out.push('[');for(i,x)in a.iter().enumerate(){if i>0{out.push_str(&f.item);}pad(out,depth+1);encode(x,f,out,depth+1,b,c)?;}
            if !a.is_empty(){pad(out,depth);}out.push(']');
        },
        Value::Object(o)=>{
            // JSON record carrier has deterministic sorted keys, not Python
            // object insertion identity. The resource workflow retains each
            // key/value, and sort_keys=True has that exact source ordering.
            out.push('{');for(i,(key,x))in o.iter().enumerate(){if i>0{out.push_str(&f.item);}pad(out,depth+1);json_quote(key,f.ascii,out);out.push_str(&f.key);encode(x,f,out,depth+1,b,c)?;}
            if !o.is_empty(){pad(out,depth);}out.push('}');
        },
        _=>out.push_str(&v.to_string()),
    }
    Ok(())
}
fn json_extent(v:&Value,f:&JsonFormat,depth:u64)->R<u64>{
    if depth>128{return err("RecursionError","JSON value depth");}
    let pad=f.indent.as_ref().map_or(0,|s|s.len()as u64).checked_mul(depth+1).ok_or("E_LIMIT: indentation extent")?.saturating_add(1);
    let mut n=64u64;
    let mut add=|x:u64|->R<()>{n=n.checked_add(x).ok_or("E_LIMIT: JSON serialization extent")?;Ok(())};
    match v{
        Value::String(s)=>add((s.len()as u64).saturating_mul(6))?,
        Value::Array(a)=>for x in a{add(json_extent(x,f,depth+1)?.saturating_add(pad).saturating_add(f.item.len()as u64))?;},
        Value::Object(o)=>for(key,x)in o{add((key.len()as u64).saturating_mul(6).saturating_add(json_extent(x,f,depth+1)?).saturating_add(pad).saturating_add(f.item.len()as u64+f.key.len()as u64))?;},
        _=>{},
    };add(pad)?;Ok(n)
}
fn dump(value:&Value,options:&Value,b:&mut Budget,c:&AtomicBool)->R<String>{
    if let Some(i)=options.get("indent").and_then(Value::as_i64){b.reserve(i.max(0)as u64)?;}
    let f=format_from(options)?;let max=json_extent(value,&f,0)?;
    b.reserve(max.checked_mul(2).ok_or("E_LIMIT: JSON serialization scratch")?)?;b.charge(max,c)?;
    let mut text=String::new();encode(value,&f,&mut text,0,b,c)?;
    if text.len()as u64>max{return err("RuntimeError","JSON serialization extent mismatch");}
    Ok(text)
}
fn parse(raw:&str,b:&mut Budget,c:&AtomicBool)->R<Value>{
    // Bound the parse tree before serde allocates it. Structural punctuation
    // drives node count; long scalar/string contents are not inflated by
    // that node overhead. Count string escapes in one source traversal.
    let mut quoted=false;let mut escaped=false;let mut structure=1u64;
    for(i,ch)in raw.bytes().enumerate(){
        if i%4096==0{b.charge(1,c)?;}
        if quoted{if escaped{escaped=false;}else if ch==b'\\'{escaped=true;}else if ch==b'"'{quoted=false;structure=structure.saturating_add(1);}}
        else if ch==b'"'{quoted=true;}else if matches!(ch,b'{'|b'['|b':'|b','){structure=structure.saturating_add(1);}
    }
    let extent=structure.saturating_mul(640).saturating_add((raw.len()as u64).saturating_mul(4)).saturating_add(2048);
    b.reserve(extent)?;b.charge(raw.len()as u64,c)?;
    serde_json::from_str(raw).map_err(|e|format!("E_SOURCE_RESOURCE: JSONDecodeError: {e}").into())
}
fn transition(store:&mut Store,op:&str,a:&[Value],b:&mut Budget,c:&AtomicBool)->R<Value>{
    match op{
        "seal"=>{check_args(a,0)?;if store.handles.is_empty(){store.next=0;}Ok(Value::Null)},
        "open"=>{check_args(a,4)?;open(store,&a[0],&a[1],&a[2],&a[3])},
        "close"=>{check_args(a,1)?;close(store,&a[0])},
        "closed"=>{check_args(a,1)?;Ok(json!(!store.handles.contains_key(string(&a[0],"file handle")?)))},
        "read"|"readline"=>{check_args(a,2)?;Ok(json!(read_chunk(store,&a[0],count(&a[1])?,op=="readline",b,c)?))},
        "readlines"=>{
            check_args(a,2)?;let hint=count(&a[1])?.filter(|n|*n>0);let mut output=Vec::new();let mut total=0usize;
            loop{let line=read_chunk(store,&a[0],None,true,b,c)?;if line.is_empty(){break;}total=total.saturating_add(line.chars().count());b.reserve(48+line.len()as u64)?;output.push(json!(line));if hint.is_some_and(|n|total>=n){break;}}Ok(json!(output))
        },
        "write"=>{check_args(a,2)?;write_chunk(store,&a[0],string(&a[1],"write data")?)},
        "writelines"=>{check_args(a,2)?;let rows=a[1].as_array().ok_or("E_SOURCE_RESOURCE: TypeError: writable text sequence")?;for text in rows{b.charge(1,c)?;write_chunk(store,&a[0],string(text,"write data")?)?;}Ok(Value::Null)},
        "flush"=>{check_args(a,1)?;handle(store,&a[0])?;Ok(Value::Null)},
        "tell"=>{check_args(a,1)?;Ok(json!(handle(store,&a[0])?.position))},
        "seek"=>{
            check_args(a,3)?;let offset=integer(&a[1],"seek offset")?;let whence=integer(&a[2],"seek origin")?;let h=handle(store,&a[0])?;
            let text=&store.files[&h.path];let next=match whence{0=>usize::try_from(offset).map_err(|_|"E_SOURCE_RESOURCE: ValueError: negative seek position")?,1 if offset==0=>h.position,2 if offset==0=>text.len(),_=>return err("UnsupportedOperation","nonzero relative text seek")};
            // Arbitrary raw byte positions are legal in this projected UTF-8
            // stream only when decoding at that position remains defined.
            if next>text.len()||!text.is_char_boundary(next){return err("ValueError","unrepresented sparse or non-character text seek");}
            handle_mut(store,&a[0])?.position=next;Ok(json!(next))
        },
        "file_name"|"file_mode"=>{check_args(a,1)?;let h=handle(store,&a[0])?;Ok(json!(if op=="file_name"{&h.display_path}else{&h.mode}))},
        "readable"|"writable"|"seekable"=>{check_args(a,1)?;let h=handle(store,&a[0])?;Ok(json!(match op{"readable"=>h.readable,"writable"=>h.writable,_=>true}))},
        "json_load"=>{
            check_args(a,1)?;let raw=read_chunk(store,&a[0],None,false,b,c)?;parse(&raw,b,c)
        },
        "json_dump"=>{
            check_args(a,3)?;let raw=dump(&a[0],&a[2],b,c)?;write_chunk(store,&a[1],&raw)?;Ok(Value::Null)
        },
        "exists"|"is_file"|"is_dir"=>{
            check_args(a,1)?;let p=key(string(&a[0],"path")?)?;
            let file=store.files.contains_key(&p);let dir=store.directories.contains(&p);
            Ok(json!(match op{"exists"=>file||dir,"is_file"=>file,_=>dir}))
        },
        "read_text"|"write_text"=>{
            check_args(a,if op=="read_text"{2}else{3})?;
            let mode=if op=="read_text"{"r"}else{"w"};
            let enc=if op=="read_text"{&a[1]}else{&a[2]};let id=open(store,&a[0],&json!(mode),enc,&Value::Null)?;
            let result=if op=="read_text"{json!(read_chunk(store,&id,None,false,b,c)?)}else{write_chunk(store,&id,string(&a[1],"write data")?)?};
            close(store,&id)?;Ok(result)
        },
        "mkdir"=>{
            check_args(a,3)?;let p=key(string(&a[0],"path")?)?;let parents=boolean(&a[1],"parents")?;let exist_ok=boolean(&a[2],"exist_ok")?;
            if store.files.contains_key(&p)||store.directories.contains(&p)&&!exist_ok{return err("FileExistsError","virtual path already exists");}
            if parents{
                let mut missing=Vec::new();let mut current=p.as_str();
                while !store.directories.contains(current){if store.files.contains_key(current){return err("NotADirectoryError","virtual ancestor is a regular file");}missing.push(current.to_owned());current=parent(current);}
                for x in missing.into_iter().rev(){b.charge(1,c)?;store.directories.insert(x);}
            }else{require_parent(store,&p)?;store.directories.insert(p);}
            Ok(Value::Null)
        },
        "unlink"=>{
            check_args(a,2)?;let p=key(string(&a[0],"path")?)?;let missing_ok=boolean(&a[1],"missing_ok")?;
            if store.directories.contains(&p){return err("IsADirectoryError","virtual path names a directory");}
            // A live open inode would survive unlink on POSIX. Rather than
            // lose its identity, reject deletion while such a handle exists.
            if store.handles.values().any(|h|h.path==p){return err("UnsupportedOperation","unlink of open virtual file requires independent inode identity");}
            if store.files.remove(&p).is_none()&&!missing_ok{return err("FileNotFoundError","virtual file does not exist");}Ok(Value::Null)
        },
        "rename"|"replace"=>{
            check_args(a,2)?;let from=key(string(&a[0],"source path")?)?;let to=key(string(&a[1],"destination path")?)?;
            require_parent(store,&to)?;
            if store.directories.contains(&from)||store.directories.contains(&to){return err("UnsupportedOperation","directory rename has separate identity semantics");}
            if store.handles.values().any(|h|h.path==to&&h.path!=from){return err("UnsupportedOperation","replacement of open destination requires independent inode identity");}
            let value=store.files.remove(&from).ok_or("E_SOURCE_RESOURCE: FileNotFoundError: virtual source file does not exist")?;
            for h in store.handles.values_mut(){if h.path==from{h.path=to.clone();}}
            store.files.insert(to,value);Ok(a[1].clone())
        },
        _=>err("TypeError","unknown source resource transition"),
    }
}
/// Generic native data operations execute under the invoking WP09 memory and
/// work grant. The caller passes only values, never host handles or callbacks.
pub(crate) fn execute(op:&str,args:Vec<Value>,b:&mut Budget,c:&AtomicBool)->R<Value>{
    execute_inner(op,args,b,c).map_err(super::source_exception::as_domain_error)
}
fn execute_inner(op:&str,mut args:Vec<Value>,b:&mut Budget,c:&AtomicBool)->R<Value>{
    let retained=args.iter().try_fold(0u64,|sum,v|->R<u64>{Ok(sum.checked_add(super::value_bytes(v,b.max_bytes,0)?).ok_or("E_LIMIT: source resource operand extent")?)})?;
    // Deserialize/rebuild one isolated namespace and construct its result
    // while actual input values remain accounted by the outer evaluator.
    b.reserve(retained.checked_mul(3).and_then(|n|n.checked_add(4096)).ok_or("E_LIMIT: source resource scratch")?)?;
    b.charge((retained/64).saturating_add(1),c)?;
    match op {
        "path"=>{if args.is_empty(){return Ok(json!("."));}let mut path=string(&args[0],"path")?.to_owned();for p in &args[1..]{path=join(&path,string(p,"path part")?)?;}Ok(json!(lexical(&path)?))},
        "os_path_join"=>{
            if args.is_empty(){return err("TypeError","os.path.join needs a first operand");}
            let mut out=string(&args[0],"path")?.to_owned();
            for a in &args[1..]{let part=string(a,"path part")?;if part.starts_with('/')||out.is_empty(){out=part.to_owned();}else{if !out.ends_with('/'){out.push('/');}out.push_str(part);}}
            Ok(json!(out))
        },
        "os_path_dirname"|"os_path_basename"=>{
            check_args(&args,1)?;let path=string(&args[0],"path")?;
            let at=path.rfind('/').map_or(0,|i|i+1);let(head,tail)=path.split_at(at);
            Ok(json!(if op=="os_path_basename"{tail}else if head.chars().all(|c|c=='/'){head}else{head.trim_end_matches('/')}))
        },
        "path_parent"=>{check_args(&args,1)?;let p=lexical(string(&args[0],"path")?)?;let parent=if p=="/"{"/"}else if let Some((a,_))=p.rsplit_once('/'){if a.is_empty(){"/"}else{a}}else{"."};Ok(json!(parent))},
        "path_name"=>{check_args(&args,1)?;let p=lexical(string(&args[0],"path")?)?;Ok(json!(if p=="."||p=="/"{""}else{path_name(&p)}))},
        "path_suffix"|"path_stem"=>{
            check_args(&args,1)?;let p=lexical(string(&args[0],"path")?)?;let tail=if p=="."||p=="/"{""}else{path_name(&p)};
            let suffix=tail.rfind('.').filter(|i|*i>0&&*i+1<tail.len()).map(|i|&tail[i..]).unwrap_or("");
            Ok(json!(if op=="path_suffix"{suffix}else{&tail[..tail.len()-suffix.len()]}))
        },
        "json_loads"=>{check_args(&args,1)?;parse(string(&args[0],"JSON text")?,b,c)},
        "json_dumps"=>{check_args(&args,2)?;Ok(json!(dump(&args[0],&args[1],b,c)?))},
        _=>{
            if args.is_empty(){return err("TypeError","source resource transition requires namespace state");}
            let state=args.remove(0);let mut store=read_store(state)?;
            let result=transition(&mut store,op,&args,b,c)?;
            let value=json!({"store":store,"result":result});
            // Independently check output tree before publishing the new
            // namespace. Every operation is an atomic value replacement.
            b.reserve(super::value_bytes(&value,b.max_bytes,0)?)?;Ok(value)
        }
    }
}
