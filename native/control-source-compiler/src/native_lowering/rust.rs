//! Compile exact owned native computational programs to standalone ordinary
//! Rust source. The same source-derived IR can express new functions,
//! control flow and data structures; this backend does not select domains.
use super::required;use crate::HostSemantics;use serde_json::Value;use std::collections::BTreeMap;
const RUNTIME:&str=r#"
use std::collections::BTreeMap;
#[derive(Clone,Debug,PartialEq,Eq)]
pub enum V { Null, Bool(bool), Int(i64), UInt(u64), Float(u64), Text(String), List(Vec<V>), Record(BTreeMap<String,V>) }
type R=Result<V,String>;
pub fn record(values:Vec<(&str,V)>)->V { V::Record(values.into_iter().map(|(k,v)|(k.to_owned(),v)).collect()) }
fn list(v:V)->Result<Vec<V>,String>{if let V::List(v)=v{Ok(v)}else{Err("native collection".into())}}
fn integer(v:&V)->Result<i64,String>{if let V::Int(v)=v{Ok(*v)}else{Err("native exact signed integer".into())}}
// IEEE finite values are represented by their exact bits, with both
// signed zero encodings sharing semantic JSON-number identity. Unsigned
// integers beyond the signed domain remain exact data, never rounded.
pub fn float_value(v:f64)->R{if !v.is_finite(){return Err("native nonfinite JSON number".into());}Ok(V::Float(if v==0.0{0}else{v.to_bits()}))}
fn pattern_type(v:&V,name:&str)->bool{match name{
 "any"=>true,"number"=>matches!(v,V::Int(_)|V::UInt(_)|V::Float(_)),"integer"=>matches!(v,V::Int(_)|V::UInt(_)),
 "string"=>matches!(v,V::Text(_)),"boolean"=>matches!(v,V::Bool(_)),"array"=>matches!(v,V::List(_)),"object"=>matches!(v,V::Record(_)),"null"=>matches!(v,V::Null),
 _=>if let V::Record(fields)=v{["type","nativeType"].iter().any(|k|matches!(fields.get(*k),Some(V::Text(x))if x==name))}else{false}
}}
fn pattern_match(p:&V,v:&V,bindings:&mut BTreeMap<String,V>)->Result<bool,String>{
 if let V::Record(fields)=p{if let Some(V::Text(name))=fields.get("$var"){
  if name.is_empty(){return Err("native empty pattern variable".into());}
  if let Some(V::Text(typ))=fields.get("$type"){if !pattern_type(v,typ){return Ok(false);}}
  if let Some(previous)=bindings.get(name){return Ok(previous==v);}bindings.insert(name.clone(),v.clone());return Ok(true);
 }}
 match(p,v){
  (V::List(a),V::List(b))=>{if a.len()!=b.len(){return Ok(false);}for(x,y)in a.iter().zip(b){if !pattern_match(x,y,bindings)?{return Ok(false);}}Ok(true)},
  (V::Record(a),V::Record(b))=>{let subset=a.get("$subset")==Some(&V::Bool(true));if !subset&&a.keys().filter(|k|k.as_str()!="$subset").count()!=b.len(){return Ok(false);}
   for(k,x)in a{if k=="$subset"{continue;}let Some(y)=b.get(k)else{return Ok(false);};if !pattern_match(x,y,bindings)?{return Ok(false);}}Ok(true)},
  _=>Ok(p==v)
 }
}
fn pattern_result(value:V,pattern:&V)->R{let mut bindings=BTreeMap::new();let matched=pattern_match(pattern,&value,&mut bindings)?;if !matched{bindings.clear();}Ok(record(vec![("matched",V::Bool(matched)),("bindings",V::Record(bindings))]))}

