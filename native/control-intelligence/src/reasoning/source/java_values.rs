//! Source-pinned Java pure value projection. This is deliberately separate
//! from the older bounded arithmetic lowering: the result uses the same
//! WP09 dataflow, typed source linkage and continuation as Rust and Python.
//! No class initialization, receiver mutation, reflection or Java execution.
use super::{Token,Symbol,tokens,pairs,symbols,java_namespace};
use super::jvm_numeric::{int,wrap_int,wrapped,remainder_parts,signed_remainder};
use crate::cognition::engineering::{digest,program,analyze_program,nonempty,required,resident_bytes};
use serde_json::{json,Value};
use std::{collections::{BTreeMap,BTreeSet},sync::atomic::{AtomicBool,Ordering}};
const UNSUPPORTED:&str="E_UNSUPPORTED: outside pure Java string/boolean/int source projection";
#[derive(Clone,Copy,Debug,PartialEq,Eq,PartialOrd,Ord)]
enum Ty{String,Bool,Int}
impl Ty{fn name(self)->&'static str{match self{Self::String=>"String",Self::Bool=>"boolean",Self::Int=>"int"}}fn parse(s:&str)->Option<Self>{match s{"String"=>Some(Self::String),"boolean"=>Some(Self::Bool),"int"=>Some(Self::Int),_=>None}}}
#[derive(Clone)]struct Signature{params:Vec<(String,Ty)>,result:Ty,body:usize,end:usize,public:bool,private:bool}
fn signature(t:&[Token],s:&Symbol)->Option<Signature>{
    let i=s.index;let body=s.body?;if i<2||t.get(i+1)?.word!="("||t.get(body)?.word!="{"||t.get(s.end)?.word!="}"{return None;}
    let result=Ty::parse(&t[i-1].word)?;
    let mut prefix=i-1;while prefix>0&&!matches!(t[prefix-1].word.as_str(),"{"|"}"|";"){prefix-=1;}
    let modifiers=t[prefix..i-1].iter().map(|t|t.word.as_str()).collect::<Vec<_>>();
    if !modifiers.contains(&"static")||modifiers.iter().any(|m|!matches!(*m,"static"|"public"|"private"|"protected"|"final")){return None;}
    let end=(i+2..body).find(|&j|t[j].word==")")?;if end+1!=body{return None;}
    let mut at=i+2;let mut params=vec![];let mut seen=BTreeSet::new();
    while at<end{
        if t[at].word=="final"{at+=1;}let ty=Ty::parse(&t.get(at)?.word)?;let name=t.get(at+1)?;
        if !name.identifier||!seen.insert(name.word.clone()){return None;}params.push((name.word.clone(),ty));at+=2;
        if at<end{if t[at].word!=","{return None;}at+=1;if at==end{return None;}}
    }
    Some(Signature{params,result,body,end:s.end,public:modifiers.contains(&"public"),private:modifiers.contains(&"private")})
}
pub(super) fn signature_metadata(t:&[Token],s:&Symbol,owner:&str)->Option<Value>{
    let sig=signature(t,s)?;Some(json!({"owner":owner,"parameterTypes":sig.params.iter().map(|(_,ty)|ty.name()).collect::<Vec<_>>(),
        "parameters":sig.params.iter().map(|(name,ty)|json!({"name":name,"type":ty.name()})).collect::<Vec<_>>(),"returnType":sig.result.name(),"bodyLowered":false}))
}
struct Unit<'source>{path:String,sha:String,source:&'source str,namespace:Value,types:BTreeSet<String>,public_types:BTreeSet<String>,inherited:BTreeSet<String>}
struct Method{unit:usize,owner:String,name:String,id:String,signature:Option<Signature>,source_id:String,byte:usize}
#[derive(Clone)]struct Expression{ty:Ty,code:Value}
impl Expression{fn new(ty:Ty,code:Value)->Self{Self{ty,code}}fn expect(self,ty:Ty)->Result<Value,String>{if self.ty!=ty{Err("E_TYPE: Java source value type mismatch".into())}else{Ok(self.code)}}}
// Transient lowering provenance is removed before the canonical WP09
// program is committed. It binds exact source tokens to semantic node paths
// without changing the existing program identity or execution semantics.
fn mark_token(code:&mut Value,kind:&str,start:usize,end:usize){
 if let Some(node)=code.as_object_mut(){node.insert("$controlSourceToken".into(),json!({"kind":kind,"startByte":start,"endByte":end}));}
}
fn collect_token_sites(code:&mut Value,path:&str,sites:&mut BTreeMap<String,Value>){
 match code{
  Value::Object(node)=>{
   if let Some(site)=node.remove("$controlSourceToken"){sites.insert(path.to_owned(),site);}
   for (key,value)in node{let key=key.replace('~',"~0").replace('/',"~1");collect_token_sites(value,&format!("{path}/{key}"),sites);}
  },
  Value::Array(values)=>for(i,value)in values.iter_mut().enumerate(){collect_token_sites(value,&format!("{path}/{i}"),sites);},
  _=>{}
 }
}
fn literal(ty:Ty,value:Value)->Expression{Expression::new(ty,json!({"op":"const","value":value}))}
fn string_literal(raw:&str)->Result<String,String>{
    if !raw.starts_with('"')||!raw.ends_with('"')||raw.starts_with("\"\"\"")||raw.contains("\\u"){return Err(UNSUPPORTED.into());}
    let mut chars=raw[1..raw.len()-1].chars().peekable();let mut out=String::new();
    while let Some(c)=chars.next(){if c!='\\'{out.push(c);continue;}let next=chars.next().ok_or(UNSUPPORTED)?;
        match next{'b'=>out.push('\x08'),'t'=>out.push('\t'),'n'=>out.push('\n'),'f'=>out.push('\x0c'),'r'=>out.push('\r'),'"'=>out.push('"'),'\''=>out.push('\''),'\\'=>out.push('\\'),
            '0'..='7'=>{let mut n=next.to_digit(8).unwrap();for _ in 0..if next<='3'{2}else{1}{if let Some(value)=chars.peek().and_then(|c|c.to_digit(8)){chars.next();n=n*8+value;}else{break;}}out.push(char::from_u32(n).ok_or(UNSUPPORTED)?);},_=>return Err(UNSUPPORTED.into())}
    }Ok(out)
}
fn package<'a>(u:&'a Unit<'_>)->&'a str{u.namespace["package"].as_str().unwrap_or("")}
fn check_string_scope(u:&Unit,units:&[Unit])->bool{
    let same=if package(u).is_empty(){"String".into()}else{format!("{}.String",package(u))};
    if units.iter().any(|unit|unit.types.contains(&same)||unit.types.iter().any(|t|t.rsplit('.').next()==Some("String"))){return false;}
    !u.namespace["imports"].as_array().into_iter().flatten().any(|i|i["static"]==false&&i["target"].as_str().is_some_and(|t|t.ends_with(".String")&&t!="java.lang.String"))
}
struct Parser<'a>{units:&'a[Unit<'a>],methods:&'a[Method],tokens:&'a[Token],current:usize,at:usize,end:usize,pending:&'a mut BTreeSet<usize>,serial:u64,cancel:&'a AtomicBool}
impl<'a> Parser<'a>{
    fn unit(&self)->&Unit<'_>{&self.units[self.methods[self.current].unit]}
    fn peek(&self)->&str{if self.at>=self.end{""}else{&self.tokens[self.at].word}}
    fn take(&mut self,expected:&str)->bool{if self.peek()==expected{self.at+=1;true}else{false}}
    fn must(&mut self,expected:&str)->Result<(),String>{if self.take(expected){Ok(())}else{Err(format!("E_SOURCE: expected Java token {expected}"))}}
    fn word(&mut self)->Result<String,String>{if self.at>=self.end||!self.tokens[self.at].identifier{return Err(UNSUPPORTED.into());}let word=self.peek().to_owned();self.at+=1;Ok(word)}
    fn double(&mut self,a:&str,b:&str)->bool{if self.peek()==a&&self.at+1<self.end&&self.tokens[self.at+1].word==b{self.at+=2;true}else{false}}
    fn check(&self,depth:usize)->Result<(),String>{if self.cancel.load(Ordering::Acquire){Err("E_CANCELLED: Java pure expression".into())}else if depth>256{Err("E_RESOURCE: Java native expression stack admission".into())}else{Ok(())}}
    fn arguments(&mut self,env:&BTreeMap<String,Expression>,depth:usize)->Result<Vec<Expression>,String>{
        self.must("(")?;let mut values=vec![];if self.take(")"){return Ok(values);}loop{values.push(self.expr(env,0,depth+1)?);if self.take(")"){break;}self.must(",")?;}Ok(values)
    }
    fn resolve_call(&mut self,callee:&str,args:Vec<Expression>)->Result<Expression,String>{
        let current=&self.methods[self.current];let u=self.unit();let mut owners=BTreeSet::new();let ty_exists=|name:&str|self.units.iter().any(|u|u.types.contains(name));
        let imports=u.namespace["imports"].as_array().map(Vec::as_slice).unwrap_or(&[]);
        let (qualifier,name)=callee.rsplit_once('.').map_or((None,callee),|(q,n)|(Some(q),n));
        if let Some(q)=qualifier{
            if ty_exists(q){owners.insert(q.to_owned());}
            let same=if package(u).is_empty(){q.to_owned()}else{format!("{}.{q}",package(u))};if ty_exists(&same){owners.insert(same);}
            let nested=format!("{}.{q}",current.owner);if ty_exists(&nested){owners.insert(nested);}
            for i in imports.iter().filter(|v|v["static"]==false){if let Some(path)=i["target"].as_str(){
                let resolved=if let Some(prefix)=path.strip_suffix(".*"){Some(format!("{prefix}.{q}"))}else if path.rsplit('.').next()==Some(q){Some(path.into())}else{None};
                if let Some(resolved)=resolved.filter(|r|ty_exists(r)){owners.insert(resolved);}
            }}
        }else{
            owners.insert(current.owner.clone());for i in imports.iter().filter(|v|v["static"]==true&&v["member"].as_str().is_some_and(|m|m==name||m=="*")){
                if let Some(owner)=i["declaringType"].as_str().filter(|v|ty_exists(v)){owners.insert(owner.to_owned());}
            }
        }
        if qualifier.is_some()&&owners.len()!=1{return Err("E_SCOPE: exact Java type qualifier is absent or ambiguous".into());}
        if qualifier.is_none(){
            if self.methods.iter().any(|m|m.owner==current.owner&&m.name==name){owners.retain(|v|v==&current.owner);}
            else if u.inherited.contains(&current.owner){return Err("E_SCOPE: inherited Java callable resolution not established".into());}
        }
        let candidates=self.methods.iter().enumerate().filter(|(_,m)|m.name==name&&owners.contains(&m.owner)).collect::<Vec<_>>();
        if candidates.iter().any(|(_,m)|m.signature.is_none()){return Err("E_SCOPE: Java overload has an unadmitted original declaration".into());}
        let mut matched=candidates.into_iter().filter(|(_,m)|m.signature.as_ref().is_some_and(|sig|sig.params.iter().map(|(_,t)|*t).eq(args.iter().map(|a|a.ty))));
        let (id,method)=matched.next().ok_or_else(||format!("E_DEPENDENCY: unresolved source-owned Java callable {callee}"))?;
        if matched.next().is_some(){return Err("E_SCOPE: ambiguous exact Java callable".into());}
        let sig=method.signature.as_ref().unwrap();
        let declaring=&self.units[method.unit];
        if sig.private&&method.owner!=current.owner||package(declaring)!=package(u)&&(!sig.public||!declaring.public_types.contains(&method.owner)){return Err("E_SCOPE: Java callable visibility not established".into());}
        self.pending.insert(id);Ok(Expression::new(sig.result,json!({"op":"call","name":method.id,"args":args.into_iter().map(|a|a.code).collect::<Vec<_>>()})))
    }
    fn adjacent_mutation(&self)->bool{matches!(self.peek(),"+"|"-")&&self.tokens.get(self.at+1).is_some_and(|t|t.word==self.peek()&&self.tokens[self.at].end==t.byte)}
    fn unique(&mut self)->Result<String,String>{self.serial=self.serial.checked_add(1).ok_or("E_RESOURCE: native Java integer identity")?;Ok(format!("jvmInt{}",self.serial))}
    fn digits(&mut self)->Result<Option<i64>,String>{
        let start=self.at;
        while self.at<self.end&&self.peek().len()==1&&self.peek().as_bytes()[0].is_ascii_digit()&&(self.at==start||self.tokens[self.at-1].end==self.tokens[self.at].byte){self.at+=1;}
        if self.at==start{return Ok(None);}
        let raw=&self.unit().source[self.tokens[start].byte..self.tokens[self.at-1].end];
        // Nonzero leading-zero Java literals are octal, not decimal. Do not
        // change the original numeric meaning by treating them as decimal.
        if raw.len()>1&&raw.starts_with('0'){return Err(UNSUPPORTED.into());}
        Ok(Some(raw.parse().map_err(|_|"E_TYPE: Java integer literal extent")?))
    }
    fn primary(&mut self,env:&BTreeMap<String,Expression>,depth:usize)->Result<Expression,String>{
        self.check(depth)?;
        if self.adjacent_mutation(){return Err("E_UNSUPPORTED: Java increment/decrement mutates original source state".into());}
        let mut value=if self.take("!"){Expression::new(Ty::Bool,json!({"op":"not","value":self.primary(env,depth+1)?.expect(Ty::Bool)?}))}
        else if self.take("-"){
            if let Some(n)=self.digits()?{literal(Ty::Int,json!(i32::try_from(-n).map_err(|_|"E_TYPE: Java Int literal range")?))}
            else{let v=self.primary(env,depth+1)?.expect(Ty::Int)?;let id=self.unique()?;Expression::new(Ty::Int,wrap_int(int("sub",json!({"op":"const","value":0}),v),&id))}
        }
        else if self.take("+"){let v=self.primary(env,depth+1)?.expect(Ty::Int)?;Expression::new(Ty::Int,v)}
        else if let Some(n)=self.digits()?{literal(Ty::Int,json!(i32::try_from(n).map_err(|_|"E_TYPE: Java Int literal range")?))}
        else if self.take("("){let value=self.expr(env,0,depth+1)?;self.must(")")?;value}
        else if self.take("true"){let mut value=literal(Ty::Bool,json!(true));let token=&self.tokens[self.at-1];mark_token(&mut value.code,"boolean-literal",token.byte,token.end);value}
        else if self.take("false"){let mut value=literal(Ty::Bool,json!(false));let token=&self.tokens[self.at-1];mark_token(&mut value.code,"boolean-literal",token.byte,token.end);value}
        else if self.peek()=="<literal>"{let token=&self.tokens[self.at];let text=string_literal(&self.unit().source[token.byte..token.end])?;self.at+=1;literal(Ty::String,json!(text))}
        else{
            let first=self.word()?;if let Some(v)=env.get(&first){let mut value=v.clone();let token=&self.tokens[self.at-1];mark_token(&mut value.code,"lexical-reference",token.byte,token.end);value}else{
                let mut callee=first;while self.take("."){callee.push('.');callee.push_str(&self.word()?);}
                if self.peek()!="("{return Err(format!("E_SCOPE: unbound Java value {callee}"));}
                let args=self.arguments(env,depth+1)?;self.resolve_call(&callee,args)?
            }
        };
        while self.take("."){
            let method=self.word()?;let args=self.arguments(env,depth+1)?;let receiver=value.expect(Ty::String)?;
            value=match(method.as_str(),args.as_slice()){
                ("equals",[arg])if arg.ty==Ty::String=>Expression::new(Ty::Bool,json!({"op":"compare","operator":"eq","args":[receiver,arg.code]})),
                ("isEmpty",[])=>Expression::new(Ty::Bool,json!({"op":"compare","operator":"eq","args":[receiver,{"op":"const","value":""}]})),
                ("concat",[arg])if arg.ty==Ty::String=>Expression::new(Ty::String,json!({"op":"concat","args":[receiver,arg.code]})),_=>return Err(UNSUPPORTED.into())};
        }Ok(value)
    }
    fn expr(&mut self,env:&BTreeMap<String,Expression>,min:u8,depth:usize)->Result<Expression,String>{
        self.check(depth)?;let mut left=self.primary(env,depth+1)?;
        loop{
            let save=self.at;
            if self.adjacent_mutation(){return Err("E_UNSUPPORTED: Java increment/decrement mutates original source state".into());}
            let (op,precedence)=if self.double("|","|"){("or",1)}else if self.double("&","&"){("and",2)}
                else if self.double("=","="){("eq",3)}else if self.double("!","="){("ne",3)}
                else if self.double("<","="){("le",4)}else if self.double(">","="){("ge",4)}
                else if self.take("<"){("lt",4)}else if self.take(">"){("gt",4)}
                else if self.take("+"){("add",5)}else if self.take("-"){("sub",5)}
                else if self.take("*"){("mul",6)}else if self.take("/"){("div",6)}else if self.take("%"){("rem",6)}else{break};
            if precedence<min{self.at=save;break;}let operator_end=self.at;let right=self.expr(env,precedence+1,depth+1)?;
            left=match op{
                "add" if left.ty==Ty::String&&right.ty==Ty::String=>Expression::new(Ty::String,json!({"op":"concat","args":[left.code,right.code]})),
                "eq"|"ne"=>{let ty=left.ty;if !matches!(ty,Ty::Bool|Ty::Int){return Err(UNSUPPORTED.into());}Expression::new(Ty::Bool,json!({"op":"compare","operator":op,"args":[left.code,right.expect(ty)?]}))},
                "lt"|"le"|"gt"|"ge"=>Expression::new(Ty::Bool,json!({"op":"compare","operator":op,"numeric":"exact-real","args":[left.expect(Ty::Int)?,right.expect(Ty::Int)?]})),
                "and"|"or"=>Expression::new(Ty::Bool,json!({"op":op,"items":[left.expect(Ty::Bool)?,right.expect(Ty::Bool)?]})),
                "rem"=>{let a=left.expect(Ty::Int)?;let b=right.expect(Ty::Int)?;let aid=self.unique()?;let bid=self.unique()?;Expression::new(Ty::Int,signed_remainder(a,b,&aid,&bid))},
                "add"|"sub"|"mul"|"div"=>{let a=left.expect(Ty::Int)?;let b=right.expect(Ty::Int)?;let id=self.unique()?;Expression::new(Ty::Int,wrap_int(int(op,a,b),&id))},
                _=>return Err(UNSUPPORTED.into())
            };
            let kind=match op{"eq"|"ne"|"lt"|"le"|"gt"|"ge"=>Some("comparison-operator"),"and"|"or"=>Some("boolean-connective"),_=>None};
            if let Some(kind)=kind{mark_token(&mut left.code,kind,self.tokens[save].byte,self.tokens[operator_end-1].end);}
        }
        if min==0&&self.take("?"){let condition=left.expect(Ty::Bool)?;let yes=self.expr(env,0,depth+1)?;self.must(":")?;let no=self.expr(env,0,depth+1)?;
            let ty=yes.ty;left=Expression::new(ty,json!({"op":"if","condition":condition,"then":yes.code,"else":no.expect(ty)?}));}
        Ok(left)
    }
    fn branch(&mut self,env:&BTreeMap<String,Expression>,result:Ty,depth:usize)->Result<Value,String>{
        if self.take("{"){let value=self.sequence(env.clone(),result,depth+1)?;self.must("}")?;Ok(value)}else{
            self.must("return")?;let value=self.expr(env,0,depth+1)?.expect(result)?;self.must(";")?;Ok(value)
        }
    }
    fn sequence(&mut self,mut env:BTreeMap<String,Expression>,result:Ty,depth:usize)->Result<Value,String>{
        self.check(depth)?;
        if self.take("return"){let code=self.expr(&env,0,depth+1)?.expect(result)?;self.must(";")?;return Ok(code);}
        if self.take("if"){
            self.must("(")?;let condition=self.expr(&env,0,depth+1)?.expect(Ty::Bool)?;self.must(")")?;
            let yes=self.branch(&env,result,depth+1)?;
            let no=if self.take("else"){self.branch(&env,result,depth+1)?}else{self.sequence(env,result,depth+1)?};
            return Ok(json!({"op":"if","condition":condition,"then":yes,"else":no}));
        }
        self.take("final");let ty=Ty::parse(self.peek()).ok_or(UNSUPPORTED)?;self.at+=1;let name=self.word()?;
        if env.contains_key(&name){return Err("E_SCOPE: Java local shadowing".into());}
        self.must("=")?;let value=self.expr(&env,0,depth+1)?.expect(ty)?;self.must(";")?;
        self.serial=self.serial.checked_add(1).ok_or("E_RESOURCE: Java value binding identity")?;let id=format!("local{}",self.serial);
        env.insert(name,Expression::new(ty,json!({"op":"var","name":id})));let rest=self.sequence(env,result,depth+1)?;
        Ok(json!({"op":"let","bindings":[{"name":id,"value":value}],"body":rest}))
    }
}
fn canonical(path:&str)->bool{!path.is_empty()&&!path.starts_with('/')&&!path.contains('\\')&&!path.chars().any(char::is_control)&&path.split('/').all(|p|!p.is_empty()&&p!="."&&p!="..")}
pub(crate) fn import(q:&Value,cancel:&AtomicBool)->Result<Value,String>{
    let snap=required(q,"snapshot")?;let entry=required(q,"entry")?;let repo=nonempty(snap,"repositoryId")?;let revision=nonempty(snap,"revision")?;
    let path=nonempty(entry,"path")?;let owner=nonempty(entry,"type")?;let name=nonempty(entry,"symbol")?;
    let types=entry["parameterTypes"].as_array().ok_or("E_TYPE: exact Java entry parameter types")?.iter().map(|ty|ty.as_str().and_then(Ty::parse).ok_or(UNSUPPORTED)).collect::<Result<Vec<_>,_>>()?;
    let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(256<<20);let mut admitted=resident_bytes(snap)?.saturating_mul(4);let mut manifest=vec![];let mut units=vec![];let mut methods=vec![];let mut seen=BTreeSet::new();
    for row in snap["files"].as_array().ok_or("E_SOURCE: exact source snapshot")?{
        if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: Java original repository linkage".into());}
        let source_path=nonempty(row,"path")?;if !canonical(&source_path)||!seen.insert(source_path.clone()){return Err("E_SOURCE: canonical original source paths required".into());}
        let source=row["source"].as_str().ok_or("E_TYPE: exact source bytes")?;let sha=asterion_store::persistence::hash(source.as_bytes());
        if row.get("sha256").is_some_and(|v|v!=&json!(sha)){return Err("E_REVISION: original Java source digest changed".into());}
        manifest.push(json!({"path":source_path,"sourceSha256":sha}));if !source_path.ends_with(".java"){continue;}
        let syntax_memory=(source.len()as u64).saturating_mul(96);
        if admitted.saturating_add(syntax_memory)>memory{return Err("E_RESOURCE: Java repository syntax memory admission".into());}
        let t=tokens(source,"java",cancel)?;let p=pairs(&t)?;let starts=std::iter::once(0).chain(source.match_indices('\n').map(|(i,_)|i+1)).collect::<Vec<_>>();let ss=symbols(&t,&p,"java",&source_path,&starts);
        let(ns,_,owners)=java_namespace(source,&t,&ss,&source_path);let type_names=ns["types"].as_array().into_iter().flatten().filter_map(|row|row["name"].as_str().map(str::to_owned)).collect::<BTreeSet<_>>();
        if ns["state"]=="lexical"{for s in ss.iter().filter(|s|s.kind=="function"){
            if let Some(owner)=owners.get(&s.id){let id=format!("java_{}",asterion_store::persistence::hash(format!("{source_path}:{}:{}",owner,s.id).as_bytes()));
                methods.push(Method{unit:units.len(),owner:owner.clone(),name:s.name.clone(),id,signature:signature(&t,s),source_id:s.id.clone(),byte:t[s.index].byte});}
        }}
        let mut public_types=BTreeSet::new();let mut inherited=BTreeSet::new();
        for row in ns["types"].as_array().into_iter().flatten(){
            let Some(name)=row["name"].as_str()else{continue};let Some(s)=ss.iter().find(|s|row["symbol"]==s.id)else{continue};
            let mut prefix=s.start;while prefix>0&&!matches!(t[prefix-1].word.as_str(),"{"|"}"|";"){prefix-=1;}
            let outer=ss.iter().filter(|p|super::java_type(p.kind)&&p.start<s.start&&s.end<=p.end).min_by_key(|p|p.end-p.start);
            let accessible=outer.is_none()||ns["types"].as_array().into_iter().flatten().any(|r|outer.is_some_and(|p|r["symbol"]==p.id)&&r["name"].as_str().is_some_and(|n|public_types.contains(n)));
            if accessible&&t[prefix..s.start].iter().any(|tok|tok.word=="public"){public_types.insert(name.to_owned());}
            if s.body.is_some_and(|end|t[s.start..end].iter().any(|tok|matches!(tok.word.as_str(),"extends"|"implements"))){inherited.insert(name.to_owned());}
        }
        // Preserve the lightweight exact namespace and signature graph only.
        // Unreached source tokens are released before the next unit is read.
        admitted=admitted.saturating_add(resident_bytes(&ns)?.saturating_mul(4)).saturating_add((ss.len()as u64).saturating_mul(1024));
        if admitted>memory{return Err("E_RESOURCE: Java repository namespace graph memory admission".into());}
        units.push(Unit{path:source_path,sha,source,namespace:ns,types:type_names,public_types,inherited});
    }
    manifest.sort_by_key(|r|r["path"].as_str().unwrap_or("").to_owned());
    let mut targets=methods.iter().enumerate().filter(|(_,m)|units[m.unit].path==path&&m.owner==owner&&m.name==name&&m.signature.as_ref().is_some_and(|sig|sig.params.iter().map(|(_,ty)|*ty).eq(types.iter().copied())));
    let (root,root_method)=targets.next().ok_or("E_DEPENDENCY: exact original Java value entry not admitted")?;if targets.next().is_some(){return Err("E_SCOPE: ambiguous original Java entry".into());}
    let mut pending=BTreeSet::from([root]);let mut root_sites=BTreeMap::new();let mut compiled=BTreeMap::new();let mut reached=vec![];let mut paths=BTreeSet::new();let mut reached_syntax=BTreeMap::<usize,Vec<Token>>::new();
    while let Some(index)=pending.pop_first(){
        let m=&methods[index];if compiled.contains_key(&m.id){continue;}let sig=m.signature.as_ref().ok_or(UNSUPPORTED)?;let u=&units[m.unit];
        if !check_string_scope(u,&units){return Err("E_SCOPE: Java String type ownership not established".into());}
        let env=sig.params.iter().enumerate().map(|(i,(name,ty))|(name.clone(),Expression::new(*ty,json!({"op":"var","name":format!("arg{i}")})))).collect();
        if !reached_syntax.contains_key(&m.unit){
            admitted=admitted.saturating_add((u.source.len()as u64).saturating_mul(96));
            if admitted>memory{return Err("E_RESOURCE: reached Java source syntax memory admission".into());}
            reached_syntax.insert(m.unit,tokens(u.source,"java",cancel)?);
        }
        let t=&reached_syntax[&m.unit];if t.get(sig.body).is_none_or(|v|v.word!="{")||t.get(sig.end).is_none_or(|v|v.word!="}"){return Err("E_INVARIANT: Java source span changed during linkage".into());}
        let mut parser=Parser{units:&units,methods:&methods,tokens:t,current:index,at:sig.body+1,end:sig.end,pending:&mut pending,serial:0,cancel};
        let mut body=parser.sequence(env,sig.result,0)?;if parser.at!=sig.end{return Err("E_UNSUPPORTED: unparsed Java method statements".into());}
        let mut sites=BTreeMap::new();collect_token_sites(&mut body,&format!("/functions/{}/body",m.id.replace('~',"~0").replace('/',"~1")),&mut sites);if index==root{root_sites=sites;}
        compiled.insert(m.id.clone(),json!({"parameters":(0..sig.params.len()).map(|i|format!("arg{i}")).collect::<Vec<_>>(),"body":body}));paths.insert(m.unit);
        reached.push(json!({"path":u.path,"sourceSha256":u.sha,"symbol":m.name,"type":m.owner,"sourceSymbol":m.source_id,"qualifiedSymbol":m.id,"definitionStartByte":m.byte,"parameterTypes":sig.params.iter().map(|(_,t)|t.name()).collect::<Vec<_>>(),"returnType":sig.result.name() }));
    }
    let sig=root_method.signature.as_ref().unwrap();let u=&units[root_method.unit];let t=&reached_syntax[&root_method.unit];let parameters=sig.params.iter().map(|(name,ty)|json!({"name":name,"type":ty.name()})).collect::<Vec<_>>();
    let args=sig.params.iter().map(|(name,_)|json!({"op":"input","path":format!("/{name}")})).collect::<Vec<_>>();
    let program=program(json!({"op":"call","name":root_method.id,"args":args}),&compiled);let semantics=analyze_program(&program,None)?;
    let closure=paths.into_iter().map(|i|json!({"path":units[i].path,"sourceSha256":units[i].sha})).collect::<Vec<_>>();
    let snapshot_id=digest("control.engineering.java-repository-snapshot",&json!({"repositoryId":repo,"revision":revision,"sourceUnits":manifest,"entry":entry}))?;
    let closure_id=digest("control.engineering.java-repository-closure",&json!({"repositoryId":repo,"revision":revision,"closure":closure,"entry":entry,"symbols":reached}))?;
    let program_digest=digest("control.engineering.source",&program)?;
    Ok(json!({"schema":"asterion.control.repository-semantics/1","state":"linked","repositoryId":repo,"revision":revision,"entry":entry,
        "snapshotDigest":snapshot_id,"closureDigest":closure_id,"programDigest":program_digest,"sourceUnits":manifest,"sourceClosure":closure,"resolvedSymbols":reached,
        "program":program,"semantics":semantics,"originalEntryBinding":{"sourcePath":path,"sourceSha256":u.sha,"entry":name,"type":owner,"parameters":parameters,"returnType":sig.result.name(),"returnProjection":{"shape":match sig.result{Ty::String=>json!({"kind":"string"}),Ty::Bool=>json!({"kind":"boolean"}),Ty::Int=>json!({"kind":"integer","minimum":i32::MIN,"maximum":i32::MAX})}},"signature":{"type":owner,"symbol":name,"parameters":parameters,"returnType":sig.result.name()},"sourceTokenSites":root_sites,"bodyStartByte":t[sig.body].byte,"bodyEndByte":t[sig.end].end},
        "parserAuthority":"native exact original Java lexical source; typed pure string, boolean and exact JVM int expressions, lexical static calls, immutable locals and conditional returns",
        "ambientModuleCodeExecuted":false,"publicationAuthorized":false,"generalRepositoryComprehension":false,"runtimeEquivalenceEstablished":false}))
}
pub(crate) fn validate_input(binding:&Value,input:&Value)->Result<Value,String>{
    let projection=crate::cognition::engineering::source_projection::java(binding)?;
    if !crate::cognition::engineering::source_projection::matches(&projection,input)?{return Err("E_TYPE: exact named non-null original Java String, primitive boolean and signed int inputs required".into());}
    Ok(json!({"validated":true,"parameters":binding["parameters"],"scope":"exact non-null Java String, primitive boolean and signed int values","inputProjection":projection}))
}

#[derive(Clone)]struct Rendered{ty:Ty,text:String}
impl Rendered{fn expect(self,ty:Ty)->Result<String,String>{if self.ty==ty{Ok(self.text)}else{Err("E_SCOPE: reconstructed Java value type differs from source projection".into())}}}
fn quote_java(s:&str)->String{
    let mut out=String::from("\"");for c in s.chars(){match c{'"'=>out.push_str("\\\""),'\\'=>out.push_str("\\134"),'\n'=>out.push_str("\\n"),'\r'=>out.push_str("\\r"),'\t'=>out.push_str("\\t"),'\x08'=>out.push_str("\\b"),'\x0c'=>out.push_str("\\f"),v if (v as u32)<32||v=='\x7f'=>out.push_str(&format!("\\{:03o}",v as u32)),v=>out.push(v)}}out.push('"');out
}
struct Emitter<'a>{program:&'a Value,original:&'a Value,inputs:BTreeMap<String,Rendered>,stack:BTreeSet<String>,serial:u64,prefix:String,target:&'a Value}
impl<'a> Emitter<'a>{
    fn slot(&mut self)->Result<String,String>{self.serial=self.serial.checked_add(1).ok_or("E_RESOURCE: native Java emission binding identity")?;Ok(format!("{}{}",self.prefix,self.serial))}
    fn expr(&mut self,node:&Value,env:&BTreeMap<String,Rendered>,depth:usize)->Result<Rendered,String>{
        if depth>256{return Err("E_RESOURCE: Java source reconstruction stack admission".into());}
        if let Some(inner)=wrapped(node){
            let operator=match inner["operator"].as_str(){Some("add")=>"+",Some("sub")=>"-",Some("mul")=>"*",Some("div")=>"/",_=>return Err(UNSUPPORTED.into())};
            let args=inner["args"].as_array().filter(|v|v.len()==2).ok_or(UNSUPPORTED)?;
            let a=self.expr(&args[0],env,depth+1)?.expect(Ty::Int)?;let b=self.expr(&args[1],env,depth+1)?.expect(Ty::Int)?;
            return Ok(Rendered{ty:Ty::Int,text:format!("({a} {operator} {b})")});
        }
        if let Some((a,b))=remainder_parts(node){
            return Ok(Rendered{ty:Ty::Int,text:format!("({} % {})",self.expr(a,env,depth+1)?.expect(Ty::Int)?,self.expr(b,env,depth+1)?.expect(Ty::Int)?)});
        }
        let code=match node["op"].as_str().ok_or(UNSUPPORTED)?{
            "input"=>{let path=node["path"].as_str().ok_or(UNSUPPORTED)?;return self.inputs.get(path).cloned().ok_or("E_SCOPE: reconstructed Java input is not a named original parameter".into());},
            "var"=>return env.get(node["name"].as_str().ok_or(UNSUPPORTED)?).cloned().ok_or("E_SCOPE: unbound native Java reconstruction value".into()),
            "const"=>if let Some(s)=node["value"].as_str(){Rendered{ty:Ty::String,text:quote_java(s)}}else if let Some(b)=node["value"].as_bool(){Rendered{ty:Ty::Bool,text:b.to_string()}}else if let Some(i)=node["value"].as_i64().and_then(|i|i32::try_from(i).ok()){Rendered{ty:Ty::Int,text:i.to_string()}}else{return Err(UNSUPPORTED.into());},
            "concat"=>{let args=node["args"].as_array().filter(|v|!v.is_empty()).ok_or(UNSUPPORTED)?;let mut parts=vec![];for a in args{parts.push(self.expr(a,env,depth+1)?.expect(Ty::String)?);}Rendered{ty:Ty::String,text:format!("({})",parts.join(" + "))}},
            "compare"=>{let args=node["args"].as_array().filter(|v|v.len()==2).ok_or(UNSUPPORTED)?;let a=self.expr(&args[0],env,depth+1)?;let ty=a.ty;let b=self.expr(&args[1],env,depth+1)?.expect(ty)?;
                let op=match node["operator"].as_str(){Some("eq")=>"==",Some("ne")=>"!=",Some("lt")if ty==Ty::Int=>"<",Some("le")if ty==Ty::Int=>"<=",Some("gt")if ty==Ty::Int=>">",Some("ge")if ty==Ty::Int=>">=",_=>return Err(UNSUPPORTED.into())};
                let text=if ty==Ty::String{format!("{}({}).equals({})",if op=="=="{""}else{"!"},a.text,b)}else{format!("({} {} {})",a.text,op,b)};
                Rendered{ty:Ty::Bool,text}},
            "and"|"or"=>{let is_and=node["op"]=="and";let args=node["items"].as_array().ok_or(UNSUPPORTED)?;let mut parts=vec![];for a in args{parts.push(self.expr(a,env,depth+1)?.expect(Ty::Bool)?);}Rendered{ty:Ty::Bool,text:if parts.is_empty(){is_and.to_string()}else{format!("({})",parts.join(if is_and{" && "}else{" || "}))}}},
            "not"=>Rendered{ty:Ty::Bool,text:format!("!({})",self.expr(&node["value"],env,depth+1)?.expect(Ty::Bool)?)},
            "if"=>{let guard=self.expr(&node["condition"],env,depth+1)?.expect(Ty::Bool)?;let yes=self.expr(&node["then"],env,depth+1)?;let ty=yes.ty;let no=self.expr(&node["else"],env,depth+1)?.expect(ty)?;Rendered{ty,text:format!("({guard} ? {} : {no})",yes.text)}},
            "call"=>{
                let name=nonempty(node,"name")?;let args=node["args"].as_array().ok_or(UNSUPPORTED)?;let mut values=vec![];for a in args{values.push(self.expr(a,env,depth+1)?);}
                if let Some(helper)=self.source_helper(&name,&values)?{return Ok(helper);}
                let function=self.program["functions"].get(&name).cloned().ok_or("E_SCOPE: absent reconstructed owned callable")?;
                let params=function["parameters"].as_array().filter(|p|p.len()==values.len()).ok_or(UNSUPPORTED)?;
                if !self.stack.insert(name.clone()){return Err("E_UNSUPPORTED: recursive Java candidate source reconstruction".into());}
                let local=params.iter().zip(values).map(|(p,v)|Ok((p.as_str().ok_or(UNSUPPORTED)?.to_owned(),v))).collect::<Result<BTreeMap<_,_>,String>>()?;
                let value=self.expr(&function["body"],&local,depth+1);self.stack.remove(&name);value?
            },
            _=>return Err(UNSUPPORTED.into())};Ok(code)
    }
    fn source_helper(&self,name:&str,values:&[Rendered])->Result<Option<Rendered>,String>{
        if self.original["program"]["functions"].get(name)!=self.program["functions"].get(name){return Ok(None);}
        let Some(m)=self.original["resolvedSymbols"].as_array().into_iter().flatten().find(|r|r["qualifiedSymbol"]==name)else{return Ok(None)};
        let is_target=m["path"]==self.target["path"]&&m["type"]==self.target["type"]&&m["symbol"]==self.target["symbol"]&&m["parameterTypes"]==self.target["parameterTypes"];
        if is_target{return Ok(None);}
        let types=m["parameterTypes"].as_array().filter(|v|v.len()==values.len()).ok_or(UNSUPPORTED)?;
        if !values.iter().zip(types).all(|(value,ty)|ty.as_str()==Some(value.ty.name())){return Err("E_SCOPE: original Java helper projection changed".into());}
        let ty=m["returnType"].as_str().and_then(Ty::parse).ok_or(UNSUPPORTED)?;
        Ok(Some(Rendered{ty,text:format!("{}.{}({})",nonempty(m,"type")?,nonempty(m,"symbol")?,values.iter().map(|v|v.text.as_str()).collect::<Vec<_>>().join(", "))}))
    }
    fn body(&mut self,node:&Value,mut env:BTreeMap<String,Rendered>,result:Ty,indent:&str,out:&mut String,depth:usize)->Result<(),String>{
        if depth>256{return Err("E_RESOURCE: Java source reconstruction stack admission".into());}
        match node["op"].as_str(){
            Some("let") if wrapped(node).is_none()&&remainder_parts(node).is_none()=>{let rows=node["bindings"].as_array().ok_or(UNSUPPORTED)?;
                // WP09 let bindings are evaluated in declaration order. The
                // fresh Java names preserve earlier values and lexical scope.
                for row in rows{let name=nonempty(row,"name")?;let value=self.expr(&row["value"],&env,depth+1)?;let slot=self.slot()?;
                    out.push_str(&format!("{indent}final {} {slot} = {};\n",value.ty.name(),value.text));env.insert(name,Rendered{ty:value.ty,text:slot});}
                self.body(&node["body"],env,result,indent,out,depth+1)},
            Some("if")=>{let guard=self.expr(&node["condition"],&env,depth+1)?.expect(Ty::Bool)?;out.push_str(&format!("{indent}if ({guard}) {{\n"));let nested=format!("{indent}    ");
                self.body(&node["then"],env.clone(),result,&nested,out,depth+1)?;out.push_str(&format!("{indent}}} else {{\n"));self.body(&node["else"],env,result,&nested,out,depth+1)?;out.push_str(&format!("{indent}}}\n"));Ok(())},
            Some("call")=>{let name=nonempty(node,"name")?;let args=node["args"].as_array().ok_or(UNSUPPORTED)?;let mut values=vec![];for a in args{values.push(self.expr(a,&env,depth+1)?);}
                if let Some(helper)=self.source_helper(&name,&values)?{out.push_str(&format!("{indent}return {};\n",helper.expect(result)?));return Ok(());}
                let function=self.program["functions"].get(&name).cloned().ok_or("E_SCOPE: absent reconstructed owned callable")?;let params=function["parameters"].as_array().filter(|p|p.len()==values.len()).ok_or(UNSUPPORTED)?;
                if !self.stack.insert(name.clone()){return Err("E_UNSUPPORTED: recursive Java candidate source reconstruction".into());}
                let mut local=BTreeMap::new();for(p,value)in params.iter().zip(values){let slot=self.slot()?;out.push_str(&format!("{indent}final {} {slot} = {};\n",value.ty.name(),value.text));local.insert(p.as_str().ok_or(UNSUPPORTED)?.to_owned(),Rendered{ty:value.ty,text:slot});}
                let emitted=self.body(&function["body"],local,result,indent,out,depth+1);self.stack.remove(&name);emitted},
            _=>{let expr=self.expr(node,&env,depth+1)?.expect(result)?;out.push_str(&format!("{indent}return {expr};\n"));Ok(())}
        }
    }
}
/// A semantic infix replacement can change the lowered representation's
/// field layout without changing the exact original operands. Preserve the
/// witnessed operator token rather than reconstructing the whole declaration.
fn binary_infix(node:&Value)->Option<(&'static str,&Vec<Value>)>{
 match node["op"].as_str()?{
  "and"|"or"=>Some((connective_token(&node["op"])?,node["items"].as_array().filter(|v|v.len()==2)?)),
  "compare"=>Some((comparison_token(&node["operator"])?,node["args"].as_array().filter(|v|v.len()==2)?)),
  _=>None
 }
}
fn scalar_differences(before:&Value,after:&Value,path:&str,out:&mut Vec<(String,Value,Value)>)->bool{
 if before==after{return true;}
 if before["op"]!=after["op"]{if let Some(((a,left),(b,right)))=binary_infix(before).zip(binary_infix(after)){if a!=b&&left==right{out.push((format!("{path}/infix-token"),json!(a),json!(b)));return true;}}}
 match(before,after){
  (Value::Object(a),Value::Object(b))if a.len()==b.len()&&a.keys().eq(b.keys())=>a.iter().all(|(k,v)|scalar_differences(v,&b[k],&format!("{path}/{}",k.replace('~',"~0").replace('/',"~1")),out)),
  (Value::Array(a),Value::Array(b))if a.len()==b.len()=>a.iter().zip(b).enumerate().all(|(i,(a,b))|scalar_differences(a,b,&format!("{path}/{i}"),out)),
  (a,b)if !a.is_array()&&!a.is_object()&&!b.is_array()&&!b.is_object()=>{out.push((path.to_owned(),a.clone(),b.clone()));true},
  _=>false
 }
}
fn comparison_token(v:&Value)->Option<&'static str>{match v.as_str()?{"eq"=>Some("=="),"ne"=>Some("!="),"lt"=>Some("<"),"le"=>Some("<="),"gt"=>Some(">"),"ge"=>Some(">="),_=>None}}
fn connective_token(v:&Value)->Option<&'static str>{match v.as_str()?{"and"=>Some("&&"),"or"=>Some("||"),_=>None}}
fn boolean_token(v:&Value)->Option<&'static str>{Some(if v.as_bool()?{"true"}else{"false"})}
/// Invert exact lowered semantic scalar edits back to original source token
/// sites. The caller must independently relink and check identical intended
/// program digest; a changed parse or absent span falls back to full emission.
pub(crate) fn emit_minimal(binding:&Value,source:&str,program:&Value,original:&Value)->Result<Option<Value>,String>{
 let sha=asterion_store::persistence::hash(source.as_bytes());if binding["sourceSha256"]!=sha{return Err("E_REVISION: original Java source changed before token reconstruction".into());}
 let Some(sites)=binding["sourceTokenSites"].as_object()else{return Ok(None);};
 let mut differences=vec![];if !scalar_differences(&original["program"],program,"",&mut differences)||differences.is_empty(){return Ok(None);}
 let Some(root)=original["program"]["body"]["name"].as_str()else{return Ok(None);};
 let Some(parameters)=original["program"]["functions"][root]["parameters"].as_array()else{return Ok(None);};
 let Some(declared)=binding["parameters"].as_array().filter(|v|v.len()==parameters.len())else{return Ok(None);};
 let mut parameter_names=BTreeMap::new();
 for (internal,source)in parameters.iter().zip(declared){
  let Some((id,(name,ty)))=internal.as_str().zip(source["name"].as_str().zip(source["type"].as_str()))else{return Ok(None);};
  parameter_names.insert(id,(name,ty));
 }
 let start=binding["bodyStartByte"].as_u64().unwrap_or(u64::MAX)as usize;let end=binding["bodyEndByte"].as_u64().unwrap_or(0)as usize;
 let mut patches=vec![];
 for (path,before,after) in differences{
  let Some((node,field))=path.rsplit_once('/')else{return Ok(None);};
  let Some(site)=sites.get(node)else{return Ok(None);};
  let tokens=match (site["kind"].as_str(),field){
   (Some("comparison-operator"|"boolean-connective"),"infix-token")=>before.as_str().zip(after.as_str()),
   (Some("comparison-operator"),"operator")=>comparison_token(&before).zip(comparison_token(&after)),
   (Some("boolean-connective"),"op")=>connective_token(&before).zip(connective_token(&after)),
   (Some("boolean-literal"),"value")=>boolean_token(&before).zip(boolean_token(&after)),
   (Some("lexical-reference"),"name")=>before.as_str().and_then(|b|parameter_names.get(b)).zip(after.as_str().and_then(|a|parameter_names.get(a))).filter(|((_,b),(_,a))|b==a).map(|((b,_),(a,_))|(*b,*a)),
   _=>None
  };
  let Some((before_token,after_token))=tokens else{return Ok(None);};
  let a=site["startByte"].as_u64().unwrap_or(u64::MAX)as usize;let b=site["endByte"].as_u64().unwrap_or(0)as usize;
  if a<start||b>end||a>=b||source.get(a..b)!=Some(before_token){return Ok(None);}
  patches.push((a,b,before_token.to_owned(),after_token.to_owned(),path));
 }
 patches.sort_by_key(|r|r.0);
 // A lowering may duplicate a source expression; conflicting or overlapping
 // sites are not sufficient evidence for an unambiguous textual patch.
 if patches.windows(2).any(|p|p[0].1>p[1].0){return Ok(None);}
 let first=patches.first().unwrap().0;let last=patches.last().unwrap().1;
 let mut segment=source[first..last].to_owned();for (a,b,_,after,_) in patches.iter().rev(){segment.replace_range(a-first..b-first,after);}
 let replacement=format!("{}{}{}",&source[..first],segment,&source[last..]);
 let token_patches=patches.iter().map(|(a,b,before,after,path)|json!({"startByte":a,"endByte":b,"before":before,"after":after,"semanticFieldPath":path})).collect::<Vec<_>>();
 Ok(Some(json!({"state":"source-proposed","language":"java","sourcePath":binding["sourcePath"],"entry":binding["entry"],"beforeSha256":sha,
  "afterSha256":asterion_store::persistence::hash(replacement.as_bytes()),"replacementSource":replacement,"patch":{"startByte":first,"endByte":last,"before":&source[first..last],"after":segment},"sourceTokenPatches":token_patches,"minimalSourceTokenEdits":true,
  "nativeAuthoredSource":true,"helperInsertion":null,"programDigest":digest("control.engineering.source",program)?,"retainedSignature":binding["signature"],"importsAdded":false,"written":false,"publicationAuthorized":false,
  "verificationRequired":["exact intended program digest after source relinking","independent behavioral replay","original downstream source retention"],"generalJavaEngineeringQualified":false})))
}
pub(crate) fn emit(binding:&Value,source:&str,program:&Value,original:&Value,entry:&Value)->Result<Value,String>{
    let sha=asterion_store::persistence::hash(source.as_bytes());if binding["sourceSha256"]!=sha{return Err("E_REVISION: original Java source changed before reconstruction".into());}
    let start=binding["bodyStartByte"].as_u64().ok_or("E_SOURCE: exact Java body start")? as usize;let end=binding["bodyEndByte"].as_u64().ok_or("E_SOURCE: exact Java body end")? as usize;
    if start>=end||end>source.len()||!source.is_char_boundary(start)||!source.is_char_boundary(end)||!source[start..end].starts_with('{')||!source[start..end].ends_with('}') {return Err("E_REVISION: exact Java original body extent".into());}
    let parameters=binding["parameters"].as_array().ok_or(UNSUPPORTED)?;let mut inputs=BTreeMap::new();let mut max=0;
    for p in parameters{let name=nonempty(p,"name")?;max=max.max(name.len());let ty=p["type"].as_str().and_then(Ty::parse).ok_or(UNSUPPORTED)?;inputs.insert(format!("/{name}"),Rendered{ty,text:name});}
    let result=binding["returnType"].as_str().and_then(Ty::parse).ok_or(UNSUPPORTED)?;
    let line=source[..start].rfind('\n').map_or(0,|i|i+1);let indent=source[line..start].chars().take_while(|c|matches!(c,' '| '\t')).collect::<String>();
    let mut body=String::from("{\n");let mut emitter=Emitter{program,original,inputs,stack:BTreeSet::new(),serial:0,prefix:format!("{}asterionValue", "a".repeat(max+1)),target:entry};
    emitter.body(&program["body"],BTreeMap::new(),result,&format!("{indent}    "),&mut body,0)?;body.push_str(&indent);body.push('}');
    let replacement=format!("{}{}{}",&source[..start],body,&source[end..]);
    Ok(json!({"state":"source-proposed","language":"java","sourcePath":binding["sourcePath"],"entry":binding["entry"],"beforeSha256":sha,
        "afterSha256":asterion_store::persistence::hash(replacement.as_bytes()),"replacementSource":replacement,"patch":{"startByte":start,"endByte":end,"before":&source[start..end],"after":body},
        "nativeAuthoredSource":true,"helperInsertion":null,"programDigest":digest("control.engineering.source",program)?,"retainedSignature":binding["signature"],"importsAdded":false,
        "written":false,"publicationAuthorized":false,"verificationRequired":["relink exact revised source with the original Java pure value frontend","independent behavioral replay","original downstream source retention"],"generalJavaEngineeringQualified":false}))
}
fn contract_literal(t:&[Token],source:&str,locals:&BTreeMap<String,Value>)->Option<Value>{
    if t.is_empty(){return None;}
    if t.windows(2).all(|p|p[0].end==p[1].byte){
        let raw=source.get(t.first()?.byte..t.last()?.end)?;
        let unsigned=raw.strip_prefix('-').or_else(||raw.strip_prefix('+')).unwrap_or(raw);
        if !unsigned.is_empty()&&unsigned.bytes().all(|b|b.is_ascii_digit())&&(unsigned.len()==1||!unsigned.starts_with('0')){
            return raw.parse::<i32>().ok().map(|n|json!(n));
        }
    }
    if t.len()!=1{return None;}let token=&t[0];match token.word.as_str(){"true"=>Some(json!(true)),"false"=>Some(json!(false)),"<literal>"=>string_literal(source.get(token.byte..token.end)?).ok().map(|v|json!(v)),name=>locals.get(name).cloned()}
}
fn contract_call(t:&[Token],p:&BTreeMap<usize,usize>,start:usize,end:usize)->Option<(String,Vec<(usize,usize)>)>{
    let open=(start..end).find(|&i|t[i].word=="(")?;let close=*p.get(&open)?;if close+1!=end{return None;}
    let name=super::java_path(&t[start..open],false)?;let mut args=vec![];let mut at=open+1;let mut first=at;
    while at<close{match t[at].word.as_str(){"("|"["|"{"=>{at=p.get(&at)?.checked_add(1)?;},","=>{if at==first{return None;}args.push((first,at));at+=1;first=at;},_=>at+=1}}
    if first<close{args.push((first,close));}else if !args.is_empty(){return None;}Some((name,args))
}
fn explicit_type(ns:&Value,qualified:&str,expected:&str,package:&str)->bool{
    if qualified==expected{return true;}
    let first=qualified.split('.').next().unwrap_or("");
    if ns["types"].as_array().into_iter().flatten().any(|row|row["simpleName"]==first&&row["name"].as_str().is_some_and(|name|name!=expected&&!expected.starts_with(&format!("{name}.")))){return false;}
    let mut admitted=BTreeSet::<String>::new();let same=if package.is_empty(){qualified.to_owned()}else{format!("{package}.{qualified}")};
    if same==expected{admitted.insert(same);}
    for i in ns["imports"].as_array().into_iter().flatten().filter(|i|i["static"]==false){if let Some(target)=i["target"].as_str(){
        // An on-demand type import can be shadowed by classes outside the
        // retained input. Source contracts require a direct explicit route.
        if !target.ends_with(".*")&&target.rsplit('.').next()==Some(qualified){admitted.insert(target.into());}
    }}admitted.len()==1&&admitted.contains(expected)
}
fn explicit_static(ns:&Value,name:&str,owner:&str)->bool{
    let imports=ns["imports"].as_array().into_iter().flatten().filter(|i|i["static"]==true&&i["member"].as_str().is_some_and(|v|v==name||v=="*")).collect::<Vec<_>>();
    imports.len()==1&&imports[0]["declaringType"]==owner
}
fn contract_route(ns:&Value,call:&str,owner:&str,name:&str,locals:&BTreeMap<String,Value>,shadow:&BTreeSet<String>,methods:&BTreeSet<String>)->bool{
    let first=call.split('.').next().unwrap_or("");if locals.contains_key(first)||shadow.contains(first){return false;}
    let package=ns["package"].as_str().unwrap_or("");
    if let Some((q,n))=call.rsplit_once('.') {n==name&&explicit_type(ns,q,owner,package)}else{call==name&&!methods.contains(name)&&explicit_static(ns,name,owner)}
}
fn junit_method(ns:&Value,t:&[Token],s:&Symbol)->bool{
    let mut start=s.index;while start>0&&!matches!(t[start-1].word.as_str(),"{"|"}"|";"){start-=1;}
    for i in start..s.index{if t[i].word!="@"{continue;}let mut j=i+1;if !t.get(j).is_some_and(|tok|tok.identifier){continue;}
        j+=1;while j+1<s.index&&t[j].word=="."&&t[j+1].identifier{j+=2;}
        if t.get(j).is_some_and(|v|v.word=="("){continue;}
        let Some(name)=super::java_path(&t[i+1..j],false)else{continue;};let pkg=ns["package"].as_str().unwrap_or("");
        if ["org.junit.Test","org.junit.jupiter.api.Test"].iter().any(|owner|explicit_type(ns,&name,owner,pkg)){return true;}
    }false
}
/// Exact source-authored JUnit assertions for the already linked Java value
/// signature. They remain attributed requirements, never an executed pass.
pub(crate) fn contracts(source:&str,path:&str,entry:&Value,binding:&Value,memory:u64,cancel:&AtomicBool)->Result<Vec<Value>,String>{
    if (source.len()as u64).saturating_mul(96)>memory{return Err("E_RESOURCE: native Java contract syntax memory admission".into());}
    let t=tokens(source,"java",cancel)?;let p=pairs(&t)?;let starts=std::iter::once(0).chain(source.match_indices('\n').map(|(i,_)|i+1)).collect::<Vec<_>>();let ss=symbols(&t,&p,"java",path,&starts);
    let(ns,_,owners)=java_namespace(source,&t,&ss,path);if ns["state"]!="lexical"{return Ok(vec![]);}
    let names=ss.iter().filter(|m|m.kind=="function").map(|m|m.name.clone()).collect::<BTreeSet<_>>();
    let Some(params)=binding["parameters"].as_array()else{return Err("E_SCOPE: original Java value binding".into());};
    let target_owner=nonempty(entry,"type")?;let target_name=nonempty(entry,"symbol")?;let sha=asterion_store::persistence::hash(source.as_bytes());let mut result=vec![];
    for f in ss.iter().filter(|s|s.kind=="function"){
        if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: native Java contract scan".into());}
        if !junit_method(&ns,&t,f)||f.index<1||t[f.index-1].word!="void"||p.get(&(f.index+1))!=Some(&(f.index+2)){continue;}
        let Some(body)=f.body else{continue};let Some(owner)=owners.get(&f.id)else{continue;};
        let Some(class)=ns["types"].as_array().into_iter().flatten().find(|row|row["name"]==*owner).and_then(|row|ss.iter().find(|s|row["symbol"]==s.id))else{continue;};
        let Some(class_body)=class.body else{continue};if t[class.start..class_body].iter().any(|tok|matches!(tok.word.as_str(),"extends"|"implements")){continue;}
        // Static routes cannot be taken from an object/field with the same
        // spelling. Conservatively exclude declared class/lexical members.
        let mut shadow=BTreeSet::new();for i in class_body+1..class.end{
            if ss.iter().any(|s|s.kind=="function"&&s.start<=i&&i<=s.end){continue;}
            if t[i].identifier&&t.get(i+1).is_some_and(|n|matches!(n.word.as_str(),"="|";"|","|"[")){shadow.insert(t[i].word.clone());}
        }
        let mut locals=BTreeMap::new();let mut staged=vec![];let mut i=body+1;let mut admitted=true;
        while i<f.end{
            if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: original Java test method scan".into());}
            let start=i;let mut end=i;while end<f.end&&t[end].word!=";"{if matches!(t[end].word.as_str(),"("|"["|"{"){let Some(close)=p.get(&end)else{admitted=false;break;};end=*close+1;}else{end+=1;}}
            if !admitted||end>=f.end{admitted=false;break;}i=end+1;
            let mut first=start;if t[first].word=="final"{first+=1;}
            if let Some(ty)=Ty::parse(&t[first].word){
                if first+3>=end||!t[first+1].identifier||t[first+2].word!="="{admitted=false;break;}
                let Some(v)=contract_literal(&t[first+3..end],source,&locals)else{admitted=false;break;};
                if ty==Ty::String&&!v.is_string()||ty==Ty::Bool&&!v.is_boolean()||ty==Ty::Int&&v.as_i64().and_then(|n|i32::try_from(n).ok()).is_none()||locals.insert(t[first+1].word.clone(),v).is_some(){admitted=false;break;}continue;
            }
            let Some((assertion,args))=contract_call(&t,&p,start,end)else{admitted=false;break;};let assertion_name=assertion.rsplit('.').next().unwrap_or("");
            // A standalone recognized assertion about another source is not
            // a namespace mutation, but never becomes this target's contract.
            if !matches!(assertion_name,"assertEquals"|"assertTrue"|"assertFalse")||!["org.junit.Assert","org.junit.jupiter.api.Assertions"].iter().any(|owner|contract_route(&ns,&assertion,owner,assertion_name,&locals,&shadow,&names)){admitted=false;break;}
            let (actual,expected)=match(assertion_name,args.as_slice()){
                ("assertEquals",[expected,actual])=>{let Some(value)=contract_literal(&t[expected.0..expected.1],source,&locals)else{continue;};(*actual,value)},
                ("assertTrue",[actual])=>(*actual,json!(true)),("assertFalse",[actual])=>(*actual,json!(false)),_=>continue};
            let Some((call,arguments))=contract_call(&t,&p,actual.0,actual.1)else{continue;};
            if !contract_route(&ns,&call,&target_owner,&target_name,&locals,&shadow,&names)||arguments.len()!=params.len(){continue;}
            let Some(values)=arguments.iter().map(|&(a,b)|contract_literal(&t[a..b],source,&locals)).collect::<Option<Vec<_>>>()else{continue;};
            let input=Value::Object(params.iter().zip(values).map(|(p,v)|Ok((nonempty(p,"name")?,v))).collect::<Result<_,String>>()?);
            if validate_input(binding,&input).is_err(){continue;}
            if binding["returnType"]=="String"&&!expected.is_string()||binding["returnType"]=="boolean"&&!expected.is_boolean()||binding["returnType"]=="int"&&expected.as_i64().and_then(|n|i32::try_from(n).ok()).is_none(){continue;}
            let a=t[start].byte;let b=t[end].end;let assertion_sha=asterion_store::persistence::hash(source[a..b].as_bytes());
            let id=digest("control.engineering.original-assertion",&json!({"path":path,"sourceSha256":sha,"startByte":a,"endByte":b,"entry":entry,"input":input,"output":expected}))?;
            staged.push(json!({"id":id,"sourceRoot":format!("sha256:{sha}"),"sourcePath":path,"sourceSha256":sha,"assertionSha256":assertion_sha,
                "startByte":a,"endByte":b,"sourceFunction":f.name,"entry":entry,"input":input,"output":expected,
                "authority":"exact original static Java JUnit expected-value assertion under lexical source route; not an observed pass",
                "runtimeBindingEstablished":false,"observedPass":false,"publicationAuthorized":false}));
        }
        if admitted{result.extend(staged);}
    }Ok(result)
}

