//! Kotlin source ownership and native, typed value-function linkage. The same
//! WP09 program runtime executes Kotlin source semantics without JVM startup,
//! build plugins or ambient Android effects. Unsupported source is unresolved.
use super::{Token,tokens,pairs,symbol,symbols};
#[path="kotlin/contracts.rs"]
mod contracts;
#[path="kotlin/emit.rs"]
mod emit;
#[path="kotlin/index.rs"]
mod index;
#[path="kotlin/type_graph.rs"]
mod type_graph;
#[path="kotlin/records.rs"]
mod records;
pub(crate) use index::Index as KotlinSourceIndex;
pub(crate) use contracts::scan as contract_cases;
pub(crate) use emit::{emit,emit_new,unify_product_input_contract};
pub use emit::infer_new_declaration;
use crate::cognition::engineering::{digest,program,analyze_program,nonempty,required,resident_bytes};
use serde_json::{json,Value};
use std::{collections::{BTreeMap,BTreeSet},sync::{Arc,atomic::{AtomicBool,Ordering}}};
const UNSUPPORTED:&str="E_UNSUPPORTED: outside admitted original Kotlin value semantics";
#[derive(Clone,Debug,Eq,PartialEq,Ord,PartialOrd,serde::Serialize,serde::Deserialize)]
enum Ty { String, Boolean, Int, Null, Nullable(Box<Ty>), List(Box<Ty>), Named(String), Record{qualified:String,fields:Vec<(String,Ty)>} }
impl Ty {
    fn parse(x:&str)->Option<Self>{
        if x=="Nothing?"{return Some(Self::Null);}
        if let Some(inner)=x.strip_suffix('?'){return Some(Self::parse(inner)?.nullable());}
        if let Some(inner)=x.strip_prefix("List<").and_then(|v|v.strip_suffix('>')){return Some(Self::List(Box::new(Self::parse(inner)?)));}
        match x{"String"=>Some(Self::String),"Boolean"=>Some(Self::Boolean),"Int"=>Some(Self::Int),_=>None}
    }
    fn parse_declared(x:&str)->Option<Self>{
        if let Some(known)=Self::parse(x){return Some(known);}
        if let Some(inner)=x.strip_suffix('?'){return Some(Self::parse_declared(inner)?.nullable());}
        if let Some(inner)=x.strip_prefix("List<").and_then(|v|v.strip_suffix('>')){return Some(Self::List(Box::new(Self::parse_declared(inner)?)));}
        match x{"kotlin.String"=>return Some(Self::String),"kotlin.Boolean"=>return Some(Self::Boolean),"kotlin.Int"=>return Some(Self::Int),_=>{}}
        if x.split('.').all(|part|!part.is_empty()&&part.chars().enumerate().all(|(i,c)|if i==0{c.is_alphabetic()||c=='_'}else{c.is_alphanumeric()||c=='_'})){Some(Self::Named(x.into()))}else{None}
    }
    fn unresolved_named(&self)->bool{match self{Self::Named(_)=>true,Self::Nullable(ty)|Self::List(ty)=>ty.unresolved_named(),Self::Record{fields,..}=>fields.iter().any(|(_,ty)|ty.unresolved_named()),_=>false}}
    fn record_names(&self,out:&mut BTreeSet<String>){match self{Self::Record{qualified,fields}=>{out.insert(qualified.clone());for(_,ty)in fields{ty.record_names(out);}},Self::Nullable(ty)|Self::List(ty)=>ty.record_names(out),_=>{}}}
    fn name(&self)->String{match self{Self::String=>"String".into(),Self::Boolean=>"Boolean".into(),Self::Int=>"Int".into(),Self::Null=>"Nothing?".into(),Self::Nullable(inner)=>format!("{}?",inner.name()),Self::List(inner)=>format!("List<{}>",inner.name()),Self::Named(name)=>name.clone(),Self::Record{qualified,..}=>qualified.clone()}}
    fn nullable(&self)->Self{if matches!(self,Self::Nullable(_)|Self::Null){self.clone()}else{Self::Nullable(Box::new(self.clone()))}}
    fn nonnull(&self)->Option<Self>{Some(match self{Self::Nullable(inner)=>(**inner).clone(),Self::Null=>return None,other=>other.clone()})}
    fn accepts(&self,actual:&Self)->bool{self==actual||match(self,actual){(Self::Nullable(_),Self::Null)=>true,(Self::Nullable(expected),Self::Nullable(provided))=>expected.accepts(provided),(Self::Nullable(expected),other)=>expected.accepts(other),(Self::List(expected),Self::List(provided))=>expected.accepts(provided),_=>false}}
    fn join(&self,other:&Self)->Option<Self>{
        if self.accepts(other){Some(self.clone())}else if other.accepts(self){Some(other.clone())}else if *self==Self::Null{Some(other.nullable())}else if *other==Self::Null{Some(self.nullable())}
        else if let(Self::List(a),Self::List(b))=(self,other){Some(Self::List(Box::new(a.join(b)?)))}
        else if matches!(self,Self::Nullable(_))||matches!(other,Self::Nullable(_)){Some(self.nonnull()?.join(&other.nonnull()?)?.nullable())}else{None}
    }
    fn projection(&self)->Value{match self{Self::String=>json!({"kind":"string"}),Self::Boolean=>json!({"kind":"boolean"}),Self::Int=>json!({"kind":"integer","minimum":i32::MIN,"maximum":i32::MAX}),Self::Null=>json!({"kind":"null"}),Self::Nullable(inner)=>json!({"kind":"union","options":[{"kind":"null"},inner.projection()]}),Self::List(inner)=>json!({"kind":"array","items":inner.projection()}),Self::Record{fields,..}=>json!({"kind":"record","fields":fields.iter().map(|(name,ty)|(name.clone(),ty.projection())).collect::<BTreeMap<_,_>>(),"additional":false}),Self::Named(_)=>json!({"kind":"unresolved"})}}
}
fn type_tokens(t:&[Token],at:&mut usize)->Option<Ty>{fn parse(t:&[Token],at:&mut usize,depth:usize)->Option<Ty>{if depth>=256{return None;}
    let mut ty=if word(t,*at)=="List"&&word(t,*at+1)=="<"{*at+=2;let item=parse(t,at,depth+1)?;if word(t,*at)!=">"{return None;}*at+=1;Ty::List(Box::new(item))}
        else{let mut written=name(t.get(*at)?)?;*at+=1;while word(t,*at)=="."&&t.get(*at+1).is_some_and(|token|token.identifier){written.push('.');written.push_str(word(t,*at+1));*at+=2;}Ty::parse_declared(&written)?};
    if word(t,*at)=="?"{ty=ty.nullable();*at+=1;}Some(ty)}parse(t,at,0)}
