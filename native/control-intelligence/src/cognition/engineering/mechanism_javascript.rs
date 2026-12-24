//! Generic JavaScript lowering of pure native program control/data flow.
//! Browser-side code has no network, ambient data, or model dependency.
use super::{analysis,required};use serde_json::Value;use std::collections::BTreeMap;
const RUNTIME:&str=r#"
const M={
 arr:(...v)=>v,
 rec:(...pairs)=>Object.fromEntries(Array.from({length:pairs.length/2},(_,i)=>[pairs[2*i],pairs[2*i+1]])),
 list(v){if(!Array.isArray(v))throw new TypeError('native collection');return v;},
 truth(v){if(typeof v!=='boolean')throw new TypeError('native boolean');return v;},
 require(v,f,code){if(!M.truth(v))throw new Error('E_PREDICATE: '+code);return f();},
 integer(v){if(!Number.isSafeInteger(v))throw new TypeError('native exact JS integer');return v;},
 get(v,path){if(path==='')return v;if(!path.startsWith('/'))throw new TypeError('native path');for(const encoded of path.slice(1).split('/')){const key=encoded.replaceAll('~1','/').replaceAll('~0','~');if(v===null||typeof v!=='object'||!Object.hasOwn(v,key))throw new TypeError('native path '+path);v=v[key];}return v;},
 at(v,key){if(v===null||typeof v!=='object'||!Object.hasOwn(v,key))throw new TypeError('native index');return v[key];},
 length(v){if(Array.isArray(v))return v.length;if(typeof v==='string')return [...v].length;if(v!==null&&typeof v==='object')return Object.keys(v).length;throw new TypeError('native extent');},
 canonical(v){if(v===null||typeof v!=='object')return JSON.stringify(v);if(Array.isArray(v))return '['+v.map(x=>M.canonical(x)).join(',')+']';return '{'+Object.keys(v).sort().map(k=>JSON.stringify(k)+':'+M.canonical(v[k])).join(',')+'}';},
 equal(a,b){return M.canonical(a)===M.canonical(b);},
 cmp(op,a,b){if(op==='eq')return M.equal(a,b);if(op==='ne')return !M.equal(a,b);if(op==='in')return M.list(b).some(v=>M.equal(v,a));let x=M.integer(a),y=M.integer(b);if(op==='lt')return x<y;if(op==='le')return x<=y;if(op==='gt')return x>y;if(op==='ge')return x>=y;throw new TypeError('native comparison');},
 integerOp(op,a,b){let x=M.integer(a),y=M.integer(b);if(op==='div'||op==='rem'){if(y===0)throw new RangeError('native integer zero divisor');const A=BigInt(x),B=BigInt(y);let r=op==='div'?A/B:A%B;if(op==='rem'&&r<0n)r=B<0n?r-B:r+B;return M.integer(Number(r));}return M.integer(op==='add'?x+y:op==='sub'?x-y:op==='mul'?x*y:NaN);},
 fold(v,a,f){M.list(v).forEach((item,index)=>{a=f(item,index,a)});return a;},
 iterate(state,maximum,condition,body){maximum=M.integer(maximum);if(maximum<0)throw new RangeError('native iterate maximum');for(let index=0;;index++){const active=M.truth(condition(state,index));if(!active||index===maximum)return M.rec('state',state,'iterations',index,'complete',!active);state=body(state,index);}},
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
 require(v,f,code){if(!M.truth(v))throw new Error('E_PREDICATE: '+code);return f();},
 integer(v){if(typeof v!=='bigint'||v<-(1n<<63n)||v>(1n<<63n)-1n)throw new TypeError('native signed integer overflow or type');return v;},
 numeric(v){if(typeof v==='bigint')return M.integer(v);if(typeof v==='number'&&Number.isFinite(v))return v;throw new TypeError('native finite numeric operand');},
 real(v){return Number(M.numeric(v));},
 arithmeticOp(op,...values){const a=values.map(M.real);let r;
  if(op==='add'){r=0;for(const x of a)r+=x;}else if(op==='mul'){r=1;for(const x of a)r*=x;}
  else if(['sub','div','pow','atan2'].includes(op)){if(a.length!==2)throw new TypeError('native binary arithmetic arity');const [x,y]=a;if(op==='sub')r=x-y;else if(op==='div')r=x/y;else if(op==='pow')r=Math.pow(x,y);else{if(x===0&&y===0)throw new RangeError('native atan2 origin');r=Math.atan2(x,y);}}
  else if(op==='min'||op==='max'){if(!a.length)throw new TypeError('native empty reduction');r=a[0];for(const v of a.slice(1))r=op==='min'?Math.min(r,v):Math.max(r,v);}
  else{if(!a.length)throw new TypeError('native unary operand');const x=a[0];if(op==='neg')r=-x;else if(op==='abs')r=Math.abs(x);else if(op==='sqrt')r=Math.sqrt(x);else if(op==='sin')r=Math.sin(x);else if(op==='cos')r=Math.cos(x);else if(op==='exp')r=Math.exp(x);else if(op==='log')r=Math.log(x);else if(op==='acos'){if(a.length!==1)throw new TypeError('native acos arity');r=Math.acos(x);}else if(op==='floor')r=Math.floor(x);else if(op==='ceil')r=Math.ceil(x);else throw new TypeError('native binary64 operator');}
  if(!Number.isFinite(r))throw new RangeError('native nonfinite arithmetic');return r;},

 get(v,path){if(path==='')return v;if(!path.startsWith('/'))throw new TypeError('native path');for(const encoded of path.slice(1).split('/')){const key=encoded.replaceAll('~1','/').replaceAll('~0','~');if(v===null||typeof v!=='object'||!Object.hasOwn(v,key))throw new TypeError('native path '+path);v=v[key];}return v;},
 at(v,key){if(v===null||typeof v!=='object'||!Object.hasOwn(v,key))throw new TypeError('native index');return v[key];},
 length(v){if(Array.isArray(v))return BigInt(v.length);if(typeof v==='string')return BigInt([...v].length);if(v!==null&&typeof v==='object')return BigInt(Object.keys(v).length);throw new TypeError('native extent');},
 canonical(v){if(typeof v==='bigint')return 'i:'+M.integer(v).toString();if(typeof v==='number')return 'f:'+M.real(v).toString();if(v===null||typeof v!=='object')return JSON.stringify(v);if(Array.isArray(v))return '['+v.map(x=>M.canonical(x)).join(',')+']';return '{'+Object.keys(v).sort().map(k=>JSON.stringify(k)+':'+M.canonical(v[k])).join(',')+'}';},
 equal(a,b){return M.canonical(a)===M.canonical(b);},
 cmp(op,a,b,exact=false){if(op==='eq')return M.equal(a,b);if(op==='ne')return !M.equal(a,b);if(op==='in')return M.list(b).some(v=>M.equal(v,a));const x=M.numeric(a),y=M.numeric(b);if(!exact&&typeof x!==typeof y)throw new TypeError('native default comparison requires same numeric type');if(op==='lt')return x<y;if(op==='le')return x<=y;if(op==='gt')return x>y;if(op==='ge')return x>=y;throw new TypeError('native comparison');},
 integerOp(op,a,b){let x=M.integer(a),y=M.integer(b);if(op==='add')return M.integer(x+y);if(op==='sub')return M.integer(x-y);if(op==='mul')return M.integer(x*y);if(op==='div'||op==='rem'){if(y===0n||(op==='div'&&x===-(1n<<63n)&&y===-1n))throw new RangeError('native integer divisor');let r=op==='div'?x/y:x%y;if(op==='rem'&&r<0n)r=y<0n?r-y:r+y;return M.integer(r);}throw new TypeError('native integer operator');},
 fold(v,a,f){M.list(v).forEach((item,index)=>{a=f(item,BigInt(index),a)});return a;},
 iterate(state,maximum,condition,body){maximum=M.integer(maximum);if(maximum<0n)throw new RangeError('native iterate maximum');for(let index=0n;;index++){const active=M.truth(condition(state,index));if(!active||index===maximum)return M.rec('state',state,'iterations',index,'complete',!active);state=body(state,index);}},
 map:(v,f)=>M.list(v).map((x,i)=>f(x,BigInt(i))),filter:(v,f)=>M.list(v).filter((x,i)=>M.truth(f(x,BigInt(i)))),
 range(a,b){a=M.integer(a);b=M.integer(b);if(a>b)throw new TypeError('native range');const r=[];for(let i=a;i<b;i++)r.push(i);return r;},
 concat(...v){if(v.every(x=>typeof x==='string'))return v.join('');return v.flatMap(x=>M.list(x));},
 sort(v,key,unique){const rows=M.list(v).map((value,index)=>({value,index,key:M.integer(key(value,BigInt(index)))}));rows.sort((a,b)=>a.key<b.key?-1:a.key>b.key?1:a.index-b.index);return rows.filter((row,i)=>!unique||!i||rows[i-1].key!==row.key).map(r=>r.value);}
};
"#;
// Strict TypeScript recursive value ABI, independent of domain vocabularies.
const RUNTIME_TS:&str=r#"
export type V=null|boolean|bigint|number|string|V[]|{[key:string]:V};
type Fn=(v:V,i:bigint)=>V;
function list(v:V):V[]{if(!Array.isArray(v))throw new TypeError('native collection');return v}
function truth(v:V):boolean{if(typeof v!=='boolean')throw new TypeError('native boolean');return v}
function integer(v:V):bigint{if(typeof v!=='bigint'||v<-(1n<<63n)||v>(1n<<63n)-1n)throw new TypeError('native signed integer');return v}
function numeric(v:V):bigint|number{if(typeof v==='bigint')return integer(v);if(typeof v==='number'&&Number.isFinite(v))return v;throw new TypeError('native finite numeric operand')}
function real(v:V):number{return Number(numeric(v))}
function arithmeticOp(op:string,...values:V[]):number{const a=values.map(real);let r:number;
 if(op==='add'){r=0;for(const x of a)r+=x}else if(op==='mul'){r=1;for(const x of a)r*=x}
 else if(['sub','div','pow','atan2'].includes(op)){if(a.length!==2)throw new TypeError('native binary arithmetic arity');const[x,y]=a;if(op==='sub')r=x-y;else if(op==='div')r=x/y;else if(op==='pow')r=Math.pow(x,y);else{if(x===0&&y===0)throw new RangeError('native atan2 origin');r=Math.atan2(x,y)}}
 else if(op==='min'||op==='max'){if(!a.length)throw new TypeError('native empty reduction');r=a[0];for(const v of a.slice(1))r=op==='min'?Math.min(r,v):Math.max(r,v)}
 else{if(!a.length)throw new TypeError('native unary operand');const x=a[0];if(op==='neg')r=-x;else if(op==='abs')r=Math.abs(x);else if(op==='sqrt')r=Math.sqrt(x);else if(op==='sin')r=Math.sin(x);else if(op==='cos')r=Math.cos(x);else if(op==='exp')r=Math.exp(x);else if(op==='log')r=Math.log(x);else if(op==='acos'){if(a.length!==1)throw new TypeError('native acos arity');r=Math.acos(x)}else if(op==='floor')r=Math.floor(x);else if(op==='ceil')r=Math.ceil(x);else throw new TypeError('native binary64 operator')}
 if(!Number.isFinite(r))throw new RangeError('native nonfinite arithmetic');return r}

