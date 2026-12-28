//! General Java lowering for ordinary pure WP09 control/data flow. This is
//! compiler infrastructure, not an application-specific implementation.
use super::required;use crate::HostSemantics;use serde_json::Value;use std::collections::BTreeMap;
const RUNTIME:&str=r#"
    @FunctionalInterface interface Step {Object apply(Object item,long index,Object accumulator);}
    @FunctionalInterface interface Item {Object apply(Object item,long index);}
    @FunctionalInterface interface Iteration {Object apply(Object state,long index);}
    static Object iterate(Object state,Object maximum,Iteration condition,Iteration body){long max=integer(maximum);if(max<0)throw new IllegalArgumentException("native iterate maximum");long index=0;while(true){active();boolean running=truth(condition.apply(state,index));if(!running||index==max)return rec("state",state,"iterations",index,"complete",!running);active();state=body.apply(state,index);index++;}}

    static LinkedHashMap<String,Object> rec(Object... values){LinkedHashMap<String,Object> result=new LinkedHashMap<>();for(int i=0;i<values.length;i+=2)result.put((String)values[i],values[i+1]);return result;}
    static ArrayList<Object> arr(Object... values){return new ArrayList<>(Arrays.asList(values));}
    static List<?> list(Object value){if(!(value instanceof List<?> rows))throw new IllegalArgumentException("native collection");return rows;}
    static boolean truth(Object value){if(!(value instanceof Boolean b))throw new IllegalArgumentException("native boolean");return b;}
    static boolean integral(Object value){if(value instanceof java.math.BigInteger n)return n.compareTo(java.math.BigInteger.valueOf(Long.MIN_VALUE))>=0&&n.compareTo(java.math.BigInteger.ONE.shiftLeft(64).subtract(java.math.BigInteger.ONE))<=0;return value instanceof Byte||value instanceof Short||value instanceof Integer||value instanceof Long;}
    static java.math.BigInteger exactIntegerData(Object value){if(!integral(value))throw new IllegalArgumentException("native exact JSON integer");return value instanceof java.math.BigInteger n?n:java.math.BigInteger.valueOf(((Number)value).longValue());}
    static long integer(Object value){return exactIntegerData(value).longValueExact();}
    static boolean floating(Object value){return value instanceof Double||value instanceof Float;}
    static double real(Object value){if(!integral(value)&&!floating(value))throw new IllegalArgumentException("native numeric operand");double v=((Number)value).doubleValue();if(!Double.isFinite(v))throw new ArithmeticException("native finite binary64");return v;}
    static double arithmeticOp(String op,Object... values){double[] a=new double[values.length];for(int i=0;i<values.length;i++)a[i]=real(values[i]);double result;
        switch(op){case "add":result=0.0;for(double v:a)result+=v;break;case "mul":result=1.0;for(double v:a)result*=v;break;
        case "sub":case "div":case "pow":case "atan2":if(a.length!=2)throw new IllegalArgumentException("native binary arithmetic arity");if(op.equals("sub"))result=a[0]-a[1];else if(op.equals("div"))result=a[0]/a[1];else if(op.equals("pow"))result=StrictMath.pow(a[0],a[1]);else{if(a[0]==0.0&&a[1]==0.0)throw new ArithmeticException("native atan2 origin");result=StrictMath.atan2(a[0],a[1]);}break;
        case "min":case "max":if(a.length==0)throw new IllegalArgumentException("native empty reduction");result=a[0];for(int i=1;i<a.length;i++)result=op.equals("min")?Math.min(result,a[i]):Math.max(result,a[i]);break;
        default:if(a.length==0)throw new IllegalArgumentException("native unary operand");double x=a[0];result=switch(op){case "neg"->-x;case "abs"->Math.abs(x);case "sqrt"->StrictMath.sqrt(x);case "sin"->StrictMath.sin(x);case "cos"->StrictMath.cos(x);case "exp"->StrictMath.exp(x);case "log"->StrictMath.log(x);case "acos"->{if(a.length!=1)throw new IllegalArgumentException("native acos arity");yield StrictMath.acos(x);}case "floor"->Math.floor(x);case "ceil"->Math.ceil(x);default->throw new IllegalArgumentException("native binary64 operator");};
        }if(!Double.isFinite(result))throw new ArithmeticException("native nonfinite result");return result;}
    record RepresentedReal(java.math.BigInteger n,java.math.BigInteger d){}
    static RepresentedReal exactReal(Object value){
        if(integral(value))return new RepresentedReal(exactIntegerData(value),java.math.BigInteger.ONE);
        if(floating(value)){java.math.BigDecimal v=new java.math.BigDecimal(real(value));java.math.BigInteger n=v.unscaledValue();int scale=v.scale();return scale<0?new RepresentedReal(n.multiply(java.math.BigInteger.TEN.pow(-scale)),java.math.BigInteger.ONE):new RepresentedReal(n,java.math.BigInteger.TEN.pow(scale));}
        if(value instanceof Map<?,?> m&&m.size()==2&&m.containsKey("numerator")&&m.containsKey("denominator")){
            java.math.BigInteger n=java.math.BigInteger.valueOf(integer(m.get("numerator"))),d=exactIntegerData(m.get("denominator"));
            if(d.signum()<=0||!n.abs().gcd(d).equals(java.math.BigInteger.ONE))throw new IllegalArgumentException("native reduced rational");
            return new RepresentedReal(n,d);
        }
        throw new IllegalArgumentException("native finite represented-real operand");
    }
    static int exactOrder(RepresentedReal a,RepresentedReal b){return a.n().multiply(b.d()).compareTo(b.n().multiply(a.d()));}
    static int orderedCompare(Object a,Object b,boolean exact){if(exact||(a instanceof Map<?,?> x&&b instanceof Map<?,?> y&&x.containsKey("numerator")&&y.containsKey("numerator")))return exactOrder(exactReal(a),exactReal(b));if(integral(a)&&integral(b))return exactIntegerData(a).compareTo(exactIntegerData(b));if(floating(a)&&floating(b)){double x=real(a),y=real(b);return x<y?-1:x>y?1:0;}throw new IllegalArgumentException("native default comparison requires same numeric type");}
    static Object get(Object value,Object rawPath){return get(value,rawPath,null);}
    static Object get(Object value,Object rawPath,java.util.function.Supplier<Object> fallback){
        if(!(rawPath instanceof String path)||( !path.isEmpty()&&!path.startsWith("/")))throw new IllegalArgumentException("native JSON pointer");if(path.isEmpty())return value;
        Object current=value;for(String encoded:path.substring(1).split("/",-1)){String key=encoded.replace("~1","/").replace("~0","~");boolean found=false;
            if(current instanceof Map<?,?> m&&m.containsKey(key)){current=m.get(key);found=true;}
            else if(current instanceof List<?> rows&&key.matches("0|[1-9][0-9]*")){try{long index=Long.parseLong(key);if(index>=0&&index<rows.size()){current=rows.get((int)index);found=true;}}catch(NumberFormatException ignored){}}
            if(!found){if(fallback!=null)return fallback.get();throw new IllegalArgumentException("native missing path "+path);}
        }return current;
    }
    static int unicodeKeyCompare(String a,String b){int i=0,j=0;while(i<a.length()&&j<b.length()){int x=a.codePointAt(i),y=b.codePointAt(j);if(x!=y)return Integer.compare(x,y);i+=Character.charCount(x);j+=Character.charCount(y);}return i==a.length()?(j==b.length()?0:-1):1;}
    static List<Object> keys(Object value){if(!(value instanceof Map<?,?> m))throw new IllegalArgumentException("native record keys");ArrayList<String> ordered=new ArrayList<>();for(Object k:m.keySet()){if(!(k instanceof String name))throw new IllegalArgumentException("native record key");ordered.add(name);}ordered.sort(SourceProgramKeyOrder::compare);return new ArrayList<Object>(ordered);}
    static final class SourceProgramKeyOrder {static int compare(String a,String b){return unicodeKeyCompare(a,b);}}
    static List<Object> entries(Object value){ArrayList<Object> out=new ArrayList<>();for(Object k:keys(value))out.add(arr(k,at(value,k)));return out;}
    static Object object(Object value){LinkedHashMap<String,Object> out=new LinkedHashMap<>();for(Object item:list(value)){List<?> pair=list(item);if(pair.size()!=2||!(pair.get(0) instanceof String key))throw new IllegalArgumentException("native computed object entry");if(out.containsKey(key))throw new IllegalArgumentException("native duplicate computed key");out.put(key,pair.get(1));}return out;}
    static Object merge(boolean replace,Object... values){LinkedHashMap<String,Object> out=new LinkedHashMap<>();for(Object value:values){if(!(value instanceof Map<?,?> m))throw new IllegalArgumentException("native merge operand");for(var e:m.entrySet()){if(!(e.getKey() instanceof String key))throw new IllegalArgumentException("native merge key");if(!replace&&out.containsKey(key)&&!equal(out.get(key),e.getValue()))throw new IllegalArgumentException("native merge conflict");out.put(key,e.getValue());}}return out;}
    static Object at(Object value,Object key){if(value instanceof List<?> rows)return rows.get(Math.toIntExact(integer(key)));if(value instanceof Map<?,?> m&&m.containsKey(key))return m.get(key);throw new IllegalArgumentException("native index");}
    static long length(Object value){if(value instanceof List<?> rows)return rows.size();if(value instanceof Map<?,?> m)return m.size();if(value instanceof String s)return s.codePointCount(0,s.length());throw new IllegalArgumentException("native extent");}
    static boolean equal(Object a,Object b){if(a instanceof Number||b instanceof Number){if(integral(a)&&integral(b))return exactIntegerData(a).equals(exactIntegerData(b));if(floating(a)&&floating(b))return real(a)==real(b);return false;}if(a instanceof List<?> x&&b instanceof List<?> y){if(x.size()!=y.size())return false;for(int i=0;i<x.size();i++)if(!equal(x.get(i),y.get(i)))return false;return true;}if(a instanceof Map<?,?> x&&b instanceof Map<?,?> y){if(!x.keySet().equals(y.keySet()))return false;for(Object k:x.keySet())if(!equal(x.get(k),y.get(k)))return false;return true;}return Objects.equals(a,b);}
    static Object canonicalValue(Object value){
        if(value instanceof String text)return java.text.Normalizer.normalize(text,java.text.Normalizer.Form.NFC);
        if(value instanceof List<?> rows){List<Object> out=new ArrayList<>();for(Object row:rows)out.add(canonicalValue(row));return out;}
        if(value instanceof Map<?,?> input){Map<String,Object> out=new TreeMap<>();for(var e:input.entrySet()){if(!(e.getKey() instanceof String k))throw new IllegalArgumentException("native record key");String key=java.text.Normalizer.normalize(k,java.text.Normalizer.Form.NFC);if(out.containsKey(key))throw new IllegalArgumentException("native duplicate normalized key");out.put(key,canonicalValue(e.getValue()));}return out;}
        return value;
    }
    static boolean canonicalEqual(Object a,Object b){return equal(canonicalValue(a),canonicalValue(b));}
    static boolean patternType(Object v,String typ){return switch(typ){case "any"->true;case "number"->integral(v)||floating(v)&&Double.isFinite(((Number)v).doubleValue());case "integer"->integral(v);case "string"->v instanceof String;case "boolean"->v instanceof Boolean;case "array"->v instanceof List<?>;case "object"->v instanceof Map<?,?>;case "null"->v==null;default->v instanceof Map<?,?> row&&(typ.equals(row.get("type"))||typ.equals(row.get("nativeType")));};}
    static boolean matchPattern(Object p,Object v,Map<String,Object> bindings){active();
        if(p instanceof Map<?,?> pattern&&pattern.get("$var") instanceof String name){if(name.isEmpty())throw new IllegalArgumentException("native empty pattern variable");if(pattern.get("$type") instanceof String typ&&!patternType(v,typ))return false;
            if(bindings.containsKey(name))return equal(bindings.get(name),v);bindings.put(name,v);return true;}
        if(p instanceof List<?> a&&v instanceof List<?> b){if(a.size()!=b.size())return false;for(int i=0;i<a.size();i++)if(!matchPattern(a.get(i),b.get(i),bindings))return false;return true;}
        if(p instanceof Map<?,?> a&&v instanceof Map<?,?> b){if(!Boolean.TRUE.equals(a.get("$subset"))&&a.keySet().stream().filter(k->!"$subset".equals(k)).count()!=b.size())return false;
            for(var e:a.entrySet()){Object k=e.getKey();if("$subset".equals(k))continue;if(!b.containsKey(k)||!matchPattern(e.getValue(),b.get(k),bindings))return false;}return true;}
        return equal(p,v);
    }
    static Object matchResult(Object value,Object pattern){Map<String,Object> bindings=new LinkedHashMap<>();boolean matched=matchPattern(pattern,value,bindings);if(!matched)bindings.clear();return rec("matched",matched,"bindings",bindings);}
    static boolean cmp(String operator,Object a,Object b,boolean exact){switch(operator){case "eq":return canonicalEqual(a,b);case "ne":return !canonicalEqual(a,b);case "in":for(Object v:list(b))if(equal(a,v))return true;return false;default:int order=orderedCompare(a,b,exact);return switch(operator){case "lt"->order<0;case "le"->order<=0;case "gt"->order>0;case "ge"->order>=0;default->throw new IllegalArgumentException("native compare");};}}
    static void active(){if(Thread.currentThread().isInterrupted())throw new java.util.concurrent.CancellationException("native computation cancelled");}
    static Object fold(Object values,Object initial,Step step){Object acc=initial;long i=0;for(Object item:list(values)){active();acc=step.apply(item,i++,acc);}return acc;}
    static List<Object> map(Object values,Item item){ArrayList<Object> result=new ArrayList<>();long i=0;for(Object value:list(values)){active();result.add(item.apply(value,i++));}return result;}
    static List<Object> filter(Object values,Item predicate){ArrayList<Object> result=new ArrayList<>();long i=0;for(Object value:list(values)){active();if(truth(predicate.apply(value,i++)))result.add(value);}return result;}
    static List<Object> range(Object start,Object end){long a=integer(start),b=integer(end);if(a>b)throw new IllegalArgumentException("native range");ArrayList<Object> result=new ArrayList<>();for(long n=a;n<b;n++){active();result.add(n);}return result;}
    static Object concat(Object... values){boolean strings=true;for(Object v:values)strings&=v instanceof String;if(strings){StringBuilder s=new StringBuilder();for(Object v:values)s.append((String)v);return s.toString();}ArrayList<Object> a=new ArrayList<>();for(Object v:values)a.addAll(list(v));return a;}
    static List<Object> sort(Object values,Item key,boolean unique){record Row(Object value,RepresentedReal key,long ordinal){}ArrayList<Row> rows=new ArrayList<>();long i=0;for(Object value:list(values)){active();rows.add(new Row(value,exactReal(key.apply(value,i)),i++));}
        rows.sort((a,b)->{int c=exactOrder(a.key(),b.key());return c==0?Long.compare(a.ordinal(),b.ordinal()):c;});ArrayList<Object> out=new ArrayList<>();RepresentedReal last=null;boolean started=false;for(Row row:rows){if(!unique||!started||exactOrder(last,row.key())!=0){out.add(row.value());last=row.key();started=true;}}return out;}
    static Object integerOp(String op,Object left,Object right){long a=integer(left),b=integer(right);return switch(op){case "add"->Math.addExact(a,b);case "sub"->Math.subtractExact(a,b);case "mul"->Math.multiplyExact(a,b);case "div"->{if(b==0||(a==Long.MIN_VALUE&&b==-1))throw new ArithmeticException("native integer division");yield a/b;}case "rem"->{if(b==0)throw new ArithmeticException("native integer remainder");long r=a%b;yield r<0?(b<0?r-b:r+b):r;}default->throw new IllegalArgumentException("native integer operator");};}
    static final class PredicateFailure extends IllegalArgumentException implements java.util.function.Supplier<String> {final String code;PredicateFailure(String code){super("E_PREDICATE: "+code);this.code=code;}public String get(){return code;}}
    static Object sourcePort(Class<?> owner,java.util.function.Supplier<Object> value){try{return value.get();}catch(RuntimeException failure){if(failure.getClass().getEnclosingClass()==owner&&failure.getClass().getSimpleName().equals("PredicateFailure")&&failure instanceof java.util.function.Supplier<?> tagged&&tagged.get() instanceof String code)throw new PredicateFailure(code);throw failure;}}
    static Object require(Object condition,java.util.function.Supplier<Object> value,String code){if(!truth(condition))throw new PredicateFailure(code);return value.get();}
    static Object attempt(java.util.function.Supplier<Object> value){try{return rec("accepted",true,"value",value.get(),"error",null);}catch(PredicateFailure failure){return rec("accepted",false,"value",null,"error",rec("code","E_PREDICATE","message",failure.code));}}
    static Object block(java.util.function.Supplier<Object> action){active();return action.get();}
