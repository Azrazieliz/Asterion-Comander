//! Lexical repository comprehension. Call targets remain candidates until
//! resolved by the relevant language compiler and type checker.
use super::{array, cancelled, text};
mod java;
mod rust;
pub(crate) mod java_values;
pub(crate) mod c_values;
mod java_api_surface;
pub(crate) mod java_trace;
mod jvm_numeric;
pub(crate) mod java_api_repair;
pub(crate) mod kotlin;
pub(crate) mod gradle_kotlin;
pub(crate) mod android_xml;
use serde_json::{json, Value};
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::atomic::AtomicBool,
};

#[derive(Clone, Debug)]
struct Token {
    word: String,
    line: usize,
    byte: usize,
    end: usize,
    identifier: bool,
}
fn tokens(source: &str, language: &str, cancel: &AtomicBool) -> Result<Vec<Token>, String> {
    let c = source.char_indices().collect::<Vec<_>>();
    let mut i = 0;
    let mut line = 1;
    let mut out = Vec::new();
    while i < c.len() {
        if i % 4096 == 0 {
            cancelled(cancel)?;
        }
        let (byte, ch) = c[i];
        if ch.is_whitespace() {
            if ch == '\n' {
                line += 1
            }
            i += 1;
            continue;
        }
        if (ch == '/' && c.get(i + 1).is_some_and(|x| x.1 == '/'))
            || (ch == '#' && language == "python")
        {
            while i < c.len() && c[i].1 != '\n' {
                i += 1
            }
            continue;
        }
        if ch == '/' && c.get(i + 1).is_some_and(|x| x.1 == '*') {
            let mut depth = 1;
            i += 2;
            while i < c.len() && depth > 0 {
                if c[i].1 == '\n' {
                    line += 1
                }
                if c[i].1 == '/' && c.get(i + 1).is_some_and(|x| x.1 == '*') && matches!(language,"rust"|"kotlin") {
                    depth += 1;
                    i += 2
                } else if c[i].1 == '*' && c.get(i + 1).is_some_and(|x| x.1 == '/') {
                    depth -= 1;
                    i += 2
                } else {
                    i += 1
                }
            }
            if depth != 0 {
                return Err(format!("E_SOURCE: unterminated comment near byte {byte}"));
            }
            continue;
        }
        if language == "rust" && (ch == 'r' || ch == 'b') {
            let mut j = i + 1;
            if ch == 'b' && c.get(j).is_some_and(|x| x.1 == 'r') {
                j += 1
            }
            let hash_begin = j;
            while c.get(j).is_some_and(|x| x.1 == '#') {
                j += 1
            }
            if c.get(j).is_some_and(|x| x.1 == '"') && (ch == 'r' || j > i + 1) {
                let hashes = j - hash_begin;
                let start_line = line;
                i = j + 1;
                let mut closed = false;
                while i < c.len() {
                    if c[i].1 == '\n' {
                        line += 1
                    }
                    if c[i].1 == '"'
                        && (0..hashes).all(|n| c.get(i + 1 + n).is_some_and(|x| x.1 == '#'))
                    {
                        i += 1 + hashes;
                        closed = true;
                        break;
                    }
                    i += 1;
                }
                if !closed {
                    return Err(format!(
                        "E_SOURCE: unterminated raw literal at line {start_line}"
                    ));
                }
                out.push(Token {
                    word: "<literal>".into(),
                    line: start_line,
                    byte,
                    end: c.get(i).map_or(source.len(), |x| x.0),
                    identifier: false,
                });
                continue;
            }
        }
        // A Groovy regex/slashy value following the match operator is
        // opaque static source; brackets inside it are not code scopes.
        if language=="groovy"&&ch=='/'&&out.last().is_some_and(|token:&Token|token.word=="~"){
            let start_line=line;i+=1;let mut closed=false;
            while i<c.len(){if c[i].1=='\n'{line+=1;}if c[i].1=='\\'{i+=2;continue;}if c[i].1=='/'{i+=1;closed=true;break;}i+=1;}
            if !closed{return Err(format!("E_SOURCE: unterminated Groovy regex at line {start_line}"));}
            out.push(Token{word:"<literal>".into(),line:start_line,byte,end:c.get(i).map_or(source.len(),|x|x.0),identifier:false});continue;
        }
        // A Rust lifetime must not be interpreted as a character literal.
        let lifetime = language == "rust"
            && ch == '\''
            && c.get(i + 1)
                .is_some_and(|x| x.1.is_alphabetic() || x.1 == '_')
            && !c.get(i + 2).is_some_and(|x| x.1 == '\'');
        if (ch == '\'' || ch == '"' || ch == '`') && !lifetime {
            let start_line = line;
            let quote = ch;
            let triple = matches!(language, "python" | "java" | "kotlin" | "groovy")
                && c.get(i + 1).is_some_and(|x| x.1 == quote)
                && c.get(i + 2).is_some_and(|x| x.1 == quote);
            i += if triple { 3 } else { 1 };
            let mut closed = false;
            while i < c.len() {
                if c[i].1 == '\n' {
                    line += 1
                }
                if c[i].1 == '\\' && !(language=="kotlin"&&triple) {
                    i += 2;
                    continue;
                }
                if c[i].1 == quote
                    && (!triple
                        || (c.get(i + 1).is_some_and(|x| x.1 == quote)
                            && c.get(i + 2).is_some_and(|x| x.1 == quote)))
                {
                    i += if triple { 3 } else { 1 };
                    closed = true;
                    break;
                }
                i += 1;
            }
            if !closed {
                return Err(format!(
                    "E_SOURCE: unterminated literal at line {start_line}"
                ));
            }
            out.push(Token {
                word: "<literal>".into(),
                line: start_line,
                byte,
                end: c.get(i).map_or(source.len(), |x| x.0),
                identifier: false,
            });
            continue;
        }
        if ch.is_alphabetic() || ch == '_' || ch == '$' {
            let begin = i;
            i += 1;
            while i < c.len() && (c[i].1.is_alphanumeric() || c[i].1 == '_' || c[i].1 == '$') {
                i += 1
            }
            let end = c.get(i).map_or(source.len(), |x| x.0);
            out.push(Token {
                word: source[c[begin].0..end].into(),
                line,
                byte,
                end,
                identifier: true,
            });
            continue;
        }
        out.push(Token {
            word: ch.to_string(),
            line,
            byte,
            end: byte + ch.len_utf8(),
            identifier: false,
        });
        i += 1;
    }
    Ok(out)
}
fn pairs(tokens: &[Token]) -> Result<BTreeMap<usize, usize>, String> {
    let mut stack = Vec::<(usize, &str)>::new();
    let mut result = BTreeMap::new();
    for (i, t) in tokens.iter().enumerate() {
        if matches!(t.word.as_str(), "(" | "{" | "[") {
            stack.push((i, t.word.as_str()));
        } else if matches!(t.word.as_str(), ")" | "}" | "]") {
            let Some((j, open)) = stack.pop() else {
                return Err(format!("E_SOURCE: unmatched {} at line {}", t.word, t.line));
            };
            if !matches!(
                (open, t.word.as_str()),
                ("(", ")") | ("{", "}") | ("[", "]")
            ) {
                return Err(format!("E_SOURCE: mismatched delimiter at line {}", t.line));
            }
            result.insert(j, i);
            result.insert(i, j);
        }
    }
    if let Some((i, _)) = stack.last() {
        return Err(format!(
            "E_SOURCE: unclosed delimiter at line {}",
            tokens[*i].line
        ));
    }
    Ok(result)
}
#[derive(Clone)]
struct Symbol {
    name: String,
    kind: &'static str,
    index: usize,
    start: usize,
    end: usize,
    body: Option<usize>,
    path: String,
    id: String,
}
fn symbol(
    name: &Token,
    kind: &'static str,
    index: usize,
    start: usize,
    end: usize,
    body: Option<usize>,
    path: &str,
) -> Symbol {
    Symbol {
        name: name.word.clone(),
        kind,
        index,
        start,
        end,
        body,
        path: path.into(),
        id: asterion_store::persistence::hash(
            format!("{path}:{}:{}:{}:{kind}", name.line, name.byte, name.word).as_bytes(),
        ),
    }
}
fn symbols(
    t: &[Token],
    p: &BTreeMap<usize, usize>,
    language: &str,
    path: &str,
    line_starts: &[usize],
) -> Vec<Symbol> {
    let mut out = Vec::new();
    let mut declared = BTreeSet::new();
    for i in 0..t.len() {
        if language=="kotlin"&&t[i].word=="enum"&&t.get(i+1).is_some_and(|tok|tok.word=="class"){continue;}
        if language=="java"&&i>0&&t[i].word=="class"&&t[i-1].word=="."{continue;} // class literal, not a declaration
        let kind = match t[i].word.as_str() {
            "fn" | "def" => "function",
            "fun" if language=="kotlin"=>"function",
            "class" => "class",
            "object" if language=="kotlin"=>"object",
            "interface" => "interface",
            "struct" => "struct",
            "enum" => "enum",
            "trait" => "trait",
            "record" if language=="java"&&t.get(i+2).is_some_and(|tok|tok.word=="(")=>"record",
            _ => continue,
        };
        let Some(name) = t.get(i + 1).filter(|x| x.identifier) else {
            continue;
        };
        let mut end = i + 1;
        let mut body = None;
        if language == "python" {
            let indent = t[i].byte - line_starts[t[i].line - 1];
            for j in i + 2..t.len() {
                if t[j].line > name.line {
                    let first_on_line = j == 0 || t[j - 1].line < t[j].line;
                    if first_on_line && t[j].byte - line_starts[t[j].line - 1] <= indent {
                        break;
                    }
                }
                end = j;
            }
        } else {
            for j in i + 2..t.len() {
                if t[j].word == "{" {
                    body = Some(j);
                    end = *p.get(&j).unwrap_or(&j);
                    break;
                }
                if t[j].word == ";" {
                    end = j;
                    break;
                }
            }
        }
        declared.insert(i + 1);
        out.push(symbol(name, kind, i + 1, i, end, body, path));
    }
    if matches!(
        language,
        "java" | "kotlin" | "c" | "cpp" | "csharp" | "javascript" | "typescript"
    ) {
        let excluded = [
            "if",
            "for",
            "while",
            "switch",
            "catch",
            "synchronized",
            "new",
            "return",
            "throw",
            "assert",
            "sizeof",
            "typeof",
            "function",
        ];
        for i in 1..t.len().saturating_sub(1) {
            if !t[i].identifier
                || t[i + 1].word != "("
                || declared.contains(&i)
                || excluded.contains(&t[i].word.as_str())
            {
                continue;
            }
            if matches!(
                t[i - 1].word.as_str(),
                "." | "=" | "new" | "return" | "throw" | "," | "(" | ":" | "!" | "&" | "|"
            ) {
                continue;
            }
            let Some(&close) = p.get(&(i + 1)) else {
                continue;
            };
            let mut body = None;
            for j in close + 1..t.len() {
                if t[j].word == "{" {
                    body = Some(j);
                    break;
                }
                if matches!(t[j].word.as_str(), ";" | "=" | "(" | "}" | ",") {
                    break;
                }
            }
            let Some(open) = body else { continue };
            if out
                .iter()
                .any(|s| s.kind == "function" && s.start < i && i < s.end)
            {
                continue;
            }
            let end = *p.get(&open).unwrap_or(&open);
            declared.insert(i);
            out.push(symbol(&t[i], "function", i, i, end, Some(open), path));
        }
    }
    out.sort_by_key(|s| s.index);
    out
}
fn java_type(kind:&str)->bool{matches!(kind,"class"|"interface"|"enum"|"record")}
fn java_path(tokens:&[Token],wildcard:bool)->Option<String>{
    if tokens.is_empty(){return None;}
    for (i,t) in tokens.iter().enumerate(){
        if i%2==0{if !t.identifier&&!(wildcard&&i+1==tokens.len()&&t.word=="*"){return None;}}
        else if t.word!="."{return None;}
    }
    if tokens.len()%2==0{return None;}
    Some(tokens.iter().map(|t|t.word.as_str()).collect())
}
// Java performs Unicode translation before lexing. Preserve exact original
// offsets only when every eligible Unicode escape is structurally inert inside
// an already delimited literal. An escaped backslash in a string is not an
// eligible Unicode introducer. Anything that can change tokens remains unknown.
fn java_namespace_escapes_safe(source:&str,tokens:&[Token])->bool{
    let bytes=source.as_bytes();let mut i=0;
    while i<bytes.len(){
        if bytes[i]!=b'\\'{i+=1;continue;}
        let start=i;while i<bytes.len()&&bytes[i]==b'\\'{i+=1;}
        if (i-start)%2==0||bytes.get(i)!=Some(&b'u'){continue;}
        let slash=i-1;while bytes.get(i)==Some(&b'u'){i+=1;}
        let Some(end)=i.checked_add(4).filter(|&n|n<=bytes.len())else{return false;};
        let Some(hex)=std::str::from_utf8(&bytes[i..end]).ok().filter(|s|s.bytes().all(|b|b.is_ascii_hexdigit()))else{return false;};
        let Ok(value)=u16::from_str_radix(hex,16)else{return false;};
        if matches!(value,0x22|0x27|0x5c|0x0d|0x0a){return false;}
        let at=tokens.partition_point(|t|t.byte<slash);
        if at==0||tokens[at-1].word!="<literal>"||end>=tokens[at-1].end{return false;}
        i=end;
    }true
}
/// Exact source namespace declarations, without pretending to perform Java
/// type checking. Import targets and class qualifiers are lexical candidates.
fn java_namespace(source:&str,tokens:&[Token],symbols:&[Symbol],path:&str)->(Value,Vec<Value>,BTreeMap<String,String>){
    if !java_namespace_escapes_safe(source,tokens){
        return (json!({"state":"unresolved","reason":"Java pre-lexical Unicode transformation not established"}),vec![],BTreeMap::new());
    }
    let mut package=String::new();let mut declared_package=false;let mut imports=vec![];
    let bound=symbols.iter().filter(|s|java_type(s.kind)).map(|s|s.start).min().unwrap_or(tokens.len());
    let mut i=0;
    while i<bound{
        if !matches!(tokens[i].word.as_str(),"package"|"import"){i+=1;continue;}
        let kind=tokens[i].word.as_str();let start=i;let Some(end)=(i+1..bound).find(|&j|tokens[j].word==";")else{
            return (json!({"state":"unresolved","reason":"incomplete namespace declaration"}),vec![],BTreeMap::new());};
        let is_static=kind=="import"&&tokens.get(i+1).is_some_and(|t|t.word=="static");
        let first=i+1+usize::from(is_static);
        let Some(target)=java_path(&tokens[first..end],kind=="import")else{
            return (json!({"state":"unresolved","reason":"unadmitted Java namespace declaration"}),vec![],BTreeMap::new());};
        if kind=="package"{
            if declared_package||!imports.is_empty(){return (json!({"state":"unresolved","reason":"ambiguous package declaration"}),vec![],BTreeMap::new());}
            package=target;declared_package=true;
        }else{
            let wildcard=target.ends_with(".*");
            let (owner,member)=if is_static{match target.rsplit_once('.') {Some((owner,member))=>(Some(owner.to_owned()),Some(member.to_owned())),None=>(None,None)}}else{(None,None)};
            if is_static&&owner.is_none(){return (json!({"state":"unresolved","reason":"unqualified static import"}),vec![],BTreeMap::new());}
            imports.push(json!({"path":path,"line":tokens[start].line,"target":target,"kind":"import","evidence":"exact Java lexical declaration",
                "javaImport":true,"static":is_static,"wildcard":wildcard,"declaringType":owner,"member":member}));
        }
        i=end+1;
    }
    let mut names=BTreeMap::<String,String>::new();let mut types=vec![];
    for s in symbols.iter().filter(|s|java_type(s.kind)){
        if symbols.iter().any(|parent|parent.kind=="function"&&parent.start<s.start&&s.end<=parent.end){continue;}
        let enclosing=symbols.iter().filter(|p|java_type(p.kind)&&p.start<s.start&&s.end<=p.end).min_by_key(|p|p.end-p.start);
        let outer=enclosing.and_then(|p|names.get(&p.id)).map(String::as_str).unwrap_or(&package);
        let name=if outer.is_empty(){s.name.clone()}else{format!("{outer}.{}",s.name)};
        names.insert(s.id.clone(),name.clone());types.push(json!({"name":name,"simpleName":s.name,"symbol":s.id,"topLevel":enclosing.is_none()}));
    }
    let mut owners=BTreeMap::new();
    for s in symbols.iter().filter(|s|s.kind=="function"){
        if let Some(owner)=symbols.iter().filter(|p|java_type(p.kind)&&p.start<s.start&&s.end<=p.end).min_by_key(|p|p.end-p.start).and_then(|p|names.get(&p.id)){
            owners.insert(s.id.clone(),owner.clone());
        }
    }
    (json!({"state":"lexical","package":package,"types":types,"imports":imports,"compilerBindingEstablished":false}),imports,owners)
}
#[derive(Default)]
pub(crate) struct JavaSourceIndex{
    types:BTreeMap<String,BTreeSet<String>>,
    packages:BTreeMap<String,BTreeSet<String>>,
    files:BTreeMap<String,Value>,
    owners:BTreeMap<String,String>,
    methods:BTreeMap<(String,String),Vec<Value>>,
}
impl JavaSourceIndex{
    pub(crate) fn new<'a>(files:impl Iterator<Item=&'a Value>)->Self{
        let mut s=Self::default();
        for f in files{
            let ns=&f["javaNamespace"];if ns["state"]!="lexical"{continue;}
            let Some(path)=f["path"].as_str()else{continue};let package=ns["package"].as_str().unwrap_or("");
            s.files.insert(path.into(),ns.clone());
            for row in ns["types"].as_array().into_iter().flatten(){if let Some(name)=row["name"].as_str(){
                s.types.entry(name.into()).or_default().insert(path.into());
                if row["topLevel"]==true{s.packages.entry(package.into()).or_default().insert(name.into());}
            }}
            for row in f["symbols"].as_array().into_iter().flatten(){
                if let (Some(owner),Some(symbol),Some(name))=(row["javaOwner"].as_str(),row["id"].as_str(),row["name"].as_str()){
                    s.owners.insert(symbol.into(),owner.into());
                    s.methods.entry((owner.into(),name.into())).or_default().push(json!({"symbol":symbol,"path":path,"declaringType":owner}));
                }
            }
        }s
    }
    pub(crate) fn import_paths(&self,row:&Value)->BTreeSet<String>{
        let mut paths=BTreeSet::new();if row["javaImport"]!=true{return paths;}
        let target=row["target"].as_str().unwrap_or("");
        if row["static"]==true{if let Some(owner)=row["declaringType"].as_str(){if let Some(p)=self.types.get(owner){paths.extend(p.iter().cloned());}}}
        else if let Some(package)=target.strip_suffix(".*"){
            // Java on-demand imports may name a package or a declaring type.
            if let Some(names)=self.packages.get(package){for name in names{if let Some(p)=self.types.get(name){paths.extend(p.iter().cloned());}}}
            let prefix=format!("{package}.");for (name,p) in self.types.range(prefix.clone()..){if !name.starts_with(&prefix){break;}if !name[prefix.len()..].contains('.') {paths.extend(p.iter().cloned());}}
        }else if let Some(p)=self.types.get(target){paths.extend(p.iter().cloned());}
        paths
    }
    pub(crate) fn call_scope(&self,path:&str,row:&Value)->Value{
        let Some(ns)=self.files.get(path)else{return Value::Null};let Some(target)=row["target"].as_str()else{return Value::Null};
        let owner=row["caller"].as_str().and_then(|id|self.owners.get(id));
        let package=ns["package"].as_str().unwrap_or("");let imports=ns["imports"].as_array().map(Vec::as_slice).unwrap_or(&[]);
        let mut candidates=BTreeMap::<String,BTreeSet<&str>>::new();
        let mut add=|name:&str,reason:&'static str|{if self.types.contains_key(name){candidates.entry(name.into()).or_default().insert(reason);}};
        match row["qualifier"].as_str(){
            None|Some("this")=>{
                if let Some(owner)=owner{add(owner,"lexical owner");}
                if row["qualifier"].is_null(){for import in imports.iter().filter(|v|v["static"]==true&&v["member"].as_str().is_some_and(|m|m==target||m=="*")){
                    if let Some(t)=import["declaringType"].as_str(){add(t,"explicit static import");}
                }}
            },
            Some("super")=>{}, // inheritance needs actual type information
            Some(q)=>{
                add(q,"qualified type syntax");
                if !q.contains('.'){
                    let same=if package.is_empty(){q.to_owned()}else{format!("{package}.{q}")};add(&same,"same declared package");
                    if let Some(owner)=owner{add(&format!("{owner}.{q}"),"lexically nested type");}
                    for import in imports.iter().filter(|v|v["static"]==false){if let Some(full)=import["target"].as_str(){
                        if let Some(prefix)=full.strip_suffix(".*"){add(&format!("{prefix}.{q}"),"on-demand lexical import");}
                        else if full.rsplit('.').next()==Some(q){add(full,"explicit lexical import");}
                    }}
                }else{ // e.g. ImportedOuter.Inner.method() is a type candidate.
                    let (first,rest)=q.split_once('.').unwrap();for import in imports.iter().filter(|v|v["static"]==false&&v["wildcard"]==false){if let Some(full)=import["target"].as_str(){if full.rsplit('.').next()==Some(first){add(&format!("{full}.{rest}"),"imported enclosing type syntax");}}}
                }
            }
        }
        let mut methods=vec![];for (name,reasons) in &candidates{if let Some(rows)=self.methods.get(&(name.clone(),target.into())){for row in rows{let mut row=row.clone();row["scopeEvidence"]=json!(reasons);methods.push(row);}}}
        json!({"candidateTypes":candidates,"candidateSymbols":methods,"runtimeBindingEstablished":false,"scope":"lexical Java namespace only; receiver binding, inheritance, overload selection and dispatch unresolved"})
    }
}