fn truth(v:&V)->Result<bool,String>{if let V::Bool(v)=v{Ok(*v)}else{Err("native boolean".into())}}
fn get(v:&V,path:&str)->R{
 if path.is_empty(){return Ok(v.clone());}
 let mut value=v;for key in path.strip_prefix('/').ok_or("native path")?.split('/'){
  let key=key.replace("~1","/").replace("~0","~");
  value=match value{V::Record(m)=>m.get(&key),V::List(a)=>key.parse::<usize>().ok().filter(|i|i.to_string()==key).and_then(|i|a.get(i)),_=>None}.ok_or("native missing path")?;
 }Ok(value.clone())
}
fn at(v:V,key:V)->R{match (v,key){(V::List(a),V::Int(i))=>usize::try_from(i).ok().and_then(|i|a.get(i).cloned()).ok_or("native index".into()),(V::Record(m),V::Text(k))=>m.get(&k).cloned().ok_or("native key".into()),_=>Err("native index".into())}}
fn keys(v:V)->R{if let V::Record(m)=v{Ok(V::List(m.into_keys().map(V::Text).collect()))}else{Err("native keys operand".into())}}
fn entries(v:V)->R{if let V::Record(m)=v{Ok(V::List(m.into_iter().map(|(k,v)|V::List(vec![V::Text(k),v])).collect()))}else{Err("native entries operand".into())}}
fn object(v:V)->R{let mut result=BTreeMap::new();for row in list(v)?{let mut pair=list(row)?;if pair.len()!=2{return Err("native computed object entry arity".into());}let value=pair.pop().ok_or("native computed object entry value")?;let key=pair.pop().ok_or("native computed object entry key")?;let V::Text(key)=key else{return Err("native computed object key".into());};if result.insert(key,value).is_some(){return Err("native duplicate computed object key".into());}}Ok(V::Record(result))}
fn merge(args:Vec<V>,replace:bool)->R{let mut result=BTreeMap::new();for arg in args{let V::Record(m)=arg else{return Err("native merge operand".into());};for(k,v)in m{if !replace&&result.get(&k).is_some_and(|old|old!=&v){return Err("native explicit field merge required".into());}result.insert(k,v);}}Ok(V::Record(result))}
fn length(v:V)->R{let len=match v{V::List(a)=>a.len(),V::Record(m)=>m.len(),V::Text(s)=>s.chars().count(),_=>return Err("native extent".into())};Ok(V::Int(i64::try_from(len).map_err(|_|"native extent overflow")?))}
fn exact_unsigned(v:&V)->Option<u64>{match v{V::Int(n)=>u64::try_from(*n).ok(),V::UInt(n)=>Some(*n),_=>None}}
#[derive(Clone,Copy)]struct Real{negative:bool,numerator:u128,denominator:u128,exponent:i32}
fn rational_parts(v:&V)->Result<Option<Real>,String>{
 let V::Record(fields)=v else{return Ok(None);};if !fields.contains_key("numerator"){return Ok(None);}
 if fields.len()!=2{return Err("native rational must have numerator and denominator".into());}
 let n=integer(fields.get("numerator").ok_or("native rational numerator")?)?;let d=exact_unsigned(fields.get("denominator").ok_or("native rational denominator")?).filter(|d|*d>0).ok_or("native positive rational denominator")?;
 let(mut a,mut b)=(n.unsigned_abs(),d);while b!=0{let r=a%b;a=b;b=r;}if a.max(1)!=1{return Err("native unreduced rational".into());}
 Ok(Some(Real{negative:n<0,numerator:n.unsigned_abs()as u128,denominator:d as u128,exponent:0}))
}
fn real_parts(v:&V)->Result<Option<Real>,String>{Ok(match v{
 V::Int(n)=>Some(Real{negative:*n<0,numerator:n.unsigned_abs()as u128,denominator:1,exponent:0}),V::UInt(n)=>Some(Real{negative:false,numerator:*n as u128,denominator:1,exponent:0}),
 V::Float(bits)=>{let value=f64::from_bits(*bits);if !value.is_finite(){return Err("native finite represented real required".into());}let e=((bits>>52)&0x7ff)as i32;let fraction=bits&((1u64<<52)-1);let(significand,exponent)=if e==0{(fraction,-1074)}else{(fraction|(1u64<<52),e-1023-52)};Some(Real{negative:bits>>63!=0&&significand!=0,numerator:significand as u128,denominator:1,exponent})},
 _=>rational_parts(v)?
})}
fn exact_real_order(a:&V,b:&V)->Result<std::cmp::Ordering,String>{
 use std::cmp::Ordering;let a=real_parts(a)?.ok_or("native represented real operand")?;let b=real_parts(b)?.ok_or("native represented real operand")?;
 if a.negative!=b.negative{return Ok(if a.negative{Ordering::Less}else{Ordering::Greater});}
 let left=a.numerator.checked_mul(b.denominator).ok_or("native exact-real cross product")?;let right=b.numerator.checked_mul(a.denominator).ok_or("native exact-real cross product")?;
 let order=if left==0||right==0{left.cmp(&right)}else{let lb=128-left.leading_zeros()as i32;let rb=128-right.leading_zeros()as i32;let magnitude=(lb+a.exponent).cmp(&(rb+b.exponent));if magnitude!=Ordering::Equal{magnitude}else if a.exponent>=b.exponent{left.checked_shl((a.exponent-b.exponent)as u32).ok_or("native exact-real alignment")?.cmp(&right)}else{left.cmp(&right.checked_shl((b.exponent-a.exponent)as u32).ok_or("native exact-real alignment")?)}};
 Ok(if a.negative{order.reverse()}else{order})
}
fn default_numeric_order(a:&V,b:&V)->Result<std::cmp::Ordering,String>{match(a,b){
 (V::Int(a),V::Int(b))=>Ok(a.cmp(b)),(V::UInt(a),V::UInt(b))=>Ok(a.cmp(b)),(V::Int(a),V::UInt(b))=>Ok(i128::from(*a).cmp(&i128::from(*b))),(V::UInt(a),V::Int(b))=>Ok(i128::from(*a).cmp(&i128::from(*b))),
 (V::Float(a),V::Float(b))=>f64::from_bits(*a).partial_cmp(&f64::from_bits(*b)).ok_or_else(||"native finite floating comparison".into()),
 (V::Record(_),V::Record(_)) if rational_parts(a)?.is_some()&&rational_parts(b)?.is_some()=>exact_real_order(a,b),
 _=>Err("native comparison requires applicable exact typed operands".into())
}}
fn compare(op:&str,a:V,b:V,exact_real:bool)->R{use std::cmp::Ordering;Ok(V::Bool(match op{"eq"=>a==b,"ne"=>a!=b,"in"=>list(b)?.contains(&a),"lt"|"le"|"gt"|"ge"=>{let order=if exact_real{exact_real_order(&a,&b)?}else{default_numeric_order(&a,&b)?};match op{"lt"=>order==Ordering::Less,"le"=>order!=Ordering::Greater,"gt"=>order==Ordering::Greater,_=>order!=Ordering::Less}},_=>return Err("native comparison".into())}))}
fn integer_op(op:&str,a:V,b:V)->R{let a=integer(&a)?;let b=integer(&b)?;let n=match op{"add"=>a.checked_add(b),"sub"=>a.checked_sub(b),"mul"=>a.checked_mul(b),_=>return Err("native integer operator".into())}.ok_or("native signed integer overflow")?;Ok(V::Int(n))}
fn iterate(mut state:V,maximum:V,mut condition:impl FnMut(V,i64)->R,mut body:impl FnMut(V,i64)->R)->R{
 let max=integer(&maximum)?;if max<0{return Err("native iterate maximum".into());}let mut index=0i64;
 loop{let running=truth(&condition(state.clone(),index)?)?;if !running||index==max{return Ok(record(vec![("state",state),("iterations",V::Int(index)),("complete",V::Bool(!running))]));}state=body(state,index)?;index=index.checked_add(1).ok_or("native iteration overflow")?;}
}
fn fold(v:V,mut acc:V,mut f:impl FnMut(V,i64,V)->R)->R{for (i,x) in list(v)?.into_iter().enumerate(){acc=f(x,i64::try_from(i).map_err(|_|"native index overflow")?,acc)?;}Ok(acc)}
fn map(v:V,mut f:impl FnMut(V,i64)->R)->R{let mut out=vec![];for (i,x) in list(v)?.into_iter().enumerate(){out.push(f(x,i64::try_from(i).map_err(|_|"native index overflow")?)?);}Ok(V::List(out))}
fn filter(v:V,mut f:impl FnMut(V,i64)->R)->R{let mut out=vec![];for (i,x) in list(v)?.into_iter().enumerate(){if truth(&f(x.clone(),i64::try_from(i).map_err(|_|"native index overflow")?)?)?{out.push(x);}}Ok(V::List(out))}
fn range(a:V,b:V)->R{let a=integer(&a)?;let b=integer(&b)?;let n=usize::try_from(b.checked_sub(a).ok_or("native range overflow")?).map_err(|_|"native range")?;let mut out=Vec::new();out.try_reserve_exact(n).map_err(|_|"native range allocation")?;for x in a..b{out.push(V::Int(x));}Ok(V::List(out))}
fn concat(a:Vec<V>)->R{if a.iter().all(|v|matches!(v,V::Text(_))){let mut s=String::new();for v in a{if let V::Text(v)=v{s.push_str(&v);}}return Ok(V::Text(s));}let mut out=vec![];for v in a{out.extend(list(v)?);}Ok(V::List(out))}
fn sort(v:V,mut key:impl FnMut(V,i64)->R,unique:bool)->R{let mut rows=vec![];for (i,x) in list(v)?.into_iter().enumerate(){let k=integer(&key(x.clone(),i64::try_from(i).map_err(|_|"native index overflow")?)?)?;rows.push((k,i,x));}rows.sort_by_key(|r|(r.0,r.1));if unique{rows.dedup_by_key(|r|r.0);}Ok(V::List(rows.into_iter().map(|r|r.2).collect()))}
"#;
fn quoted(s:&str)->String{format!("{s:?}")}
fn literal(v:&Value)->Result<String,String>{Ok(match v{
 Value::Null=>"V::Null".into(),Value::Bool(b)=>format!("V::Bool({b})"),Value::String(s)=>format!("V::Text({}.to_owned())",quoted(s)),
 Value::Number(n)=>if let Some(i)=n.as_i64(){format!("V::Int({i}i64)")}else if let Some(i)=n.as_u64(){format!("V::UInt({i}u64)")}else{let v=n.as_f64().filter(|v|v.is_finite()).ok_or("E_TYPE: Rust source finite JSON number")?;format!("V::Float({}u64)",if v==0.0{0}else{v.to_bits()})},
 Value::Array(a)=>format!("V::List(vec![{}])",a.iter().map(literal).collect::<Result<Vec<_>,_>>()?.join(",")),
 Value::Object(o)=>format!("record(vec![{}])",o.iter().map(|(k,v)|Ok(format!("({}, {})",quoted(k),literal(v)?))).collect::<Result<Vec<_>,String>>()?.join(","))
})}
struct Emitter{names:BTreeMap<String,String>,serial:u64}
impl Emitter{
 fn fresh(&mut self)->String{self.serial+=1;format!("v{}",self.serial)}
 fn expression(&mut self,n:&Value,env:&BTreeMap<String,String>,depth:usize)->Result<String,String>{
  if depth>256{return Err("E_RESOURCE: Rust backend source stack".into());}let d=depth+1;
  let op=n["op"].as_str().ok_or("E_TYPE: Rust source expression")?;
  Ok(match op{
   "const"=>literal(&n["value"])?,
   "input"=>format!("get(input,{})?",quoted(n["path"].as_str().unwrap_or(""))),
   "var"=>format!("{}.clone()",env.get(n["name"].as_str().ok_or("E_SCOPE: Rust binding")?).ok_or("E_SCOPE: Rust binding unavailable")?),
   "get"=>{if n.get("default").is_some(){return Err("E_UNSUPPORTED: default Rust path".into());}format!("get(&({}),{})?",self.expression(&n["value"],env,d)?,quoted(n["path"].as_str().ok_or("E_TYPE: Rust path")?))},
   "at"=>format!("at({}, {})?",self.expression(&n["value"],env,d)?,self.expression(&n["key"],env,d)?),
   "length"=>format!("length({})?",self.expression(&n["value"],env,d)?),
   "keys"|"entries"=>format!("{op}({})?",self.expression(&n["value"],env,d)?),
   "object"=>format!("object({})?",self.expression(&n["entries"],env,d)?),
   "merge"=>{let args=n["args"].as_array().ok_or("E_TYPE: Rust object merge operands")?.iter().map(|v|self.expression(v,env,d)).collect::<Result<Vec<_>,_>>()?.join(",");format!("merge(vec![{args}],{})?",n["replace"]==true)},
   "match"=>format!("pattern_result({},&({}))?",self.expression(&n["value"],env,d)?,literal(&n["pattern"])?),
   "range"=>format!("range({}, {})?",self.expression(&n["start"],env,d)?,self.expression(&n["end"],env,d)?),
   "array"|"concat"=>{let v=if op=="array"{&n["items"]}else{&n["args"]};let a=v.as_array().ok_or("E_TYPE: Rust array operands")?.iter().map(|v|self.expression(v,env,d)).collect::<Result<Vec<_>,_>>()?.join(",");if op=="array"{format!("V::List(vec![{a}])")}else{format!("concat(vec![{a}])?")}},
   "record"=>{let a=n["fields"].as_object().ok_or("E_TYPE: Rust record fields")?.iter().map(|(k,v)|Ok(format!("({}, {})",quoted(k),self.expression(v,env,d)?))).collect::<Result<Vec<_>,String>>()?.join(",");format!("record(vec![{a}])")},
   "if"=>format!("if truth(&({}))? {{ {} }} else {{ {} }}",self.expression(&n["condition"],env,d)?,self.expression(&n["then"],env,d)?,self.expression(&n["else"],env,d)?),
   "assert"=>{let code=match n.get("code"){None=>"required owned constraint",Some(v)=>v.as_str().ok_or("E_TYPE: Rust owned predicate identifier")?};format!("{{if !truth(&({}))?{{return Err({}.to_owned());}} {}}}",self.expression(&n["condition"],env,d)?,quoted(code),self.expression(&n["value"],env,d)?)},
   "iterate"=>{let initial=self.expression(&n["initial"],env,d)?;let maximum=self.expression(&n["maximum"],env,d)?;
    let state=n["stateName"].as_str().unwrap_or("state");let index=n["indexName"].as_str().unwrap_or("iteration");if state.is_empty()||index.is_empty()||state==index{return Err("E_TYPE: distinct iterate state/index bindings".into());}
    let mut local=env.clone();let s=self.fresh();let i=self.fresh();let raw=self.fresh();local.insert(state.into(),s.clone());local.insert(index.into(),i.clone());let condition=self.expression(&n["condition"],&local,d)?;let body=self.expression(&n["body"],&local,d)?;
    format!("iterate({initial},{maximum},|{s},{raw}|{{let {i}=V::Int({raw});Ok({condition})}},|{s},{raw}|{{let {i}=V::Int({raw});Ok({body})}})?")},
   "compare"|"integer"=>{let a=n["args"].as_array().filter(|a|a.len()==2).ok_or("E_TYPE: Rust binary operands")?;let operator=n["operator"].as_str().ok_or("E_TYPE: Rust operation")?;let left=self.expression(&a[0],env,d)?;let right=self.expression(&a[1],env,d)?;
    if op=="compare"{if !matches!(operator,"eq"|"ne"|"in")&&n.get("numeric").is_some()&&n["numeric"]!="exact-real"{return Err("E_TYPE: exact Rust comparison policy".into());}format!("compare({}, {left}, {right}, {})?",quoted(operator),n["numeric"]=="exact-real")}else{format!("integer_op({}, {left}, {right})?",quoted(operator))}},
   "and"|"or"=>{let terms=n["items"].as_array().ok_or("E_TYPE: Rust logical operands")?.iter().map(|v|Ok(format!("truth(&({}))?",self.expression(v,env,d)?))).collect::<Result<Vec<_>,String>>()?;format!("V::Bool({})",if terms.is_empty(){(op=="and").to_string()}else{terms.join(if op=="and"{" && "}else{" || "})})},
   "not"=>format!("V::Bool(!truth(&({}))?)",self.expression(&n["value"],env,d)?),
   "let"=>{let mut scope=env.clone();let mut result=String::from("{ ");for b in n["bindings"].as_array().ok_or("E_TYPE: Rust lexical block")?{let value=self.expression(&b["value"],&scope,d)?;let name=self.fresh();result.push_str(&format!("let {name}={value};"));scope.insert(b["name"].as_str().ok_or("E_SCOPE: Rust name")?.into(),name);}result.push_str(&self.expression(&n["body"],&scope,d)?);result.push_str(" }");result},
   "fold"|"map"|"filter"|"sort"|"unique"=>{
    let values=self.expression(&n["value"],env,d)?;let item=self.fresh();let raw_index=self.fresh();let index=self.fresh();let mut scope=env.clone();scope.insert(n["itemName"].as_str().unwrap_or("item").into(),item.clone());scope.insert(n["indexName"].as_str().unwrap_or("index").into(),index.clone());
    if op=="fold"{let initial=self.expression(&n["initial"],env,d)?;let acc=self.fresh();scope.insert(n["accumulatorName"].as_str().unwrap_or("acc").into(),acc.clone());let body=self.expression(&n["body"],&scope,d)?;format!("fold({values},{initial},|{item},{raw_index},{acc}|{{let {index}=V::Int({raw_index});Ok({body})}})?")}
    else if matches!(op,"sort"|"unique"){if n["order"]!="numeric"{return Err("E_UNSUPPORTED: Rust canonical order".into());}let body=self.expression(&n["key"],&scope,d)?;format!("sort({values},|{item},{raw_index}|{{let {index}=V::Int({raw_index});Ok({body})}}, {})?",op=="unique")}
    else{let body=self.expression(&n["body"],&scope,d)?;format!("{op}({values},|{item},{raw_index}|{{let {index}=V::Int({raw_index});Ok({body})}})?")}
   },
   "call"=>{let f=self.names.get(n["name"].as_str().ok_or("E_SCOPE: Rust callable")?).ok_or("E_DEPENDENCY: Rust callable")?.clone();let args=n["args"].as_array().ok_or("E_TYPE: Rust call args")?.iter().map(|x|self.expression(x,env,d)).collect::<Result<Vec<_>,_>>()?;format!("{f}(input{})?",if args.is_empty(){String::new()}else{format!(",{}",args.join(","))})},
   _=>return Err(format!("E_UNSUPPORTED: Rust lowering for {op}")),
  })
 }
}
pub fn compile(host:&dyn HostSemantics,program:&Value)->Result<String,String>{compile_partition(host,program,&BTreeMap::new(),false,&[])}
pub fn compile_partition(host:&dyn HostSemantics,program:&Value,ports:&BTreeMap<String,String>,child:bool,root_modules:&[String])->Result<String,String>{
 host.pure_closed(program)?;
 let functions=required(program,"functions")?.as_object().ok_or("E_TYPE: Rust native functions")?;
 let mut emitter=Emitter{names:functions.keys().enumerate().map(|(i,k)|(k.clone(),format!("mechanism{i}"))).collect(),serial:0};
 let mut code=if child{"use super::*;\n".to_owned()}else{String::from(RUNTIME)};
 if !child{for module in root_modules{if !module.bytes().all(|b|b.is_ascii_alphanumeric()||b==b'_'){return Err("E_SCOPE: Rust partition module identity".into());}code.push_str(&format!("mod {module};\n"));}}
 for (name,function) in functions{
  let id=emitter.names[name].clone();let mut args=vec!["input:&V".to_owned()];let mut env=BTreeMap::new();
  for p in function["parameters"].as_array().ok_or("E_TYPE: Rust native parameters")?{let alias=emitter.fresh();env.insert(p.as_str().ok_or("E_TYPE: Rust parameter")?.into(),alias.clone());args.push(format!("{alias}:V"));}
  let body=if let Some(target)=ports.get(name){if args.len()!=2||!target.bytes().all(|b|b.is_ascii_alphanumeric()||b==b'_'){return Err("E_TYPE: exact one-record Rust source port".into());}let arg=args[1].strip_suffix(":V").ok_or("E_INTEGRITY: Rust port argument")?;format!("{}::{target}::solve(&{arg})?",if child{"super"}else{"self"})}else{emitter.expression(&function["body"],&env,0)?};code.push_str(&format!("fn {id}({})->R{{Ok({body})}}\n",args.join(",")));
 }
 let body=emitter.expression(&program["body"],&BTreeMap::new(),0)?;
 code.push_str(&format!("pub fn solve(input:&V)->R{{Ok({body})}}\n"));
 Ok(code)
}
