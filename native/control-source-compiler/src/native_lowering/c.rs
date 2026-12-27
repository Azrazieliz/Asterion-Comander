//! Standalone ISO C11 lowering with explicit lexical scopes, typed values,
//! arena ownership, checked arithmetic and lazy control flow. No C++,
//! domain-specific generator, interpreter subprocess or external model.
use super::required;use crate::HostSemantics;use serde_json::Value;use std::collections::BTreeMap;
const RUNTIME:&str=r#"
#include <stdbool.h>
#include <stdint.h>
#include <stddef.h>
#include <stdlib.h>
#include <string.h>
#include <limits.h>
typedef struct Entry Entry;typedef struct V V;
typedef struct {const char *p;size_t n;} S;
typedef struct {V *p;size_t n;} A;
typedef struct {Entry *p;size_t n;} O;
enum Tag {NIL,BOOL,INT,STR,ARRAY,OBJECT};
struct V {enum Tag tag;union{bool b;int64_t i;S s;A a;O o;}u;};
struct Entry{S key;V value;};
typedef struct Block{void *p;struct Block *next;}Block;
typedef struct {Block *head;const char *error;} Ctx;
static void release(Ctx*c){while(c->head){Block*b=c->head;c->head=b->next;free(b->p);free(b);}}
static V nil(void){return(V){.tag=NIL};}
static V fail(Ctx*c,const char*m){if(!c->error)c->error=m;return nil();}
static void *alloc(Ctx*c,size_t n,size_t width){
 if(c->error)return NULL;if(width&&n>SIZE_MAX/width){fail(c,"native allocation overflow");return NULL;}
 if(!n)n=1;Block*b=malloc(sizeof *b);void*p=calloc(n,width?width:1);
 if(!b||!p){free(b);free(p);fail(c,"native allocation failed");return NULL;}b->p=p;b->next=c->head;c->head=b;return p;}
static S str(const char*p,size_t n){return(S){p,n};}
static V vs(S s){return(V){.tag=STR,.u.s=s};}
static V vi(int64_t i){return(V){.tag=INT,.u.i=i};}
static V vb(bool b){return(V){.tag=BOOL,.u.b=b};}
static bool seq(S a,S b){return a.n==b.n&&(!a.n||memcmp(a.p,b.p,a.n)==0);}
static V array(Ctx*c,size_t n,const V *src){V*p=alloc(c,n,sizeof *p);if(!p)return nil();if(n&&src)memcpy(p,src,n*sizeof *p);return(V){.tag=ARRAY,.u.a={p,n}};}
static V object(Ctx*c,size_t n,const Entry *src){Entry*p=alloc(c,n,sizeof *p);if(!p)return nil();if(n&&src)memcpy(p,src,n*sizeof *p);return(V){.tag=OBJECT,.u.o={p,n}};}
static int64_t integer(Ctx*c,V v){if(v.tag!=INT){fail(c,"native integer");return 0;}return v.u.i;}
static bool truth(Ctx*c,V v){if(v.tag!=BOOL){fail(c,"native boolean");return false;}return v.u.b;}
static A list(Ctx*c,V v){if(v.tag!=ARRAY){fail(c,"native list");return(A){NULL,0};}return v.u.a;}
static V at(Ctx*c,V v,V key){if(c->error)return nil();
 if(v.tag==ARRAY&&key.tag==INT&&key.u.i>=0&&(uint64_t)key.u.i<v.u.a.n)return v.u.a.p[(size_t)key.u.i];
 if(v.tag==OBJECT&&key.tag==STR){for(size_t i=0;i<v.u.o.n;i++)if(seq(key.u.s,v.u.o.p[i].key))return v.u.o.p[i].value;}
 return fail(c,"native index");}
static V get(Ctx*c,V v,S path){
 if(!path.n)return v;if(path.p[0]!='/')return fail(c,"native path");size_t x=1;
 while(!c->error){size_t y=x;while(y<path.n&&path.p[y]!='/')y++;
  char*k=alloc(c,y-x+1,1);if(!k)return nil();size_t n=0;
  for(size_t i=x;i<y;i++){char a=path.p[i];if(a=='~'&&i+1<y&&(path.p[i+1]=='0'||path.p[i+1]=='1'))a=path.p[++i]=='0'?'~':'/';k[n++]=a;}
  V key=vs(str(k,n));if(v.tag==ARRAY){uint64_t ind=0;if(!n||(n>1&&k[0]=='0'))return fail(c,"native index");for(size_t i=0;i<n;i++){if(k[i]<'0'||k[i]>'9'||ind>((uint64_t)INT64_MAX-(unsigned)(k[i]-'0'))/10)return fail(c,"native index");ind=ind*10+(unsigned)(k[i]-'0');}key=vi((int64_t)ind);}
  v=at(c,v,key);if(y==path.n)return v;x=y+1;
 }return nil();}