#[derive(Clone)]struct Signature { params:Vec<(String,Ty)>, result:Option<Ty>, body:usize,end:usize,block:bool,private:bool,admitted:bool }
#[derive(Clone)]struct Decl { name:String, index:usize,start:usize,end:usize, top:bool, sig:Option<Signature> }
#[derive(Clone)]struct Namespace {package:String, imports:Vec<(String,Option<String>,bool)> }
fn check(cancel:&AtomicBool)->Result<(),String>{if cancel.load(Ordering::Acquire){Err("E_CANCELLED: Kotlin original source computation".into())}else{Ok(())}}
fn word(t:&[Token],i:usize)->&str{t.get(i).map(|v|v.word.as_str()).unwrap_or("")}
fn canonical(path:&str)->bool{!path.is_empty()&&!path.starts_with('/')&&!path.contains('\\')&&!path.chars().any(char::is_control)&&path.split('/').all(|p|!p.is_empty()&&p!="."&&p!="..")}
fn name(token:&Token)->Option<String>{if token.identifier&&!token.word.contains('$'){Some(token.word.clone())}else{None}}
fn namespace(t:&[Token])->Result<Namespace,String>{
    let mut ns=Namespace{package:String::new(),imports:vec![]};let mut at=0;let mut package_seen=false;
    // File annotations are metadata, not directives the value linker executes.
    while at<t.len(){
        if word(t,at)=="@" {let line=t[at].line;while at<t.len()&&t[at].line==line{at+=1;}continue;}
        let kind=word(t,at);if !matches!(kind,"package"|"import"){break;}
        let line=t[at].line;at+=1;let mut parts=vec![];let mut wildcard=false;
        loop{let part=t.get(at).and_then(name).ok_or("E_SOURCE: Kotlin qualified package/import path")?;parts.push(part);at+=1;
            if word(t,at)!="."{break;}at+=1;if word(t,at)=="*"{wildcard=true;at+=1;break;}}
        let mut alias=None;if word(t,at)=="as"{at+=1;alias=Some(t.get(at).and_then(name).ok_or("E_SOURCE: Kotlin import alias")?);at+=1;}
        if word(t,at)==";"{at+=1;}else if t.get(at).is_some_and(|tok|tok.line==line){return Err("E_SOURCE: ambiguous Kotlin package/import suffix".into());}
        if kind=="package"{if package_seen||alias.is_some()||wildcard{return Err("E_SOURCE: Kotlin package declaration".into());}package_seen=true;ns.package=parts.join(".");}
        else{if wildcard&&alias.is_some(){return Err("E_SOURCE: Kotlin wildcard alias".into());}ns.imports.push((parts.join("."),alias,wildcard));}
    }Ok(ns)
}
fn next_decl(t:&[Token],start:usize,p:&BTreeMap<usize,usize>)->usize{
    let mut at=start;while at<t.len(){
        if word(t,at)==";"{return at;}
        if at>start&&t[at].line>t[at-1].line&&matches!(word(t,at),"fun"|"class"|"enum"|"interface"|"object"|"typealias"|"val"|"var"|"private"|"public"|"internal"|"protected"|"override"|"suspend"|"inline"|"@") {return at;}
        if matches!(word(t,at),"("|"["|"{"){if let Some(end)=p.get(&at){at=end+1;continue;}}
        if word(t,at)=="}"{return at;}at+=1;
    }at
}
fn signature(t:&[Token],p:&BTreeMap<usize,usize>,i:usize,top:bool)->Option<(Decl,usize)>{
    let index=i+1;let n=t.get(index).and_then(name)?;let mut at=index+1;
    if word(t,at)!="("{return None;}let close=*p.get(&at)?;at+=1;
    let mut params=vec![];let mut seen=BTreeSet::new();let mut supported=true;
    while at<close{
        let Some(parameter)=t.get(at).and_then(name)else{supported=false;break;};at+=1;
        if word(t,at)!=":"{supported=false;break;}at+=1;
        let Some(ty)=type_tokens(t,&mut at)else{supported=false;break;};
        if !seen.insert(parameter.clone()){supported=false;break;}params.push((parameter,ty));
        if at==close{break;}if word(t,at)!=","{supported=false;break;}at+=1;
    }
    at=close+1;let result=if word(t,at)==":"{at+=1;let ty=type_tokens(t,&mut at);if ty.is_none(){supported=false;at+=1;}ty}else{None};
    let (body,end,block)=if word(t,at)=="{"{let end=*p.get(&at)?;(at+1,end,true)}else if word(t,at)=="="{(at+1,next_decl(t,at+1,p),false)}else{return Some((Decl{name:n,index,start:i,end:close,top,sig:None},close+1));};
    let mut prefix=i;while prefix>0&&matches!(word(t,prefix-1),"public"|"private"|"internal"|"protected"|"inline"|"suspend"|"operator"|"tailrec"|"infix"|"external"|"override"|"actual"|"expect"){prefix-=1;}
    let mods=&t[prefix..i];let private=mods.iter().any(|m|matches!(m.word.as_str(),"private"|"internal"));
    let safe_mods=mods.iter().all(|m|matches!(m.word.as_str(),"public"|"private"|"internal"));
    // Only top-level value declarations with an admitted signature enter the
    // pure linker. Kotlin effectful annotations/receiver/init semantics are
    // not silently treated as ordinary functions.
    let annotated=(0..prefix).rev().take_while(|&j|t[j].line+1>=t[prefix].line&&!matches!(word(t,j),"}"|";"|"fun"|"package"|"import")).any(|j|word(t,j)=="@");
    let admitted=top&&supported&&safe_mods&&!annotated&&(!block||result.is_some())&&body<end;
    let sig=Signature{params,result,body,end,block,private,admitted};
    let last=if block{end}else{end.saturating_sub(1).max(close)};Some((Decl{name:n,index,start:prefix,end:last,top,sig:Some(sig)},if block{end+1}else{end}))
}
fn declarations(t:&[Token],p:&BTreeMap<usize,usize>)->Vec<Decl>{
    let mut out=vec![];let mut depth=0usize;for i in 0..t.len(){
        if word(t,i)=="fun"{if let Some((decl,_))=signature(t,p,i,depth==0){out.push(decl);}}
        if matches!(word(t,i),"{"|"("|"["){depth+=1;}else if matches!(word(t,i),"}"|")"|"]"){depth=depth.saturating_sub(1);}
    }out
}
fn metadata(d:&Decl,ns:&Namespace)->Option<Value>{let sig=d.sig.as_ref().filter(|s|s.admitted)?;Some(json!({"package":ns.package,"parameterTypes":sig.params.iter().map(|(_,ty)|ty.name()).collect::<Vec<_>>(),"parameters":sig.params.iter().map(|(name,ty)|json!({"name":name,"type":ty.name()})).collect::<Vec<_>>(),"returnType":sig.result.as_ref().map(Ty::name),"topLevel":d.top,"bodyLowered":false}))}
fn declared_name(ns:&Namespace,written:&str)->(Option<String>,&'static str){
    let first=written.split('.').next().unwrap_or("");let suffix=written.strip_prefix(first).unwrap_or("");let imports=ns.imports.iter().filter(|(target,alias,wildcard)|!*wildcard&&alias.as_deref().unwrap_or_else(||target.rsplit('.').next().unwrap_or(""))==first).map(|(target,_,_)|format!("{target}{suffix}")).collect::<BTreeSet<_>>();
    if imports.len()==1{return (imports.into_iter().next(),"explicit-import");}if imports.is_empty()&&written.contains('.')&&first.chars().next().is_some_and(char::is_lowercase){return(Some(written.into()),"written-qualified");}(None,"unresolved")
}
fn annotations(t:&[Token],p:&BTreeMap<usize,usize>,start:usize,ns:&Namespace)->Vec<Value>{
    let mut result=vec![];let mut cursor=start;
    loop{while cursor>0&&matches!(word(t,cursor-1),"public"|"private"|"internal"|"protected"|"override"|"abstract"|"open"|"final"|"suspend"|"inline"|"data"|"sealed"){cursor-=1;}
        if cursor==0{break;}let end=cursor;let arguments=word(t,cursor-1)==")";if arguments{let Some(open)=p.get(&(cursor-1))else{break;};cursor=*open;}
        let name_end=cursor;if cursor==0||!t[cursor-1].identifier{break;}cursor-=1;while cursor>=2&&word(t,cursor-1)=="."&&t[cursor-2].identifier{cursor-=2;}
        let written=t[cursor..name_end].iter().map(|t|t.word.as_str()).collect::<String>();let use_site=if cursor>=2&&word(t,cursor-1)==":"&&t[cursor-2].identifier{let site=t[cursor-2].word.clone();cursor-=2;Some(site)}else{None};
        if cursor==0||word(t,cursor-1)!="@"{break;}cursor-=1;let(qualified,resolution)=declared_name(ns,&written);
        result.push(json!({"writtenName":written,"qualifiedName":qualified,"resolution":resolution,"useSite":use_site,"argumentsPresent":arguments,"startByte":t[cursor].byte,"endByte":t[end-1].end,"runtimeBindingEstablished":false}));
    }result.reverse();result
}
fn supertypes(t:&[Token],p:&BTreeMap<usize,usize>,s:&super::Symbol,ns:&Namespace)->Vec<Value>{
    let mut at=s.index+1;let end=s.body.unwrap_or(s.end+1);let mut out=vec![];
    if word(t,at)=="<"{let mut depth=1usize;at+=1;while at<end&&depth>0{match word(t,at){"<"=>depth+=1,">"=>depth-=1,_=>{}}at+=1;}}
    if word(t,at)=="("{let Some(close)=p.get(&at)else{return out;};at=close+1;}
    if word(t,at)!=":"{return out;}at+=1;
    while at<end&&t[at].identifier{let start=at;let mut written=t[at].word.clone();at+=1;while at+1<end&&word(t,at)=="."&&t[at+1].identifier{written.push('.');written.push_str(&t[at+1].word);at+=2;}
        let(qualified,resolution)=declared_name(ns,&written);let last=at-1;
        if word(t,at)=="<"{let mut depth=1usize;at+=1;while at<end&&depth>0{match word(t,at){"<"=>depth+=1,">"=>depth-=1,_=>{}}at+=1;}}
        if word(t,at)=="("{let Some(close)=p.get(&at)else{break;};at=close+1;}
        out.push(json!({"writtenName":written,"qualifiedName":qualified,"resolution":resolution,"startByte":t[start].byte,"endByte":t[last].end,"runtimeBindingEstablished":false}));
        if word(t,at)!=","{break;}at+=1;
    }out
}
/// Exact source declaration, owner and scope observation for repository
/// discovery. Native value lowering is separately performed on selected
/// reached original source, not claimed by this metadata.
pub(super) fn analyze(source:&str,path:&str,revision:Option<&Value>,memory:u64,cancel:&AtomicBool)->Result<(Value,Vec<Value>,Vec<Value>),String>{
    if (source.len()as u64).saturating_mul(64)>memory{return Err("E_RESOURCE: Kotlin source syntax admission".into());}
    let t=tokens(source,"kotlin",cancel)?;let p=pairs(&t)?;let ns=namespace(&t)?;let declarations=declarations(&t,&p);
    let starts=std::iter::once(0).chain(source.match_indices('\n').map(|(i,_)|i+1)).collect::<Vec<_>>();
    let mut found=symbols(&t,&p,"kotlin",path,&starts);let mut headers=BTreeMap::new();
    for header in type_graph::function_headers(source,&t,&p,&ns,path,cancel)?.into_iter().chain(type_graph::class_headers(source,&t,&p,&ns,path,cancel)?).chain(type_graph::property_headers(source,&t,&ns,path,cancel)?){
        let index=header.symbol.index;headers.insert(index,header.metadata);
        if let Some(existing)=found.iter_mut().find(|row|row.kind==header.symbol.kind&&row.index==index){*existing=header.symbol;}else{found.push(header.symbol);}
    }
    for d in &declarations{if let Some(existing)=found.iter_mut().find(|s|s.kind=="function"&&s.index==d.index){*existing=symbol(&t[d.index],"function",d.index,d.start,d.end,d.sig.as_ref().map(|s|s.body),path);}else{
        found.push(symbol(&t[d.index],"function",d.index,d.start,d.end,d.sig.as_ref().map(|s|s.body),path));}}
    let exact_function=|symbol:&super::Symbol|symbol.kind!="function"||headers.contains_key(&symbol.index)||declarations.iter().any(|d|d.index==symbol.index);
    let mut rows=vec![];let mut calls=vec![];let mut deps=vec![];let mut references=vec![];
    for s in &found{check(cancel)?;let parent=found.iter().filter(|p|exact_function(p)&&p.id!=s.id&&p.start<s.start&&s.end<=p.end).min_by_key(|p|p.end-p.start);
        let mut row=json!({"id":s.id,"name":s.name,"kind":s.kind,"path":path,"line":t[s.start].line,"end_line":t[s.end].line,"byte_start":t[s.start].byte,"byte_end":t[s.end].end,"parent":parent.map(|p|p.id.clone()),"has_body":s.body.is_some()});
        if let Some(d)=declarations.iter().find(|d|d.index==s.index){row["kotlinTopLevel"]=json!(d.top);row["kotlinPackage"]=json!(ns.package);if let Some(sig)=metadata(d,&ns){
            let named=d.sig.as_ref().is_some_and(|sig|sig.params.iter().any(|(_,ty)|ty.unresolved_named())||sig.result.as_ref().is_some_and(Ty::unresolved_named));
            row[if named{"kotlinCandidateValueSignature"}else{"kotlinValueSignature"}]=sig;
        }}
        row["kotlinDeclarationEvidence"]=json!(if exact_function(s){"exact-source-declaration"}else{"lexical-unconfirmed"});
        if let Some(header)=headers.get(&s.index){
            let mut inherited=BTreeSet::new();for scope in found.iter().filter(|scope|exact_function(scope)&&scope.id!=s.id&&scope.start<s.start&&s.end<=scope.end){
                if let Some(header)=headers.get(&scope.index){for ty in header["typeParameters"].as_array().into_iter().flatten().filter_map(Value::as_str){inherited.insert(ty.to_owned());}}
            }
            let mut header=header.clone();type_graph::bind_inherited_type_parameters(&mut header,&inherited);
            type_graph::type_references(&header,"header",&s.id,path,t[s.start].line,&mut references);row["kotlinDeclaredTypeHeader"]=header;
            if s.kind=="function"&&row.get("kotlinTopLevel").is_none(){row["kotlinTopLevel"]=json!(parent.is_none());row["kotlinPackage"]=json!(ns.package);}
        }
        row["kotlinAnnotations"]=json!(annotations(&t,&p,s.start,&ns));if matches!(s.kind,"class"|"object"|"interface"){row["kotlinSupertypes"]=json!(supertypes(&t,&p,s,&ns));
        }rows.push(row);
    }
    let mut import_lines=t.iter().filter(|token|token.word=="import").map(|token|token.line);
    for (target,alias,wildcard) in &ns.imports{deps.push(json!({"path":path,"line":import_lines.next(),"target":target,"kind":"import","kotlinImport":true,"alias":alias,"wildcard":wildcard,"evidence":"exact Kotlin import declaration","runtimeBindingEstablished":false}));}
    let names=found.iter().filter(|s|exact_function(s)).map(|s|s.index).collect::<BTreeSet<_>>();
    for i in 0..t.len().saturating_sub(1){check(cancel)?;if !t[i].identifier||!matches!(word(&t,i+1),"("|"{")||names.contains(&i)||matches!(word(&t,i),"if"|"when"|"while"|"for"|"catch"|"return"|"try"|"else"|"finally"|"init"|"do"){continue;}
        if let Some(owner)=found.iter().filter(|s|s.kind=="function"&&exact_function(s)&&s.start<i&&i<=s.end).min_by_key(|s|s.end-s.start){
            let qualifier=if i>=2&&word(&t,i-1)=="."{let mut start=i-2;while start>=2&&word(&t,start-1)=="."&&t[start-2].identifier{start-=2;}Some(t[start..i-1].iter().map(|t|t.word.as_str()).collect::<String>())}else{None};
            calls.push(json!({"caller":owner.id,"target":t[i].word,"qualifier":qualifier,"path":path,"line":t[i].line,"evidence":"original Kotlin invocation syntax","resolution":"unresolved"}));}
    }
    let imports=ns.imports.iter().map(|(target,alias,wildcard)|json!({"target":target,"alias":alias,"wildcard":wildcard})).collect::<Vec<_>>();
    let data_classes=records::definitions(source,&t,&p,&ns,path,&asterion_store::persistence::hash(source.as_bytes()),cancel)?;
    Ok((json!({"path":path,"language":"kotlin","source_sha256":asterion_store::persistence::hash(source.as_bytes()),"revision_claim":revision,"lines":source.lines().count(),"tokens":t.len(),"symbols":rows,"kotlinNamespace":{"package":ns.package,"imports":imports,"compilerBindingEstablished":false},"kotlinSemanticProfile":7,"kotlinTypeReferences":references,"kotlinDataClasses":data_classes,"parser":"native Kotlin token/owned declaration and signature analysis","lexicalOnly":false,"semanticQualification":false}),calls,deps))
}
#[derive(Clone)]struct Unit<'a>{path:String,sha:String,source:&'a str,ns:Namespace}
#[derive(Clone)]struct Function{unit:usize,decl:Decl,id:String,receiver:Option<String>}
#[derive(Clone)]struct Expr{ty:Ty,code:Value}
impl Expr{fn new(ty:Ty,code:Value)->Self{Self{ty,code}}fn expect(self,ty:Ty)->Result<Value,String>{if ty.accepts(&self.ty){Ok(self.code)}else{Err("E_TYPE: Kotlin source value type mismatch".into())}}}
fn constant(value:Value)->Value{json!({"op":"const","value":value})}
// Guard refinement is valid only for exact immutable lexical values, never
// arbitrary properties, mutable state, virtual calls or aliased storage.
fn null_guard(code:&Value)->Option<(&str,bool)>{
    if code["op"]=="not"{let(name,polarity)=null_guard(&code["value"])?;return Some((name,!polarity));}
    if code["op"]!="compare"||code["operator"]!="in"{return None;}
    let args=code["args"].as_array().filter(|v|v.len()==2)?;
    let singleton=args[1]["items"].as_array().filter(|items|args[1]["op"]=="array"&&items.len()==1)?;
    let (a,b)=(&args[0],&singleton[0]);
    if a["op"]=="var"&&b["op"]=="const"&&b.get("value").is_some_and(Value::is_null){return Some((a["name"].as_str()?,true));}
    if b["op"]=="var"&&a["op"]=="const"&&a.get("value").is_some_and(Value::is_null){return Some((b["name"].as_str()?,true));}
    None
}
fn refined_env(env:&BTreeMap<String,Expr>,guard:&Value,truth:bool)->BTreeMap<String,Expr>{
    let mut result=env.clone();if let Some((name,positive_null))=null_guard(guard){
        for value in result.values_mut(){if value.code["op"]=="var"&&value.code["name"]==name&&value.ty.nullable()==value.ty&&value.ty!=Ty::Null{
            value.ty=if truth==positive_null{Ty::Null}else{value.ty.nonnull().unwrap()};
        }}
    }result
}
use super::jvm_numeric::{int,wrap_int};
/// Bind original arguments to the source-owned declaration without changing
/// evaluation order. Positional-after-named and currently unsupported
/// default/vararg semantics are not guessed.
fn argument_order(parameters:&[(String,Ty)],names:&[Option<String>])->Option<Vec<usize>>{
    if parameters.len()!=names.len(){return None;}
    let mut order=vec![usize::MAX;parameters.len()];let mut named=false;
    for (i,name) in names.iter().enumerate(){
        let index=if let Some(name)=name{named=true;parameters.iter().position(|(parameter,_)|parameter==name)?}else{if named{return None;}i};
        if order[index]!=usize::MAX{return None;}order[index]=i;
    }Some(order)
}
struct Linker<'a>{units:Arc<Vec<Unit<'a>>>,functions:Arc<Vec<Function>>,compiled:BTreeMap<String,Value>,types:BTreeMap<usize,Ty>,active:BTreeSet<usize>,reached:BTreeSet<usize>,routes:Vec<Value>,records:Arc<records::Catalog>,used_records:BTreeSet<String>,memory:u64,resident:u64,serial:u64,cancel:&'a AtomicBool}
impl<'a> Linker<'a>{
    fn resolved_signature(&self,unit:usize,raw:&Signature)->Result<Signature,String>{
        let mut sig=raw.clone();let ns=&self.units[unit].ns;
        for(_,ty)in &mut sig.params{*ty=self.records.resolve(ns,ty)?;}
        if let Some(ty)=&mut sig.result{*ty=self.records.resolve(ns,ty)?;}Ok(sig)
    }
    fn construct(&mut self,caller:usize,target:&str,args:&[Expr],names:&[Option<String>])->Result<Option<Expr>,String>{
        let unit=self.functions[caller].unit;
        let Some(def)=self.records.select(&self.units[unit].ns,target)?.cloned()else{return Ok(None);};
        if self.functions.iter().any(|f|f.receiver.is_none()&&f.decl.name==def.symbol&&self.units[f.unit].ns.package==def.ns.package){return Err("E_SCOPE: Kotlin constructor and source callable require overload resolution".into());}
        let ty=self.records.type_for(&def)?;
        let Ty::Record{fields,..}=&ty else{return Err("E_INTEGRITY: record type resolution".into());};
        let order=argument_order(fields,names).ok_or("E_TYPE: Kotlin data-class value constructor argument names")?;
        if fields.iter().zip(&order).any(|((_,field),&index)|!field.accepts(&args[index].ty)){return Err("E_TYPE: Kotlin data-class value constructor arguments".into());}
        let mut bindings=vec![];let mut vars=vec![];for arg in args{
            let id=self.unique()?;bindings.push(json!({"name":id,"value":arg.code}));vars.push(json!({"op":"var","name":id}));
        }
        let values=fields.iter().zip(order).map(|((name,_),index)|(name.clone(),vars[index].clone())).collect::<BTreeMap<_,_>>();
        ty.record_names(&mut self.used_records);
        Ok(Some(Expr::new(ty,json!({"op":"let","bindings":bindings,"body":{"op":"record","fields":values}}))))
    }
    fn compile(&mut self,idx:usize)->Result<Ty,String>{
        check(self.cancel)?;if let Some(ty)=self.types.get(&idx){return Ok(ty.clone());}
        let f=self.functions[idx].clone();let sig=self.resolved_signature(f.unit,f.decl.sig.as_ref().filter(|s|s.admitted).ok_or(UNSUPPORTED)?)?;
        for(_,ty)in &sig.params{ty.record_names(&mut self.used_records);}if let Some(ty)=&sig.result{ty.record_names(&mut self.used_records);}
        if !self.active.insert(idx){return sig.result.ok_or("E_SCOPE: Kotlin recursive inferred return type requires independent compiler binding".into());}
        let unit=&self.units[f.unit];let source=unit.source;let need=(source.len()as u64).saturating_mul(64);if self.resident.saturating_add(need)>self.memory{return Err("E_RESOURCE: reached Kotlin source syntax memory admission".into());}
        let t=tokens(source,"kotlin",self.cancel)?;if sig.end>t.len()||sig.body>=sig.end{return Err("E_INVARIANT: Kotlin function source span changed".into());}
        self.resident=self.resident.saturating_add(need);
        let mut env:BTreeMap<String,Expr>=sig.params.iter().map(|(name,ty)|(name.clone(),Expr::new(ty.clone(),json!({"op":"var","name":name})))).collect();
        let mut parameters=sig.params.iter().map(|(name,_)|name.clone()).collect::<Vec<_>>();
        if let Some(owner)=&f.receiver{
            let receiver=self.records.resolve(&self.units[f.unit].ns,&Ty::Named(owner.clone()))?;
            let Ty::Record{fields,..}=&receiver else{return Err("E_TYPE: Kotlin member receiver must be an admitted immutable data class".into());};
            let mut receiver_name="__asterion_receiver".to_owned();while parameters.contains(&receiver_name)||fields.iter().any(|(name,_)|name==&receiver_name){receiver_name.push('_');}
            receiver.record_names(&mut self.used_records);let value=json!({"op":"var","name":receiver_name});
            for(name,ty)in fields{env.entry(name.clone()).or_insert_with(||Expr::new(ty.clone(),json!({"op":"get","value":value,"path":format!("/{name}")})));}
            env.insert("this".into(),Expr::new(receiver.clone(),value));parameters.insert(0,receiver_name);
        }
        let mut parser=Parser{linker:self,idx,t:&t,source,at:sig.body,end:sig.end};
        let expr=if sig.block{parser.sequence(env,true,0)?}else{parser.expr(&env,0,0)?};if parser.at!=sig.end{return Err("E_UNSUPPORTED: unparsed Kotlin source function body".into());}
        if sig.result.as_ref().is_some_and(|ty|!ty.accepts(&expr.ty)){return Err("E_TYPE: Kotlin declared return type mismatch".into());}
        let ty=sig.result.clone().unwrap_or_else(||expr.ty.clone());ty.record_names(&mut self.used_records);let function=json!({"parameters":parameters,"body":expr.code});
        self.resident=self.resident.saturating_sub(need).saturating_add(resident_bytes(&function)?.saturating_mul(4));
        if self.resident>self.memory{return Err("E_RESOURCE: Kotlin reached program memory admission".into());}
        self.compiled.insert(f.id,function);self.types.insert(idx,ty.clone());self.active.remove(&idx);self.reached.insert(idx);Ok(ty)
    }
    fn call(&mut self,caller:usize,target:&str,args:Vec<Expr>,names:&[Option<String>])->Result<Expr,String>{
        check(self.cancel)?;let own=self.functions[caller].unit;let ns=&self.units[own].ns;
        let mut targets=BTreeSet::new();let mut explicit=false;
        if target.contains('.') {targets.insert(target.to_owned());}
        else{
            for (path,alias,wildcard) in &ns.imports{if !wildcard&&alias.as_deref().unwrap_or_else(||path.rsplit('.').next().unwrap_or(""))==target{targets.insert(path.clone());explicit=true;}}
            targets.insert(if ns.package.is_empty(){target.into()}else{format!("{}.{target}",ns.package)});
            if !explicit{for(path,_,wildcard)in &ns.imports{if *wildcard{targets.insert(format!("{path}.{target}"));}}}
        }
        let mut matched=vec![];let mut exact=vec![];for (i,f) in self.functions.iter().enumerate(){if !f.decl.top{continue;}let u=&self.units[f.unit];let qualified=if u.ns.package.is_empty(){f.decl.name.clone()}else{format!("{}.{}",u.ns.package,f.decl.name)};
            if !targets.contains(&qualified){continue;}let Some(sig)=&f.decl.sig else{return Err("E_SCOPE: unresolved Kotlin overload signature".into());};
            if sig.private&&f.unit!=own{continue;}if !sig.admitted{return Err("E_SCOPE: unresolved original Kotlin overload semantics".into());}
            if sig.params.len()!=args.len(){continue;}let sig=self.resolved_signature(f.unit,sig)?;
            let Some(order)=argument_order(&sig.params,names)else{continue;};
            if sig.params.iter().zip(&order).all(|((_,ty),&index)|ty.accepts(&args[index].ty)){
                matched.push(i);if sig.params.iter().zip(&order).all(|((_,ty),&index)|ty==&args[index].ty){exact.push(i);}
            }
        }
        if !exact.is_empty(){matched=exact;}
        if matched.len()!=1{return Err(format!("E_DEPENDENCY: Kotlin source callable {target} missing or ambiguous in exact original scope"));}
        let idx=matched[0];let ty=self.compile(idx)?;let f=&self.functions[idx];let from=&self.functions[caller];
        self.routes.push(json!({"fromPath":self.units[from.unit].path,"fromSymbol":from.decl.name,"originalCall":target,"targetPath":self.units[f.unit].path,"targetSymbol":f.decl.name,"qualifiedSymbol":f.id}));
        let name=f.id.clone();let sig=f.decl.sig.as_ref().ok_or(UNSUPPORTED)?;
        let order=argument_order(&sig.params,names).ok_or("E_SCOPE: Kotlin original argument binding changed")?;
        let mut bindings=vec![];let mut values=vec![];
        if names.iter().any(Option::is_some){
            for arg in args{let id=self.unique()?;bindings.push(json!({"name":id,"value":arg.code}));values.push(json!({"op":"var","name":id}));}
        }else{values=args.into_iter().map(|arg|arg.code).collect();}
        let call=json!({"op":"call","name":name,"args":order.into_iter().map(|index|values[index].clone()).collect::<Vec<_>>()});
        Ok(Expr::new(ty,if bindings.is_empty(){call}else{json!({"op":"let","bindings":bindings,"body":call})}))
    }
    fn member_exists(&self,receiver:&Ty,name:&str)->bool{
        matches!(receiver,Ty::Record{qualified,..} if self.functions.iter().any(|f|f.receiver.as_ref()==Some(qualified)&&f.decl.name==name))
    }
    fn member_call(&mut self,caller:usize,receiver:Expr,target:&str,args:Vec<Expr>,names:&[Option<String>])->Result<Expr,String>{
        let Ty::Record{qualified,..}=&receiver.ty else{return Err("E_TYPE: Kotlin method receiver".into());};
        let mut matched=vec![];let mut exact=vec![];
        for(i,f)in self.functions.iter().enumerate(){
            if f.receiver.as_ref()!=Some(qualified)||f.decl.name!=target{continue;}
            let raw=f.decl.sig.as_ref().ok_or("E_SCOPE: original member signature")?;
            if !raw.admitted{return Err("E_SCOPE: unresolved original Kotlin member semantics".into());}
            if raw.private&&self.functions[caller].receiver.as_ref()!=Some(qualified){continue;}
            let sig=self.resolved_signature(f.unit,raw)?;
            let Some(order)=argument_order(&sig.params,names)else{continue;};
            if sig.params.iter().zip(&order).all(|((_,ty),&index)|ty.accepts(&args[index].ty)){
                matched.push(i);if sig.params.iter().zip(&order).all(|((_,ty),&index)|ty==&args[index].ty){exact.push(i);}
            }
        }
        if !exact.is_empty(){matched=exact;}if matched.len()!=1{return Err(format!("E_DEPENDENCY: exact Kotlin member {qualified}.{target} missing or ambiguous"));}
        let idx=matched[0];let ty=self.compile(idx)?;let f=&self.functions[idx];let from=&self.functions[caller];
        self.routes.push(json!({"fromPath":self.units[from.unit].path,"fromSymbol":from.decl.name,"originalCall":target,
            "targetPath":self.units[f.unit].path,"targetSymbol":f.decl.name,"qualifiedSymbol":f.id,"receiverOwner":qualified}));
        let name=f.id.clone();let sig=f.decl.sig.as_ref().ok_or(UNSUPPORTED)?;
        let order=argument_order(&sig.params,names).ok_or("E_SCOPE: Kotlin original member arguments changed")?;
        let mut bindings=vec![];let mut values=vec![];
        let receiver_value=if names.iter().any(Option::is_some){let id=self.unique()?;bindings.push(json!({"name":id,"value":receiver.code}));json!({"op":"var","name":id})}else{receiver.code};
        if names.iter().any(Option::is_some){for arg in args{let id=self.unique()?;bindings.push(json!({"name":id,"value":arg.code}));values.push(json!({"op":"var","name":id}));}}
        else{values=args.into_iter().map(|arg|arg.code).collect();}
        let mut operands=vec![receiver_value];operands.extend(order.into_iter().map(|index|values[index].clone()));
        let call=json!({"op":"call","name":name,"args":operands});
        Ok(Expr::new(ty,if bindings.is_empty(){call}else{json!({"op":"let","bindings":bindings,"body":call})}))
    }
    fn standard_extension(&self,idx:usize,method:&str,package:&str)->Result<(),String>{
        let caller=&self.units[self.functions[idx].unit];let standard=format!("{package}.{method}");
        for(path,alias,wildcard)in &caller.ns.imports{
            if *wildcard{if path!=package&&path!="kotlin"{return Err("E_SCOPE: Kotlin extension binding under unresolved wildcard import".into());}}
            else if alias.as_deref().unwrap_or_else(||path.rsplit('.').next().unwrap_or(""))==method&&path!=&standard{return Err("E_SCOPE: source-owned Kotlin extension shadows standard value extension".into());}
        }
        for unit in self.units.iter().filter(|u|u.ns.package==caller.ns.package){
            check(self.cancel)?;if self.resident.saturating_add((unit.source.len()as u64).saturating_mul(64))>self.memory{return Err("E_RESOURCE: Kotlin extension ownership scan".into());}
            let t=tokens(unit.source,"kotlin",self.cancel)?;let p=pairs(&t)?;
            let headers=type_graph::function_headers(unit.source,&t,&p,&unit.ns,&unit.path,self.cancel)?;
            if headers.iter().any(|header|header.symbol.name==method&&!header.metadata["receiverType"].is_null()){
                return Err("E_SCOPE: original Kotlin extension ownership requires full resolution".into());}
            // Also conservatively catch a named extension whose receiver
            // signature could not be represented by the structural parser.
            for(i,tok)in t.iter().enumerate(){if tok.word!="fun"{continue;}let mut j=i+1;
                while j<t.len()&&!matches!(word(&t,j),"("|"{"|"}"|";"|"="){
                    if j>i+1&&t[j].line>t[j-1].line&&matches!(word(&t,j),"fun"|"val"|"var"|"class"|"interface"|"object"){break;}
                    if word(&t,j)==method&&j>i+1&&word(&t,j-1)=="."&&word(&t,j+1)=="("{return Err("E_SCOPE: original Kotlin extension ownership requires full resolution".into());}
                    j+=1;
                }
            }
        }Ok(())
    }
    fn standard_list_factory(&self,idx:usize,target:&str)->Option<&'static str>{
        let ns=&self.units[self.functions[idx].unit].ns;
        let mut selected=target.to_owned();
        if !target.contains('.') {for(path,alias,wildcard)in &ns.imports{
            if *wildcard{if path!="kotlin.collections"&&path!="kotlin"{return None;}}
            else if alias.as_deref().unwrap_or_else(||path.rsplit('.').next().unwrap_or(""))==target{selected=path.clone();}
        }}
        let kind=match selected.as_str(){"listOf"|"kotlin.collections.listOf"=>"listOf","emptyList"|"kotlin.collections.emptyList"=>"emptyList",_=>return None};
        if self.functions.iter().any(|f|f.decl.name==kind&&(self.units[f.unit].ns.package==ns.package||self.units[f.unit].ns.package=="kotlin.collections")){return None;}
        Some(kind)
    }
    fn unique(&mut self)->Result<String,String>{self.serial=self.serial.checked_add(1).ok_or("E_RESOURCE: Kotlin lexical binding identity")?;Ok(format!("kotlin-local:{}",self.serial))}
}
struct Parser<'b,'a>{linker:&'b mut Linker<'a>,idx:usize,t:&'b[Token],source:&'a str,at:usize,end:usize}
impl Parser<'_,'_>{
    fn peek(&self)->&str{if self.at>=self.end{""}else{word(self.t,self.at)}}
    fn take(&mut self,w:&str)->bool{if self.peek()==w{self.at+=1;true}else{false}}
    fn must(&mut self,w:&str)->Result<(),String>{if self.take(w){Ok(())}else{Err(format!("E_SOURCE: expected Kotlin {w}, found {}",self.peek()))}}
    fn ident(&mut self)->Result<String,String>{let v=self.t.get(self.at).filter(|_|self.at<self.end).and_then(name).ok_or(UNSUPPORTED)?;self.at+=1;Ok(v)}
    fn check(&self,depth:usize)->Result<(),String>{check(self.linker.cancel)?;if depth>=256{return Err("E_RESOURCE: Kotlin expression stack admission".into());}Ok(())}
    fn digits(&mut self)->Result<Option<i64>,String>{let start=self.at;while self.at<self.end&&self.peek().len()==1&&self.peek().as_bytes()[0].is_ascii_digit()&&(self.at==start||self.t[self.at-1].end==self.t[self.at].byte){self.at+=1;}if start==self.at{return Ok(None);}let raw=&self.source[self.t[start].byte..self.t[self.at-1].end];Ok(Some(raw.parse().map_err(|_|"E_TYPE: Kotlin integer literal extent")?))}
    fn string(&mut self,env:&BTreeMap<String,Expr>)->Result<Expr,String>{
        let tok=&self.t[self.at];self.at+=1;let raw=self.source.get(tok.byte..tok.end).ok_or(UNSUPPORTED)?;let triple=raw.starts_with("\"\"\"");
        if !raw.starts_with('"')||!raw.ends_with('"'){return Err(UNSUPPORTED.into());}let width=if triple{3}else{1};let body=raw.get(width..raw.len().saturating_sub(width)).ok_or(UNSUPPORTED)?;
        let mut chars=body.chars().peekable();let mut text=String::new();let mut parts=vec![];
        while let Some(c)=chars.next(){if !triple&&c=='\\'{let e=chars.next().ok_or(UNSUPPORTED)?;text.push(match e{'n'=>'\n','r'=>'\r','t'=>'\t','b'=>'\x08','"'=>'"','\''=>'\'','\\'=>'\\','$'=>'$',_=>return Err(UNSUPPORTED.into())});continue;}
            if c=='$'&&chars.peek().is_some_and(|c|*c=='{'||c.is_alphabetic()||*c=='_'){
                if !text.is_empty(){parts.push(constant(json!(std::mem::take(&mut text))));}let braced=chars.peek()==Some(&'{');if braced{chars.next();}
                let mut id=String::new();while chars.peek().is_some_and(|ch|ch.is_alphanumeric()||*ch=='_'){id.push(chars.next().unwrap());}
                if braced&&chars.next()!=Some('}'){return Err(UNSUPPORTED.into());}let v=env.get(&id).ok_or("E_SCOPE: Kotlin string template reference not an admitted local")?.clone();
                parts.push(match v.ty{Ty::String=>v.code,Ty::Boolean=>json!({"op":"if","condition":v.code,"then":constant(json!("true")),"else":constant(json!("false"))}),_=>return Err("E_UNSUPPORTED: Kotlin template value rendering not admitted for this exact type".into())});
            }else{text.push(c);}
        }if !text.is_empty()||parts.is_empty(){parts.push(constant(json!(text)));}Ok(Expr::new(Ty::String,if parts.len()==1{parts.pop().unwrap()}else{json!({"op":"concat","args":parts})}))
    }
    fn when_value(&mut self,env:&BTreeMap<String,Expr>,depth:usize)->Result<Expr,String>{
        self.check(depth)?;
        let mut scope=env.clone();let mut subject=None;let mut binding=None;
        if self.take("("){
            let name=if self.take("val"){let name=self.ident()?;self.must("=")?;Some(name)}else{None};
            let value=self.expr(env,0,depth+1)?;self.must(")")?;
            let id=self.linker.unique()?;let stored=Expr::new(value.ty.clone(),json!({"op":"var","name":id}));
            if let Some(name)=name{if scope.contains_key(&name){return Err("E_SCOPE: Kotlin when subject local shadowing".into());}scope.insert(name,stored.clone());}
            binding=Some(json!({"name":id,"value":value.code}));subject=Some(stored);
        }
        self.must("{")?;let mut arms=vec![];let mut scope_remaining=scope.clone();
        let fallback=loop{
            self.check(depth)?;
            if self.take("else"){
                self.must("-")?;self.must(">")?;let result=self.branch(&scope_remaining,depth+1)?;self.take(";");self.must("}")?;break result;
            }
            if self.peek()=="}"||self.peek().is_empty(){return Err("E_UNSUPPORTED: Kotlin when expression needs an admitted exhaustive else".into());}
            let mut guards=vec![];
            loop{
                let condition=self.expr(&scope_remaining,0,depth+1)?;
                let guard=if let Some(value)=&subject{
                    let ty=value.ty.join(&condition.ty).ok_or("E_TYPE: Kotlin when subject and case types")?;
                    json!({"op":"compare","operator":"in","args":[value.clone().expect(ty.clone())?,{"op":"array","items":[condition.expect(ty)?]}]})
                }else{condition.expect(Ty::Boolean)?};
                guards.push(guard);if !self.take(","){break;}
            }
            self.must("-")?;self.must(">")?;
            let cond=if guards.len()==1{guards.remove(0)}else{guards.into_iter().rev().fold(constant(json!(false)),|rest,guard|json!({"op":"if","condition":guard,"then":constant(json!(true)),"else":rest}))};
            let body=self.branch(&refined_env(&scope_remaining,&cond,true),depth+1)?;
            scope_remaining=refined_env(&scope_remaining,&cond,false);
            self.take(";");arms.push((cond,body));
        };
        let mut result=fallback;
        for (cond,body) in arms.into_iter().rev(){
            let ty=body.ty.join(&result.ty).ok_or("E_TYPE: Kotlin when arms have no common value type")?;
            result=Expr::new(ty.clone(),json!({"op":"if","condition":cond,"then":body.expect(ty.clone())?,"else":result.expect(ty)?}));
        }
        if let Some(binding)=binding{result.code=json!({"op":"let","bindings":[binding],"body":result.code});}
        Ok(result)
    }
    fn primary(&mut self,env:&BTreeMap<String,Expr>,depth:usize)->Result<Expr,String>{
        self.check(depth)?;
        if self.take("when"){return self.when_value(env,depth+1);}
        if self.take("if"){self.must("(")?;let cond=self.expr(env,0,depth+1)?.expect(Ty::Boolean)?;self.must(")")?;let yes=self.branch(&refined_env(env,&cond,true),depth+1)?;self.must("else")?;let no=self.branch(&refined_env(env,&cond,false),depth+1)?;let ty=yes.ty.join(&no.ty).ok_or("E_TYPE: Kotlin branch types have no admitted common value type")?;return Ok(Expr::new(ty.clone(),json!({"op":"if","condition":cond,"then":yes.expect(ty.clone())?,"else":no.expect(ty)?})));}
        if self.take("("){let value=self.expr(env,0,depth+1)?;self.must(")")?;return Ok(value);}
        if self.take("!"){return Ok(Expr::new(Ty::Boolean,json!({"op":"not","value":self.postfix(env,depth+1)?.expect(Ty::Boolean)?})));}
        if self.take("-"){if let Some(n)=self.digits()?{let value=i32::try_from(-n).map_err(|_|"E_TYPE: Kotlin Int literal range")?;return Ok(Expr::new(Ty::Int,constant(json!(value))));}let value=self.postfix(env,depth+1)?.expect(Ty::Int)?;let id=self.linker.unique()?;return Ok(Expr::new(Ty::Int,wrap_int(int("sub",constant(json!(0)),value),&id)));}
        if let Some(n)=self.digits()?{return Ok(Expr::new(Ty::Int,constant(json!(i32::try_from(n).map_err(|_|"E_TYPE: Kotlin Int literal range")?))));}
        if self.take("true"){return Ok(Expr::new(Ty::Boolean,constant(json!(true))));}if self.take("false"){return Ok(Expr::new(Ty::Boolean,constant(json!(false))));}
        if self.take("null"){return Ok(Expr::new(Ty::Null,constant(Value::Null)));}
        if self.peek()=="<literal>"{return self.string(env);}
        let mut id=self.ident()?;if env.contains_key(&id){return Ok(env.get(&id).unwrap().clone());}while self.take("."){id.push('.');id.push_str(&self.ident()?);}
        // A fully qualified standard Kotlin run block evaluates its local
        // value sequence exactly once. Preserve lexical bindings and order
        // rather than approximating a block as an eager inline expression.
        if id=="kotlin.run"&&self.peek()=="{"{
            if self.linker.functions.iter().any(|f|f.decl.name=="run"&&self.linker.units[f.unit].ns.package=="kotlin"){
                return Err("E_SCOPE: original Kotlin source owns a conflicting kotlin.run declaration".into());
            }
            self.must("{")?;let result=self.sequence(env.clone(),false,depth+1)?;self.must("}")?;return Ok(result);
        }
        let factory=self.linker.standard_list_factory(self.idx,&id);let explicit=if factory.is_some()&&self.take("<"){let ty=type_tokens(self.t,&mut self.at).ok_or(UNSUPPORTED)?;self.must(">")?;Some(ty)}else{None};
        if self.take("("){if id.split('.').next().is_some_and(|name|env.contains_key(name)){return Err("E_SCOPE: Kotlin member dispatch not admitted as a top-level function".into());}
            let mut args=vec![];let mut names=vec![];if !self.take(")"){loop{
                let named=self.t.get(self.at).is_some_and(|tok|tok.identifier)&&word(self.t,self.at+1)=="="&&word(self.t,self.at+2)!="=";
                let name=if named{let name=self.ident()?;self.must("=")?;Some(name)}else{None};
                names.push(name);args.push(self.expr(env,0,depth+1)?);if self.take(")"){break;}self.must(",")?;if self.take(")"){break;}}}
            if let Some(factory)=factory{
                if names.iter().any(Option::is_some){return Err("E_UNSUPPORTED: named Kotlin collection-factory arguments".into());}
                if factory=="emptyList"&&!args.is_empty(){return Err("E_TYPE: Kotlin emptyList arguments".into());}
                let item=if let Some(explicit)=explicit{explicit}else{let mut kinds=args.iter().map(|arg|arg.ty.clone());let mut inferred=kinds.next().ok_or("E_UNSUPPORTED: empty Kotlin collection needs an admitted explicit element type")?;for next in kinds{inferred=inferred.join(&next).ok_or("E_TYPE: Kotlin collection elements have no admitted common type")?;}inferred};
                if args.iter().any(|arg|!item.accepts(&arg.ty)){return Err("E_TYPE: Kotlin collection element type mismatch".into());}
                return Ok(Expr::new(Ty::List(Box::new(item)),json!({"op":"array","items":args.into_iter().map(|arg|arg.code).collect::<Vec<_>>()})));
            }
            if let Some(receiver)=env.get("this").filter(|value|self.linker.member_exists(&value.ty,&id)){
                return self.linker.member_call(self.idx,receiver.clone(),&id,args,&names);
            }
            if let Some(record)=self.linker.construct(self.idx,&id,&args,&names)?{return Ok(record);}
            return self.linker.call(self.idx,&id,args,&names);}
        env.get(&id).cloned().ok_or_else(||format!("E_SCOPE: Kotlin unbound source value {id}"))
    }
    fn null_test(code:Value)->Value{json!({"op":"compare","operator":"in","args":[code,{"op":"array","items":[constant(Value::Null)]}]})}
    fn postfix(&mut self,env:&BTreeMap<String,Expr>,depth:usize)->Result<Expr,String>{
        let mut value=self.primary(env,depth+1)?;
        loop{
            if self.take("["){
                let Ty::List(item)=&value.ty else{return Err("E_TYPE: Kotlin indexed receiver must be an admitted immutable List".into());};
                let item=(**item).clone();let index=self.expr(env,0,depth+1)?.expect(Ty::Int)?;self.must("]")?;
                value=Expr::new(item,json!({"op":"at","value":value.code,"key":index}));continue;
            }
            let safe=self.peek()=="?"&&word(self.t,self.at+1)==".";if safe{self.at+=2;}else if !self.take("."){break;}
            let method=self.ident()?;let base=value.ty.nonnull().ok_or(UNSUPPORTED)?;
            if !safe&&value.ty!=base&&!(base==Ty::String&&method=="isNullOrEmpty"){return Err("E_TYPE: nullable Kotlin receiver requires safe access".into());}
            let id=self.linker.unique()?;let var=json!({"op":"var","name":id});
            let (result,action)=match base{
                Ty::String=>{
                    if !matches!(method.as_str(),"isEmpty"|"isNotEmpty"|"isNullOrEmpty"){return Err("E_UNSUPPORTED: Kotlin String member not admitted".into());}
                    if method!="isEmpty"{self.linker.standard_extension(self.idx,&method,"kotlin.text")?;}
                    self.must("(")?;self.must(")")?;
                    let empty=json!({"op":"compare","operator":"in","args":[var.clone(),{"op":"array","items":[constant(json!(""))]}]});
                    let action=if method=="isNotEmpty"{json!({"op":"not","value":empty})}else{empty};
                    let body=if !safe&&method=="isNullOrEmpty"&&value.ty!=Ty::String{json!({"op":"if","condition":Self::null_test(var.clone()),"then":constant(json!(true)),"else":action})}else{action};
                    (Ty::Boolean,body)
                },
                Ty::List(item)=>{
                    let length=json!({"op":"length","value":var.clone()});
                    let empty=json!({"op":"compare","operator":"eq","numeric":"exact-real","args":[length.clone(),constant(json!(0))]});
                    match method.as_str(){
                        "size"=>(Ty::Int,length),
                        "isEmpty"=>{self.must("(")?;self.must(")")?;(Ty::Boolean,empty)},
                        "isNotEmpty"=>{self.linker.standard_extension(self.idx,&method,"kotlin.collections")?;self.must("(")?;self.must(")")?;(Ty::Boolean,json!({"op":"not","value":empty}))},
                        "get"=>{self.must("(")?;let index=self.expr(env,0,depth+1)?.expect(Ty::Int)?;self.must(")")?;((*item).clone(),json!({"op":"at","value":var.clone(),"key":index}))},
                        "contains"=>{self.must("(")?;let argument=self.expr(env,0,depth+1)?.expect((*item).clone())?;self.must(")")?;(Ty::Boolean,json!({"op":"compare","operator":"in","args":[argument,var.clone()]}))},
                        "firstOrNull"|"lastOrNull"=>{
                            self.linker.standard_extension(self.idx,&method,"kotlin.collections")?;self.must("(")?;self.must(")")?;
                            let index=if method=="firstOrNull"{constant(json!(0))}else{int("sub",length,constant(json!(1)))};
                            (item.nullable(),json!({"op":"if","condition":empty,"then":constant(Value::Null),"else":{"op":"at","value":var.clone(),"key":index}}))
                        },
                        "map"|"filter"=>{
                            self.linker.standard_extension(self.idx,&method,"kotlin.collections")?;
                            let paren=self.take("(");self.must("{")?;
                            let parameter=if self.t.get(self.at).is_some_and(|token|token.identifier)&&word(self.t,self.at+1)=="-"&&word(self.t,self.at+2)==">"{let name=self.ident()?;self.at+=2;name}else{"it".into()};
                            let binding=self.linker.unique()?;let mut local=env.clone();local.insert(parameter,Expr::new((*item).clone(),json!({"op":"var","name":binding})));
                            let body=self.sequence(local,false,depth+1)?;self.must("}")?;if paren{self.must(")")?;}
                            if method=="filter"{(Ty::List(item),json!({"op":"filter","value":var.clone(),"itemName":binding,"body":body.expect(Ty::Boolean)?}))}
                            else{(Ty::List(Box::new(body.ty.clone())),json!({"op":"map","value":var.clone(),"itemName":binding,"body":body.code}))}
                        },
                        _=>return Err("E_UNSUPPORTED: Kotlin List operation not admitted".into()),
                    }
                },
                Ty::Record{ref fields,..}=>{
                    if self.take("("){
                        let mut args=vec![];let mut names=vec![];
                        if !self.take(")"){loop{
                            let named=self.t.get(self.at).is_some_and(|tok|tok.identifier)&&word(self.t,self.at+1)=="="&&word(self.t,self.at+2)!="=";
                            let name=if named{let name=self.ident()?;self.must("=")?;Some(name)}else{None};
                            names.push(name);args.push(self.expr(env,0,depth+1)?);if self.take(")"){break;}self.must(",")?;if self.take(")"){break;}
                        }}
                        let called=self.linker.member_call(self.idx,Expr::new(base.clone(),var.clone()),&method,args,&names)?;
                        (called.ty,called.code)
                    }else{
                        let (_,field)=fields.iter().find(|(name,_)|name==&method).ok_or("E_SCOPE: original Kotlin record property not declared")?;
                        (field.clone(),json!({"op":"get","value":var.clone(),"path":format!("/{method}")}))
                    }
                },
                _=>return Err("E_UNSUPPORTED: Kotlin member receiver type".into()),
            };
            let body=if safe{json!({"op":"if","condition":Self::null_test(var),"then":constant(Value::Null),"else":action})}else{action};
            value=Expr::new(if safe{result.nullable()}else{result},json!({"op":"let","bindings":[{"name":id,"value":value.code}],"body":body}));
        }Ok(value)
    }
    fn operator(&mut self)->Option<(&'static str,u8)>{let a=self.peek();let b=if self.at+1<self.end{word(self.t,self.at+1)}else{""};let (op,priority,len)=match(a,b){
        ("|","|")=>("or",1,2),("&","&")=>("and",2,2),("=","=")=>("eq",3,2),("!","=")=>("ne",3,2),("<","=")=>("le",4,2),(">","=")=>("ge",4,2),("<",_)=>("lt",4,1),(">",_)=>("gt",4,1),
        ("?",":")=>("elvis",5,2),("+",_)=>("add",6,1),("-",">")=>return None,("-",_)=>("sub",6,1),("*",_)=>("mul",7,1),("/",_)=>("div",7,1),("%",_)=>("rem",7,1),_=>return None};self.at+=len;Some((op,priority))}
    fn expr(&mut self,env:&BTreeMap<String,Expr>,min:u8,depth:usize)->Result<Expr,String>{self.check(depth)?;let mut left=self.postfix(env,depth+1)?;
        loop{let save=self.at;let Some((op,priority))=self.operator()else{break;};if priority<min{self.at=save;break;}let refined=match op{"and"=>Some(refined_env(env,&left.code,true)),"or"=>Some(refined_env(env,&left.code,false)),_=>None};let right=self.expr(refined.as_ref().unwrap_or(env),if op=="elvis"{priority}else{priority+1},depth+1)?;
            left=match op{
                "and"|"or"=>Expr::new(Ty::Boolean,json!({"op":"if","condition":left.expect(Ty::Boolean)?,"then":if op=="and"{right.clone().expect(Ty::Boolean)?}else{constant(json!(true))},"else":if op=="or"{right.expect(Ty::Boolean)?}else{constant(json!(false))}})),
                "elvis"=>{let ty=if left.ty==Ty::Null{right.ty.clone()}else{left.ty.nonnull().ok_or(UNSUPPORTED)?.join(&right.ty).ok_or("E_TYPE: Kotlin Elvis operands have no admitted common type")?};let id=self.linker.unique()?;let var=json!({"op":"var","name":id});Expr::new(ty,json!({"op":"let","bindings":[{"name":id,"value":left.code}],"body":{"op":"if","condition":Self::null_test(var.clone()),"then":right.code,"else":var}}))},
                "eq"|"ne"=>{let ty=left.ty.join(&right.ty).ok_or("E_TYPE: Kotlin comparison has no admitted common type")?;let a=left.expect(ty.clone())?;let b=right.expect(ty)?;let cmp=json!({"op":"compare","operator":"in","args":[a,{"op":"array","items":[b]}]});Expr::new(Ty::Boolean,if op=="eq"{cmp}else{json!({"op":"not","value":cmp})})},
                "lt"|"le"|"gt"|"ge"=>Expr::new(Ty::Boolean,json!({"op":"compare","operator":op,"numeric":"exact-real","args":[left.expect(Ty::Int)?,right.expect(Ty::Int)?]})),
                "add" if left.ty==Ty::String&&right.ty==Ty::String=>Expr::new(Ty::String,json!({"op":"concat","args":[left.code,right.code]})),
                "rem"=>{let a=left.expect(Ty::Int)?;let b=right.expect(Ty::Int)?;let aid=self.linker.unique()?;let bid=self.linker.unique()?;let av=json!({"op":"var","name":aid});let bv=json!({"op":"var","name":bid});Expr::new(Ty::Int,json!({"op":"let","bindings":[{"name":aid,"value":a},{"name":bid,"value":b}],"body":int("sub",av.clone(),int("mul",int("div",av,bv.clone()),bv))}))},
                _=>{let a=left.expect(Ty::Int)?;let b=right.expect(Ty::Int)?;let id=self.linker.unique()?;Expr::new(Ty::Int,wrap_int(int(op,a,b),&id))}
            };
        }Ok(left)}
    fn branch(&mut self,env:&BTreeMap<String,Expr>,depth:usize)->Result<Expr,String>{if self.take("{"){let value=self.sequence(env.clone(),false,depth+1)?;self.must("}")?;Ok(value)}else{self.expr(env,0,depth+1)}}
    fn sequence(&mut self,env:BTreeMap<String,Expr>,return_required:bool,depth:usize)->Result<Expr,String>{
        // New nested value blocks own their local mutation scope. Until
        // branch-join lowering is supported, a nested block may not mutate
        // a variable owned by an outer block.
        self.sequence_locals(env,BTreeMap::new(),return_required,depth)
    }
    fn sequence_locals(&mut self,mut env:BTreeMap<String,Expr>,mut mutable:BTreeMap<String,Ty>,return_required:bool,depth:usize)->Result<Expr,String>{self.check(depth)?;
        let variable=match self.peek(){"val"=>Some(false),"var"=>Some(true),_=>None};
        if let Some(is_mutable)=variable{
            self.at+=1;let name=self.ident()?;if env.contains_key(&name){return Err("E_SCOPE: Kotlin local shadowing requires exact lexical binding".into());}
            let declared=if self.take(":"){Some(self.linker.records.resolve(&self.linker.units[self.linker.functions[self.idx].unit].ns,&type_tokens(self.t,&mut self.at).ok_or(UNSUPPORTED)?)?)}else{None};
            self.must("=")?;let value=self.expr(&env,0,depth+1)?;
            if declared.as_ref().is_some_and(|ty|!ty.accepts(&value.ty)){return Err("E_TYPE: Kotlin local binding type mismatch".into());}
            if !self.take(";")&&self.at>0&&self.at<self.end&&self.t[self.at].line==self.t[self.at-1].line{return Err("E_SOURCE: Kotlin local statement boundary".into());}
            let native=self.linker.unique()?;let ty=declared.unwrap_or_else(||value.ty.clone());
            if is_mutable{mutable.insert(name.clone(),ty.clone());}
            env.insert(name,Expr::new(ty,json!({"op":"var","name":native})));
            let rest=self.sequence_locals(env,mutable,return_required,depth+1)?;
            return Ok(Expr::new(rest.ty,json!({"op":"let","bindings":[{"name":native,"value":value.code}],"body":rest.code})));
        }
        // Straight-line local state evolves through distinct SSA values.
        // This admits real Kotlin assignments without guessing heap effects,
        // mutation inside a lambda, external setters or branch phi values.
        let op=word(self.t,self.at+1);
        let assignment=self.t.get(self.at).is_some_and(|tok|tok.identifier)&&
            ((op=="="&&word(self.t,self.at+2)!="=")||matches!(op,"+"|"-"|"*"|"/")&&word(self.t,self.at+2)=="=");
        if assignment{
            let op=op.to_owned();let name=self.ident()?;
            let ty=mutable.get(&name).cloned().ok_or("E_SCOPE: only a local var in this exact Kotlin block may be assigned")?;
            self.at+=if op=="="{1}else{2};
            let rhs=self.expr(&env,0,depth+1)?;
            let changed=if op=="="{rhs}else{
                let lhs=env.get(&name).ok_or("E_INTEGRITY: original mutable local binding absent")?.clone();
                if op=="+"&&ty==Ty::String{Expr::new(Ty::String,json!({"op":"concat","args":[lhs.expect(Ty::String)?,rhs.expect(Ty::String)?]}))}
                else{
                    let operation=match op.as_str(){"+"=>"add","-"=>"sub","*"=>"mul","/"=>"div",_=>return Err(UNSUPPORTED.into())};
                    let id=self.linker.unique()?;
                    Expr::new(Ty::Int,wrap_int(int(operation,lhs.expect(Ty::Int)?,rhs.expect(Ty::Int)?),&id))
                }
            };
            if !ty.accepts(&changed.ty){return Err("E_TYPE: Kotlin local assignment changes declared type".into());}
            if !self.take(";")&&self.at>0&&self.at<self.end&&self.t[self.at].line==self.t[self.at-1].line{return Err("E_SOURCE: Kotlin assignment statement boundary".into());}
            let native=self.linker.unique()?;env.insert(name,Expr::new(ty,json!({"op":"var","name":native})));
            let rest=self.sequence_locals(env,mutable,return_required,depth+1)?;
            return Ok(Expr::new(rest.ty,json!({"op":"let","bindings":[{"name":native,"value":changed.code}],"body":rest.code})));
        }
        let has_return=self.take("return");if return_required&&!has_return{return Err("E_UNSUPPORTED: Kotlin block-bodied value function needs an explicit return".into());}if !return_required&&has_return{return Err("E_UNSUPPORTED: nonlocal return inside Kotlin value expression".into());}
        let v=self.expr(&env,0,depth+1)?;self.take(";");Ok(v)
    }
}
/// Qualify only source-defined immutable record input shapes. Execution
/// still independently relinks the original snapshot and rejects unsupported bodies.
pub(crate) struct RecordIndex{catalog:records::Catalog}
impl RecordIndex{
    pub(crate) fn new(units:&[Value])->Result<Self,String>{
        let rows=units.iter().flat_map(|u|u["file"]["kotlinDataClasses"].as_array().into_iter().flatten().cloned());
        Ok(Self{catalog:records::Catalog::from_definitions(rows)?})
    }
    pub(crate) fn qualify(&self,unit:&mut Value,cancel:&AtomicBool)->Result<(),String>{
        if unit["language"]!="kotlin"||unit["status"]!="indexed"{return Ok(());}
        let namespace=&unit["file"]["kotlinNamespace"];
        let ns=Namespace{package:namespace["package"].as_str().ok_or("E_SOURCE: Kotlin index package")?.into(),
            imports:namespace["imports"].as_array().ok_or("E_SOURCE: Kotlin index imports")?.iter().map(|row|Ok((nonempty(row,"target")?,row["alias"].as_str().map(str::to_owned),row["wildcard"]==true))).collect::<Result<Vec<_>,String>>()?};
        for row in unit["file"]["symbols"].as_array_mut().into_iter().flatten(){
            check(cancel)?;
            let Some(mut sig)=row.get("kotlinCandidateValueSignature").cloned()else{continue;};
            let Some(parameters)=sig["parameters"].as_array_mut()else{continue;};
            let mut valid=true;for parameter in parameters{
                let Some(raw)=parameter["type"].as_str().and_then(Ty::parse_declared)else{valid=false;break;};
                let Ok(resolved)=self.catalog.resolve(&ns,&raw)else{valid=false;break;};
                parameter["valueShape"]=resolved.projection();
            }
            if !valid{continue;}
            if let Some(raw)=sig["returnType"].as_str(){
                let Some(raw)=Ty::parse_declared(raw)else{continue;};
                let Ok(resolved)=self.catalog.resolve(&ns,&raw)else{continue;};sig["returnShape"]=resolved.projection();
            }
            sig["recordInputBindingEstablished"]=json!(true);row["kotlinValueSignature"]=sig;
        }Ok(())
    }
}
fn source_projection(sig:&Signature)->Value{json!({"schema":"asterion.control.source-input-projection/1","sourceLanguage":"kotlin","shape":{"kind":"record","fields":sig.params.iter().map(|(name,ty)|(name.clone(),ty.projection())).collect::<BTreeMap<_,_>>(),"additional":false}})}
/// A single immutable original snapshot admission. Product discovery can
/// independently link many entries without rebuilding the repository-wide
/// lexical namespace and record catalog for every candidate.
pub(crate) struct RepositoryCatalog<'a>{
    repo:String,revision:String,manifest:Vec<Value>,units:Arc<Vec<Unit<'a>>>,
    functions:Arc<Vec<Function>>,records:Arc<records::Catalog>,resident:u64,memory:u64,
    bindings:Vec<Value>,
}
impl<'a> RepositoryCatalog<'a>{
pub(crate) fn new(snap:&'a Value,memory:u64,cancel:&AtomicBool)->Result<Self,String>{
    let repo=nonempty(snap,"repositoryId")?;let revision=nonempty(snap,"revision")?;
    let mut resident=resident_bytes(snap)?.saturating_mul(4);let mut manifest=vec![];let mut units=vec![];let mut functions=vec![];let mut record_defs=vec![];let mut seen=BTreeSet::new();
    for row in snap["files"].as_array().ok_or("E_SOURCE: original Kotlin repository snapshot")?{check(cancel)?;let source_path=nonempty(row,"path")?;if !canonical(&source_path)||!seen.insert(source_path.clone()){return Err("E_SOURCE: canonical original Kotlin repository paths required".into());}let source=row["source"].as_str().ok_or("E_TYPE: exact original source bytes")?;let sha=asterion_store::persistence::hash(source.as_bytes());
        if row.get("sha256").is_some_and(|pin|pin!=&json!(sha)){return Err("E_REVISION: original Kotlin source bytes changed".into());}manifest.push(json!({"path":source_path,"sourceSha256":sha}));if !source_path.ends_with(".kt"){continue;}
        let need=(source.len()as u64).saturating_mul(64);if resident.saturating_add(need)>memory{return Err("E_RESOURCE: Kotlin source namespace admission".into());}
        let t=tokens(source,"kotlin",cancel)?;let p=pairs(&t)?;let ns=namespace(&t)?;
        if ns.imports.iter().any(|(path,alias,wildcard)|!wildcard&&(Ty::parse(alias.as_deref().unwrap_or_else(||path.rsplit('.').next().unwrap_or(""))).is_some()||alias.as_deref().unwrap_or_else(||path.rsplit('.').next().unwrap_or(""))=="List")&&!matches!(path.as_str(),"kotlin.String"|"kotlin.Boolean"|"kotlin.Int"|"kotlin.collections.List"))||
            t.iter().enumerate().any(|(i,tok)|matches!(tok.word.as_str(),"class"|"interface"|"object"|"typealias")&&(Ty::parse(word(&t,i+1)).is_some()||word(&t,i+1)=="List")){
            return Err("E_SCOPE: Kotlin built-in value type ownership shadowed in selected source".into());
        }
        let defs=records::definitions(source,&t,&p,&ns,&source_path,&sha,cancel)?;resident=resident.saturating_add(resident_bytes(&json!(defs))?.saturating_mul(4));let unit=units.len();
        for definition in &defs{let owner=nonempty(definition,"qualifiedName")?;
            for member in definition["memberFunctions"].as_array().into_iter().flatten(){
                let at=member["funToken"].as_u64().ok_or("E_SOURCE: original member token")?as usize;
                let(mut d,_)=signature(&t,&p,at,true).ok_or("E_SOURCE: original member signature")?;
                if member["name"].as_str()!=Some(d.name.as_str())||!d.sig.as_ref().is_some_and(|sig|sig.admitted){return Err("E_REVISION: original data class method declaration changed".into());}d.top=false;
                let id=format!("kotlin:{}:{}:{}",source_path,t[d.index].byte,d.name);functions.push(Function{unit,decl:d,id,receiver:Some(owner.clone())});
            }
        }
        record_defs.extend(defs);
        for d in declarations(&t,&p){if !d.top{continue;}let id=format!("kotlin:{}:{}:{}",source_path,t[d.index].byte,d.name);functions.push(Function{unit,decl:d,id,receiver:None});}
        resident=resident.saturating_add((t.len()as u64).saturating_mul(4));if resident>memory{return Err("E_RESOURCE: Kotlin declarations memory admission".into());}units.push(Unit{path:source_path,sha,source,ns});
    }
    manifest.sort_by_key(|row|row["path"].as_str().unwrap_or("").to_owned());
    let records=Arc::new(records::Catalog::from_definitions(record_defs.into_iter())?);
    let bindings=functions.iter().map(|f|{let u=&units[f.unit];let sig=f.decl.sig.as_ref();json!({"path":u.path,"sourceSha256":u.sha,"symbol":f.decl.name,"qualified":if u.ns.package.is_empty(){f.decl.name.clone()}else{format!("{}.{}",u.ns.package,f.decl.name)},"receiverOwner":f.receiver,"private":sig.is_some_and(|s|s.private),"admitted":sig.is_some_and(|s|s.admitted),"parameterTypes":sig.map(|s|s.params.iter().map(|(_,ty)|ty.name()).collect::<Vec<_>>()),"parameters":sig.map(|s|s.params.iter().map(|(name,ty)|json!({"name":name,"type":ty.name()})).collect::<Vec<_>>())})}).collect::<Vec<_>>();
    // Account for the retained declaration catalog; per-entry proof work has
    // a separate fresh budget rather than sharing a mutable compiled state.
    if resident.saturating_add(resident_bytes(&json!(bindings))?.saturating_mul(4))>memory{return Err("E_RESOURCE: Kotlin declaration binding catalog admission".into());}
    Ok(Self{repo,revision,manifest,units:Arc::new(units),functions:Arc::new(functions),records,resident,memory,bindings})
}
pub(crate) fn link(&self,entry:&Value,cancel:&AtomicBool)->Result<Value,String>{self.link_entry(entry,cancel,false)}
pub(crate) fn discover(&self,entry:&Value,cancel:&AtomicBool)->Result<Value,String>{self.link_entry(entry,cancel,true)}
/// Resolve an original Kotlin typed callable declaration (including actual
/// imported records) without compiling its possibly absent/defective
/// implementation. No return type is inferred from a missing body.
pub(crate) fn signature_only(&self,entry:&Value,cancel:&AtomicBool)->Result<Value,String>{
    check(cancel)?;let path=nonempty(entry,"path")?;let symbol_name=nonempty(entry,"symbol")?;let params=entry["parameterTypes"].as_array().ok_or("E_TYPE: exact Kotlin entry parameter types")?.iter().map(|ty|ty.as_str().and_then(Ty::parse_declared).ok_or(UNSUPPORTED)).collect::<Result<Vec<_>,_>>()?;
    let selected=self.functions.iter().enumerate().filter(|(_,f)|f.receiver.is_none()&&self.units[f.unit].path==path&&f.decl.name==symbol_name&&f.decl.sig.as_ref().is_some_and(|sig|sig.admitted&&sig.params.iter().map(|(_,ty)|ty.clone()).eq(params.iter().cloned()))).map(|(i,_)|i).collect::<Vec<_>>();if selected.len()!=1{return Err("E_SCOPE: unique exact admitted Kotlin source declaration required".into());}
    let f=self.functions[selected[0]].clone();let raw=f.decl.sig.as_ref().ok_or(UNSUPPORTED)?.clone();let mut linker=Linker{units:Arc::clone(&self.units),functions:Arc::clone(&self.functions),records:Arc::clone(&self.records),used_records:BTreeSet::new(),compiled:BTreeMap::new(),types:BTreeMap::new(),active:BTreeSet::new(),reached:BTreeSet::new(),routes:vec![],memory:self.memory,resident:self.resident,serial:0,cancel};let sig=linker.resolved_signature(f.unit,&raw)?;let result=sig.result.as_ref().ok_or("E_TYPE: Kotlin type-only original declaration requires an explicit return annotation")?;
    let source=&self.units[f.unit];let source_tokens=tokens(source.source,"kotlin",cancel)?;let start=source_tokens.get(sig.body.checked_sub(1).ok_or("E_SOURCE: Kotlin original declaration body start")?).ok_or("E_SOURCE: Kotlin original declaration body start")?.byte;let end=source_tokens.get(if sig.block{sig.end}else{sig.end.checked_sub(1).ok_or("E_SOURCE: Kotlin original declaration body end")?}).ok_or("E_SOURCE: Kotlin original declaration body end")?.end;let original_body=source.source.get(start..end).ok_or("E_SOURCE: exact Kotlin declaration body extent")?;
    let mut record_bindings=vec![];for qualified in &linker.used_records{let def=linker.records.definition(qualified).ok_or("E_SOURCE: missing original record declaration")?;record_bindings.push(json!({"qualifiedName":qualified,"symbol":def.symbol,"path":def.path,"sourceSha256":def.sha,"type":linker.records.type_for(def)?}));}
    let signature=json!({"inputProjection":source_projection(&sig),"returnProjection":{"shape":result.projection()},"parameters":sig.params.iter().map(|(name,ty)|json!({"name":name,"shape":ty.projection(),"type":ty.name()})).collect::<Vec<_>>(),"actualResolvedOriginalRecordBindings":record_bindings});
    Ok(json!({"state":"original-typed-declaration-observed","entry":entry,"sourceSha256":source.sha,"bodyStartByte":start,"bodyEndByte":end,"originalBody":original_body,"expressionBody":!sig.block,"originalDeclaredValueSignature":signature,"returnType":raw.result.as_ref().map(Ty::name),"package":source.ns.package,"actualOriginalBodyBehaviorEstablished":false,"actualOriginalHostCodeExecuted":false}))
}
fn link_entry(&self,entry:&Value,cancel:&AtomicBool,compact:bool)->Result<Value,String>{
    check(cancel)?;
    let path=nonempty(entry,"path")?;let symbol_name=nonempty(entry,"symbol")?;
    let params=entry["parameterTypes"].as_array().ok_or("E_TYPE: exact Kotlin entry parameter types")?.iter().map(|ty|ty.as_str().and_then(Ty::parse_declared).ok_or(UNSUPPORTED)).collect::<Result<Vec<_>,_>>()?;
    let repo=&self.repo;let revision=&self.revision;let manifest=&self.manifest;
    let selected=self.functions.iter().enumerate().filter(|(_,f)|f.receiver.is_none()&&self.units[f.unit].path==path&&f.decl.name==symbol_name&&f.decl.sig.as_ref().is_some_and(|sig|sig.admitted&&sig.params.iter().map(|(_,ty)|ty.clone()).eq(params.iter().cloned()))).map(|(i,_)|i).collect::<Vec<_>>();
    if selected.len()!=1{return Err("E_SCOPE: unique exact admitted Kotlin source entry required".into());}
    let root=selected[0];let f=self.functions[root].clone();let raw_sig=f.decl.sig.as_ref().unwrap().clone();
    if compact&&raw_sig.private{return Err("E_SCOPE: original private declaration cannot be reused as a product entry".into());}
    let mut linker=Linker{units:Arc::clone(&self.units),functions:Arc::clone(&self.functions),records:Arc::clone(&self.records),used_records:BTreeSet::new(),compiled:BTreeMap::new(),types:BTreeMap::new(),active:BTreeSet::new(),reached:BTreeSet::new(),routes:vec![],memory:self.memory,resident:self.resident,serial:0,cancel};
    let sig=linker.resolved_signature(f.unit,&raw_sig)?;
    let result=linker.compile(root)?;let reached=linker.reached.iter().map(|&i|{let f=&linker.functions[i];let u=&linker.units[f.unit];let raw=f.decl.sig.as_ref().ok_or(UNSUPPORTED)?;let resolved=linker.resolved_signature(f.unit,raw)?;let mut parameters=resolved.params.iter().map(|(_,ty)|ty.clone()).collect::<Vec<_>>();
        if let Some(owner)=&f.receiver{parameters.insert(0,linker.records.resolve(&u.ns,&Ty::Named(owner.clone()))?);}
        Ok(json!({"path":u.path,"sourceSha256":u.sha,"symbol":f.decl.name,"qualifiedSymbol":f.id,"package":u.ns.package,"parameterTypes":raw.params.iter().map(|(_,ty)|ty.name()).collect::<Vec<_>>(),"receiverOwner":f.receiver,"private":raw.private,"returnType":linker.types[&i].name(),"resolvedValueTypes":{"parameters":parameters,"return":linker.types[&i]}}))}).collect::<Result<Vec<_>,String>>()?;
    let mut closure_units=linker.reached.iter().map(|&i|linker.functions[i].unit).collect::<BTreeSet<_>>();
    let mut record_bindings=vec![];
    for qualified in &linker.used_records{
        let def=linker.records.definition(qualified).ok_or("E_SOURCE: missing record declaration")?;
        let i=linker.units.iter().position(|u|u.path==def.path&&u.sha==def.sha).ok_or("E_SOURCE: record source absent from admitted snapshot")?;
        closure_units.insert(i);
        record_bindings.push(json!({"qualifiedName":qualified,"symbol":def.symbol,"path":def.path,"sourceSha256":def.sha,"type":linker.records.type_for(def)?}));
    }
    let closure=closure_units.into_iter().map(|i|json!({"path":linker.units[i].path,"sourceSha256":linker.units[i].sha})).collect::<Vec<_>>();let source=&linker.units[f.unit];
    let program=program(json!({"op":"call","name":f.id,"args":sig.params.iter().map(|(name,_)|json!({"op":"input","path":format!("/{name}")})).collect::<Vec<_>>() }),&linker.compiled);let semantics=analyze_program(&program,None)?;
    let closure_digest=digest("control.engineering.kotlin-repository-closure",&json!({"repositoryId":repo,"revision":revision,"closure":closure,"entry":entry,"symbols":reached,"records":record_bindings}))?;
    let program_digest=digest("control.engineering.source",&program)?;
    if compact{return Ok(json!({"state":"linked","returnType":result.name(),"closureDigest":closure_digest,"programDigest":program_digest}));}
    let source_tokens=tokens(source.source,"kotlin",cancel)?;let start=source_tokens[sig.body-1].byte;let end=if sig.block{source_tokens[sig.end].end}else{source_tokens[sig.end-1].end};let original_body=source.source.get(start..end).ok_or("E_SOURCE: exact Kotlin function body span")?;
    let binding=json!({"sourcePath":path,"sourceSha256":source.sha,"entry":symbol_name,"package":source.ns.package,"parameters":sig.params.iter().map(|(name,ty)|json!({"name":name,"type":ty.name()})).collect::<Vec<_>>(),"returnType":result.name(),"signature":entry,"inputProjection":source_projection(&sig),"returnProjection":{"shape":result.projection()},"resolvedValueTypes":{"parameters":sig.params.iter().cloned().collect::<BTreeMap<_,_>>(),"return":result},"bodyStartByte":start,"bodyEndByte":end,"originalBody":original_body,"expressionBody":!sig.block,"explicitReturnType":sig.result.is_some()});
    Ok(json!({"schema":"asterion.control.repository-semantics/1","state":"linked","repositoryId":repo,"revision":revision,"entry":entry,"snapshotDigest":digest("control.engineering.kotlin-repository-snapshot",&json!({"repositoryId":repo,"revision":revision,"sourceUnits":manifest,"entry":entry}))?,"closureDigest":closure_digest,"programDigest":program_digest,"sourceUnits":manifest,"sourceClosure":closure,"resolvedSymbols":reached,"recordDeclarations":record_bindings,"declarationBindings":self.bindings,"dependencyRoutes":linker.routes,"program":program,"semantics":semantics,"originalEntryBinding":binding,"parserAuthority":"native original Kotlin typed top-level value functions, exact package/import linkage, immutable bindings, conditional expressions and JVM Int wrapping","runtimeEquivalenceEstablished":false,"ambientModuleCodeExecuted":false,"publicationAuthorized":false,"generalRepositoryComprehension":false}))
}
}
pub(crate) fn signature_only(q:&Value,cancel:&AtomicBool)->Result<Value,String>{let snap=required(q,"snapshot")?;let entry=required(q,"entry")?;RepositoryCatalog::new(snap,q["grant"]["memoryBytes"].as_u64().unwrap_or(256<<20),cancel)?.signature_only(entry,cancel)}
pub(crate) fn import(q:&Value,cancel:&AtomicBool)->Result<Value,String>{
    let snap=required(q,"snapshot")?;let entry=required(q,"entry")?;
    RepositoryCatalog::new(snap,q["grant"]["memoryBytes"].as_u64().unwrap_or(256<<20),cancel)?.link(entry,cancel)
}

