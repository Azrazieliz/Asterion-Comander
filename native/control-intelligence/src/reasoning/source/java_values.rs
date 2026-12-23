//! Source-pinned Java pure value projection. This is deliberately separate
//! from the older bounded arithmetic lowering: the result uses the same
//! WP09 dataflow, typed source linkage and continuation as Rust and Python.
//! No class initialization, receiver mutation, reflection or Java execution.
use super::{Token,Symbol,tokens,pairs,symbols,java_namespace};
use crate::cognition::engineering::{digest,program,analyze_program,nonempty,required,resident_bytes};
use serde_json::{json,Value};
use std::{collections::{BTreeMap,BTreeSet},sync::atomic::{AtomicBool,Ordering}};
const UNSUPPORTED:&str="E_UNSUPPORTED: outside pure Java string/boolean source projection";
#[derive(Clone,Copy,Debug,PartialEq,Eq,PartialOrd,Ord)]
enum Ty{String,Bool}
impl Ty{fn name(self)->&'static str{match self{Self::String=>"String",Self::Bool=>"boolean"}}fn parse(s:&str)->Option<Self>{match s{"String"=>Some(Self::String),"boolean"=>Some(Self::Bool),_=>None}}}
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
    fn primary(&mut self,env:&BTreeMap<String,Expression>,depth:usize)->Result<Expression,String>{
        self.check(depth)?;
        let mut value=if self.take("!"){Expression::new(Ty::Bool,json!({"op":"not","value":self.primary(env,depth+1)?.expect(Ty::Bool)?}))}
        else if self.take("("){let value=self.expr(env,0,depth+1)?;self.must(")")?;value}
        else if self.take("true"){literal(Ty::Bool,json!(true))}else if self.take("false"){literal(Ty::Bool,json!(false))}
        else if self.peek()=="<literal>"{let token=&self.tokens[self.at];let text=string_literal(&self.unit().source[token.byte..token.end])?;self.at+=1;literal(Ty::String,json!(text))}
        else{
            let first=self.word()?;if let Some(v)=env.get(&first){v.clone()}else{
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
            let (op,precedence)=if self.double("|","|"){("or",1)}else if self.double("&","&"){("and",2)}else if self.double("=","="){("eq",3)}else if self.double("!","="){("ne",3)}else if self.take("+"){("concat",4)}else{break};
            if precedence<min{self.at=save;break;}let right=self.expr(env,precedence+1,depth+1)?;
            left=match op{"concat"=>Expression::new(Ty::String,json!({"op":"concat","args":[left.expect(Ty::String)?,right.expect(Ty::String)?]})),
                "eq"|"ne"=>Expression::new(Ty::Bool,json!({"op":"compare","operator":op,"args":[left.expect(Ty::Bool)?,right.expect(Ty::Bool)?]})),
                _=>Expression::new(Ty::Bool,json!({"op":op,"items":[left.expect(Ty::Bool)?,right.expect(Ty::Bool)?]}))};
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
    let mut pending=BTreeSet::from([root]);let mut compiled=BTreeMap::new();let mut reached=vec![];let mut paths=BTreeSet::new();let mut reached_syntax=BTreeMap::<usize,Vec<Token>>::new();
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
        let body=parser.sequence(env,sig.result,0)?;if parser.at!=sig.end{return Err("E_UNSUPPORTED: unparsed Java method statements".into());}
        compiled.insert(m.id.clone(),json!({"parameters":(0..sig.params.len()).map(|i|format!("arg{i}")).collect::<Vec<_>>(),"body":body}));paths.insert(m.unit);
        reached.push(json!({"path":u.path,"sourceSha256":u.sha,"symbol":m.name,"type":m.owner,"sourceSymbol":m.source_id,"definitionStartByte":m.byte,"parameterTypes":sig.params.iter().map(|(_,t)|t.name()).collect::<Vec<_>>() }));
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
        "program":program,"semantics":semantics,"originalEntryBinding":{"sourcePath":path,"sourceSha256":u.sha,"entry":name,"type":owner,"parameters":parameters,"returnType":sig.result.name(),"bodyStartByte":t[sig.body].byte,"bodyEndByte":t[sig.end].end},
        "parserAuthority":"native exact original Java lexical source; typed pure string and boolean expressions, lexical static calls, immutable locals and conditional returns",
        "ambientModuleCodeExecuted":false,"publicationAuthorized":false,"generalRepositoryComprehension":false,"runtimeEquivalenceEstablished":false}))
}
pub(crate) fn validate_input(binding:&Value,input:&Value)->Result<Value,String>{
    let args=input.as_object().ok_or("E_TYPE: exact Java input object required")?;let params=binding["parameters"].as_array().ok_or("E_SCOPE: Java source parameter profile")?;
    if args.len()!=params.len(){return Err("E_TYPE: exact Java named argument set".into());}
    for p in params{let name=nonempty(p,"name")?;let v=args.get(&name).ok_or("E_TYPE: missing original Java argument")?;
        match p["type"].as_str(){Some("String")if v.is_string()=>{},Some("boolean")if v.is_boolean()=>{},_=>return Err("E_TYPE: Java pure projection requires non-null String or primitive boolean".into())}}
    Ok(json!({"validated":true,"parameters":params,"scope":"exact non-null Java String and primitive boolean values"}))
}
