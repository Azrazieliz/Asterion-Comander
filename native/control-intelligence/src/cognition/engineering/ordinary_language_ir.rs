//! Shared typed source-level intent IR for ordinary target-language emission.
//! The input is the independently parsed source statement tree generated from
//! original requirements, not a native-program wrapper or a domain engine.
//! Every backend emits ordinary declarations/variables/control statements.
use super::{nonempty,python_syntax,source_port_inventory,foreign_source_project_revision as revision};
use serde_json::{json,Value};use std::collections::{BTreeMap,BTreeSet};
#[derive(Clone,Debug,PartialEq,Eq)]enum T{Int,Int32,Float,Bool,Text,Unit,List(Box<T>),Map(Box<T>),Unknown}
#[derive(Clone,Copy,PartialEq,Eq,PartialOrd,Ord)]enum L{Rust,Java,Kotlin,C,Cpp,Ts,Js}
impl L{
 fn get(s:&str)->Option<Self>{Some(match s{"rust"|"rs"=>Self::Rust,"java"=>Self::Java,"kotlin"|"kt"=>Self::Kotlin,"c"=>Self::C,"cpp"|"c++"|"cxx"=>Self::Cpp,"typescript"|"ts"=>Self::Ts,"javascript"|"js"=>Self::Js,_=>return None})}
 fn name(self)->&'static str{match self{Self::Rust=>"rust",Self::Java=>"java",Self::Kotlin=>"kotlin",Self::C=>"c",Self::Cpp=>"cpp",Self::Ts=>"typescript",Self::Js=>"javascript"}}
 fn dynamic(self)->bool{matches!(self,Self::Ts|Self::Js)}
 fn semi(self)->&'static str{if self==Self::Kotlin{""}else{";"}}
 fn extension(self)->&'static str{match self{Self::Rust=>"rs",Self::Java=>"java",Self::Kotlin=>"kt",Self::C=>"c",Self::Cpp=>"cpp",Self::Ts=>"ts",Self::Js=>"js"}}
}
fn kind(v:&Value)->&str{v["_type"].as_str().unwrap_or("")}
fn annotation(v:&Value)->Result<T,String>{
 if kind(v)=="Name"{return Ok(match v["id"].as_str().unwrap_or(""){"int"=>T::Int,"int32"=>T::Int32,"float"=>T::Float,"bool"=>T::Bool,"str"=>T::Text,"list"=>T::List(Box::new(T::Unknown)),"dict"=>T::Map(Box::new(T::Unknown)),"object"=>T::Unknown,_=>return Err("E_TYPE: unknown original language annotation".into())});}
 if kind(v)=="Constant"&&v["value"].is_null(){return Ok(T::Unit);}
 if kind(v)=="Subscript"&&kind(&v["value"])=="Name"{return match v["value"]["id"].as_str(){Some("list")=>Ok(T::List(Box::new(annotation(&v["slice"])?))),Some("dict")=>{let a=v["slice"]["elts"].as_array().filter(|x|x.len()==2).ok_or("E_TYPE: original typed map annotation")?;if annotation(&a[0])?!=T::Text{return Err("E_TYPE: original map keys must be strings".into());}Ok(T::Map(Box::new(annotation(&a[1])?)))},_=>Err("E_TYPE: original composite source annotation".into())};}
 Err("E_TYPE: original typed ordinary source declaration required".into())
}
fn type_name(l:L,t:&T,boxed:bool)->Result<String,String>{
 let out=match (l,t){
 (L::Rust,T::Int)=>"i64".into(),(L::Rust,T::Int32)=>"i32".into(),(L::Rust,T::Float)=>"f64".into(),(L::Rust,T::Bool)=>"bool".into(),(L::Rust,T::Text)=>"String".into(),(L::Rust,T::Unit)=>"()".into(),
 (L::Java,T::Int32)=>(if boxed{"Integer"}else{"int"}).into(),(L::Java,T::Int)=>(if boxed{"Long"}else{"long"}).into(),(L::Java,T::Float)=>(if boxed{"Double"}else{"double"}).into(),(L::Java,T::Bool)=>(if boxed{"Boolean"}else{"boolean"}).into(),(L::Java,T::Text)=>"String".into(),(L::Java,T::Unit)=>"void".into(),
 (L::Kotlin,T::Int)=>"Long".into(),(L::Kotlin,T::Int32)=>"Int".into(),(L::Kotlin,T::Float)=>"Double".into(),(L::Kotlin,T::Bool)=>"Boolean".into(),(L::Kotlin,T::Text)=>"String".into(),(L::Kotlin,T::Unit)=>"Unit".into(),
 (L::C|L::Cpp,T::Int)=>"int64_t".into(),(L::C|L::Cpp,T::Int32)=>"int32_t".into(),(L::C|L::Cpp,T::Float)=>"double".into(),(L::C|L::Cpp,T::Bool)=>"bool".into(),(L::C,T::Text)=>"const char *".into(),(L::Cpp,T::Text)=>"std::string".into(),(L::C|L::Cpp,T::Unit)=>"void".into(),
 (L::Ts|L::Js,T::Int)=>"bigint".into(),(L::Ts|L::Js,T::Int32|T::Float)=>"number".into(),(L::Ts|L::Js,T::Bool)=>"boolean".into(),(L::Ts|L::Js,T::Text)=>"string".into(),(L::Ts|L::Js,T::Unit)=>"void".into(),(L::Ts|L::Js,T::Unknown)=>"unknown".into(),
 (l,T::List(x))if l!=L::C=>{let x=type_name(l,x,true)?;match l{L::Rust=>format!("Vec<{x}>"),L::Java=>format!("java.util.List<{x}>"),L::Kotlin=>format!("MutableList<{x}>"),L::Cpp=>format!("std::vector<{x}>"),L::Ts|L::Js=>format!("Array<{x}>"),_=>unreachable!()}},
 (l,T::Map(x))if l!=L::C=>{let x=type_name(l,x,true)?;match l{L::Rust=>format!("std::collections::BTreeMap<String, {x}>"),L::Java=>format!("java.util.Map<String, {x}>"),L::Kotlin=>format!("MutableMap<String, {x}>"),L::Cpp=>format!("std::map<std::string, {x}>"),L::Ts|L::Js=>format!("Record<string, {x}>"),_=>unreachable!()}},
 _=>return Err(format!("E_UNSUPPORTED: {} direct source type {:?}",l.name(),t))};Ok(out)
}
fn module_id(m:&str)->String{m.replace('.',"_")}
fn class_id(m:&str)->String{let mut out=String::from("Module_");for p in m.split('.') {out.push_str(p);out.push('_');}out}
#[derive(Clone)]struct Sig{module:String,name:String,params:Vec<(String,T)>,out:T,node:Value}
#[derive(Clone)]struct E{src:String,ty:T}
type Env=BTreeMap<String,T>;
struct Emitter<'a>{lang:L,module:&'a str,functions:&'a BTreeMap<(String,String),Sig>,deps:BTreeMap<String,BTreeSet<String>>,depth:usize,existing_target:Option<&'a revision::Target>,existing_targets:Option<&'a BTreeMap<revision::Key,revision::Target>>,attachments:BTreeSet<String>,module_languages:Option<&'a BTreeMap<String,L>>}
fn literal_type(v:&Value)->T{if v.is_boolean(){T::Bool}else if v.as_i64().is_some(){T::Int}else if v.is_number(){T::Float}else if v.is_string(){T::Text}else{T::Unit}}
fn same(a:&T,b:&T)->bool{a==b||matches!((a,b),(T::List(x),T::List(y))|(T::Map(x),T::Map(y)) if **x==T::Unknown||**y==T::Unknown)}
fn require(a:&T,b:&T)->Result<(),String>{if same(a,b){Ok(())}else{Err(format!("E_TYPE: ordinary source type {:?} is not {:?}",a,b))}}
fn literal(l:L,x:&Value)->Result<E,String>{
 let t=literal_type(x);let src=match &t{
 T::Bool=>x.as_bool().unwrap().to_string(),T::Int=>{let n=x.as_i64().unwrap();match l{L::Rust=>format!("{n}i64"),L::Java|L::Kotlin=>format!("{n}L"),L::C|L::Cpp=>format!("{n}LL"),L::Ts|L::Js=>format!("{n}n")}},
 T::Float=>{let n=x.as_f64().filter(|v|v.is_finite()).ok_or("E_TYPE: finite original float")?;format!("{n:?}")},
 T::Text=>{let s=x.as_str().unwrap();let escaped=match l{L::Rust=>format!("{s:?}"),L::Kotlin=>serde_json::to_string(s).map_err(|e|e.to_string())?.replace('$',"\\$"),_=>serde_json::to_string(s).map_err(|e|e.to_string())?};match l{L::Rust=>format!("{escaped}.to_owned()"),L::Cpp=>format!("std::string({escaped})"),_=>escaped}},
 T::Unit=>match l{L::Rust=>"()".into(),L::Ts|L::Js=>"undefined".into(),L::Kotlin=>"Unit".into(),_=>return Err("E_UNSUPPORTED: original null value in static source expression".into())},
 _=>return Err("E_TYPE: original literal".into())};Ok(E{src,ty:t})
}
fn numeric(t:&T)->bool{matches!(t,T::Int|T::Int32|T::Float)}
fn cloned(l:L,e:E)->String{if l==L::Rust&&matches!(e.ty,T::Text|T::List(_)|T::Map(_)){format!("({}).clone()",e.src)}else{e.src}}
impl<'a> Emitter<'a>{
 fn function(&mut self,n:&str)->Result<Sig,String>{
 let key=(self.module.to_owned(),n.to_owned());if let Some(s)=self.functions.get(&key){return Ok(s.clone());}
 let mut matches=self.functions.values().filter(|s|s.name==n).collect::<Vec<_>>();
 if let Some(routes)=self.existing_targets{let mut seen=BTreeSet::new();matches.retain(|s|routes.get(&(s.module.clone(),s.name.clone())).is_some_and(|t|seen.insert((t.path.clone(),t.owner.clone(),t.name.clone(),format!("{:?}",s.params)))));}
 let [s]=matches.as_slice()else{return Err(format!("E_DEPENDENCY: ordinary source call {n} has no unique owned declaration"));};self.deps.entry(s.module.clone()).or_default().insert(s.name.clone());Ok((**s).clone())
 }
 fn call_name(&mut self,s:&Sig)->Result<String,String>{if let Some(current)=self.existing_target{let targets=self.existing_targets.ok_or("E_INTEGRITY: original owned call route inventory")?;let t=targets.get(&(s.module.clone(),s.name.clone())).ok_or("E_SCOPE: original owned call target source identity unresolved")?;let (name,attachment)=revision::call_route(self.lang.name(),current,t)?;if let Some(line)=attachment{self.attachments.insert(line);}return Ok(name);}
 if s.module==self.module{return Ok(s.name.clone());}
 if let Some(languages)=self.module_languages{let owner=*languages.get(&s.module).ok_or("E_SCOPE: original callable target language unresolved")?;if owner!=self.lang{
   boundary(self.lang,owner,s)?;
   return Ok(match (self.lang,owner){(L::Java,L::Kotlin)=>format!("control.generated.{}.ModuleKt.{}",module_id(&s.module),s.name),(L::Kotlin,L::Java)=>format!("control.generated.{}.{}",class_id(&s.module),s.name),_=>s.name.clone()});
 }}
 Ok(match self.lang{L::Rust=>format!("crate::{}::{}",module_id(&s.module),s.name),L::Java=>format!("{}.{}",class_id(&s.module),s.name),L::Kotlin=>format!("control.generated.{}.{}",module_id(&s.module),s.name),_=>s.name.clone()})}
 fn expr(&mut self,x:&Value,env:&Env,expected:Option<&T>)->Result<E,String>{self.depth+=1;if self.depth>128{return Err("E_RESOURCE: ordinary source expression depth".into());}let r=self.inner(x,env,expected);self.depth-=1;r}
 fn inner(&mut self,x:&Value,env:&Env,expected:Option<&T>)->Result<E,String>{let l=self.lang;match kind(x){
 "Constant"=>{let v=literal(l,&x["value"])?;if expected==Some(&T::Int32)&&v.ty==T::Int{let n=x["value"].as_i64().filter(|n|i32::try_from(*n).is_ok()).ok_or("E_TYPE: original signed 32-bit literal out of range")?;let src=match l{L::Rust=>format!("{n}i32"),_=>n.to_string()};Ok(E{src,ty:T::Int32})}else{Ok(v)}},
 "Name"=>{let n=nonempty(x,"id")?;let t=env.get(&n).cloned().ok_or_else(||format!("E_SCOPE: target source local {n} undefined"))?;Ok(E{src:n,ty:t})},
 "List"|"Tuple"=>{let items=x["elts"].as_array().ok_or("E_SOURCE: original list")?;let hint=expected.and_then(|t|if let T::List(v)=t{Some(v.as_ref())}else{None});let mut es=vec![];for v in items{es.push(self.expr(v,env,hint)?);}let ty=hint.cloned().or_else(||es.first().map(|e|e.ty.clone())).ok_or("E_TYPE: original empty list needs declared element type")?;for a in &es{require(&ty,&a.ty)?;}let a=es.into_iter().map(|e|cloned(l,e)).collect::<Vec<_>>().join(",");
 let t=T::List(Box::new(ty.clone()));let src=match l{L::Rust=>format!("vec![{a}]"),L::Java=>if a.is_empty(){format!("new java.util.ArrayList<{}>()",type_name(l,&ty,true)?)}else{format!("new java.util.ArrayList<>(java.util.List.of({a}))")},L::Kotlin=>format!("mutableListOf<{}>({a})",type_name(l,&ty,true)?),L::Cpp=>format!("{}{{{a}}}",type_name(l,&t,false)?),L::Ts|L::Js=>format!("[{a}]"),_=>return Err("E_UNSUPPORTED: C direct source collection".into())};Ok(E{src,ty:t})},
 "Dict"=>{let keys=x["keys"].as_array().ok_or("E_SOURCE: original record keys")?;let vals=x["values"].as_array().ok_or("E_SOURCE: original record values")?;let hint=expected.and_then(|t|if let T::Map(v)=t{Some(v.as_ref())}else{None});let mut pairs=vec![];let mut ty=hint.cloned();for (k,v)in keys.iter().zip(vals){let k=self.expr(k,env,Some(&T::Text))?;require(&T::Text,&k.ty)?;let v=self.expr(v,env,ty.as_ref())?;if let Some(t)=&ty{require(t,&v.ty)?;}else{ty=Some(v.ty.clone());}pairs.push((cloned(l,k),cloned(l,v)));}
 let ty=ty.ok_or("E_TYPE: original empty map needs declared value type")?;let t=T::Map(Box::new(ty.clone()));let p=match l{L::Rust|L::Kotlin=>pairs.iter().map(|(k,v)|if l==L::Rust{format!("({k},{v})")}else{format!("{k} to {v}")}).collect::<Vec<_>>().join(","),L::Java=>pairs.iter().map(|(k,v)|format!("java.util.Map.entry({k},{v})")).collect::<Vec<_>>().join(","),L::Cpp=>pairs.iter().map(|(k,v)|format!("{{{k},{v}}}")).collect::<Vec<_>>().join(","),L::Ts|L::Js=>pairs.iter().map(|(k,v)|format!("[{k}]:{v}")).collect::<Vec<_>>().join(","),_=>return Err("E_UNSUPPORTED: direct C map source".into())};
 let src=match l{L::Rust=>format!("std::collections::BTreeMap::from([{p}])"),L::Java=>format!("new java.util.LinkedHashMap<>(java.util.Map.ofEntries({p}))"),L::Kotlin=>format!("linkedMapOf<String,{}>({p})",type_name(l,&ty,true)?),L::Cpp=>format!("{}{{{p}}}",type_name(l,&t,false)?),L::Ts|L::Js=>format!("{{{p}}}"),_=>unreachable!()};Ok(E{src,ty:t})},
 "BinOp"=>{let a=self.expr(&x["left"],env,expected)?;let b=self.expr(&x["right"],env,Some(&a.ty))?;require(&a.ty,&b.ty)?;let op=kind(&x["op"]);let t=a.ty.clone();if t==T::Text&&op=="Add"{let src=match l{L::Rust=>format!("({} + &{})",cloned(l,a),b.src),L::C=>return Err("E_UNSUPPORTED: C owned string concatenation".into()),_=>format!("({} + {})",a.src,b.src)};return Ok(E{src,ty:t});}if !numeric(&t){return Err("E_UNSUPPORTED: nonnumeric ordinary binary operation".into());}
 let symbol=match op{"Add"=>"+","Sub"=>"-","Mult"=>"*","Div"=>"/","Mod"=>"%","BitAnd"=>"&","BitOr"=>"|","BitXor"=>"^",_=>return Err(format!("E_UNSUPPORTED: {} source operator {op}",l.name()))};
 if op=="Div"&&matches!(t,T::Int|T::Int32){return Err("E_TYPE: Python division is not integer division; original numeric policy unresolved".into());}if op=="Mod"&&matches!(t,T::Int|T::Int32){return Err("E_UNSUPPORTED: negative remainder semantics differ between source languages".into());}
 let src=if self.existing_target.is_none()&&matches!(t,T::Int|T::Int32)&&matches!(op,"Add"|"Sub"|"Mult"){match l{L::Rust=>format!("({}).checked_{}({}).expect(\"integer overflow\")",a.src,match op{"Add"=>"add","Sub"=>"sub",_=>"mul"},b.src),L::Java|L::Kotlin=>format!("Math.{}Exact({},{})",match op{"Add"=>"add","Sub"=>"subtract",_=>"multiply"},a.src,b.src),L::C|L::Cpp=>format!("control_checked_{}{}({},{})",match op{"Add"=>"add","Sub"=>"sub",_=>"mul"},if t==T::Int32{"32"}else{""},a.src,b.src),L::Ts|L::Js=>format!("({} {symbol} {})",a.src,b.src)}}else{format!("({} {symbol} {})",a.src,b.src)};Ok(E{src,ty:t})},
 "UnaryOp"=>{let a=self.expr(&x["operand"],env,expected)?;let op=kind(&x["op"]);let sym=match op{"Not"=>{require(&T::Bool,&a.ty)?;"!"},"UAdd" if numeric(&a.ty)=>"+","USub" if numeric(&a.ty)=>"-","Invert" if matches!(a.ty,T::Int|T::Int32)=>"~",_=>return Err("E_UNSUPPORTED: original unary operator target semantics".into())};if l==L::Rust&&sym=="+"{return Ok(a);}if l==L::Rust&&sym=="~"{return Ok(E{src:format!("!({})",a.src),ty:a.ty});}Ok(E{src:format!("{sym}({})",a.src),ty:a.ty})},
 "BoolOp"=>{let mut terms=vec![];for row in x["values"].as_array().ok_or("E_SOURCE: logical expressions")?{let a=self.expr(row,env,Some(&T::Bool))?;require(&T::Bool,&a.ty)?;terms.push(a.src);}Ok(E{src:format!("({})",terms.join(if kind(&x["op"])=="And"{" && "}else{" || "})),ty:T::Bool})},
 "Compare"=>{let ops=x["ops"].as_array().filter(|v|v.len()==1).ok_or("E_UNSUPPORTED: chained comparison source target requires a single-evaluation temporary")?;let a=self.expr(&x["left"],env,None)?;let op=kind(&ops[0]);let b=self.expr(&x["comparators"][0],env,if matches!(op,"In"|"NotIn"){None}else{Some(&a.ty)})?;
 if matches!(op,"In"|"NotIn"){let src=match (&b.ty,l){(T::List(t),_)=>{require(t,&a.ty)?;match l{L::Rust=>format!("{}.contains(&{})",b.src,a.src),L::Java|L::Kotlin=>format!("{}.contains({})",b.src,a.src),L::Ts|L::Js=>format!("{}.includes({})",b.src,a.src),L::Cpp=>format!("std::find({0}.begin(),{0}.end(),{1}) != {0}.end()",b.src,a.src),_=>return Err("E_UNSUPPORTED: C membership".into())}},(T::Map(_),_)=>{require(&T::Text,&a.ty)?;match l{L::Rust=>format!("{}.contains_key(&{})",b.src,a.src),L::Java|L::Kotlin=>format!("{}.containsKey({})",b.src,a.src),L::Ts|L::Js=>format!("Object.prototype.hasOwnProperty.call({},{})",b.src,a.src),L::Cpp=>format!("{}.find({}) != {}.end()",b.src,a.src,b.src),_=>return Err("E_UNSUPPORTED: C map membership".into())}},_=>return Err("E_UNSUPPORTED: noncollection membership".into())};return Ok(E{src:if op=="NotIn"{format!("!({src})")}else{format!("({src})")},ty:T::Bool});}
 require(&a.ty,&b.ty)?;let equality=matches!(op,"Eq"|"NotEq");let symbol=match op{"Eq"=>if l.dynamic(){"==="}else{"=="},"NotEq"=>if l.dynamic(){"!=="}else{"!="},"Lt"=>"<","LtE"=>"<=","Gt"=>">","GtE"=>">=",_=>return Err("E_UNSUPPORTED: original comparator".into())};
 let src=if equality&&a.ty==T::Text&&l==L::Java{format!("{}{}.equals({})",if op=="NotEq"{"!"}else{""},a.src,b.src)}else if a.ty==T::Text&&l==L::C{format!("(strcmp({},{}) {symbol} 0)",a.src,b.src)}else if a.ty==T::Text&&l==L::Java{return Err("E_UNSUPPORTED: original string ordering Java direct source".into());}else if matches!(a.ty,T::List(_)|T::Map(_))&&l.dynamic(){return Err("E_UNSUPPORTED: JavaScript reference equality differs from original structural equality".into());}else if equality&&matches!(a.ty,T::List(_)|T::Map(_))&&l==L::Java{format!("{}{}.equals({})",if op=="NotEq"{"!"}else{""},a.src,b.src)}else{format!("({} {symbol} {})",a.src,b.src)};Ok(E{src,ty:T::Bool})},
 "IfExp"=>{let g=self.expr(&x["test"],env,Some(&T::Bool))?;require(&T::Bool,&g.ty)?;let a=self.expr(&x["body"],env,expected)?;let b=self.expr(&x["orelse"],env,Some(&a.ty))?;require(&a.ty,&b.ty)?;let t=a.ty.clone();let a=cloned(l,a);let b=cloned(l,b);let src=match l{L::Rust=>format!("if {} {{ {a} }} else {{ {b} }}",g.src),L::Kotlin=>format!("if ({}) {a} else {b}",g.src),_=>format!("({} ? {a} : {b})",g.src)};Ok(E{src,ty:t})},
 "Subscript"=>{let value=self.expr(&x["value"],env,None)?;let key=self.expr(&x["slice"],env,None)?;let(t,map)=match &value.ty{T::List(t)=>{require(&T::Int,&key.ty)?;((**t).clone(),false)},T::Map(t)=>{require(&T::Text,&key.ty)?;((**t).clone(),true)},_=>return Err("E_UNSUPPORTED: original indexed value type".into())};
 let src=match l{L::Rust=>if map{format!("{}.get(&{}).expect(\"missing key\").clone()",value.src,key.src)}else{format!("{}[usize::try_from({}).expect(\"invalid index\")].clone()",value.src,key.src)},L::Java=>if map{format!("{}.get({})",value.src,key.src)}else{format!("{}.get(Math.toIntExact({}))",value.src,key.src)},L::Kotlin=>if map{format!("{}.getValue({})",value.src,key.src)}else{format!("{}[Math.toIntExact({})]",value.src,key.src)},L::Cpp=>format!("{}.at({})",value.src,key.src),L::Ts|L::Js=>if map{format!("{}[{}]",value.src,key.src)}else{format!("{}[Number({})]",value.src,key.src)},_=>return Err("E_UNSUPPORTED: C indexed value type".into())};Ok(E{src,ty:t})},
 "Call"=>{if kind(&x["func"])!="Name"{return Err("E_UNSUPPORTED: dynamic source call".into());}let name=nonempty(&x["func"],"id")?;let args=x["args"].as_array().ok_or("E_SOURCE: ordinary call operands")?;
 if name=="len"&&args.len()==1{let a=self.expr(&args[0],env,None)?;let text=a.ty==T::Text;let src=match l{L::Rust=>format!("i64::try_from({}.{}()).expect(\"length overflow\")",a.src,if text{"chars().count"}else{"len"}),L::Java=>if text{format!("(long){}.codePointCount(0,{}.length())",a.src,a.src)}else{format!("(long){}.size()",a.src)},L::Kotlin=>if text{format!("{}.codePointCount(0,{}.length).toLong()",a.src,a.src)}else{format!("{}.size.toLong()",a.src)},L::Cpp=>if text{return Err("E_UNSUPPORTED: C++ Unicode text length semantics".into());}else{format!("static_cast<int64_t>({}.size())",a.src)},L::C=>return Err("E_UNSUPPORTED: C Unicode text length".into()),L::Ts|L::Js=>if text{format!("BigInt(Array.from({}).length)",a.src)}else if matches!(a.ty,T::Map(_)){format!("BigInt(Object.keys({}).length)",a.src)}else{format!("BigInt({}.length)",a.src)}};return Ok(E{src,ty:T::Int});}
 let sig=self.function(&name)?;if args.len()!=sig.params.len(){return Err("E_TYPE: ordinary source call arity".into());}let mut operands=vec![];for (a,(_,t))in args.iter().zip(&sig.params){let v=self.expr(a,env,Some(t))?;require(t,&v.ty)?;operands.push(cloned(l,v));}Ok(E{src:format!("{}({})",self.call_name(&sig)?,operands.join(",")),ty:sig.out})},
 other=>Err(format!("E_UNSUPPORTED: {} direct expression syntax {other}",l.name()))}}
 fn declaration(&self,name:&str,t:&T,v:E,mutable:bool)->Result<String,String>{let l=self.lang;let val=cloned(l,v);let ty=type_name(l,t,false)?;Ok(match l{L::Rust=>format!("let {}{name}: {ty} = {val};",if mutable{"mut "}else{""}),L::Kotlin=>format!("{} {name}: {ty} = {val}",if mutable{"var"}else{"val"}),L::Ts=>format!("let {name}: {ty} = {val};"),L::Js=>format!("let {name} = {val};"),_=>format!("{ty} {name} = {val};")})}
 fn block(&mut self,rows:&[Value],env:&mut Env,result:&T,indent:usize)->Result<String,String>{if indent>32{return Err("E_RESOURCE: ordinary source statement depth".into());}let l=self.lang;let pad="    ".repeat(indent);let mut out=String::new();
 for x in rows{let mut line=String::new();match kind(x){
 "Return"=>{if x["value"].is_null(){require(result,&T::Unit)?;line=format!("return{}",l.semi());}else{let v=self.expr(&x["value"],env,Some(result))?;require(result,&v.ty)?;line=format!("return {}{}",cloned(l,v),l.semi());}},
 "Assign"|"AnnAssign"=>{let target=if kind(x)=="Assign"{x["targets"].as_array().filter(|a|a.len()==1).and_then(|a|a.first()).ok_or("E_SOURCE: one original assignment target")?}else{&x["target"]};
 if kind(target)=="Name"{let name=nonempty(target,"id")?;let annotated=if kind(x)=="AnnAssign"{Some(annotation(&x["annotation"])?) }else{None};let hint=annotated.as_ref().or_else(||env.get(&name));let v=self.expr(&x["value"],env,hint)?;let ty=hint.cloned().unwrap_or_else(||v.ty.clone());require(&ty,&v.ty)?;
 if let Some(old)=env.get(&name){require(old,&ty)?;line=format!("{name} = {}{}",cloned(l,v),l.semi());}else{line=self.declaration(&name,&ty,v,true)?;env.insert(name,ty);}}
 else if kind(target)=="Subscript"{let collection=self.expr(&target["value"],env,None)?;let key=self.expr(&target["slice"],env,Some(&T::Text))?;require(&T::Text,&key.ty)?;let T::Map(t)=&collection.ty else{return Err("E_SCOPE: original record assignment target".into());};let value=self.expr(&x["value"],env,Some(t))?;require(t,&value.ty)?;let k=cloned(l,key);let v=cloned(l,value);line=match l{L::Rust=>format!("{}.insert({k},{v});",collection.src),L::Java=>format!("{}.put({k},{v});",collection.src),L::Kotlin|L::Cpp|L::Ts|L::Js=>format!("{}[{k}] = {v}{}",collection.src,l.semi()),_=>return Err("E_UNSUPPORTED: C record assignment".into())};}
 else{return Err("E_UNSUPPORTED: ordinary source assignment target".into());}},
 "If"|"While"=>{let test=self.expr(&x["test"],env,Some(&T::Bool))?;require(&T::Bool,&test.ty)?;let word=if kind(x)=="If"{"if"}else{"while"};let g=if l==L::Rust{test.src}else{format!("({})",test.src)};out.push_str(&format!("{pad}{word} {g} {{\n"));let mut child=env.clone();out.push_str(&self.block(x["body"].as_array().ok_or("E_SOURCE: original conditional body")?,&mut child,result,indent+1)?);out.push_str(&format!("{pad}}}"));
 let other=x["orelse"].as_array().filter(|x|!x.is_empty());if let Some(other)=other{if word=="while"{return Err("E_UNSUPPORTED: original while alternate target language".into());}out.push_str(" else {\n");out.push_str(&self.block(other,&mut env.clone(),result,indent+1)?);out.push_str(&format!("{pad}}}"));}out.push('\n');continue;},
 "For"=>{if kind(&x["target"])!="Name"{return Err("E_SCOPE: ordinary loop variable target".into());}let n=nonempty(&x["target"],"id")?;let iterator=&x["iter"];let mut child=env.clone();let head=if kind(iterator)=="Call"&&iterator["func"]["id"]=="range"{let args=iterator["args"].as_array().filter(|a|(1..=2).contains(&a.len())).ok_or("E_SCOPE: original bounded range requires one or two integer arguments")?;let lo=if args.len()==1{literal(l,&json!(0))?}else{self.expr(&args[0],env,Some(&T::Int))?};let hi=self.expr(args.last().unwrap(),env,Some(&T::Int))?;require(&T::Int,&lo.ty)?;require(&T::Int,&hi.ty)?;child.insert(n.clone(),T::Int);match l{L::Rust=>format!("for {n} in {}..{}",lo.src,hi.src),L::Kotlin=>format!("for ({n} in {} until {})",lo.src,hi.src),L::Java=>format!("for (long {n}={}; {n}<{}; {n}++)",lo.src,hi.src),L::C|L::Cpp=>format!("for (int64_t {n}={}; {n}<{}; {n}++)",lo.src,hi.src),L::Ts|L::Js=>format!("for (let {n}={}; {n}<{}; {n}++)",lo.src,hi.src)}}
 else{let v=self.expr(iterator,env,None)?;let T::List(t)=&v.ty else{return Err("E_UNSUPPORTED: original iteration requires typed list".into());};child.insert(n.clone(),(**t).clone());match l{L::Rust=>format!("for {n} in {}.clone()",v.src),L::Java=>format!("for ({} {n} : {})",type_name(l,t,false)?,v.src),L::Kotlin=>format!("for ({n} in {})",v.src),L::Cpp=>format!("for (const auto& {n} : {})",v.src),L::Ts|L::Js=>format!("for (const {n} of {})",v.src),L::C=>return Err("E_UNSUPPORTED: C typed list iteration".into())}};
 out.push_str(&format!("{pad}{head} {{\n"));out.push_str(&self.block(x["body"].as_array().ok_or("E_SOURCE: original loop body")?,&mut child,result,indent+1)?);out.push_str(&format!("{pad}}}\n"));continue;},
 "Expr"=>{let x=&x["value"];if kind(x)=="Call"&&kind(&x["func"])=="Attribute"&&x["func"]["attr"]=="append"{let collection=self.expr(&x["func"]["value"],env,None)?;let T::List(t)=&collection.ty else{return Err("E_TYPE: original append target typed list".into());};let a=self.expr(&x["args"][0],env,Some(t))?;require(t,&a.ty)?;let a=cloned(l,a);line=match l{L::Rust|L::Ts|L::Js=>format!("{}.push({a});",collection.src),L::Java=>format!("{}.add({a});",collection.src),L::Kotlin=>format!("{}.add({a})",collection.src),L::Cpp=>format!("{}.push_back({a});",collection.src),_=>return Err("E_UNSUPPORTED: C append".into())};}else{let v=self.expr(x,env,None)?;line=format!("{}{}",v.src,l.semi());}},
 "Assert"=>{let cond=self.expr(&x["test"],env,Some(&T::Bool))?;require(&T::Bool,&cond.ty)?;line=match l{L::Rust=>format!("assert!({});",cond.src),L::Java=>format!("if (!({})) throw new IllegalArgumentException(\"original constraint\");",cond.src),L::Kotlin=>format!("require({})",cond.src),L::Cpp=>format!("if (!({})) throw std::invalid_argument(\"original constraint\");",cond.src),L::C=>format!("assert({});",cond.src),L::Ts|L::Js=>format!("if (!({})) throw new Error(\"original constraint\");",cond.src)};},
 "Raise"=>{let x=&x["exc"];if kind(x)!="Call"||x["func"]["id"]!="ValueError"{return Err("E_UNSUPPORTED: original exception declaration".into());}let v=self.expr(&x["args"][0],env,Some(&T::Text))?;require(&T::Text,&v.ty)?;line=match l{L::Rust=>format!("panic!(\"{{}}\",{});",v.src),L::Java=>format!("throw new IllegalArgumentException({});",v.src),L::Kotlin=>format!("throw IllegalArgumentException({})",v.src),L::Cpp=>format!("throw std::invalid_argument({});",v.src),L::Ts|L::Js=>format!("throw new Error({});",v.src),L::C=>return Err("E_UNSUPPORTED: C original exception needs explicit status/error ABI".into())};},
 "Break"|"Continue"=>line=format!("{}{}",kind(x).to_ascii_lowercase(),l.semi()),
 o=>return Err(format!("E_UNSUPPORTED: {} direct source statement {o}",l.name()))}
 out.push_str(&format!("{pad}{line}\n"));}Ok(out)}
}
fn signature(s:&Sig,l:L)->Result<String,String>{let params=s.params.iter().map(|(n,t)|{let ty=type_name(l,t,false)?;Ok(match l{L::Rust=>format!("mut {n}: {ty}"),L::Kotlin|L::Ts=>format!("{n}: {ty}"),L::Js=>n.clone(),_=>format!("{ty} {n}")})}).collect::<Result<Vec<_>,String>>()?.join(", ");let ret=type_name(l,&s.out,false)?;
 Ok(match l{L::Rust=>format!("pub fn {}({params}) -> {ret}",s.name),L::Java=>format!("public static {ret} {}({params})",s.name),L::Kotlin=>format!("fun {}({params}): {ret}",s.name),L::Ts=>format!("export function {}({params}): {ret}",s.name),L::Js=>format!("export function {}({params})",s.name),L::C|L::Cpp=>format!("{ret} {}({params})",s.name)})}
