//! Compile owned native source programs directly to ordinary standalone C++17.
use super::required;use crate::HostSemantics;use serde_json::Value;use std::collections::BTreeMap;
const RUNTIME:&str=r#"
#include <algorithm>
#include <cstdint>
#include <limits>
#include <map>
#include <stdexcept>
#include <string>
#include <utility>
#include <variant>
#include <vector>
struct V {
    using A=std::vector<V>;using O=std::map<std::string,V>;
    std::variant<std::monostate,bool,std::int64_t,std::string,A,O> value;
    V():value(std::monostate{}){} explicit V(bool x):value(x){} explicit V(std::int64_t x):value(x){} explicit V(std::string x):value(std::move(x)){} explicit V(A x):value(std::move(x)){} explicit V(O x):value(std::move(x)){}
    bool operator==(const V& other)const{return value==other.value;} bool operator!=(const V& other)const{return !(*this==other);}
};
static V rec(std::initializer_list<std::pair<const std::string,V>> v){return V(V::O(v));}
static V arr(std::initializer_list<V> v){return V(V::A(v));}
static V::A list(const V& v){if(auto p=std::get_if<V::A>(&v.value))return *p;throw std::runtime_error("native collection");}
static std::int64_t integer(const V& v){if(auto p=std::get_if<std::int64_t>(&v.value))return *p;throw std::runtime_error("native signed integer");}
static bool truth(const V& v){if(auto p=std::get_if<bool>(&v.value))return *p;throw std::runtime_error("native boolean");}
static std::string decode(std::string x){for(std::size_t p=0;(p=x.find("~1",p))!=std::string::npos;)x.replace(p,2,"/");for(std::size_t p=0;(p=x.find("~0",p))!=std::string::npos;)x.replace(p++,2,"~");return x;}
static V get(V v,const std::string& path){
 if(path.empty())return v;if(path.front()!='/')throw std::runtime_error("native path");std::size_t a=1;
 for(;;){auto b=path.find('/',a);auto key=decode(path.substr(a,b-a));V next;
  if(auto m=std::get_if<V::O>(&v.value)){next=m->at(key);}
  else if(auto l=std::get_if<V::A>(&v.value)){auto i=std::stoull(key);if(std::to_string(i)!=key)throw std::runtime_error("native index");next=l->at(i);}
  else throw std::runtime_error("native path");v=std::move(next);if(b==std::string::npos)return v;a=b+1;
 }
}
static V at(const V& v,const V& k){if(auto l=std::get_if<V::A>(&v.value)){auto i=integer(k);if(i<0)throw std::runtime_error("native index");return l->at(static_cast<std::size_t>(i));}if(auto m=std::get_if<V::O>(&v.value))return m->at(std::get<std::string>(k.value));throw std::runtime_error("native index");}
static V length(const V& v){std::size_t n=0;if(auto l=std::get_if<V::A>(&v.value))n=l->size();else if(auto m=std::get_if<V::O>(&v.value))n=m->size();else if(auto s=std::get_if<std::string>(&v.value)){for(unsigned char c:*s)if((c&0xc0)!=0x80)++n;}else throw std::runtime_error("native extent");if(n>static_cast<std::size_t>(INT64_MAX))throw std::runtime_error("native extent overflow");return V(static_cast<std::int64_t>(n));}
static V cmp(const std::string& op,const V& a,const V& b){if(op=="eq")return V(a==b);if(op=="ne")return V(a!=b);if(op=="in"){auto rows=list(b);return V(std::find(rows.begin(),rows.end(),a)!=rows.end());}auto x=integer(a),y=integer(b);if(op=="lt")return V(x<y);if(op=="le")return V(x<=y);if(op=="gt")return V(x>y);if(op=="ge")return V(x>=y);throw std::runtime_error("native comparison");}
static V math(const std::string& op,const V& a,const V& b){auto x=integer(a),y=integer(b);std::int64_t z=0;
 if(op=="add"){if((y>0&&x>INT64_MAX-y)||(y<0&&x<INT64_MIN-y))throw std::overflow_error("native integer");z=x+y;}
 else if(op=="sub"){if((y<0&&x>INT64_MAX+y)||(y>0&&x<INT64_MIN+y))throw std::overflow_error("native integer");z=x-y;}
 else if(op=="mul"){if(x!=0&&y!=0){if(x>0){if((y>0&&x>INT64_MAX/y)||(y<0&&y<INT64_MIN/x))throw std::overflow_error("native integer");}else{if((y>0&&x<INT64_MIN/y)||(y<0&&x<INT64_MAX/y))throw std::overflow_error("native integer");}}z=x*y;}
 else throw std::runtime_error("native integer operator");return V(z);}