#[cfg(test)]mod jvm_integer_tests{
 use super::*;
 #[test]fn original_java_int_import_wraps_and_checks_input_domain(){
  let c=AtomicBool::new(false);
  let snapshot=json!({"repositoryId":"owner/jvm-source","revision":"source","files":[{"path":"MathBox.java","source":"public final class MathBox { public static int mix(int a, int b) { return (a + b) * 3 - a; } }"}]});
  let entry=json!({"language":"java","path":"MathBox.java","type":"MathBox","symbol":"mix","parameterTypes":["int","int"]});
  let linked=import(&json!({"snapshot":snapshot,"entry":entry,"grant":{"memoryBytes":64<<20}}),&c).unwrap();
  for (a,b) in [(i32::MAX,1i32),(i32::MIN,-1i32),(-512,19)]{
   let input=json!({"a":a,"b":b});validate_input(&linked["originalEntryBinding"],&input).unwrap();
   let native=crate::cognition::continuation::run(&linked["program"],&input,&json!({"steps":4096,"memoryBytes":64<<20}),&c).unwrap();
   assert_eq!(native["result"],a.wrapping_add(b).wrapping_mul(3).wrapping_sub(a));
  }
  assert!(validate_input(&linked["originalEntryBinding"],&json!({"a":2147483648i64,"b":0})).is_err());
 }
}