static V length(Ctx*c,V v){size_t n=0;if(v.tag==ARRAY)n=v.u.a.n;else if(v.tag==OBJECT)n=v.u.o.n;else if(v.tag==STR){for(size_t i=0;i<v.u.s.n;i++)if(((unsigned char)v.u.s.p[i]&0xc0)!=0x80)n++;}else return fail(c,"native extent");if(n>INT64_MAX)return fail(c,"native extent overflow");return vi((int64_t)n);}
static bool equal(V a,V b){if(a.tag!=b.tag)return false;switch(a.tag){case NIL:return true;case BOOL:return a.u.b==b.u.b;case INT:return a.u.i==b.u.i;case STR:return seq(a.u.s,b.u.s);case ARRAY:if(a.u.a.n!=b.u.a.n)return false;for(size_t i=0;i<a.u.a.n;i++)if(!equal(a.u.a.p[i],b.u.a.p[i]))return false;return true;case OBJECT:if(a.u.o.n!=b.u.o.n)return false;for(size_t i=0;i<a.u.o.n;i++){bool found=false;for(size_t j=0;j<b.u.o.n;j++)if(seq(a.u.o.p[i].key,b.u.o.p[j].key)){found=equal(a.u.o.p[i].value,b.u.o.p[j].value);break;}if(!found)return false;}return true;}return false;}
static V compare(Ctx*c,const char*op,V a,V b){if(!strcmp(op,"eq"))return vb(equal(a,b));if(!strcmp(op,"ne"))return vb(!equal(a,b));if(!strcmp(op,"in")){A rows=list(c,b);for(size_t i=0;i<rows.n;i++)if(equal(a,rows.p[i]))return vb(true);return vb(false);}int64_t x=integer(c,a),y=integer(c,b);if(!strcmp(op,"lt"))return vb(x<y);if(!strcmp(op,"le"))return vb(x<=y);if(!strcmp(op,"gt"))return vb(x>y);if(!strcmp(op,"ge"))return vb(x>=y);return fail(c,"native comparison");}
static V mathop(Ctx*c,const char*op,V a,V b){int64_t x=integer(c,a),y=integer(c,b);if(c->error)return nil();
 if(!strcmp(op,"add")){if((y>0&&x>INT64_MAX-y)||(y<0&&x<INT64_MIN-y))return fail(c,"native integer overflow");return vi(x+y);}
 if(!strcmp(op,"sub")){if((y<0&&x>INT64_MAX+y)||(y>0&&x<INT64_MIN+y))return fail(c,"native integer overflow");return vi(x-y);}
 if(!strcmp(op,"mul")){if(x&&y){if(x>0){if((y>0&&x>INT64_MAX/y)||(y<0&&y<INT64_MIN/x))return fail(c,"native integer overflow");}else if((y>0&&x<INT64_MIN/y)||(y<0&&x<INT64_MAX/y))return fail(c,"native integer overflow");}return vi(x*y);}return fail(c,"native integer operation");}
static V range(Ctx*c,V a,V b){int64_t x=integer(c,a),y=integer(c,b);if(c->error||x>y)return fail(c,"native range");uint64_t n=(uint64_t)y-(uint64_t)x;if(n>SIZE_MAX)return fail(c,"native range extent");V out=array(c,(size_t)n,NULL);if(c->error)return nil();for(size_t i=0;i<(size_t)n;i++)out.u.a.p[i]=vi(x++);return out;}
static V concat(Ctx*c,size_t n,const V*v){bool strings=true;size_t total=0;for(size_t i=0;i<n;i++)if(v[i].tag!=STR)strings=false;
 for(size_t i=0;i<n;i++){size_t z=strings?v[i].u.s.n:list(c,v[i]).n;if(c->error||z>SIZE_MAX-total)return fail(c,"native concat extent");total+=z;}
 if(strings){char*p=alloc(c,total,1);if(!p)return nil();size_t at=0;for(size_t i=0;i<n;i++){memcpy(p+at,v[i].u.s.p,v[i].u.s.n);at+=v[i].u.s.n;}return vs(str(p,total));}
 V out=array(c,total,NULL);if(c->error)return nil();size_t at=0;for(size_t i=0;i<n;i++){A a=list(c,v[i]);memcpy(out.u.a.p+at,a.p,a.n*sizeof(V));at+=a.n;}return out;}