template<class F>static V fold(const V& v,V acc,F f){std::int64_t i=0;for(auto& x:list(v))acc=f(x,i++,acc);return acc;}
template<class F>static V map(const V& v,F f){V::A out;std::int64_t i=0;for(auto& x:list(v))out.push_back(f(x,i++));return V(std::move(out));}
template<class F>static V filter(const V& v,F f){V::A out;std::int64_t i=0;for(auto& x:list(v))if(truth(f(x,i++)))out.push_back(x);return V(std::move(out));}
static V range(const V& a,const V& b){auto x=integer(a),y=integer(b);if(x>y)throw std::runtime_error("native range");V::A out;auto n=static_cast<std::uint64_t>(y)-static_cast<std::uint64_t>(x);if(n>out.max_size())throw std::length_error("native range");out.reserve(static_cast<std::size_t>(n));while(x<y){out.emplace_back(x);++x;}return V(std::move(out));}
static V concat(std::initializer_list<V> a){if(std::all_of(a.begin(),a.end(),[](auto&v){return std::holds_alternative<std::string>(v.value);})){std::string out;for(auto&v:a)out+=std::get<std::string>(v.value);return V(out);}V::A out;for(auto&v:a){auto r=list(v);out.insert(out.end(),r.begin(),r.end());}return V(std::move(out));}
template<class F>static V numeric_sort(const V& v,F f,bool unique){struct Row{std::int64_t key;V value;};std::vector<Row> rows;std::int64_t i=0;for(auto&x:list(v))rows.push_back({integer(f(x,i++)),x});std::stable_sort(rows.begin(),rows.end(),[](auto&a,auto&b){return a.key<b.key;});if(unique)rows.erase(std::unique(rows.begin(),rows.end(),[](auto&a,auto&b){return a.key==b.key;}),rows.end());V::A out;for(auto&x:rows)out.push_back(std::move(x.value));return V(std::move(out));}
"#;
fn quoted(s:&str)->String{let mut out=String::from("\"");for b in s.bytes(){match b{b'"'=>out.push_str("\\\""),b'\\'=>out.push_str("\\\\"),0x20..=0x7e=>out.push(b as char),_=>out.push_str(&format!("\\x{b:02x}\"\""))}}out.push('"');format!("std::string({out},{})",s.len())}
fn literal(v:&Value)->Result<String,String>{Ok(match v{Value::Null=>"V()".into(),Value::Bool(b)=>format!("V({b})"),Value::String(s)=>format!("V({})",quoted(s)),Value::Number(n)=>{let n=n.as_i64().ok_or("E_TYPE: C++ signed integer")?;if n==i64::MIN{"V(std::int64_t{INT64_MIN})".into()}else{format!("V(std::int64_t{{{n}}})")}},Value::Array(a)=>format!("arr({{ {} }})",a.iter().map(literal).collect::<Result<Vec<_>,_>>()?.join(",")),Value::Object(o)=>format!("rec({{ {} }})",o.iter().map(|(k,v)|Ok(format!("{{{}, {}}}",quoted(k),literal(v)?))).collect::<Result<Vec<_>,String>>()?.join(","))})}
struct Emit{names:BTreeMap<String,String>,serial:u64}
impl Emit{
 fn fresh(&mut self)->String{self.serial+=1;format!("v{}",self.serial)}
 fn expr(&mut self,n:&Value,env:&BTreeMap<String,String>,d:usize)->Result<String,String>{if d>256{return Err("E_RESOURCE: C++ source depth".into());}let op=n["op"].as_str().ok_or("E_TYPE: C++ expression")?;let depth=d+1;
 Ok(match op{
 "const"=>literal(&n["value"])?,
 "input"=>format!("get(input,{})",quoted(n["path"].as_str().unwrap_or(""))),
 "var"=>env.get(n["name"].as_str().ok_or("E_SCOPE: C++ variable")?).ok_or("E_SCOPE: C++ variable missing")?.clone(),
 "get"=>{if n.get("default").is_some(){return Err("E_UNSUPPORTED: default C++ path".into());}format!("get({}, {})",self.expr(&n["value"],env,depth)?,quoted(n["path"].as_str().ok_or("E_TYPE: C++ path")?))},
 "at"=>format!("at({}, {})",self.expr(&n["value"],env,depth)?,self.expr(&n["key"],env,depth)?),
 "length"=>format!("length({})",self.expr(&n["value"],env,depth)?),
 "range"=>format!("range({}, {})",self.expr(&n["start"],env,depth)?,self.expr(&n["end"],env,depth)?),
 "array"|"concat"=>{let v=if op=="array"{&n["items"]}else{&n["args"]};let a=v.as_array().ok_or("E_TYPE: C++ array")?.iter().map(|v|self.expr(v,env,depth)).collect::<Result<Vec<_>,_>>()?.join(",");format!("{}({{ {a} }})",if op=="array"{"arr"}else{"concat"})},
 "record"=>{let a=n["fields"].as_object().ok_or("E_TYPE: C++ record")?.iter().map(|(k,v)|Ok(format!("{{{}, {}}}",quoted(k),self.expr(v,env,depth)?))).collect::<Result<Vec<_>,String>>()?.join(",");format!("rec({{ {a} }})")},
 "if"=>format!("(truth({})?({}):({}))",self.expr(&n["condition"],env,depth)?,self.expr(&n["then"],env,depth)?,self.expr(&n["else"],env,depth)?),
 "compare"|"integer"=>{let a=n["args"].as_array().filter(|v|v.len()==2).ok_or("E_TYPE: C++ operands")?;format!("{}({}, {}, {})",if op=="compare"{"cmp"}else{"math"},quoted(n["operator"].as_str().ok_or("E_TYPE: C++ op")?),self.expr(&a[0],env,depth)?,self.expr(&a[1],env,depth)?)},
 "and"|"or"=>{let a=n["items"].as_array().ok_or("E_TYPE: C++ logic")?.iter().map(|v|Ok(format!("truth({})",self.expr(v,env,depth)?))).collect::<Result<Vec<_>,String>>()?;format!("V({})",if a.is_empty(){(op=="and").to_string()}else{a.join(if op=="and"{" && "}else{" || "})})},
 "not"=>format!("V(!truth({}))",self.expr(&n["value"],env,depth)?),
 "let"=>{let mut env=env.clone();let mut out=String::from("([&]()->V{");for b in n["bindings"].as_array().ok_or("E_TYPE: C++ block")?{let value=self.expr(&b["value"],&env,depth)?;let alias=self.fresh();out.push_str(&format!("V {alias}={value};"));env.insert(b["name"].as_str().ok_or("E_TYPE: C++ name")?.into(),alias);}out.push_str(&format!("return {};}}())",self.expr(&n["body"],&env,depth)?));out},
 "fold"|"map"|"filter"|"sort"|"unique"=>{let value=self.expr(&n["value"],env,depth)?;let item=self.fresh();let i=self.fresh();let index=self.fresh();let mut env=env.clone();env.insert(n["itemName"].as_str().unwrap_or("item").into(),item.clone());env.insert(n["indexName"].as_str().unwrap_or("index").into(),index.clone());
  if op=="fold"{let acc=self.fresh();let initial=self.expr(&n["initial"],&env,depth)?;env.insert(n["accumulatorName"].as_str().unwrap_or("acc").into(),acc.clone());format!("fold({value},{initial},[&](V {item},std::int64_t {i},V {acc})->V{{V {index}({i});return {};}})",self.expr(&n["body"],&env,depth)?)}
  else if matches!(op,"sort"|"unique"){if n["order"]!="numeric"{return Err("E_UNSUPPORTED: C++ order".into());}format!("numeric_sort({value},[&](V {item},std::int64_t {i})->V{{V {index}({i});return {};}}, {})",self.expr(&n["key"],&env,depth)?,op=="unique")}
  else{format!("{op}({value},[&](V {item},std::int64_t {i})->V{{V {index}({i});return {};}})",self.expr(&n["body"],&env,depth)?)}},
 "call"=>{let f=self.names.get(n["name"].as_str().ok_or("E_SCOPE: C++ call")?).ok_or("E_DEPENDENCY: C++ call")?.clone();let a=n["args"].as_array().ok_or("E_TYPE: C++ args")?.iter().map(|v|self.expr(v,env,depth)).collect::<Result<Vec<_>,_>>()?;format!("{f}(input{})",if a.is_empty(){String::new()}else{format!(",{}",a.join(","))})},
 other=>return Err(format!("E_UNSUPPORTED: C++ lowering for {other}"))
 })
 }
}
pub fn compile(host:&dyn HostSemantics,program:&Value)->Result<String,String>{compile_partition(host,program,None,&BTreeMap::new(),false)}
pub fn partition_runtime()->String{format!("#ifndef CONTROL_SYNTHESIZED_RUNTIME_HPP\n#define CONTROL_SYNTHESIZED_RUNTIME_HPP\n{RUNTIME}\n#endif\n")}
pub fn compile_partition(host:&dyn HostSemantics,program:&Value,stage:Option<&str>,ports:&BTreeMap<String,String>,partitioned:bool)->Result<String,String>{
 host.pure_closed(program)?;let functions=required(program,"functions")?.as_object().ok_or("E_TYPE: C++ native functions")?;
 let mut em=Emit{names:functions.keys().enumerate().map(|(i,k)|(k.clone(),format!("mechanism{i}"))).collect(),serial:0};let mut code=if partitioned{"#include \"source_runtime.hpp\"\n".to_owned()}else{String::from(RUNTIME)};
 for target in ports.values(){if !target.bytes().all(|b|b.is_ascii_alphanumeric()||b==b'_'){return Err("E_TYPE: C++ source port identity".into());}code.push_str(&format!("V {target}_solve(const V&);\n"));}
 for (name,f) in functions{let count=f["parameters"].as_array().ok_or("E_TYPE: C++ parameters")?.len();code.push_str(&format!("static V {}(const V&{});\n",em.names[name],",V".repeat(count)));}
 for (name,f) in functions{let id=em.names[name].clone();let mut env=BTreeMap::new();let mut args=vec!["const V& input".into()];for p in f["parameters"].as_array().unwrap(){let alias=em.fresh();env.insert(p.as_str().ok_or("E_TYPE: C++ parameter")?.into(),alias.clone());args.push(format!("V {alias}"));}let body=if let Some(target)=ports.get(name){if args.len()!=2{return Err("E_TYPE: exact one-record C++ source port".into());}let arg=args[1].strip_prefix("V ").ok_or("E_INTEGRITY: C++ port argument")?;format!("{target}_solve({arg})")}else{em.expr(&f["body"],&env,0)?};code.push_str(&format!("static V {id}({}){{return {body};}}\n",args.join(",")));}
 let body=em.expr(&program["body"],&BTreeMap::new(),0)?;let entry=stage.map(|s|format!("{s}_solve")).unwrap_or("solve".into());if !entry.bytes().all(|b|b.is_ascii_alphanumeric()||b==b'_'){return Err("E_SCOPE: C++ module identity".into());}code.push_str(&format!("V {entry}(const V& input){{return {body};}}\n"));Ok(code)
}