#[cfg(test)]
mod catalog_tests {
    use super::*;
    #[test]
    fn product_catalog_links_many_entries_with_independent_exact_proofs() {
        let cancel=AtomicBool::new(false);
        let snapshot=json!({"repositoryId":"test","revision":"exact","files":[
            {"path":"A.kt","source":"package app\nfun increment(n: Int): Int = n + 1\nfun twice(n: Int): Int = n + n"},
            {"path":"B.kt","source":"package app\nfun chain(n: Int): Int = twice(increment(n))\nprivate fun hidden(n: Int): Int = n"}
        ]});
        let catalog=RepositoryCatalog::new(&snapshot,256<<20,&cancel).unwrap();
        for (path,symbol) in [("A.kt","increment"),("A.kt","twice"),("B.kt","chain")] {
            let entry=json!({"language":"kotlin","path":path,"symbol":symbol,"parameterTypes":["Int"]});
            let compact=catalog.discover(&entry,&cancel).unwrap();
            let complete=catalog.link(&entry,&cancel).unwrap();
            let fresh=import(&json!({"snapshot":snapshot,"entry":entry}),&cancel).unwrap();
            assert_eq!(complete,fresh);
            assert_eq!(compact["closureDigest"],complete["closureDigest"]);
            assert_eq!(compact["programDigest"],complete["programDigest"]);
            assert_eq!(compact["returnType"],"Int");
        }
        let hidden=json!({"path":"B.kt","symbol":"hidden","parameterTypes":["Int"]});
        assert!(catalog.discover(&hidden,&cancel).is_err());
        let entry=json!({"path":"A.kt","symbol":"increment","parameterTypes":["Int"]});
        cancel.store(true,Ordering::Release);
        assert!(catalog.discover(&entry,&cancel).is_err());
    }
}