// Python's exact native syntax is shared with the repository semantic linker.
// Keep scope/call/import identities, not an entire duplicated AST, in the public graph.
fn python_graph(source:&str,path:&str,memory:u64,cancel:&AtomicBool)->Result<(Vec<Value>,Vec<Value>,Vec<Value>),String>{
    let syntax=crate::cognition::engineering::python_syntax::module(source,memory)?;
    let starts=crate::cognition::engineering::python_syntax::line_starts(source);
    let point=|line:&Value,column:&Value|->Result<usize,String>{
        let row=line.as_u64().and_then(|n|n.checked_sub(1)).ok_or("E_SOURCE: native syntax line")? as usize;
        let base=*starts.get(row).ok_or("E_SOURCE: native syntax outside source")?;
        let offset=column.as_u64().ok_or("E_SOURCE: native syntax byte column")? as usize;
        base.checked_add(offset).filter(|n|*n<=source.len()&&source.is_char_boundary(*n)).ok_or("E_SOURCE: native syntax byte span".into())
    };
    let mut symbols=Vec::new();let mut calls=Vec::new();let mut imports=Vec::new();
    let mut pending=vec![(&syntax,None::<String>,None::<String>)];
    while let Some((node,parent,caller))=pending.pop(){
        cancelled(cancel)?;
        match node {
            Value::Array(values)=>{for child in values.iter().rev(){pending.push((child,parent.clone(),caller.clone()));}},
            Value::Object(fields)=>{
                let typ=node["_type"].as_str().unwrap_or("");
                let mut nested_parent=parent.clone();let mut nested_caller=caller.clone();
                if matches!(typ,"FunctionDef"|"AsyncFunctionDef"|"ClassDef"){
                    let name=node["name"].as_str().ok_or("E_SOURCE: native declaration identity")?;
                    let begin=point(&node["lineno"],&node["col_offset"])?;
                    let end=point(&node["end_lineno"],&node["end_col_offset"])?;
                    if begin>=end{return Err("E_SOURCE: empty native declaration span".into());}
                    let id=format!("{path}:{begin}:{name}");
                    let kind=if typ=="ClassDef"{"class"}else{"function"};
                    let mut symbol=json!({"id":id,"name":name,"kind":kind,"path":path,"line":node["lineno"],
                        "end_line":node["end_lineno"],"byte_start":begin,"byte_end":end,"parent":parent,"has_body":true,
                        "syntaxKind":typ});
                    if parent.is_none(){if let Some(signature)=crate::cognition::engineering::source_projection::python_declared_signature(node){symbol["pythonValueSignature"]=signature;}}
                    symbols.push(symbol);
                    nested_parent=Some(id.clone());
                    // A class body inside a callable is not attributed to the
                    // outer callable as if its methods run at class definition.
                    nested_caller=if kind=="function"{Some(id)}else{None};
                }
                if typ=="Call"{
                    let func=&node["func"];
                    let (target,qualifier)=match func["_type"].as_str().unwrap_or(""){
                        "Name"=>(func["id"].as_str().unwrap_or("<name>"),Value::Null),
                        "Attribute"=>{
                            let value=&func["value"];
                            let q=if value["_type"]=="Name"{value["id"].clone()}else{Value::Null};
                            (func["attr"].as_str().unwrap_or("<attribute>"),q)
                        },
                        _=>("<dynamic callable>",Value::Null),
                    };
                    calls.push(json!({"caller":caller,"target":target,"qualifier":qualifier,"path":path,
                        "line":node["lineno"],"evidence":"native parsed invocation syntax","resolution":"unresolved"}));
                }
                if typ=="Import"||typ=="ImportFrom"{
                    if let Some(names)=node["names"].as_array(){
                        for alias in names{
                            let name=alias["name"].as_str().ok_or("E_SOURCE: native import alias")?;
                            let target=if typ=="ImportFrom"{
                                let level=node["level"].as_u64().unwrap_or(0) as usize;
                                let module=node["module"].as_str().unwrap_or("");
                                format!("{}{}{}{}", ".".repeat(level),module,if module.is_empty(){""}else{"."},name)
                            }else{name.to_owned()};
                            imports.push(json!({"path":path,"line":node["lineno"],"target":target,
                                "alias":alias["asname"],"kind":typ,"module":if typ=="ImportFrom"{node["module"].clone()}else{json!(name)},
                                "relativeLevel":if typ=="ImportFrom"{node["level"].clone()}else{json!(0)},
                                "importedName":if typ=="ImportFrom"{json!(name)}else{Value::Null},
                                "evidence":"native parsed import declaration"}));
                        }
                    }
                }
                for (field,child) in fields.iter().rev(){
                    // Decorators/defaults are evaluated in the enclosing scope.
                    let (p,c)=if matches!(typ,"FunctionDef"|"AsyncFunctionDef"|"ClassDef")&&field!="body"{
                        (&parent,&caller)
                    }else{(&nested_parent,&nested_caller)};
                    pending.push((child,p.clone(),c.clone()));
                }
            },
            _=>{},
        }
    }
    symbols.sort_by_key(|row|row["byte_start"].as_u64().unwrap_or(0));
    calls.sort_by_key(|row|row["line"].as_u64().unwrap_or(0));
    imports.sort_by_key(|row|row["line"].as_u64().unwrap_or(0));
    Ok((symbols,calls,imports))
}
/// Admit the finite native Rust parser stack and approximate resident syntax
/// footprint before passing exact source into a recursive AST parser.
pub(crate) fn admit_rust_source(source:&str,memory:u64,cancel:&AtomicBool)->Result<u64,String>{
    let estimate=(source.len()as u64).saturating_mul(96).saturating_add(65536);
    if estimate>memory{return Err("E_RESOURCE: native Rust source syntax memory admission".into());}
    cancelled(cancel)?;
    let tokens=tokens(source,"rust",cancel)?;let mut nesting=0usize;
    for token in &tokens{match token.word.as_str(){"("|"["|"{"=>{nesting+=1;if nesting>512{return Err("E_RESOURCE: native Rust parser stack admission".into());}},")"|"]"|"}"=>nesting=nesting.saturating_sub(1),_=>{}}}
    Ok(estimate)
}
pub(super) fn analyze(request: &Value, cancel: &AtomicBool) -> Result<Value, String> {
    let files = array(request, "files")?;
    let target = request
        .get("semanticTarget")
        .map(|v| text(v, "path"))
        .transpose()?;
    let compare = request["semanticTarget"]
        .get("comparePath")
        .map(|_| text(&request["semanticTarget"], "comparePath"))
        .transpose()?;
    let acquisition = request["semanticTarget"]
        .get("compareAcquisition")
        .is_some();
    if acquisition {
        // This is a read-only comparison, never a way to send future labels,
        // alter a fitted program, request a repair, or start a challenge.
        let contract = request["semanticTarget"]
            .as_object()
            .ok_or("E_INPUT: semantic target")?;
        if !contract.contains_key("sourceFileSha256")
            || contract.keys().any(|key| {
                !matches!(
                    key.as_str(),
                    "path"
                        | "method"
                        | "sourceFileSha256"
                        | "domain"
                        | "bindings"
                        | "compareAcquisition"
                        | "exhaustiveLimit"
                )
            })
            || [
                "validation",
                "observation",
                "observations",
                "challenge",
                "expected",
                "heldout",
                "predict",
                "points",
                "expression",
            ]
            .iter()
            .any(|key| request.get(*key).is_some())
        {
            return Err("E_INPUT: compareAcquisition requires one pinned method and no independent answers or comparison source".into());
        }
    }
    if compare.is_none()
        && !acquisition
        && ["compareSourceFileSha256", "exhaustiveLimit"]
            .iter()
            .any(|key| request["semanticTarget"].get(*key).is_some())
    {
        return Err("E_INPUT: comparison controls require comparePath".into());
    }
    if compare.is_some() && compare == target {
        return Err("E_INPUT: distinct arithmetic comparison paths required".into());
    }
    let mut meter = target.map(|_| java::meter(request, cancel)).transpose()?;
    let mut semantics = None;
    let mut candidate = None;
    let mut range_rejection = None;
    let mut file_results = Vec::new();
    let mut calls = Vec::<Value>::new();
    let mut dependencies = Vec::new();
    let mut paths = BTreeSet::new();
    for file in files {
        cancelled(cancel)?;
        let path = text(file, "path")?;
        let language = text(file, "language")?.to_ascii_lowercase();
        let source = text(file, "source")?;
        if path.is_empty() || !paths.insert(path.to_owned()) {
            return Err("E_INPUT: distinct nonempty source paths required".into());
        }
        if !matches!(
            language.as_str(),
            "rust"
                | "java"
                | "kotlin"
                | "python"
                | "c"
                | "cpp"
                | "csharp"
                | "javascript"
                | "typescript"
                | "xml"
                | "groovy"
        ) {
            return Err(format!(
                "E_LANGUAGE: unsupported structural lexer {language}"
            ));
        }
        let selected = target == Some(path) || compare == Some(path);
        if selected {
            if language != "java" {
                return Err(
                    "E_LANGUAGE: semantic lowering currently supports bounded Java integer methods"
                        .into(),
                );
            }
            java::admit(request, source, compare == Some(path))?;
        }
        if language=="python"{
            let memory=request["memory_bytes"].as_u64().unwrap_or(64<<20);
            let (symbols,mut parsed_calls,mut parsed_imports)=python_graph(source,path,memory,cancel)?;
            calls.append(&mut parsed_calls);dependencies.append(&mut parsed_imports);
            file_results.push(json!({"path":path,"language":language,"source_sha256":asterion_store::persistence::hash(source.as_bytes()),
                "revision_claim":file.get("revision"),"lines":source.lines().count(),"symbols":symbols,
                "parser":"native RustPython syntax","pythonValueProfile":3,"lexicalOnly":false,"semanticQualification":false}));
            continue;
        }
        if language=="rust"{
            let memory=request["memory_bytes"].as_u64().unwrap_or(64<<20);
            let (symbols,mut parsed_calls,mut parsed_imports)=rust::analyze(source,path,memory,cancel)?;
            calls.append(&mut parsed_calls);dependencies.append(&mut parsed_imports);
            file_results.push(json!({"path":path,"language":language,"source_sha256":asterion_store::persistence::hash(source.as_bytes()),
                "revision_claim":file.get("revision"),"lines":source.lines().count(),"symbols":symbols,
                "parser":"native syn Rust syntax","rustValueProfile":1,"lexicalOnly":false,"semanticQualification":false,
                "syntaxScope":"declarations, owned function call syntax, use trees and opaque macros; no compiler or build effects"}));
            continue;
        }
        if language=="kotlin"{
            let memory=request["memory_bytes"].as_u64().unwrap_or(64<<20);
            let (mut unit,mut observed_calls,mut observed_imports)=kotlin::analyze(source,path,file.get("revision"),memory,cancel)?;
            if path.ends_with(".gradle.kts"){unit["gradleStructure"]=gradle_kotlin::analyze(source,path,memory,cancel)?;}
            file_results.push(unit);calls.append(&mut observed_calls);dependencies.append(&mut observed_imports);continue;
        }
        if language=="groovy"{
            if !path.ends_with(".gradle"){return Err("E_LANGUAGE: only original Groovy Gradle declaration syntax is admitted".into());}
            let memory=request["memory_bytes"].as_u64().unwrap_or(64<<20);
            let structure=gradle_kotlin::analyze(source,path,memory,cancel)?;
            file_results.push(json!({"path":path,"language":"groovy","source_sha256":asterion_store::persistence::hash(source.as_bytes()),"revision_claim":file.get("revision"),"lines":source.lines().count(),"symbols":[],"gradleStructure":structure,"parser":"native static Groovy Gradle declarations","lexicalOnly":false,"semanticQualification":false}));continue;
        }
        if language=="xml"{
            let memory=request["memory_bytes"].as_u64().unwrap_or(64<<20);
            file_results.push(android_xml::analyze(source,path,file.get("revision"),memory,cancel)?);continue;
        }
        let ts = tokens(source, &language, cancel)?;
        let starts = std::iter::once(0)
            .chain(source.match_indices('\n').map(|(i, _)| i + 1))
            .collect::<Vec<_>>();
        let pairs = pairs(&ts)?;
        let ss = symbols(&ts, &pairs, &language, path, &starts);
        if selected {
            let checked = java::lower(
                request,
                source,
                &ts,
                &ss,
                meter.as_mut().ok_or("E_INPUT: missing target")?,
                cancel,
            )?;
            match checked {
                java::Assessment::Executable(unit) if target == Some(path) => {
                    semantics = Some(unit)
                }
                java::Assessment::Executable(unit) => candidate = Some(unit),
                java::Assessment::Rejected(report) => range_rejection = Some(report),
            }
        }
        let (namespace,mut java_imports,java_owners)=if language=="java"{java_namespace(source,&ts,&ss,path)}else{(Value::Null,vec![],BTreeMap::new())};
        dependencies.append(&mut java_imports);
        let declarations = ss.iter().map(|s| s.index).collect::<BTreeSet<_>>();
        for i in 0..ts.len() {
            if language!="java"&&matches!(ts[i].word.as_str(), "use" | "import" | "include") {
                let end = (i + 1..ts.len())
                    .find(|&j| ts[j].word == ";" || ts[j].line > ts[i].line)
                    .unwrap_or(ts.len());
                let target = ts[i + 1..end]
                    .iter()
                    .map(|t| t.word.as_str())
                    .collect::<String>();
                dependencies.push(json!({"path":path,"line":ts[i].line,"target":target,"kind":ts[i].word,"evidence":"lexical declaration"}));
            }
            if ts[i].identifier
                && ts.get(i + 1).is_some_and(|t| t.word == "(")
                && !declarations.contains(&i)
                && ![
                    "if",
                    "for",
                    "while",
                    "switch",
                    "catch",
                    "synchronized",
                    "sizeof",
                    "typeof",
                    "with",
                    "match",
                ]
                .contains(&ts[i].word.as_str())
            {
                let owner = ss
                    .iter()
                    .filter(|s| s.kind == "function" && s.start < i && i <= s.end)
                    .min_by_key(|s| s.end - s.start);
                if let Some(owner) = owner {
                    let qualifier = if i >= 2 && matches!(ts[i - 1].word.as_str(), "." | ":") {
                        if language=="java"&&ts[i-1].word=="."&&ts[i-2].identifier{
                            let mut start=i-2;while start>=2&&ts[start-1].word=="."&&ts[start-2].identifier{start-=2;}
                            Some(ts[start..i-1].iter().map(|t|t.word.as_str()).collect::<String>())
                        }else{Some(ts[i - 2].word.clone())}
                    } else {
                        None
                    };
                    calls.push(json!({"caller":owner.id,"target":ts[i].word,"qualifier":qualifier,"path":path,"line":ts[i].line,"evidence":"observed invocation syntax","resolution":"unresolved"}));
                }
            }
        }
        let encoded=ss.iter().map(|s|{let parent=ss.iter().filter(|p|p.id!=s.id&&p.start<s.start&&s.end<=p.end).min_by_key(|p|p.end-p.start);
            let mut row=json!({"id":s.id,"name":s.name,"kind":s.kind,"path":path,"line":ts[s.start].line,"end_line":ts[s.end].line,"byte_start":ts[s.start].byte,"byte_end":ts[s.end].end,"parent":parent.map(|p|p.id.clone()),"has_body":s.body.is_some()||language=="python"});
            if let Some(owner)=java_owners.get(&s.id){row["javaOwner"]=json!(owner);if let Some(signature)=java_values::signature_metadata(&ts,s,owner){row["javaValueSignature"]=signature;}if let Some(surface)=java_api_surface::surface(&ts,&pairs,s,owner){row["javaApiSurface"]=surface;}}row}).collect::<Vec<_>>();
        let digest = asterion_store::persistence::hash(source.as_bytes());
        let mut file=json!({"path":path,"language":language,"source_sha256":digest,"revision_claim":file.get("revision"),"lines":source.lines().count(),"tokens":ts.len(),"symbols":encoded,"lexicalOnly":true,"semanticQualification":false});
        if language=="java"{file["javaNamespace"]=namespace;file["javaValueProfile"]=json!(2);file["javaApiProfile"]=json!(1);}file_results.push(file);
    }
    let java_index=JavaSourceIndex::new(file_results.iter());
    for dep in &mut dependencies{if dep["javaImport"]==true{dep["candidateSourcePaths"]=json!(java_index.import_paths(dep));dep["runtimeBindingEstablished"]=json!(false);}}
    for c in &mut calls {
        let target = c["target"].as_str().unwrap_or("");
        let options = file_results.iter().flat_map(|f| f["symbols"].as_array().into_iter().flatten())
            .filter(|s| s["kind"] == "function" && s["name"] == target)
            .map(|s| json!({"symbol":s["id"],"path":s["path"]}))
            .collect::<Vec<_>>();
        c["resolution"] = json!(if options.is_empty() {
            "unresolved"
        } else if options.len() == 1 {
            "candidate"
        } else {
            "ambiguous"
        });
        c["candidates"] = json!(options);
        let scope=java_index.call_scope(c["path"].as_str().unwrap_or(""),c);
        if !scope.is_null(){c["javaLexicalScope"]=scope;}
    }
    let mut result = json!({"schema":"asterion.control.source-structure/1","files":file_results,"calls":calls,"dependencies":dependencies,"observed":{"source_digests":true,"lexical_spans":true},
        "limitations":["Call targets are candidates until resolved by a language compiler/type checker.","Preprocessor expansion, dynamic dispatch, reflection, macros and generated sources are not resolved.","Source structure is a bootstrap mechanism, not independently qualified software-engineering intelligence."],"external_intelligence_used":false});
    if let Some(report) = range_rejection {
        result["semantics"] = report;
    } else if let Some(mut meter) = meter {
        let mut reference =
            semantics.ok_or("E_SCOPE: requested semantic source path not present")?;
        if compare.is_some() || acquisition {
            let revised = if acquisition {
                None
            } else {
                Some(
                    candidate
                        .as_deref()
                        .ok_or("E_SCOPE: requested comparison source path not present")?,
                )
            };
            let report = java::compare(request, &reference, revised, &mut meter)?;
            reference.compiled.document["comparison"] = report;
            reference.compiled.document["workUnits"] = json!(meter.spent);
        }
        result["semantics"] = reference.compiled.document;
    }
    Ok(result)
}
