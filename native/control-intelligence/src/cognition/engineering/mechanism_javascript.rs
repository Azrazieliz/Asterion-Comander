//! Generic JavaScript lowering of pure native program control/data flow.
//! Browser-side code has no network, ambient data, or model dependency.
use super::{analysis,required};use serde_json::Value;use std::collections::BTreeMap;
const RUNTIME:&str=r#"
const M={
 arr:(...v)=>v,
 rec:(...pairs)=>Object.fromEntries(Array.from({length:pairs.length/2},(_,i)=>[pairs[2*i],pairs[2*i+1]])),
 list(v){if(!Array.isArray(v))throw new TypeError('native collection');return v;},
 truth(v){if(typeof v!=='boolean')throw new TypeError('native boolean');return v;},
 integer(v){if(!Number.isSafeInteger(v))throw new TypeError('native exact JS integer');return v;},
 get(v,path){if(path==='')return v;if(!path.startsWith('/'))throw new TypeError('native path');for(const encoded of path.slice(1).split('/')){const key=encoded.replaceAll('~1','/').replaceAll('~0','~');if(v===null||typeof v!=='object'||!Object.hasOwn(v,key))throw new TypeError('native path '+path);v=v[key];}return v;},
 at(v,key){if(v===null||typeof v!=='object'||!Object.hasOwn(v,key))throw new TypeError('native index');return v[key];},
 length(v){if(Array.isArray(v))return v.length;if(typeof v==='string')return [...v].length;if(v!==null&&typeof v==='object')return Object.keys(v).length;throw new TypeError('native extent');},
 canonical(v){if(v===null||typeof v!=='object')return JSON.stringify(v);if(Array.isArray(v))return '['+v.map(x=>M.canonical(x)).join(',')+']';return '{'+Object.keys(v).sort().map(k=>JSON.stringify(k)+':'+M.canonical(v[k])).join(',')+'}';},
 equal(a,b){return M.canonical(a)===M.canonical(b);},
 cmp(op,a,b){if(op==='eq')return M.equal(a,b);if(op==='ne')return !M.equal(a,b);if(op==='in')return M.list(b).some(v=>M.equal(v,a));let x=M.integer(a),y=M.integer(b);if(op==='lt')return x<y;if(op==='le')return x<=y;if(op==='gt')return x>y;if(op==='ge')return x>=y;throw new TypeError('native comparison');},
 integerOp(op,a,b){let x=M.integer(a),y=M.integer(b);return M.integer(op==='add'?x+y:op==='sub'?x-y:op==='mul'?x*y:NaN);},
 fold(v,a,f){M.list(v).forEach((item,index)=>{a=f(item,index,a)});return a;},
 map:(v,f)=>M.list(v).map(f),filter:(v,f)=>M.list(v).filter((x,i)=>M.truth(f(x,i))),
 range(a,b){a=M.integer(a);b=M.integer(b);if(a>b)throw new TypeError('native range');return Array.from({length:b-a},(_,i)=>a+i);},
 concat(...v){if(v.every(x=>typeof x==='string'))return v.join('');return v.flatMap(x=>M.list(x));},
 sort(v,key,unique){const rows=M.list(v).map((value,index)=>({value,index,key:M.integer(key(value,index))}));rows.sort((a,b)=>a.key-b.key||a.index-b.index);return rows.filter((row,i)=>!unique||!i||rows[i-1].key!==row.key).map(r=>r.value);}
};
"#;
// The same expression emitter supports a second exact, signed-64-bit
// platform representation. This is general compiler infrastructure, not a
// graph or application-specific operator vocabulary.
const RUNTIME_I64:&str=r#"
const M={
 arr:(...v)=>v,
 rec:(...pairs)=>Object.fromEntries(Array.from({length:pairs.length/2},(_,i)=>[pairs[2*i],pairs[2*i+1]])),
 list(v){if(!Array.isArray(v))throw new TypeError('native collection');return v;},
 truth(v){if(typeof v!=='boolean')throw new TypeError('native boolean');return v;},
 integer(v){if(typeof v!=='bigint'||v<-(1n<<63n)||v>(1n<<63n)-1n)throw new TypeError('native signed integer overflow or type');return v;},
 get(v,path){if(path==='')return v;if(!path.startsWith('/'))throw new TypeError('native path');for(const encoded of path.slice(1).split('/')){const key=encoded.replaceAll('~1','/').replaceAll('~0','~');if(v===null||typeof v!=='object'||!Object.hasOwn(v,key))throw new TypeError('native path '+path);v=v[key];}return v;},
 at(v,key){if(v===null||typeof v!=='object'||!Object.hasOwn(v,key))throw new TypeError('native index');return v[key];},
 length(v){if(Array.isArray(v))return BigInt(v.length);if(typeof v==='string')return BigInt([...v].length);if(v!==null&&typeof v==='object')return BigInt(Object.keys(v).length);throw new TypeError('native extent');},
 canonical(v){if(typeof v==='bigint')return 'i:'+M.integer(v).toString();if(v===null||typeof v!=='object')return JSON.stringify(v);if(Array.isArray(v))return '['+v.map(x=>M.canonical(x)).join(',')+']';return '{'+Object.keys(v).sort().map(k=>JSON.stringify(k)+':'+M.canonical(v[k])).join(',')+'}';},
 equal(a,b){return M.canonical(a)===M.canonical(b);},
 cmp(op,a,b){if(op==='eq')return M.equal(a,b);if(op==='ne')return !M.equal(a,b);if(op==='in')return M.list(b).some(v=>M.equal(v,a));let x=M.integer(a),y=M.integer(b);if(op==='lt')return x<y;if(op==='le')return x<=y;if(op==='gt')return x>y;if(op==='ge')return x>=y;throw new TypeError('native comparison');},
 integerOp(op,a,b){let x=M.integer(a),y=M.integer(b);if(op==='add')return M.integer(x+y);if(op==='sub')return M.integer(x-y);if(op==='mul')return M.integer(x*y);throw new TypeError('native integer operator');},
 fold(v,a,f){M.list(v).forEach((item,index)=>{a=f(item,BigInt(index),a)});return a;},
 map:(v,f)=>M.list(v).map((x,i)=>f(x,BigInt(i))),filter:(v,f)=>M.list(v).filter((x,i)=>M.truth(f(x,BigInt(i)))),
 range(a,b){a=M.integer(a);b=M.integer(b);if(a>b)throw new TypeError('native range');const r=[];for(let i=a;i<b;i++)r.push(i);return r;},
 concat(...v){if(v.every(x=>typeof x==='string'))return v.join('');return v.flatMap(x=>M.list(x));},
 sort(v,key,unique){const rows=M.list(v).map((value,index)=>({value,index,key:M.integer(key(value,BigInt(index)))}));rows.sort((a,b)=>a.key<b.key?-1:a.key>b.key?1:a.index-b.index);return rows.filter((row,i)=>!unique||!i||rows[i-1].key!==row.key).map(r=>r.value);}
};
"#;
fn exact_literal(v:&Value)->Result<String,String>{Ok(match v{
 Value::Number(n)=>format!("{}n",n.as_i64().ok_or("E_TYPE: JavaScript signed integer source literal")?),
 Value::Array(a)=>format!("M.arr({})",a.iter().map(exact_literal).collect::<Result<Vec<_>,_>>()?.join(",")),
 Value::Object(o)=>format!("M.rec({})",o.iter().map(|(k,x)|Ok(format!("{},{}",quoted(k),exact_literal(x)?))).collect::<Result<Vec<_>,String>>()?.join(",")),
 _=>v.to_string()
})}
fn quoted(s:&str)->String{serde_json::to_string(s).unwrap()}
fn literal(v:&Value)->Result<String,String>{if let Some(n)=v.as_i64(){if n.unsigned_abs()>9_007_199_254_740_991{return Err("E_TYPE: JavaScript exact integer source extent".into());}}else if v.is_number(){return Err("E_TYPE: JavaScript mechanism numeric projection".into());}if let Some(a)=v.as_array(){for x in a{literal(x)?;}}if let Some(o)=v.as_object(){for x in o.values(){literal(x)?;}}Ok(v.to_string())}
struct Emitter{names:BTreeMap<String,String>,serial:u64,exact_i64:bool}
impl Emitter{
 fn fresh(&mut self)->String{self.serial+=1;format!("v{}",self.serial)}
 fn expression(&mut self,node:&Value,env:&BTreeMap<String,String>,depth:usize)->Result<String,String>{
  if depth>256{return Err("E_RESOURCE: generic JavaScript source stack extent".into());}
  let op=node["op"].as_str().ok_or("E_TYPE: JavaScript mechanism expression")?;let d=depth+1;
  let result=match op{
   "const"=>if self.exact_i64{exact_literal(&node["value"])?}else{literal(&node["value"])?},
   "input"=>format!("M.get(input,{})",quoted(node["path"].as_str().unwrap_or(""))),
   "var"=>env.get(node["name"].as_str().ok_or("E_TYPE: JavaScript native binding")?).cloned().ok_or("E_SCOPE: JavaScript binding absent")?,
   "get"=>{if node.get("default").is_some(){return Err("E_UNSUPPORTED: JavaScript default path semantics".into());}format!("M.get({},{})",self.expression(&node["value"],env,d)?,quoted(node["path"].as_str().ok_or("E_TYPE: JS path")?))},
   "at"=>format!("M.at({},{})",self.expression(&node["value"],env,d)?,self.expression(&node["key"],env,d)?),
   "length"=>format!("M.length({})",self.expression(&node["value"],env,d)?),
   "range"=>format!("M.range({},{})",self.expression(&node["start"],env,d)?,self.expression(&node["end"],env,d)?),
   "array"|"concat"=>{let values=if op=="array"{&node["items"]}else{&node["args"]};let args=values.as_array().ok_or("E_TYPE: JavaScript list operands")?.iter().map(|v|self.expression(v,env,d)).collect::<Result<Vec<_>,_>>()?;format!("M.{}({})",if op=="array"{"arr"}else{"concat"},args.join(","))},
   "record"=>{let fields=node["fields"].as_object().ok_or("E_TYPE: JavaScript record fields")?;let args=fields.iter().map(|(k,v)|Ok(format!("{},{}",quoted(k),self.expression(v,env,d)?))).collect::<Result<Vec<_>,String>>()?;format!("M.rec({})",args.join(","))},
   "if"=>format!("(M.truth({})?({}):({}))",self.expression(&node["condition"],env,d)?,self.expression(&node["then"],env,d)?,self.expression(&node["else"],env,d)?),
   "compare"|"integer"=>{let args=node["args"].as_array().filter(|v|v.len()==2).ok_or("E_TYPE: JavaScript binary operands")?;format!("M.{}({},{},{})",if op=="compare"{"cmp"}else{"integerOp"},quoted(node["operator"].as_str().ok_or("E_TYPE: JavaScript binary operator")?),self.expression(&args[0],env,d)?,self.expression(&args[1],env,d)?)},
   "and"|"or"=>{let terms=node["items"].as_array().ok_or("E_TYPE: JavaScript boolean operands")?.iter().map(|v|Ok(format!("M.truth({})",self.expression(v,env,d)?))).collect::<Result<Vec<_>,String>>()?;if terms.is_empty(){(op=="and").to_string()}else{format!("({})",terms.join(if op=="and"{"&&"}else{"||"}))}},
   "not"=>format!("(!M.truth({}))",self.expression(&node["value"],env,d)?),
   "let"=>{let mut local=env.clone();let mut body=String::new();for row in node["bindings"].as_array().ok_or("E_TYPE: JavaScript lexical block")?{let value=self.expression(&row["value"],&local,d)?;let name=self.fresh();body.push_str(&format!("const {name}={value};"));local.insert(row["name"].as_str().ok_or("E_TYPE: lexical symbol")?.into(),name);}
    let value=self.expression(&node["body"],&local,d)?;format!("(()=>{{{body}return {value};}})()")},
   "fold"|"map"|"filter"|"sort"|"unique"=>{
    let values=self.expression(&node["value"],env,d)?;let initial=if op=="fold"{Some(self.expression(&node["initial"],env,d)?)}else{None};
    let mut local=env.clone();let item=self.fresh();let i=self.fresh();local.insert(node["itemName"].as_str().unwrap_or("item").into(),item.clone());local.insert(node["indexName"].as_str().unwrap_or("index").into(),i.clone());
    if let Some(initial)=initial{let acc=self.fresh();local.insert(node["accumulatorName"].as_str().unwrap_or("acc").into(),acc.clone());let body=self.expression(&node["body"],&local,d)?;format!("M.fold({values},{initial},({item},{i},{acc})=>({body}))")}
    else if matches!(op,"sort"|"unique"){if node["order"]!="numeric"{return Err("E_UNSUPPORTED: JS canonical ordering".into());}let key=self.expression(&node["key"],&local,d)?;format!("M.sort({values},({item},{i})=>({key}),{})",op=="unique")}
    else{let body=self.expression(&node["body"],&local,d)?;format!("M.{op}({values},({item},{i})=>({body}))")}
   },
   "call"=>{let symbol=node["name"].as_str().ok_or("E_TYPE: JS function name")?;let function=self.names.get(symbol).cloned().ok_or("E_DEPENDENCY: JS generated function")?;
    let args=node["args"].as_array().ok_or("E_TYPE: JS call arguments")?.iter().map(|v|self.expression(v,env,d)).collect::<Result<Vec<_>,_>>()?;format!("{function}(input{})",if args.is_empty(){String::new()}else{format!(",{}",args.join(","))})},
   _=>return Err(format!("E_UNSUPPORTED: generic JavaScript lowering for {op}")),
  };Ok(result)
 }
}
fn compile_mode(program:&Value,exact_i64:bool,module:bool)->Result<String,String>{
 analysis::pure_closed(program)?;
 let functions=required(program,"functions")?.as_object().ok_or("E_TYPE: JS mechanism functions")?;
 let mut emitter=Emitter{names:functions.keys().enumerate().map(|(i,k)|(k.clone(),format!("mechanism{i}"))).collect(),serial:0,exact_i64};
 let mut code=if exact_i64{RUNTIME_I64}else{RUNTIME}.to_owned();
 for(name,function)in functions{
  let id=emitter.names[name].clone();let mut env=BTreeMap::new();let mut params=vec!["input".to_owned()];
  for p in function["parameters"].as_array().ok_or("E_TYPE: JS function parameters")?{let symbol=emitter.fresh();env.insert(p.as_str().ok_or("E_TYPE: JS parameter name")?.into(),symbol.clone());params.push(symbol);}
  let body=emitter.expression(&function["body"],&env,0)?;code.push_str(&format!("function {id}({}){{return {body};}}\n",params.join(",")));
 }
 let body=emitter.expression(&program["body"],&BTreeMap::new(),0)?;
 code.push_str(&format!("{}function solve(input){{return {body};}}\n",if module{"export "}else{""}));
 Ok(code)
}

pub(super) fn compile(program:&Value)->Result<String,String>{compile_mode(program,false,true)}
pub(super) fn compile_exact_i64_script(program:&Value)->Result<String,String>{compile_mode(program,true,false)}