"#;
fn quoted(s:&str)->String{serde_json::to_string(s).unwrap()}
fn lit(value:&Value)->Result<String,String>{Ok(match value{
 Value::Null=>"((Object)null)".into(),Value::Bool(b)=>b.to_string(),Value::String(s)=>quoted(s),Value::Number(n)=>if let Some(v)=n.as_i64(){if v==i64::MIN{"Long.MIN_VALUE".into()}else{format!("{v}L")}}else if let Some(v)=n.as_u64(){format!("new java.math.BigInteger({})",quoted(&v.to_string()))}else if n.is_f64(){let v=n.as_f64().filter(|v|v.is_finite()).ok_or("E_TYPE: Java finite binary64 literal")?;format!("Double.longBitsToDouble(0x{:016x}L)",v.to_bits())}else{return Err("E_TYPE: Java mechanism exact signed integer literal".into())},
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
   "get"=>{let value=self.expression(&node["value"],env,d)?;let path=if let Some(path)=node["path"].as_str(){quoted(path)}else{self.expression(&node["path"],env,d)?};
    if let Some(default)=node.get("default"){format!("get({value},{path},()->({}))",self.expression(default,env,d)?)}else{format!("get({value},{path})")}}, 
   "object"=>format!("object({})",self.expression(&node["entries"],env,d)?),
   "keys"|"entries"=>format!("{op}({})",self.expression(&node["value"],env,d)?),
   "merge"=>{let args=node["args"].as_array().ok_or("E_TYPE: Java merge operands")?.iter().map(|n|self.expression(n,env,d)).collect::<Result<Vec<_>,_>>()?;format!("merge({}{})",node["replace"]==true,if args.is_empty(){String::new()}else{format!(",{}",args.join(","))})},
   "at"=>format!("at({},{})",self.expression(&node["value"],env,d)?,self.expression(&node["key"],env,d)?),
   "length"=>format!("length({})",self.expression(&node["value"],env,d)?),
   "match"=>format!("matchResult({},{})",self.expression(&node["value"],env,d)?,lit(&node["pattern"])?),
   "range"=>format!("range({},{})",self.expression(&node["start"],env,d)?,self.expression(&node["end"],env,d)?),
   "array"|"concat"=>{let values=if op=="array"{&node["items"]}else{&node["args"]};let args=values.as_array().ok_or("E_TYPE: Java list operands")?.iter().map(|v|self.expression(v,env,d)).collect::<Result<Vec<_>,_>>()?;format!("{}({})",if op=="array"{"arr"}else{"concat"},args.join(","))},
   "record"=>{let fields=node["fields"].as_object().ok_or("E_TYPE: Java record fields")?;let args=fields.iter().map(|(k,v)|Ok(format!("{},{}",quoted(k),self.expression(v,env,d)?))).collect::<Result<Vec<_>,String>>()?;format!("rec({})",args.join(","))},
   "if"=>format!("(truth({})?({}):({}))",self.expression(&node["condition"],env,d)?,self.expression(&node["then"],env,d)?,self.expression(&node["else"],env,d)?),
   "attempt"=>format!("attempt(()->({}))",self.expression(&node["value"],env,d)?),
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
    let mut local=env.clone();let item=self.fresh();let i=self.fresh();local.insert(if matches!(op,"sort"|"unique"){"item".into()}else{node["itemName"].as_str().unwrap_or("item").into()},item.clone());local.insert(node["indexName"].as_str().unwrap_or("index").into(),i.clone());
    if let Some(initial)=initial{let acc=self.fresh();local.insert(node["accumulatorName"].as_str().unwrap_or("acc").into(),acc.clone());let body=self.expression(&node["body"],&local,d)?;format!("fold({values},{initial},({item},{i},{acc})->({body}))")}
    else if matches!(op,"sort"|"unique"){if node["order"]!="numeric"{return Err("E_UNSUPPORTED: generic Java canonical sort ordering".into());}let key=if let Some(expression)=node.get("key"){self.expression(expression,&local,d)?}else{item.clone()};format!("sort({values},({item},{i})->({key}),{})",op=="unique")}
    else{let body=self.expression(&node["body"],&local,d)?;format!("{op}({values},({item},{i})->({body}))")}
   },
   "call"=>{let symbol=node["name"].as_str().ok_or("E_TYPE: Java function name")?;let function=self.names.get(symbol).cloned().ok_or("E_DEPENDENCY: Java generated function")?;
    let args=node["args"].as_array().ok_or("E_TYPE: Java call arguments")?.iter().map(|v|self.expression(v,env,d)).collect::<Result<Vec<_>,_>>()?;format!("{function}(input{})",if args.is_empty(){String::new()}else{format!(",{}",args.join(","))})},
   _=>return Err(format!("E_UNSUPPORTED: generic Java lowering for {op}")),
  };Ok(result)
 }
}
pub fn compile(host:&dyn HostSemantics,program:&Value,class:&str)->Result<String,String>{compile_ports(host,program,class,&BTreeMap::new())}
pub fn compile_ports(host:&dyn HostSemantics,program:&Value,class:&str,ports:&BTreeMap<String,String>)->Result<String,String>{
 host.pure_closed(program)?;
 if class.is_empty()||!class.chars().enumerate().all(|(i,c)|if i==0{c.is_ascii_alphabetic()}else{c.is_ascii_alphanumeric()||c=='_'}){return Err("E_SOURCE: generated Java mechanism class".into());}
 let functions=required(program,"functions")?.as_object().ok_or("E_TYPE: Java mechanism functions")?;
 let mut emitter=Emitter{names:functions.keys().enumerate().map(|(i,k)|(k.clone(),format!("mechanism{i}"))).collect(),serial:0};
 let mut code=format!("import java.util.*;\npublic final class {class} {{\n{RUNTIME}\n");
 for(name,function)in functions{
  let id=emitter.names[name].clone();let mut env=BTreeMap::new();let mut params=vec!["Object input".to_owned()];
  for p in function["parameters"].as_array().ok_or("E_TYPE: Java function parameters")?{let symbol=emitter.fresh();env.insert(p.as_str().ok_or("E_TYPE: Java parameter name")?.into(),symbol.clone());params.push(format!("Object {symbol}"));}
  let body=if let Some(target)=ports.get(name){if params.len()!=2||!target.bytes().all(|b|b.is_ascii_alphanumeric()||b==b'_'){return Err("E_TYPE: exact one-record Java source port".into());}let arg=params[1].strip_prefix("Object ").ok_or("E_INTEGRITY: Java port argument")?;format!("sourcePort({target}.class,()->{target}.solve({arg}))")}else{emitter.expression(&function["body"],&env,0)?};code.push_str(&format!(" static Object {id}({}){{active();return {body};}}\n",params.join(",")));
 }
 let body=emitter.expression(&program["body"],&BTreeMap::new(),0)?;
 code.push_str(&format!(" public static Object solve(Object input){{return {body};}}\n}}\n"));
 Ok(code)
}