fn file(p:&str,source:String)->Value{json!({"path":p,"sha256":asterion_store::persistence::hash(source.as_bytes()),"source":source})}
fn intent_functions(python:&Value,memory:u64)->Result<BTreeMap<(String,String),Sig>,String>{let mut functions=BTreeMap::new();for row in python["files"].as_array().into_iter().flatten(){let module=nonempty(row,"module")?;let src=nonempty(row,"source")?;let ast=python_syntax::module(&src,memory/4)?;
 for node in ast["body"].as_array().into_iter().flatten().filter(|x|kind(x)=="FunctionDef"){let name=nonempty(node,"name")?;let params=node["args"]["args"].as_array().ok_or("E_SCOPE: original typed source arguments")?.iter().map(|x|Ok((nonempty(x,"arg")?,annotation(&x["annotation"])?))).collect::<Result<Vec<_>,String>>()?;
 let out=annotation(&node["returns"])?;let s=Sig{module:module.clone(),name:name.clone(),params,out,node:node.clone()};if functions.insert((module.clone(),name),s).is_some(){return Err("E_SCOPE: duplicate ordinary source declaration".into());}}}
 Ok(functions)}
// Only stable, exact ABI shapes cross language boundaries. Unknown and
// ownership-dependent values are kept unresolved instead of silently cast.
fn boundary(caller:L,owner:L,s:&Sig)->Result<(),String>{
 let primitive=|t:&T|matches!(t,T::Int|T::Int32|T::Float|T::Bool|T::Unit);
 let jvm=|t:&T|primitive(t)||*t==T::Text;
 let allowed=if matches!((caller,owner),(L::C,L::Cpp)|(L::Cpp,L::C)){s.params.iter().all(|(_,t)|primitive(t)&&*t!=T::Unit)&&primitive(&s.out)}else if matches!((caller,owner),(L::Java,L::Kotlin)|(L::Kotlin,L::Java)){s.params.iter().all(|(_,t)|jvm(t)&&*t!=T::Unit)&&jvm(&s.out)}else if matches!((caller,owner),(L::Js,L::Ts)|(L::Ts,L::Js)){s.out!=T::Unknown&&s.params.iter().all(|(_,t)|*t!=T::Unknown&&*t!=T::Unit)}else{false};
 if !allowed{return Err(format!("E_SCOPE: original cross-language ABI of {}.{} has unsupported ownership or type semantics",s.module,s.name));}Ok(())
}
const JVM_MIXED_POM:&str=r#"<project xmlns="http://maven.apache.org/POM/4.0.0">
<modelVersion>4.0.0</modelVersion><groupId>control.generated</groupId><artifactId>ordinary-source</artifactId><version>1.0</version>
<properties><maven.compiler.release>17</maven.compiler.release><kotlin.version>1.9.24</kotlin.version></properties>
<dependencies><dependency><groupId>org.jetbrains.kotlin</groupId><artifactId>kotlin-stdlib</artifactId><version>${kotlin.version}</version></dependency></dependencies>
<build><plugins><plugin><groupId>org.jetbrains.kotlin</groupId><artifactId>kotlin-maven-plugin</artifactId><version>${kotlin.version}</version><executions><execution><id>kotlin-compile</id><phase>process-sources</phase><goals><goal>compile</goal></goals><configuration><jvmTarget>17</jvmTarget><sourceDirs><sourceDir>${project.basedir}/src/main/kotlin</sourceDir><sourceDir>${project.basedir}/src/main/java</sourceDir></sourceDirs></configuration></execution></executions></plugin><plugin><groupId>org.apache.maven.plugins</groupId><artifactId>maven-compiler-plugin</artifactId><version>3.11.0</version></plugin></plugins></build>
</project>"#;
pub(super) fn lower(python:&Value,requested:&str,memory:u64)->Result<(Value,Vec<Value>,BTreeMap<(String,String),Value>),String>{
 let l=L::get(requested).ok_or("E_UNSUPPORTED: ordinary source target language")?;let functions=intent_functions(python,memory)?;
 let languages=functions.keys().map(|(m,_)|(m.clone(),l)).collect();lower_partition(functions,&languages)
}
pub(super) fn lower_mixed(python:&Value,assignment:&BTreeMap<String,String>,memory:u64)->Result<(Value,Vec<Value>,BTreeMap<(String,String),Value>),String>{
 let functions=intent_functions(python,memory)?;let mut languages=BTreeMap::new();for(m,l)in assignment{languages.insert(m.clone(),L::get(l).ok_or("E_UNSUPPORTED: original mixed module language")?);}
 if functions.keys().map(|(m,_)|m).collect::<BTreeSet<_>>()!=languages.keys().collect::<BTreeSet<_>>(){return Err("E_SCOPE: every actual original module must have an explicit mixed-language owner".into());}
 lower_partition(functions,&languages)
}
fn lower_partition(functions:BTreeMap<(String,String),Sig>,languages:&BTreeMap<String,L>)->Result<(Value,Vec<Value>,BTreeMap<(String,String),Value>),String>{
 let all=languages.values().copied().collect::<BTreeSet<_>>();let l=*all.first().ok_or("E_SCOPE: no actual original module language")?;
 let mixed=all.len()>1;
 let jvm=all.iter().all(|l|matches!(l,L::Java|L::Kotlin));let web=all.iter().all(|l|matches!(l,L::Ts|L::Js));let cabi=all.iter().all(|l|matches!(l,L::C|L::Cpp));
 if mixed&&!jvm&&!web&&!cabi{return Err("E_UNSUPPORTED: no independently admitted direct ABI for original language partition".into());}
 let mut cross=BTreeMap::<String,BTreeSet<String>>::new();
 let mut files=vec![];let mut entries=BTreeMap::new();let modules=functions.keys().map(|(m,_)|m.clone()).collect::<BTreeSet<_>>();let mut flat=BTreeSet::new();if modules.iter().any(|m|!flat.insert(module_id(m))){return Err("E_SCOPE: target module identity collision".into());}
 if matches!(l,L::C|L::Cpp){let mut names=BTreeSet::new();if functions.values().any(|f|!names.insert(f.name.clone())){return Err("E_SCOPE: global C/C++ callable namespace collision".into());}}
 for module in &modules{let l=languages[module];let id=module_id(module);let mut declarations=vec![];let mut deps=BTreeMap::<String,BTreeSet<String>>::new();let mut headers=vec![];
 let path=match l{L::Rust=>format!("src/{id}.rs"),L::Java=>format!("src/main/java/control/generated/{}.java",class_id(module)),L::Kotlin=>format!("src/main/kotlin/control/generated/{id}/Module.kt"),_=>format!("{id}.{}",l.extension())};
 for ((m,n),s)in functions.iter().filter(|((m,_),_)|m==module){let sig=signature(s,l)?;let mut e=Emitter{lang:l,module,functions:&functions,deps:BTreeMap::new(),depth:0,existing_target:None,existing_targets:None,attachments:BTreeSet::new(),module_languages:Some(languages)};let mut env=s.params.iter().cloned().collect::<Env>();let body=e.block(s.node["body"].as_array().ok_or("E_SOURCE: original function body")?,&mut env,&s.out,if l==L::Java{2}else{1})?;let pref=if l==L::Java{"    "}else{""};if mixed&&l==L::Js{let mut doc=String::from("/**\n");for(n,t)in &s.params{doc.push_str(&format!(" * @param {{{}}} {n}\n",type_name(l,t,false)?));}doc.push_str(&format!(" * @returns {{{}}}\n */\n",type_name(l,&s.out,false)?));declarations.push(doc);}declarations.push(format!("{pref}{sig} {{\n{body}{pref}}}\n"));headers.push(format!("{sig};"));for (owner,names)in e.deps{if languages[&owner]!=l{cross.entry(owner.clone()).or_default().extend(names.iter().cloned());}deps.entry(owner).or_default().extend(names);}
 let mut entry=json!({"language":l.name(),"path":path,"symbol":n});if l==L::Java{entry["type"]=json!(format!("control.generated.{}",class_id(module)));entry["parameterTypes"]=json!(s.params.iter().map(|(_,t)|type_name(l,t,false)).collect::<Result<Vec<_>,_>>()?);}if l==L::Kotlin{entry["parameterTypes"]=json!(s.params.iter().map(|(_,t)|type_name(l,t,false)).collect::<Result<Vec<_>,_>>()?);}entries.insert((m.clone(),n.clone()),entry);}
 let prelude=match l{L::Rust=>String::new(),L::Java=>"package control.generated;\n".into(),L::Kotlin=>format!("package control.generated.{id}\n"),L::C=>format!("#include \"{id}.h\"\n#include <assert.h>\n#include <string.h>\n"),L::Cpp=>format!("#include \"{id}.h\"\n#include <algorithm>\n#include <stdexcept>\n"),L::Ts|L::Js=>String::new()};
 let mut source=prelude;
 for (dep,used_names)in &deps{let depid=module_id(dep);match l{L::C|L::Cpp=>{let suffix=if mixed&&l==L::C&&languages[dep]==L::Cpp{"_abi.h"}else{".h"};source.push_str(&format!("#include \"{depid}{suffix}\"\n"));},L::Ts|L::Js=>{let names=used_names.iter().cloned().collect::<Vec<_>>().join(",");source.push_str(&format!("import {{ {names} }} from \"./{depid}.js\";\n"));},_=>{}}}
 if l==L::Java{source.push_str(&format!("public final class {} {{\n",class_id(module)));}source.push_str(&declarations.join("\n"));if l==L::Java{source.push_str("}\n");}files.push(file(&path,source));
 if matches!(l,L::C|L::Cpp){let includes=if l==L::C{"#include <stdint.h>\n#include <stdbool.h>\n#include <stdlib.h>"}else{"#include <cstdint>\n#include <string>\n#include <vector>\n#include <map>\n#include <stdexcept>"};
 files.push(file(&format!("{id}.h"),format!("#pragma once\n{includes}\n#include \"control_checked_integer.h\"\n{}\n",if mixed&&l==L::C{format!("#ifdef __cplusplus\nextern \"C\" {{\n#endif\n{}\n#ifdef __cplusplus\n}}\n#endif",headers.join("\n"))}else{headers.join("\n")}))));}}
 if mixed&&cabi{
   for(owner,names)in &cross{if languages[owner]!=L::Cpp{continue;}let id=module_id(owner);let path=format!("{id}.cpp");let header=format!("{id}.h");let mut abi=vec![];
     for name in names{let sig=functions.get(&(owner.clone(),name.clone())).ok_or("E_INTEGRITY: cross-language source callable missing")?;let declaration=signature(sig,L::Cpp)?;let c_signature=signature(sig,L::C)?;
       abi.push(format!("{c_signature};"));for f in &mut files{if f["path"]==path||f["path"]==header{let source=nonempty(f,"source")?;let target=format!("extern \"C\" {declaration}");let count=source.matches(&declaration).count();if count!=1{return Err("E_INTEGRITY: cross-language declaration source identity ambiguous".into());}let next=source.replacen(&declaration,&target,1);*f=file(f["path"].as_str().unwrap(),next);}}
     }files.push(file(&format!("{id}_abi.h"),format!("#pragma once\n#include <stdint.h>\n#include <stdbool.h>\n#ifdef __cplusplus\nextern \"C\" {{\n#endif\n{}\n#ifdef __cplusplus\n}}\n#endif\n",abi.join("\n"))));
   }
 }

 if matches!(l,L::C|L::Cpp){let fail=if l==L::C||mixed{"abort();"}else{"throw std::overflow_error(\"integer overflow\");"};let h=format!(r#"#pragma once
#include <stdint.h>
#include <stdlib.h>
#ifdef __cplusplus
#include <stdexcept>
#endif
static inline int64_t control_checked_add(int64_t a,int64_t b){{if((b>0&&a>INT64_MAX-b)||(b<0&&a<INT64_MIN-b)){{{fail}}}return a+b;}}
static inline int64_t control_checked_sub(int64_t a,int64_t b){{if((b<0&&a>INT64_MAX+b)||(b>0&&a<INT64_MIN+b)){{{fail}}}return a-b;}}
static inline int64_t control_checked_mul(int64_t a,int64_t b){{
 if(a>0){{if((b>0&&a>INT64_MAX/b)||(b<0&&b<INT64_MIN/a)){{{fail}}}}}
 else if(a<0){{if((b>0&&a<INT64_MIN/b)||(b<0&&a<INT64_MAX/b)){{{fail}}}}}
 return a*b;
}}
static inline int32_t control_checked_add32(int32_t a,int32_t b){{int64_t v=(int64_t)a+b;if(v<INT32_MIN||v>INT32_MAX){{{fail}}}return (int32_t)v;}}
static inline int32_t control_checked_sub32(int32_t a,int32_t b){{int64_t v=(int64_t)a-b;if(v<INT32_MIN||v>INT32_MAX){{{fail}}}return (int32_t)v;}}
static inline int32_t control_checked_mul32(int32_t a,int32_t b){{int64_t v=(int64_t)a*b;if(v<INT32_MIN||v>INT32_MAX){{{fail}}}return (int32_t)v;}}
"#);files.push(file("control_checked_integer.h",h));}
 if mixed&&jvm{files.push(file("pom.xml",JVM_MIXED_POM.into()));}
 else if mixed&&web{files.push(file("package.json","{\"name\":\"control-ordinary-source\",\"version\":\"1.0.0\",\"private\":true,\"type\":\"module\"}".into()));files.push(file("tsconfig.json","{\"compilerOptions\":{\"target\":\"ES2022\",\"module\":\"NodeNext\",\"moduleResolution\":\"NodeNext\",\"strict\":true,\"allowJs\":true,\"checkJs\":false,\"outDir\":\"dist\"},\"include\":[\"*.ts\",\"*.js\"]}".into()));}
 else if mixed&&cabi{files.push(file("CMakeLists.txt",format!("cmake_minimum_required(VERSION 3.16)\nproject(control_ordinary_source C CXX)\nset(CMAKE_C_STANDARD 11)\nset(CMAKE_CXX_STANDARD 17)\nadd_library(control_ordinary_source STATIC {})\n",modules.iter().map(|m|format!("{}.{}",module_id(m),languages[m].extension())).collect::<Vec<_>>().join(" "))));}
 else{match l{
 L::Rust=>{files.push(file("src/lib.rs",modules.iter().map(|m|format!("pub mod {};\n",module_id(m))).collect::<String>()));files.push(file("Cargo.toml","[package]\nname = \"control-invented-source\"\nversion = \"0.1.0\"\nedition = \"2021\"\n".into()));},
 L::Java=>files.push(file("pom.xml","<project xmlns=\"http://maven.apache.org/POM/4.0.0\"><modelVersion>4.0.0</modelVersion><groupId>control.generated</groupId><artifactId>ordinary-source</artifactId><version>1.0</version><properties><maven.compiler.release>17</maven.compiler.release></properties></project>".into())),
 L::Kotlin=>files.push(file("README.build.txt","Compile emitted ordinary Kotlin/JVM sources with an authorized installed Kotlin compiler. No external build tool or dependency version inferred.".into())),
 L::C|L::Cpp=>files.push(file("CMakeLists.txt",format!("cmake_minimum_required(VERSION 3.16)\nproject(control_ordinary_source {})\nadd_library(control_ordinary_source STATIC {})\n",if l==L::C{"C"}else{"CXX"},modules.iter().map(|m|format!("{}.{}",module_id(m),l.extension())).collect::<Vec<_>>().join(" ")))),
 L::Ts|L::Js=>{files.push(file("package.json","{\"name\":\"control-ordinary-source\",\"version\":\"1.0.0\",\"private\":true,\"type\":\"module\"}".into()));if l==L::Ts{files.push(file("tsconfig.json","{\"compilerOptions\":{\"target\":\"ES2022\",\"module\":\"NodeNext\",\"moduleResolution\":\"NodeNext\",\"strict\":true,\"outDir\":\"dist\"},\"include\":[\"*.ts\"]}".into()));}}
 }}
 let snapshot=json!({"repositoryId":"control/ordinary-target-source","revision":"isolated-direct-language-candidate","files":files});source_port_inventory::manifest(&snapshot)?;
 let changes=snapshot["files"].as_array().unwrap().iter().map(|r|json!({"path":r["path"],"beforeSource":null,"beforeSha256":null,"afterSource":r["source"],"afterSha256":r["sha256"]})).collect();
 Ok((snapshot,changes,entries))
}

fn shape_type(shape:&Value)->Result<T,String>{Ok(match shape["kind"].as_str(){
 Some("integer")=>if shape["minimum"].as_i64()==Some(i32::MIN as i64)&&shape["maximum"].as_i64()==Some(i32::MAX as i64){T::Int32}else{T::Int},
 Some("number")=>T::Float,Some("boolean")=>T::Bool,Some("string")=>T::Text,Some("null")=>T::Unit,Some("array")=>T::List(Box::new(shape_type(&shape["items"])?)),
 Some("record")=>{let fields=shape["fields"].as_object().ok_or("E_TYPE: original record source interface")?;let mut values=fields.values().map(shape_type);let first=values.next().transpose()?.ok_or("E_SCOPE: original empty structural record type unresolved")?;for next in values{require(&first,&next?)?;}T::Map(Box::new(first))},
 _=>return Err("E_TYPE: actual original source type has no explicit ordinary-language direct mapping".into())})}
fn original_sig(module:&str,p:&source_port_inventory::Port)->Result<Sig,String>{
 let bind=&p.actual_source_binding["originalEntryBinding"];let params=bind["parameters"].as_array().or_else(||bind["originalDeclaredValueSignature"]["parameters"].as_array()).ok_or("E_SCOPE: original ordered source parameters")?;
 let fields=p.signature["inputProjection"]["shape"]["fields"].as_object().ok_or("E_SCOPE: original named typed source interface")?;let mut ps=vec![];
 for row in params{let n=row.as_str().or_else(||row["name"].as_str()).ok_or("E_SCOPE: original named parameter")?;ps.push((n.to_owned(),shape_type(fields.get(n).ok_or("E_SCOPE: original typed parameter missing")?)?));}
 Ok(Sig{module:module.to_owned(),name:nonempty(&p.declaration.entry,"symbol")?,params:ps,out:shape_type(&p.signature["returnProjection"]["shape"])?,node:Value::Null})
}
fn mutable_parameter_assigned(node:&Value,names:&BTreeSet<String>)->bool{match node{Value::Object(o)=>{if matches!(kind(node),"Assign"|"AnnAssign"){let targets=if kind(node)=="Assign"{node["targets"].as_array().cloned().unwrap_or_default()}else{vec![node["target"].clone()]};if targets.iter().any(|t|kind(t)=="Name"&&t["id"].as_str().is_some_and(|n|names.contains(n))){return true;}}o.values().any(|v|mutable_parameter_assigned(v,names))},Value::Array(a)=>a.iter().any(|v|mutable_parameter_assigned(v,names)),_=>false}}
pub(super) fn emit_existing(python:&Value,plan:&revision::Plan,requested:&str,memory:u64)->Result<Vec<revision::Body>,String>{
 let l=L::get(requested).ok_or("E_UNSUPPORTED: existing ordinary source language")?;let mut functions=intent_functions(python,memory)?;let mut routes=plan.targets.clone();
 // Actual original source functions are possible dependencies, not donor
 // algorithms. Retain their true owner and exact typed public interface.
 for((module,n),p)in &plan.original_ports{if n.contains('@'){continue;}if functions.contains_key(&(module.clone(),n.clone())){continue;}
 if let Ok(s)=original_sig(module,p){let path=nonempty(&p.declaration.entry,"path")?;let bind=&p.actual_source_binding["originalEntryBinding"];
 let owner=match requested{"rust"=>nonempty(bind,"module")?,"java"=>nonempty(bind,"type")?,"kotlin"=>bind["package"].as_str().unwrap_or("").into(),_=>path.clone()};
 routes.insert((module.clone(),n.clone()),revision::Target{module:module.clone(),name:n.clone(),path,owner,original:Some(p.clone()),representative:p.clone()});functions.insert((module.clone(),n.clone()),s);}}
 // Alias each source-owned helper into the original objective module spelling
 // when it is on the same real owner. Conflicting overloads remain explicit.
 for target in plan.targets.values(){for p in plan.original_ports.values(){let path=nonempty(&p.declaration.entry,"path")?;if path!=target.path{continue;}let bind=&p.actual_source_binding["originalEntryBinding"];let owner=match requested{"rust"=>nonempty(bind,"module")?,"java"=>nonempty(bind,"type")?,"kotlin"=>bind["package"].as_str().unwrap_or("").into(),_=>path.clone()};if owner!=target.owner{continue;}
 let n=nonempty(&p.declaration.entry,"symbol")?;let k=(target.module.clone(),n.clone());if functions.contains_key(&k){continue;}if let Ok(s)=original_sig(&target.module,p){routes.insert(k.clone(),revision::Target{module:target.module.clone(),name:n,path,owner,original:Some(p.clone()),representative:p.clone()});functions.insert(k,s);}}}
 let mut out=vec![];for(k,target)in &plan.targets{let s=functions.get(k).ok_or("E_INTEGRITY: original intended source declaration absent")?;let sig=signature(s,l)?;let parameters=s.params.iter().map(|(_,t)|type_name(l,t,false)).collect::<Result<Vec<_>,_>>()?;
 let mut e=Emitter{lang:l,module:&target.module,functions:&functions,deps:BTreeMap::new(),depth:0,existing_target:Some(target),existing_targets:Some(&routes),attachments:BTreeSet::new(),module_languages:None};
 let mut env=s.params.iter().cloned().collect::<Env>();if target.original.is_some()&&matches!(l,L::Rust|L::Kotlin)&&mutable_parameter_assigned(&s.node["body"],&s.params.iter().map(|(n,_)|n.clone()).collect()){return Err("E_SCOPE: existing immutable source parameter assignment needs an explicit local copy".into());}
 let block=e.block(s.node["body"].as_array().ok_or("E_SOURCE: intended ordinary source function body")?,&mut env,&s.out,if l==L::Java{2}else{1})?;let pad=if l==L::Java{"    "}else{""};
 out.push(revision::Body{key:k.clone(),signature:sig,block:format!("{{\n{block}{pad}}}"),attachments:e.attachments,parameter_types:parameters});}Ok(out)
}