function at(v:V,k:V):V{if(v===null||typeof v!=='object')throw new TypeError('native index');if(Array.isArray(v)){const i=typeof k==='bigint'?k:typeof k==='string'&&/^(0|[1-9][0-9]*)$/.test(k)?BigInt(k):-1n;if(i<0n||i>=BigInt(v.length))throw new TypeError('native index');return v[Number(i)]}if(typeof k!=='string'||!Object.hasOwn(v,k))throw new TypeError('native key');return v[k]}
function canonical(v:V):string{if(typeof v==='bigint')return 'i:'+integer(v);if(typeof v==='number')return 'f:'+real(v).toString();if(v===null||typeof v!=='object')return JSON.stringify(v);if(Array.isArray(v))return '['+v.map(canonical).join(',')+']';return '{'+Object.keys(v).sort().map(k=>JSON.stringify(k)+':'+canonical(v[k])).join(',')+'}'}
const M={
 arr:(...v:V[]):V=>v,
 rec:(...pairs:V[]):V=>{const out:{[k:string]:V}=Object.create(null);for(let i=0;i<pairs.length;i+=2){const k=pairs[i];if(typeof k!=='string')throw new TypeError('native key');out[k]=pairs[i+1]}return out},
 list,truth,integer,at,canonical,arithmeticOp,
 require(v:V,f:()=>V,code:string):V{if(!truth(v))throw new Error('E_PREDICATE: '+code);return f()},
 get(v:V,path:string):V{if(path==='')return v;if(!path.startsWith('/'))throw new TypeError('native path');for(const key of path.slice(1).split('/'))v=at(v,key.replaceAll('~1','/').replaceAll('~0','~'));return v},
 length(v:V):V{if(Array.isArray(v))return BigInt(v.length);if(typeof v==='string')return BigInt([...v].length);if(v!==null&&typeof v==='object')return BigInt(Object.keys(v).length);throw new TypeError('native extent')},
 equal(a:V,b:V):boolean{return canonical(a)===canonical(b)},
 cmp(op:string,a:V,b:V,exact:boolean=false):V{if(op==='eq')return M.equal(a,b);if(op==='ne')return !M.equal(a,b);if(op==='in')return list(b).some(v=>M.equal(v,a));const x=numeric(a),y=numeric(b);if(!exact&&typeof x!==typeof y)throw new TypeError('native default comparison requires same numeric type');if(op==='lt')return x<y;if(op==='le')return x<=y;if(op==='gt')return x>y;if(op==='ge')return x>=y;throw new TypeError('native comparison')},
 integerOp(op:string,a:V,b:V):V{const x=integer(a),y=integer(b);if(op==='add')return integer(x+y);if(op==='sub')return integer(x-y);if(op==='mul')return integer(x*y);if(op==='div'||op==='rem'){if(y===0n||(op==='div'&&x===-(1n<<63n)&&y===-1n))throw new RangeError('native integer divisor');let r=op==='div'?x/y:x%y;if(op==='rem'&&r<0n)r=y<0n?r-y:r+y;return integer(r)}throw new TypeError('native integer operator')},
 fold(v:V,a:V,f:(item:V,index:bigint,acc:V)=>V):V{list(v).forEach((item,index)=>{a=f(item,BigInt(index),a)});return a},
 iterate(state:V,maximum:V,condition:(s:V,i:bigint)=>V,body:(s:V,i:bigint)=>V):V{const max=integer(maximum);if(max<0n)throw new RangeError('native iterate maximum');for(let index=0n;;index++){const active=truth(condition(state,index));if(!active||index===max)return M.rec('state',state,'iterations',index,'complete',!active);state=body(state,index)}},
 map:(v:V,f:Fn):V=>list(v).map((x,i)=>f(x,BigInt(i))),
 filter:(v:V,f:Fn):V=>list(v).filter((x,i)=>truth(f(x,BigInt(i)))),
 range(a:V,b:V):V{const lo=integer(a),hi=integer(b);if(lo>hi)throw new TypeError('native range');const r:V[]=[];for(let i=lo;i<hi;i++)r.push(i);return r},
 concat(...v:V[]):V{if(v.every(x=>typeof x==='string'))return v.join('');return v.flatMap(list)},
 sort(v:V,key:Fn,unique:boolean):V{const rows=list(v).map((value,index)=>({value,index,key:integer(key(value,BigInt(index)))}));rows.sort((a,b)=>a.key<b.key?-1:a.key>b.key?1:a.index-b.index);return rows.filter((row,i)=>!unique||!i||rows[i-1].key!==row.key).map(r=>r.value)}
};
"#;
fn exact_literal(v:&Value)->Result<String,String>{Ok(match v{
 Value::Number(n)=>if let Some(v)=n.as_i64(){format!("{v}n")}else if n.is_f64(){let _=n.as_f64().filter(|v|v.is_finite()).ok_or("E_TYPE: JavaScript finite binary64 literal")?;n.to_string()}else{return Err("E_TYPE: JavaScript signed integer source literal".into())},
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
   "assert"=>{let code=match node.get("code"){None=>"required owned constraint",Some(v)=>v.as_str().ok_or("E_TYPE: JavaScript owned predicate identifier")?};format!("M.require({},()=>({}),{})",self.expression(&node["condition"],env,d)?,self.expression(&node["value"],env,d)?,quoted(code))},
   "arithmetic"=>{if !self.exact_i64{return Err("E_UNSUPPORTED: binary64 source requires distinct exact-integer JS ABI".into());}let operator=node["operator"].as_str().ok_or("E_TYPE: JS binary64 operator")?;if !matches!(operator,"add"|"mul"|"sub"|"div"|"pow"|"min"|"max"|"neg"|"abs"|"sqrt"|"sin"|"cos"|"exp"|"log"|"acos"|"atan2"|"floor"|"ceil"){return Err("E_UNSUPPORTED: JS binary64 operator".into());}let args=node["args"].as_array().ok_or("E_TYPE: JS binary64 operands")?.iter().map(|v|self.expression(v,env,d)).collect::<Result<Vec<_>,_>>()?;format!("M.arithmeticOp({}{})",quoted(operator),if args.is_empty(){String::new()}else{format!(",{}",args.join(","))})},
   "integer"=>{let args=node["args"].as_array().filter(|v|v.len()==2).ok_or("E_TYPE: JavaScript integer operands")?;format!("M.integerOp({},{},{})",quoted(node["operator"].as_str().ok_or("E_TYPE: JavaScript integer operator")?),self.expression(&args[0],env,d)?,self.expression(&args[1],env,d)?)},
   "compare"=>{let args=node["args"].as_array().filter(|v|v.len()==2).ok_or("E_TYPE: JavaScript comparison operands")?;let operator=node["operator"].as_str().ok_or("E_TYPE: JavaScript comparator")?;let exact=match node.get("numeric"){None=>false,Some(_) if matches!(operator,"eq"|"ne"|"in")=>false,Some(v) if v=="exact-real"&&self.exact_i64=>true,_=>return Err("E_UNSUPPORTED: explicit JS numeric comparison policy".into())};format!("M.cmp({},{},{})",quoted(operator),self.expression(&args[0],env,d)?,format!("{}{}",self.expression(&args[1],env,d)?,if self.exact_i64{if exact{",true"}else{",false"}}else{""}))},
   "and"|"or"=>{let terms=node["items"].as_array().ok_or("E_TYPE: JavaScript boolean operands")?.iter().map(|v|Ok(format!("M.truth({})",self.expression(v,env,d)?))).collect::<Result<Vec<_>,String>>()?;if terms.is_empty(){(op=="and").to_string()}else{format!("({})",terms.join(if op=="and"{"&&"}else{"||"}))}},
   "not"=>format!("(!M.truth({}))",self.expression(&node["value"],env,d)?),
   "let"=>{let mut local=env.clone();let mut body=String::new();for row in node["bindings"].as_array().ok_or("E_TYPE: JavaScript lexical block")?{let value=self.expression(&row["value"],&local,d)?;let name=self.fresh();body.push_str(&format!("const {name}={value};"));local.insert(row["name"].as_str().ok_or("E_TYPE: lexical symbol")?.into(),name);}
    let value=self.expression(&node["body"],&local,d)?;format!("(()=>{{{body}return {value};}})()")},
   "iterate"=>{let initial=self.expression(&node["initial"],env,d)?;let maximum=self.expression(&node["maximum"],env,d)?;
    let state=node["stateName"].as_str().unwrap_or("state");let index=node["indexName"].as_str().unwrap_or("iteration");if state.is_empty()||index.is_empty()||state==index{return Err("E_TYPE: distinct iterate state/index bindings".into());}
    let mut local=env.clone();let s=self.fresh();let i=self.fresh();local.insert(state.into(),s.clone());local.insert(index.into(),i.clone());let condition=self.expression(&node["condition"],&local,d)?;let body=self.expression(&node["body"],&local,d)?;
    format!("M.iterate({initial},{maximum},({s},{i})=>({condition}),({s},{i})=>({body}))")},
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
fn compile_mode(program:&Value,exact_i64:bool,module:bool,typed:bool)->Result<String,String>{
 analysis::pure_closed(program)?;
 let functions=required(program,"functions")?.as_object().ok_or("E_TYPE: JS mechanism functions")?;
 let mut emitter=Emitter{names:functions.keys().enumerate().map(|(i,k)|(k.clone(),format!("mechanism{i}"))).collect(),serial:0,exact_i64};
 let mut code=if typed{RUNTIME_TS}else if exact_i64{RUNTIME_I64}else{RUNTIME}.to_owned();
 for(name,function)in functions{
  let id=emitter.names[name].clone();let mut env=BTreeMap::new();let mut params=vec!["input".to_owned()];
  for p in function["parameters"].as_array().ok_or("E_TYPE: JS function parameters")?{let symbol=emitter.fresh();env.insert(p.as_str().ok_or("E_TYPE: JS parameter name")?.into(),symbol.clone());params.push(symbol);}
  let body=emitter.expression(&function["body"],&env,0)?;let params=if typed{params.iter().map(|p|format!("{p}:V")).collect::<Vec<_>>().join(",")}else{params.join(",")};code.push_str(&format!("function {id}({params}){}{{return {body};}}\n",if typed{":V"}else{""}));
 }
 let body=emitter.expression(&program["body"],&BTreeMap::new(),0)?;
 code.push_str(&format!("{}function solve(input{}){}{{return {body};}}\n",if module{"export "}else{""},if typed{":V"}else{""},if typed{":V"}else{""}));
 Ok(code)
}

pub(super) fn compile(program:&Value)->Result<String,String>{compile_mode(program,false,true,false)}
pub(super) fn compile_exact_i64_script(program:&Value)->Result<String,String>{compile_mode(program,true,false,false)}

pub(super) fn compile_typescript(program:&Value)->Result<String,String>{compile_mode(program,true,true,true)}
