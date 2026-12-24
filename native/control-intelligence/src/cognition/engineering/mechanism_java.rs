//! General Java lowering for ordinary pure WP09 control/data flow. This is
//! compiler infrastructure, not an application-specific implementation.
use super::{analysis,required};use serde_json::Value;use std::collections::BTreeMap;
const RUNTIME:&str=r#"
    @FunctionalInterface interface Step {Object apply(Object item,long index,Object accumulator);}
    @FunctionalInterface interface Item {Object apply(Object item,long index);}
    @FunctionalInterface interface Iteration {Object apply(Object state,long index);}
    static Object iterate(Object state,Object maximum,Iteration condition,Iteration body){long max=integer(maximum);if(max<0)throw new IllegalArgumentException("native iterate maximum");long index=0;while(true){active();boolean running=truth(condition.apply(state,index));if(!running||index==max)return rec("state",state,"iterations",index,"complete",!running);active();state=body.apply(state,index);index++;}}

    static LinkedHashMap<String,Object> rec(Object... values){LinkedHashMap<String,Object> result=new LinkedHashMap<>();for(int i=0;i<values.length;i+=2)result.put((String)values[i],values[i+1]);return result;}
    static ArrayList<Object> arr(Object... values){return new ArrayList<>(Arrays.asList(values));}
    static List<?> list(Object value){if(!(value instanceof List<?> rows))throw new IllegalArgumentException("native collection");return rows;}
    static boolean truth(Object value){if(!(value instanceof Boolean b))throw new IllegalArgumentException("native boolean");return b;}
    static long integer(Object value){if(!(value instanceof Byte||value instanceof Short||value instanceof Integer||value instanceof Long))throw new IllegalArgumentException("native integer");return ((Number)value).longValue();}
    static boolean integral(Object value){return value instanceof Byte||value instanceof Short||value instanceof Integer||value instanceof Long;}
    static boolean floating(Object value){return value instanceof Double||value instanceof Float;}
    static double real(Object value){if(!integral(value)&&!floating(value))throw new IllegalArgumentException("native numeric operand");double v=((Number)value).doubleValue();if(!Double.isFinite(v))throw new ArithmeticException("native finite binary64");return v;}
    static double arithmeticOp(String op,Object... values){double[] a=new double[values.length];for(int i=0;i<values.length;i++)a[i]=real(values[i]);double result;
        switch(op){case "add":result=0.0;for(double v:a)result+=v;break;case "mul":result=1.0;for(double v:a)result*=v;break;
        case "sub":case "div":case "pow":case "atan2":if(a.length!=2)throw new IllegalArgumentException("native binary arithmetic arity");if(op.equals("sub"))result=a[0]-a[1];else if(op.equals("div"))result=a[0]/a[1];else if(op.equals("pow"))result=StrictMath.pow(a[0],a[1]);else{if(a[0]==0.0&&a[1]==0.0)throw new ArithmeticException("native atan2 origin");result=StrictMath.atan2(a[0],a[1]);}break;
        case "min":case "max":if(a.length==0)throw new IllegalArgumentException("native empty reduction");result=a[0];for(int i=1;i<a.length;i++)result=op.equals("min")?Math.min(result,a[i]):Math.max(result,a[i]);break;
        default:if(a.length==0)throw new IllegalArgumentException("native unary operand");double x=a[0];result=switch(op){case "neg"->-x;case "abs"->Math.abs(x);case "sqrt"->StrictMath.sqrt(x);case "sin"->StrictMath.sin(x);case "cos"->StrictMath.cos(x);case "exp"->StrictMath.exp(x);case "log"->StrictMath.log(x);case "acos"->{if(a.length!=1)throw new IllegalArgumentException("native acos arity");yield StrictMath.acos(x);}case "floor"->Math.floor(x);case "ceil"->Math.ceil(x);default->throw new IllegalArgumentException("native binary64 operator");};
        }if(!Double.isFinite(result))throw new ArithmeticException("native nonfinite result");return result;}
    static java.math.BigDecimal exactReal(Object value){if(integral(value))return java.math.BigDecimal.valueOf(integer(value));return new java.math.BigDecimal(real(value));}
    static int orderedCompare(Object a,Object b,boolean exact){if(exact)return exactReal(a).compareTo(exactReal(b));if(integral(a)&&integral(b))return Long.compare(integer(a),integer(b));if(floating(a)&&floating(b)){double x=real(a),y=real(b);return x<y?-1:x>y?1:0;}throw new IllegalArgumentException("native default comparison requires same numeric type");}
    static Object get(Object value,String path){if(path.isEmpty())return value;if(!path.startsWith("/"))throw new IllegalArgumentException("native path");Object current=value;for(String encoded:path.substring(1).split("/",-1)){String key=encoded.replace("~1","/").replace("~0","~");
        if(current instanceof Map<?,?> m&&m.containsKey(key))current=m.get(key);else if(current instanceof List<?> rows&&key.matches("0|[1-9][0-9]*"))current=rows.get(Integer.parseInt(key));else throw new IllegalArgumentException("native missing path "+path);}return current;}
    static Object at(Object value,Object key){if(value instanceof List<?> rows)return rows.get(Math.toIntExact(integer(key)));if(value instanceof Map<?,?> m&&m.containsKey(key))return m.get(key);throw new IllegalArgumentException("native index");}
    static long length(Object value){if(value instanceof List<?> rows)return rows.size();if(value instanceof Map<?,?> m)return m.size();if(value instanceof String s)return s.codePointCount(0,s.length());throw new IllegalArgumentException("native extent");}
    static boolean equal(Object a,Object b){if(a instanceof Number||b instanceof Number){if(integral(a)&&integral(b))return integer(a)==integer(b);if(floating(a)&&floating(b))return real(a)==real(b);return false;}if(a instanceof List<?> x&&b instanceof List<?> y){if(x.size()!=y.size())return false;for(int i=0;i<x.size();i++)if(!equal(x.get(i),y.get(i)))return false;return true;}if(a instanceof Map<?,?> x&&b instanceof Map<?,?> y){if(!x.keySet().equals(y.keySet()))return false;for(Object k:x.keySet())if(!equal(x.get(k),y.get(k)))return false;return true;}return Objects.equals(a,b);}
    static boolean cmp(String operator,Object a,Object b,boolean exact){switch(operator){case "eq":return equal(a,b);case "ne":return !equal(a,b);case "in":for(Object v:list(b))if(equal(a,v))return true;return false;default:int order=orderedCompare(a,b,exact);return switch(operator){case "lt"->order<0;case "le"->order<=0;case "gt"->order>0;case "ge"->order>=0;default->throw new IllegalArgumentException("native compare");};}}
    static void active(){if(Thread.currentThread().isInterrupted())throw new java.util.concurrent.CancellationException("native computation cancelled");}
    static Object fold(Object values,Object initial,Step step){Object acc=initial;long i=0;for(Object item:list(values)){active();acc=step.apply(item,i++,acc);}return acc;}
    static List<Object> map(Object values,Item item){ArrayList<Object> result=new ArrayList<>();long i=0;for(Object value:list(values)){active();result.add(item.apply(value,i++));}return result;}
    static List<Object> filter(Object values,Item predicate){ArrayList<Object> result=new ArrayList<>();long i=0;for(Object value:list(values)){active();if(truth(predicate.apply(value,i++)))result.add(value);}return result;}
    static List<Object> range(Object start,Object end){long a=integer(start),b=integer(end);if(a>b)throw new IllegalArgumentException("native range");ArrayList<Object> result=new ArrayList<>();for(long n=a;n<b;n++){active();result.add(n);}return result;}
    static Object concat(Object... values){boolean strings=true;for(Object v:values)strings&=v instanceof String;if(strings){StringBuilder s=new StringBuilder();for(Object v:values)s.append((String)v);return s.toString();}ArrayList<Object> a=new ArrayList<>();for(Object v:values)a.addAll(list(v));return a;}
    static List<Object> sort(Object values,Item key,boolean unique){record Row(Object value,Object key,long ordinal){}ArrayList<Row> rows=new ArrayList<>();long i=0;for(Object value:list(values)){active();rows.add(new Row(value,key.apply(value,i),i++));}
        rows.sort((a,b)->{int c=Long.compare(integer(a.key()),integer(b.key()));return c==0?Long.compare(a.ordinal(),b.ordinal()):c;});ArrayList<Object> out=new ArrayList<>();Object last=null;boolean started=false;for(Row row:rows){if(!unique||!started||!equal(last,row.key())){out.add(row.value());last=row.key();started=true;}}return out;}
    static Object integerOp(String op,Object left,Object right){long a=integer(left),b=integer(right);return switch(op){case "add"->Math.addExact(a,b);case "sub"->Math.subtractExact(a,b);case "mul"->Math.multiplyExact(a,b);case "div"->{if(b==0||(a==Long.MIN_VALUE&&b==-1))throw new ArithmeticException("native integer division");yield a/b;}case "rem"->{if(b==0)throw new ArithmeticException("native integer remainder");long r=a%b;yield r<0?(b<0?r-b:r+b):r;}default->throw new IllegalArgumentException("native integer operator");};}
    static Object require(Object condition,java.util.function.Supplier<Object> value,String code){if(!truth(condition))throw new IllegalArgumentException("E_PREDICATE: "+code);return value.get();}
    static Object block(java.util.function.Supplier<Object> action){active();return action.get();}