#[cfg(test)]mod source_token_patch_tests{
 use super::*;
 #[test]fn token_provenance_preserves_source_and_relinks_exact_semantic_edit(){
  let c=AtomicBool::new(false);
  let source="public final class Gate { public static boolean allowed(boolean a, boolean b, boolean c) { /* raw || */ return a || b || c; } }";
  let snapshot=json!({"repositoryId":"owner/source-fidelity","revision":"source","files":[{"path":"Gate.java","source":source}]});
  let entry=json!({"language":"java","path":"Gate.java","type":"Gate","symbol":"allowed","parameterTypes":["boolean","boolean","boolean"]});
  let linked=import(&json!({"snapshot":snapshot,"entry":entry,"grant":{"memoryBytes":64<<20}}),&c).unwrap();
  let mut changed=linked["program"].clone();let id=changed["body"]["name"].as_str().unwrap().to_owned();
  changed["functions"][&id]["body"]["op"]=json!("and");changed["functions"][&id]["body"]["items"][0]["op"]=json!("and");
  let proposed=emit_minimal(&linked["originalEntryBinding"],source,&changed,&linked).unwrap().unwrap();
  assert_eq!(proposed["replacementSource"],source.replace("a || b || c","a && b && c"));
  assert_eq!(proposed["sourceTokenPatches"].as_array().unwrap().len(),2);
  assert!(!changed.to_string().contains("$controlSourceToken"));
  let revised=json!({"repositoryId":"owner/source-fidelity","revision":"revised","files":[{"path":"Gate.java","source":proposed["replacementSource"]}]});
  let relink=import(&json!({"snapshot":revised,"entry":entry,"grant":{"memoryBytes":64<<20}}),&c).unwrap();
  assert_eq!(relink["program"],changed);
 }
}
/// Materialize a newly invented owned callable inside an existing original
/// Java class, using the generic value emitter rather than a domain template.
/// The supplied declaration is a native function with actual captured lexical
/// parameters; its type and expression are inferred by existing Java emission.
/// The synthetic registry is only rendering context, never a linkage receipt.
/// The repository engine must independently re-link the actual original bytes
/// and verify every old plus exactly the expected new declaration signature.
pub(crate) fn emit_invented_callable(binding:&Value,source:&str,program:&Value,original:&Value,entry:&Value,declaration:&Value)->Result<Value,String>{
 let native=nonempty(declaration,"nativeName")?;let source_name=nonempty(declaration,"sourceName")?;
 if !source_name.chars().all(|c|c.is_ascii_alphanumeric()||c=='_')||source_name.chars().next().is_none_or(|c|!c.is_ascii_alphabetic()&&c!='_')||source.contains(source_name.as_str()){return Err("E_SCOPE: invented Java callable source identity unavailable".into());}
 let function=program["functions"].get(&native).ok_or("E_SCOPE: invented native callable absent")?;if original["program"]["functions"].get(&native).is_some(){return Err("E_SCOPE: invented Java declaration already exists".into());}
 let rows=declaration["parameters"].as_array().ok_or("E_SCOPE: invented Java lexical captures")?;let names=function["parameters"].as_array().filter(|v|v.len()==rows.len()).ok_or("E_SCOPE: invented callable parameter correspondence")?;
 let mut env=BTreeMap::new();let mut params=vec![];let mut types=vec![];
 for (row,n) in rows.iter().zip(names){let name=nonempty(row,"name")?;if *n!=name||!name.chars().all(|c|c.is_ascii_alphanumeric()||c=='_')||name.chars().next().is_none_or(|c|!c.is_ascii_alphabetic()&&c!='_'){return Err("E_SCOPE: invented Java parameter identity".into());}let ty=row["type"].as_str().and_then(Ty::parse).ok_or("E_UNSUPPORTED: invented Java parameter type")?;if env.insert(name.clone(),Rendered{ty,text:name.clone()}).is_some(){return Err("E_SCOPE: duplicate invented Java parameter".into());}params.push(format!("{} {name}",ty.name()));types.push(ty.name());}
 let empty_inputs=BTreeMap::new();let mut expression_emitter=Emitter{program,original,inputs:empty_inputs,stack:BTreeSet::new(),serial:0,prefix:"asterionLearnedExpression".into(),target:entry};let expression=expression_emitter.expr(&function["body"],&env,0)?;let return_type=expression.ty.name();
 let new_signature=json!({"path":binding["sourcePath"],"type":binding["type"],"symbol":source_name,"parameterTypes":types,"returnType":return_type,"nativeName":native,"visibility":"private static"});
 let mut rendering_registry=original.clone();rendering_registry["program"]["functions"][&native]=function.clone();rendering_registry["resolvedSymbols"].as_array_mut().ok_or("E_SCOPE: original Java callable registry")?.push(json!({"path":binding["sourcePath"],"type":binding["type"],"symbol":source_name,"parameterTypes":types,"returnType":return_type,"qualifiedSymbol":native}));
 let emitted=emit(binding,source,program,&rendering_registry,entry)?;let start=emitted["patch"]["startByte"].as_u64().ok_or("E_SOURCE: emitted original Java body start")? as usize;let end=emitted["patch"]["endByte"].as_u64().ok_or("E_SOURCE: emitted original Java body end")? as usize;let text=emitted["patch"]["after"].as_str().ok_or("E_SOURCE: emitted original Java body")?;
 let inserted=format!("\n    private static {return_type} {source_name}({}) {{\n        return {};\n    }}\n",params.join(", "),expression.text);let replacement=format!("{}{}{}{}",&source[..start],text,inserted,&source[end..]);
 Ok(json!({"state":"source-proposed","schema":"asterion.control.invented-java-source-callable/1","language":"java","sourcePath":binding["sourcePath"],"entry":binding["entry"],"beforeSha256":emitted["beforeSha256"],"afterSha256":asterion_store::persistence::hash(replacement.as_bytes()),"replacementSource":replacement,"patch":{"startByte":start,"endByte":end,"before":&source[start..end],"after":format!("{text}{inserted}")},"helperInsertion":{"originalInsertionByte":end,"newDeclaration":new_signature,"insertedSource":inserted},"retainedSignature":binding["signature"],"nativeAuthoredSource":true,"nativeInventedCallable":true,"renderingRegistryWasSynthetic":true,"written":false,"publicationAuthorized":false,"verificationRequired":["independently link all original and exactly the new source declaration","prove intended native callable structure after actual source relinking","independent behavioral replay"]}))
}