typedef struct {V value;int64_t key;size_t original;} SortRow;
static int row_order(const void*x,const void*y){const SortRow*a=x,*b=y;if(a->key!=b->key)return a->key<b->key?-1:1;return a->original<b->original?-1:a->original>b->original?1:0;}
static V sorted(Ctx*c,SortRow*r,size_t n,bool unique){if(c->error)return nil();qsort(r,n,sizeof *r,row_order);V out=array(c,n,NULL);if(c->error)return nil();size_t k=0;for(size_t i=0;i<n;i++)if(!unique||!i||r[i].key!=r[i-1].key)out.u.a.p[k++]=r[i].value;out.u.a.n=k;return out;}
"#;
fn quoted(s:&str)->String{let mut b=String::from("\"");for x in s.bytes(){match x{b'"'=>b.push_str("\\\""),b'\\'=>b.push_str("\\\\"),0x20..=0x7e=>b.push(x as char),_=>b.push_str(&format!("\\{x:03o}"))}}b.push('"');b}
fn string(s:&str)->String{format!("str({}, {})",quoted(s),s.len())}
fn lit(v:&Value)->Result<String,String>{Ok(match v{Value::Null=>"nil()".into(),Value::Bool(b)=>format!("vb({b})"),Value::String(s)=>format!("vs({})",string(s)),Value::Number(n)=>{let n=n.as_i64().ok_or("E_TYPE: C signed integer")?;if n==i64::MIN{"vi(INT64_MIN)".into()}else{format!("vi(INT64_C({n}))")}},Value::Array(a)=>{let values=a.iter().map(lit).collect::<Result<Vec<_>,_>>()?;format!("array(c,{}, {})",values.len(),if values.is_empty(){"NULL".into()}else{format!("(V[]){{{}}}",values.join(","))})},Value::Object(o)=>{let a=o.iter().map(|(k,v)|Ok(format!("{{{}, {}}}",string(k),lit(v)?))).collect::<Result<Vec<_>,String>>()?;format!("object(c,{}, {})",a.len(),if a.is_empty(){"NULL".into()}else{format!("(Entry[]){{{}}}",a.join(","))})}})}
struct Emitter{serial:u64,names:BTreeMap<String,String>}
impl Emitter{
 fn fresh(&mut self)->String{self.serial+=1;format!("v{}",self.serial)}
 fn temp(&mut self,out:&mut String,value:String)->String{let x=self.fresh();out.push_str(&format!("V {x}={value};\n"));x}
 fn expr(&mut self,n:&Value,env:&BTreeMap<String,String>,out:&mut String,depth:usize)->Result<String,String>{
  if depth>256{return Err("E_RESOURCE: C expression nesting".into());}let d=depth+1;let op=n["op"].as_str().ok_or("E_TYPE: C expression")?;
  let value=match op{
   "var"=>return env.get(n["name"].as_str().ok_or("E_SCOPE: C binding")?).cloned().ok_or("E_SCOPE: C binding absent".into()),
   "const"=>lit(&n["value"])?,
   "input"=>format!("get(c,input,{})",string(n["path"].as_str().unwrap_or(""))),
   "get"=>{if n.get("default").is_some(){return Err("E_UNSUPPORTED: C default path".into());}let a=self.expr(&n["value"],env,out,d)?;format!("get(c,{a},{})",string(n["path"].as_str().ok_or("E_TYPE: C path")?))},
   "at"=>{let a=self.expr(&n["value"],env,out,d)?;let b=self.expr(&n["key"],env,out,d)?;format!("at(c,{a},{b})")},
   "length"=>{let a=self.expr(&n["value"],env,out,d)?;format!("length(c,{a})")},
   "range"=>{let a=self.expr(&n["start"],env,out,d)?;let b=self.expr(&n["end"],env,out,d)?;format!("range(c,{a},{b})")},
   "array"|"concat"=>{let rows=if op=="array"{&n["items"]}else{&n["args"]};let a=rows.as_array().ok_or("E_TYPE: C collection")?.iter().map(|v|self.expr(v,env,out,d)).collect::<Result<Vec<_>,_>>()?;format!("{op}(c,{}, {})",a.len(),if a.is_empty(){"NULL".into()}else{format!("(V[]){{{}}}",a.join(","))})},
   "record"=>{let mut a=vec![];for(k,v)in n["fields"].as_object().ok_or("E_TYPE: C record")?{a.push(format!("{{{}, {}}}",string(k),self.expr(v,env,out,d)?));}format!("object(c,{}, {})",a.len(),if a.is_empty(){"NULL".into()}else{format!("(Entry[]){{{}}}",a.join(","))})},
   "compare"|"integer"=>{let a=n["args"].as_array().filter(|v|v.len()==2).ok_or("E_TYPE: C operands")?;let x=self.expr(&a[0],env,out,d)?;let y=self.expr(&a[1],env,out,d)?;format!("{}(c,{},{x},{y})",if op=="compare"{"compare"}else{"mathop"},quoted(n["operator"].as_str().ok_or("E_TYPE: C operator")?))},
   "not"=>{let a=self.expr(&n["value"],env,out,d)?;format!("vb(!truth(c,{a}))")},
   "if"=>{let cond=self.expr(&n["condition"],env,out,d)?;let dest=self.temp(out,"nil()".into());out.push_str(&format!("if(!c->error && truth(c,{cond})){{\n"));let a=self.expr(&n["then"],env,out,d)?;out.push_str(&format!("{dest}={a};\n}}else if(!c->error){{\n"));let b=self.expr(&n["else"],env,out,d)?;out.push_str(&format!("{dest}={b};\n}}\n"));return Ok(dest);},
   "and"|"or"=>{let dest=self.temp(out,format!("vb({})",op=="and"));for x in n["items"].as_array().ok_or("E_TYPE: C logic")?{out.push_str(&format!("if(!c->error && {}truth(c,{dest})){{\n",if op=="or"{"!"}else{""}));let a=self.expr(x,env,out,d)?;out.push_str(&format!("{dest}=vb(truth(c,{a}));\n}}\n"));}return Ok(dest);},
   "let"=>{let dest=self.temp(out,"nil()".into());out.push_str("{\n");let mut local=env.clone();for row in n["bindings"].as_array().ok_or("E_TYPE: C let")?{let a=self.expr(&row["value"],&local,out,d)?;local.insert(row["name"].as_str().ok_or("E_TYPE: C binding")?.into(),a);}let b=self.expr(&n["body"],&local,out,d)?;out.push_str(&format!("{dest}={b};\n}}\n"));return Ok(dest);},
   "fold"|"map"|"filter"|"sort"|"unique"=>{
      let a=self.expr(&n["value"],env,out,d)?;let rows=self.fresh();out.push_str(&format!("A {rows}=list(c,{a});\n"));let ix=self.fresh();let index=self.fresh();let item=self.fresh();let mut local=env.clone();local.insert(n["itemName"].as_str().unwrap_or("item").into(),item.clone());local.insert(n["indexName"].as_str().unwrap_or("index").into(),index.clone());
      let sorting=matches!(op,"sort"|"unique");if sorting&&n["order"]!="numeric"{return Err("E_UNSUPPORTED: C order".into());}
      let dest=if op=="fold"{let initial=self.expr(&n["initial"],env,out,d)?;self.temp(out,initial)}else{self.temp(out,if sorting{"nil()".into()}else{format!("array(c,{rows}.n,NULL)")})};
      let sort_buffer=self.fresh();if sorting{out.push_str(&format!("SortRow*{sort_buffer}=alloc(c,{rows}.n,sizeof(SortRow));\n"));}
      let count=self.fresh();if op=="filter"{out.push_str(&format!("size_t {count}=0;\n"));}
      out.push_str(&format!("for(size_t {ix}=0;!c->error&&{ix}<{rows}.n;{ix}++){{V {item}={rows}.p[{ix}],{index}=vi((int64_t){ix});\n"));
      if op=="fold"{let acc=self.fresh();out.push_str(&format!("V {acc}={dest};\n"));local.insert(n["accumulatorName"].as_str().unwrap_or("acc").into(),acc);}
      let b=self.expr(if sorting{&n["key"]}else{&n["body"]},&local,out,d)?;
      match op{"fold"=>out.push_str(&format!("{dest}={b};\n")),"map"=>out.push_str(&format!("{dest}.u.a.p[{ix}]={b};\n")),"filter"=>out.push_str(&format!("if(truth(c,{b})){dest}.u.a.p[{count}++]={item};\n")),_=>out.push_str(&format!("{sort_buffer}[{ix}]=(SortRow){{{item},integer(c,{b}),{ix}}};\n"))}
      out.push_str("}\n");if sorting{out.push_str(&format!("{dest}=sorted(c,{sort_buffer},{rows}.n,{});\n",op=="unique"));}if op=="filter"{out.push_str(&format!("if(!c->error){dest}.u.a.n={count};\n"));}return Ok(dest);
   },
   "call"=>{let f=self.names.get(n["name"].as_str().ok_or("E_SCOPE: C call")?).cloned().ok_or("E_DEPENDENCY: C call")?;let a=n["args"].as_array().ok_or("E_TYPE: C args")?.iter().map(|v|self.expr(v,env,out,d)).collect::<Result<Vec<_>,_>>()?;format!("{f}(c,input{})",if a.is_empty(){String::new()}else{format!(",{}",a.join(","))})},
   other=>return Err(format!("E_UNSUPPORTED: C lowering for {other}"))
  };Ok(self.temp(out,value))
 }
}
pub fn compile(host:&dyn HostSemantics,program:&Value)->Result<String,String>{compile_partition(host,program,None,&BTreeMap::new(),false)}
pub fn partition_runtime()->String{format!("#ifndef CONTROL_SYNTHESIZED_RUNTIME_H\n#define CONTROL_SYNTHESIZED_RUNTIME_H\n{RUNTIME}\n#endif\n")}
pub fn compile_partition(host:&dyn HostSemantics,program:&Value,stage:Option<&str>,ports:&BTreeMap<String,String>,partitioned:bool)->Result<String,String>{
 host.pure_closed(program)?;let functions=required(program,"functions")?.as_object().ok_or("E_TYPE: C functions")?;let mut em=Emitter{serial:0,names:functions.keys().enumerate().map(|(i,k)|(k.clone(),format!("mechanism{i}"))).collect()};
 let mut code=if partitioned{"#include \"source_runtime.h\"\n".to_owned()}else{String::from(RUNTIME)};
 for target in ports.values(){if !target.bytes().all(|b|b.is_ascii_alphanumeric()||b==b'_'){return Err("E_TYPE: C source port identity".into());}code.push_str(&format!("V {target}_solve(Ctx*,V);\n"));}
 for(name,f)in functions{let n=f["parameters"].as_array().ok_or("E_TYPE: C parameters")?.len();code.push_str(&format!("static V {}(Ctx*,V{});\n",em.names[name],",V".repeat(n)));}
 for(name,f)in functions{let id=em.names[name].clone();let mut env=BTreeMap::new();let mut args=vec!["Ctx*c".into(),"V input".into()];for p in f["parameters"].as_array().unwrap(){let a=em.fresh();env.insert(p.as_str().ok_or("E_TYPE: C name")?.into(),a.clone());args.push(format!("V {a}"));}code.push_str(&format!("static V {id}({}){{\n",args.join(",")));let ret=if let Some(target)=ports.get(name){if args.len()!=3{return Err("E_TYPE: exact one-record C source port".into());}let arg=args[2].strip_prefix("V ").ok_or("E_INTEGRITY: C port argument")?;format!("{target}_solve(c,{arg})")}else{em.expr(&f["body"],&env,&mut code,0)?};code.push_str(&format!("return c->error?nil():{ret};\n}}\n"));}
 let entry=stage.map(|s|format!("{s}_solve")).unwrap_or("solve".into());if !entry.bytes().all(|b|b.is_ascii_alphanumeric()||b==b'_'){return Err("E_SCOPE: C module identity".into());}code.push_str(&format!("V {entry}(Ctx*c,V input){{\n"));let ret=em.expr(&program["body"],&BTreeMap::new(),&mut code,0)?;code.push_str(&format!("return c->error?nil():{ret};\n}}\n"));Ok(code)
}