"#;
fn quoted(s:&str)->String{serde_json::to_string(s).unwrap()}
fn lit(value:&Value)->Result<String,String>{Ok(match value{
 Value::Null=>"null".into(),Value::Bool(b)=>b.to_string(),Value::String(s)=>quoted(s),Value::Number(n)=>if let Some(v)=n.as_i64(){if v==i64::MIN{"Long.MIN_VALUE".into()}else{format!("{v}L")}}else if n.is_f64(){let v=n.as_f64().filter(|v|v.is_finite()).ok_or("E_TYPE: Java finite binary64 literal")?;format!("Double.longBitsToDouble(0x{:016x}L)",v.to_bits())}else{return Err("E_TYPE: Java mechanism exact signed integer literal".into())},
 Value::Array(a)=>format!("arr({})",a.iter().map(lit).collect::<Result<Vec<_>,_>>()?.join(",")),
 Value::Object(o)=>format!("rec({})",o.iter().map(|(k,v)|Ok(format!("{},{}",quoted(k),lit(v)?))).collect::<Result<Vec<_>,String>>()?.join(",")),
})}
struct Emitter{names:BTreeMap<String,String>,serial:u64}
impl Emitter{
 fn fresh(&mut self)->String{self.serial+=1;format!("v{}",self.serial)}
 fn expression(&mut self,node:&Value,env:&BTreeMap<String,String>,depth:usize)->Result<String,String>{
  if depth>256{return Err("E_RESOURCE: generic Java source stack extent".into());}
  let op=node["op"].as_str().ok_or("E_TYPE: Java mechanism expression")?;let d=depth+1;
  let result=match op{
   "const"=>lit(&node["value"])?,
   "input"=>{let path=node["path"].as_str().unwrap_or("");format!("get(input,{})",quoted(path))},
   "var"=>env.get(node["name"].as_str().ok_or("E_TYPE: Java native binding")?).cloned().ok_or("E_SCOPE: Java native binding absent")?,
   "get"=>{if node.get("default").is_some(){return Err("E_UNSUPPORTED: generic Java default path semantics".into());}format!("get({},{})",self.expression(&node["value"],env,d)?,quoted(node["path"].as_str().ok_or("E_TYPE: Java path")?))},
   "at"=>format!("at({},{})",self.expression(&node["value"],env,d)?,self.expression(&node["key"],env,d)?),
   "length"=>format!("length({})",self.expression(&node["value"],env,d)?),
   "range"=>format!("range({},{})",self.expression(&node["start"],env,d)?,self.expression(&node["end"],env,d)?),
   "array"|"concat"=>{let values=if op=="array"{&node["items"]}else{&node["args"]};let args=values.as_array().ok_or("E_TYPE: Java list operands")?.iter().map(|v|self.expression(v,env,d)).collect::<Result<Vec<_>,_>>()?;format!("{}({})",if op=="array"{"arr"}else{"concat"},args.join(","))},
   "record"=>{let fields=node["fields"].as_object().ok_or("E_TYPE: Java record fields")?;let args=fields.iter().map(|(k,v)|Ok(format!("{},{}",quoted(k),self.expression(v,env,d)?))).collect::<Result<Vec<_>,String>>()?;format!("rec({})",args.join(","))},
   "if"=>format!("(truth({})?({}):({}))",self.expression(&node["condition"],env,d)?,self.expression(&node["then"],env,d)?,self.expression(&node["else"],env,d)?),
   "assert"=>{let code=match node.get("code"){None=>"required owned constraint",Some(v)=>v.as_str().ok_or("E_TYPE: Java owned predicate identifier")?};format!("require({},()->({}),{})",self.expression(&node["condition"],env,d)?,self.expression(&node["value"],env,d)?,quoted(code))},
   "arithmetic"=>{let operator=node["operator"].as_str().ok_or("E_TYPE: Java binary64 operator")?;if !matches!(operator,"add"|"mul"|"sub"|"div"|"pow"|"min"|"max"|"neg"|"abs"|"sqrt"|"sin"|"cos"|"exp"|"log"|"acos"|"atan2"|"floor"|"ceil"){return Err("E_UNSUPPORTED: Java binary64 operator".into());}let args=node["args"].as_array().ok_or("E_TYPE: Java binary64 operands")?.iter().map(|v|self.expression(v,env,d)).collect::<Result<Vec<_>,_>>()?;format!("arithmeticOp({}{})",quoted(operator),if args.is_empty(){String::new()}else{format!(",{}",args.join(","))})},
   "integer"=>{let args=node["args"].as_array().filter(|v|v.len()==2).ok_or("E_TYPE: Java integer operands")?;format!("integerOp({},{},{})",quoted(node["operator"].as_str().ok_or("E_TYPE: Java integer operator")?),self.expression(&args[0],env,d)?,self.expression(&args[1],env,d)?)},
   "compare"=>{let args=node["args"].as_array().filter(|v|v.len()==2).ok_or("E_TYPE: Java comparison operands")?;let operator=node["operator"].as_str().ok_or("E_TYPE: Java comparator")?;let exact=match node.get("numeric"){None=>false,Some(_) if matches!(operator,"eq"|"ne"|"in")=>false,Some(v) if v=="exact-real"=>true,_=>return Err("E_UNSUPPORTED: explicit Java numeric comparison policy".into())};format!("cmp({},{},{},{exact})",quoted(operator),self.expression(&args[0],env,d)?,self.expression(&args[1],env,d)?)},
   "and"|"or"=>{let terms=node["items"].as_array().ok_or("E_TYPE: Java boolean operands")?.iter().map(|v|Ok(format!("truth({})",self.expression(v,env,d)?))).collect::<Result<Vec<_>,String>>()?;if terms.is_empty(){(op=="and").to_string()}else{format!("({})",terms.join(if op=="and"{"&&"}else{"||"}))}},
   "not"=>format!("(!truth({}))",self.expression(&node["value"],env,d)?),
   "let"=>{let mut local=env.clone();let mut body=String::new();for row in node["bindings"].as_array().ok_or("E_TYPE: Java lexical block")?{let value=self.expression(&row["value"],&local,d)?;let name=self.fresh();body.push_str(&format!("final Object {name}={value};"));local.insert(row["name"].as_str().ok_or("E_TYPE: Java lexical symbol")?.into(),name);}
    let value=self.expression(&node["body"],&local,d)?;format!("block(()->{{{body}return {value};}})")},
   "iterate"=>{let initial=self.expression(&node["initial"],env,d)?;let maximum=self.expression(&node["maximum"],env,d)?;
    let state=node["stateName"].as_str().unwrap_or("state");let index=node["indexName"].as_str().unwrap_or("iteration");if state.is_empty()||index.is_empty()||state==index{return Err("E_TYPE: distinct iterate state/index bindings".into());}
    let mut local=env.clone();let s=self.fresh();let i=self.fresh();local.insert(state.into(),s.clone());local.insert(index.into(),i.clone());let condition=self.expression(&node["condition"],&local,d)?;let body=self.expression(&node["body"],&local,d)?;
    format!("iterate({initial},{maximum},({s},{i})->({condition}),({s},{i})->({body}))")},
   "fold"|"map"|"filter"|"sort"|"unique"=>{
    let values=self.expression(&node["value"],env,d)?;let initial=if op=="fold"{Some(self.expression(&node["initial"],env,d)?)}else{None};
    let mut local=env.clone();let item=self.fresh();let i=self.fresh();local.insert(node["itemName"].as_str().unwrap_or("item").into(),item.clone());local.insert(node["indexName"].as_str().unwrap_or("index").into(),i.clone());
    if let Some(initial)=initial{let acc=self.fresh();local.insert(node["accumulatorName"].as_str().unwrap_or("acc").into(),acc.clone());let body=self.expression(&node["body"],&local,d)?;format!("fold({values},{initial},({item},{i},{acc})->({body}))")}
    else if matches!(op,"sort"|"unique"){if node["order"]!="numeric"{return Err("E_UNSUPPORTED: generic Java canonical sort ordering".into());}let key=self.expression(&node["key"],&local,d)?;format!("sort({values},({item},{i})->({key}),{})",op=="unique")}
    else{let body=self.expression(&node["body"],&local,d)?;format!("{op}({values},({item},{i})->({body}))")}
   },
   "call"=>{let symbol=node["name"].as_str().ok_or("E_TYPE: Java function name")?;let function=self.names.get(symbol).cloned().ok_or("E_DEPENDENCY: Java generated function")?;
    let args=node["args"].as_array().ok_or("E_TYPE: Java call arguments")?.iter().map(|v|self.expression(v,env,d)).collect::<Result<Vec<_>,_>>()?;format!("{function}(input{})",if args.is_empty(){String::new()}else{format!(",{}",args.join(","))})},
   _=>return Err(format!("E_UNSUPPORTED: generic Java lowering for {op}")),
  };Ok(result)
 }
}
pub(super) fn compile(program:&Value,class:&str)->Result<String,String>{
 analysis::pure_closed(program)?;
 if class.is_empty()||!class.chars().enumerate().all(|(i,c)|if i==0{c.is_ascii_alphabetic()}else{c.is_ascii_alphanumeric()||c=='_'}){return Err("E_SOURCE: generated Java mechanism class".into());}
 let functions=required(program,"functions")?.as_object().ok_or("E_TYPE: Java mechanism functions")?;
 let mut emitter=Emitter{names:functions.keys().enumerate().map(|(i,k)|(k.clone(),format!("mechanism{i}"))).collect(),serial:0};
 let mut code=format!("import java.util.*;\npublic final class {class} {{\n{RUNTIME}\n");
 for(name,function)in functions{
  let id=emitter.names[name].clone();let mut env=BTreeMap::new();let mut params=vec!["Object input".to_owned()];
  for p in function["parameters"].as_array().ok_or("E_TYPE: Java function parameters")?{let symbol=emitter.fresh();env.insert(p.as_str().ok_or("E_TYPE: Java parameter name")?.into(),symbol.clone());params.push(format!("Object {symbol}"));}
  let body=emitter.expression(&function["body"],&env,0)?;code.push_str(&format!(" static Object {id}({}){{active();return {body};}}\n",params.join(",")));
 }
 let body=emitter.expression(&program["body"],&BTreeMap::new(),0)?;
 code.push_str(&format!(" public static Object solve(Object input){{return {body};}}\n}}\n"));
 Ok(code)
}
