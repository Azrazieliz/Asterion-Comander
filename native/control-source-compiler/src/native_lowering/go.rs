//! Compile owned native source programs directly to ordinary standalone Go.
use super::required;use crate::HostSemantics;use serde_json::Value;use std::collections::BTreeMap;
const RUNTIME:&str=r#"
package main
import("fmt";"math";"reflect";"sort";"strconv";"strings";"unicode/utf8")
type V = any
func integer(v V) int64 { switch x:=v.(type){case int64:return x;case int:return int64(x);case int32:return int64(x);default:panic("native signed integer")} }
func truth(v V) bool { if x,ok:=v.(bool);ok{return x};panic("native boolean") }
func list(v V) []V { if x,ok:=v.([]V);ok{return x};panic("native list") }
func get(v V,path string) V { if path==""{return v};if !strings.HasPrefix(path,"/"){panic("native path")};for _,encoded:=range strings.Split(path[1:],"/"){k:=strings.ReplaceAll(strings.ReplaceAll(encoded,"~1","/"),"~0","~");switch row:=v.(type){case map[string]V: x,ok:=row[k];if !ok{panic("native key")};v=x;case []V:i,e:=strconv.Atoi(k);if e!=nil||strconv.Itoa(i)!=k{panic("native index")};v=row[i];default:panic("native path")}};return v }
func at(v,k V) V {switch row:=v.(type){case []V:return row[integer(k)];case map[string]V:x,ok:=row[k.(string)];if !ok{panic("native key")};return x;default:panic("native index")} }
func length(v V) int64 {switch x:=v.(type){case []V:return int64(len(x));case map[string]V:return int64(len(x));case string:return int64(utf8.RuneCountInString(x));default:panic("native extent")} }
func equal(a,b V) bool {switch x:=a.(type){case int64,int,int32: switch b.(type){case int64,int,int32:return integer(a)==integer(b)};case []V:y,ok:=b.([]V);if !ok||len(x)!=len(y){return false};for i,v:=range x{if !equal(v,y[i]){return false}};return true;case map[string]V:y,ok:=b.(map[string]V);if !ok||len(x)!=len(y){return false};for k,v:=range x{w,ok:=y[k];if !ok||!equal(v,w){return false}};return true};return reflect.DeepEqual(a,b)}
func cmp(op string,a,b V) bool {switch op{case "eq":return equal(a,b);case "ne":return !equal(a,b);case "in":for _,v:=range list(b){if equal(a,v){return true}};return false;case "lt":return integer(a)<integer(b);case "le":return integer(a)<=integer(b);case "gt":return integer(a)>integer(b);case "ge":return integer(a)>=integer(b)};panic("native comparison")}
func mathOp(op string,a,b V) int64 {x,y:=integer(a),integer(b);switch op{case "add":if(y>0&&x>math.MaxInt64-y)||(y<0&&x<math.MinInt64-y){panic("native overflow")};return x+y;case "sub":if(y<0&&x>math.MaxInt64+y)||(y>0&&x<math.MinInt64+y){panic("native overflow")};return x-y;case "mul":if x!=0&&y!=0{if x>0{if(y>0&&x>math.MaxInt64/y)||(y<0&&y<math.MinInt64/x){panic("native overflow")}}else{if(y>0&&x<math.MinInt64/y)||(y<0&&x<math.MaxInt64/y){panic("native overflow")}}};return x*y};panic("native integer operation")}
func fold(v,acc V,f func(V,int64,V)V) V {for i,x:=range list(v){acc=f(x,int64(i),acc)};return acc}
func mapValues(v V,f func(V,int64)V) V {out:=[]V{};for i,x:=range list(v){out=append(out,f(x,int64(i)))};return out}
func filterValues(v V,f func(V,int64)V) V {out:=[]V{};for i,x:=range list(v){if truth(f(x,int64(i))){out=append(out,x)}};return out}
func rangeValues(a,b V) V {lo,hi:=integer(a),integer(b);if lo>hi{panic("native range")};n:=uint64(hi)-uint64(lo);if n>uint64(^uint(0)>>1){panic("native range extent")};out:=make([]V,0,int(n));for x:=lo;x<hi;x++{out=append(out,x)};return out}
func concat(values ...V) V {all:=true;for _,v:=range values{if _,ok:=v.(string);!ok{all=false}};if all{var b strings.Builder;for _,v:=range values{b.WriteString(v.(string))};return b.String()};out:=[]V{};for _,v:=range values{out=append(out,list(v)...)};return out}
func sortValues(v V,key func(V,int64)V,unique bool) V {type Row struct{value V;k int64};rows:=[]Row{};for i,x:=range list(v){rows=append(rows,Row{x,integer(key(x,int64(i)))})};sort.SliceStable(rows,func(a,b int)bool{return rows[a].k<rows[b].k});out:=[]V{};for i,x:=range rows{if !unique||i==0||x.k!=rows[i-1].k{out=append(out,x.value)}};return out}
"#;
fn quoted(s:&str)->String{serde_json::to_string(s).unwrap()}
fn literal(v:&Value)->Result<String,String>{Ok(match v{Value::Null=>"nil".into(),Value::Bool(b)=>b.to_string(),Value::String(s)=>quoted(s),Value::Number(n)=>format!("int64({})",n.as_i64().ok_or("E_TYPE: Go signed integer")?),Value::Array(a)=>format!("[]V{{{}}}",a.iter().map(literal).collect::<Result<Vec<_>,_>>()?.join(",")),Value::Object(o)=>format!("map[string]V{{{}}}",o.iter().map(|(k,v)|Ok(format!("{}:{}",quoted(k),literal(v)?))).collect::<Result<Vec<_>,String>>()?.join(","))})}
struct Emit{names:BTreeMap<String,String>,serial:u64}
impl Emit{
 fn fresh(&mut self)->String{self.serial+=1;format!("v{}",self.serial)}
 fn expr(&mut self,n:&Value,env:&BTreeMap<String,String>,d:usize)->Result<String,String>{if d>256{return Err("E_RESOURCE: Go source depth".into());}let op=n["op"].as_str().ok_or("E_TYPE: Go expression")?;let depth=d+1;
 Ok(match op{
 "const"=>literal(&n["value"])?,
 "input"=>format!("get(input,{})",quoted(n["path"].as_str().unwrap_or(""))),
 "var"=>env.get(n["name"].as_str().ok_or("E_SCOPE: Go variable")?).ok_or("E_SCOPE: Go variable missing")?.clone(),
 "get"=>{if n.get("default").is_some(){return Err("E_UNSUPPORTED: default Go path".into());}format!("get({}, {})",self.expr(&n["value"],env,depth)?,quoted(n["path"].as_str().ok_or("E_TYPE: Go path")?))},
 "at"=>format!("at({}, {})",self.expr(&n["value"],env,depth)?,self.expr(&n["key"],env,depth)?),
 "length"=>format!("length({})",self.expr(&n["value"],env,depth)?),
 "range"=>format!("rangeValues({}, {})",self.expr(&n["start"],env,depth)?,self.expr(&n["end"],env,depth)?),
 "array"|"concat"=>{let v=if op=="array"{&n["items"]}else{&n["args"]};let a=v.as_array().ok_or("E_TYPE: Go array")?.iter().map(|v|self.expr(v,env,depth)).collect::<Result<Vec<_>,_>>()?.join(",");if op=="array"{format!("[]V{{{a}}}")}else{format!("concat({a})")}},
 "record"=>{let a=n["fields"].as_object().ok_or("E_TYPE: Go record")?.iter().map(|(k,v)|Ok(format!("{}:{}",quoted(k),self.expr(v,env,depth)?))).collect::<Result<Vec<_>,String>>()?.join(",");format!("map[string]V{{{a}}}")},
 "if"=>format!("func()V{{if truth({}){{return {}}};return {}}}()",self.expr(&n["condition"],env,depth)?,self.expr(&n["then"],env,depth)?,self.expr(&n["else"],env,depth)?),
 "compare"|"integer"=>{let a=n["args"].as_array().filter(|v|v.len()==2).ok_or("E_TYPE: Go operands")?;format!("{}({}, {}, {})",if op=="compare"{"cmp"}else{"mathOp"},quoted(n["operator"].as_str().ok_or("E_TYPE: Go op")?),self.expr(&a[0],env,depth)?,self.expr(&a[1],env,depth)?)},
 "and"|"or"=>{let a=n["items"].as_array().ok_or("E_TYPE: Go logic")?.iter().map(|v|Ok(format!("truth({})",self.expr(v,env,depth)?))).collect::<Result<Vec<_>,String>>()?;if a.is_empty(){(op=="and").to_string()}else{format!("({})",a.join(if op=="and"{" && "}else{" || "}))}},
 "not"=>format!("(!truth({}))",self.expr(&n["value"],env,depth)?),
 "let"=>{let mut env=env.clone();let mut out=String::from("func()V{");for b in n["bindings"].as_array().ok_or("E_TYPE: Go block")?{let value=self.expr(&b["value"],&env,depth)?;let alias=self.fresh();out.push_str(&format!("var {alias} V={value};_={alias};"));env.insert(b["name"].as_str().ok_or("E_TYPE: Go name")?.into(),alias);}out.push_str(&format!("return {}}}()",self.expr(&n["body"],&env,depth)?));out},
 "fold"|"map"|"filter"|"sort"|"unique"=>{let value=self.expr(&n["value"],env,depth)?;let item=self.fresh();let i=self.fresh();let index=self.fresh();let mut env=env.clone();env.insert(n["itemName"].as_str().unwrap_or("item").into(),item.clone());env.insert(n["indexName"].as_str().unwrap_or("index").into(),index.clone());
  if op=="fold"{let acc=self.fresh();let initial=self.expr(&n["initial"],&env,depth)?;env.insert(n["accumulatorName"].as_str().unwrap_or("acc").into(),acc.clone());format!("fold({value},{initial},func({item} V,{i} int64,{acc} V)V{{var {index} V={i};_={index};return {}}})",self.expr(&n["body"],&env,depth)?)}
  else if matches!(op,"sort"|"unique"){if n["order"]!="numeric"{return Err("E_UNSUPPORTED: Go order".into());}format!("sortValues({value},func({item} V,{i} int64)V{{var {index} V={i};_={index};return {}}}, {})",self.expr(&n["key"],&env,depth)?,op=="unique")}
  else{format!("{}({value},func({item} V,{i} int64)V{{var {index} V={i};_={index};return {}}})",if op=="map"{"mapValues"}else{"filterValues"},self.expr(&n["body"],&env,depth)?)}},
 "call"=>{let f=self.names.get(n["name"].as_str().ok_or("E_SCOPE: Go call")?).ok_or("E_DEPENDENCY: Go call")?.clone();let a=n["args"].as_array().ok_or("E_TYPE: Go args")?.iter().map(|v|self.expr(v,env,depth)).collect::<Result<Vec<_>,_>>()?;format!("{f}(input{})",if a.is_empty(){String::new()}else{format!(",{}",a.join(","))})},
 other=>return Err(format!("E_UNSUPPORTED: Go lowering for {other}"))
 })
 }
}
pub fn compile(host:&dyn HostSemantics,program:&Value)->Result<String,String>{compile_partition(host,program,None,&BTreeMap::new())}
pub fn compile_partition(host:&dyn HostSemantics,program:&Value,stage:Option<&str>,ports:&BTreeMap<String,String>)->Result<String,String>{
 host.pure_closed(program)?;let functions=required(program,"functions")?.as_object().ok_or("E_TYPE: Go native functions")?;
 let namespace=stage.unwrap_or("root");if !namespace.bytes().all(|b|b.is_ascii_alphanumeric()||b==b'_'){return Err("E_SCOPE: Go module identity".into());}
 let mut em=Emit{names:functions.keys().enumerate().map(|(i,k)|(k.clone(),if stage.is_none()&&ports.is_empty(){format!("mechanism{i}")}else{format!("{namespace}_mechanism{i}")})).collect(),serial:0};let mut code=if stage.is_some(){"package main\n".to_owned()}else{String::from(RUNTIME)};
 for (name,f) in functions{let id=em.names[name].clone();let mut env=BTreeMap::new();let mut args=vec!["input V".into()];for p in f["parameters"].as_array().ok_or("E_TYPE: Go parameters")?{let alias=em.fresh();env.insert(p.as_str().ok_or("E_TYPE: Go parameter")?.into(),alias.clone());args.push(format!("{alias} V"));}let body=if let Some(target)=ports.get(name){if args.len()!=2||!target.bytes().all(|b|b.is_ascii_alphanumeric()||b==b'_'){return Err("E_TYPE: exact one-record Go source port".into());}let arg=args[1].strip_suffix(" V").ok_or("E_INTEGRITY: Go port argument")?;format!("{target}_solve({arg})")}else{em.expr(&f["body"],&env,0)?};code.push_str(&format!("func {id}({}) V {{return {body}}}\n",args.join(",")));}
 let body=em.expr(&program["body"],&BTreeMap::new(),0)?;if let Some(stage)=stage{code.push_str(&format!("func {stage}_solve(input V)V{{return {body}}}\n"));}else{code.push_str(&format!("func Solve(input V)(out V,err error){{defer func(){{if r:=recover();r!=nil{{err=fmt.Errorf(\"native computation: %v\",r)}}}}();return {body},nil}}\n"));}Ok(code)
}
