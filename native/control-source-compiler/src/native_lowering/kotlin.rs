//! Compile owned native source programs directly to ordinary Kotlin/JVM.
use super::required;use crate::HostSemantics;use serde_json::Value;use std::collections::BTreeMap;
const RUNTIME:&str=r#"
    class PredicateFailure(val sourceCode:String):IllegalStateException("E_PREDICATE: "+sourceCode),java.util.function.Supplier<String>{override fun get():String=sourceCode}
    private fun sourcePort(owner:Class<*>,value:()->Any?):Any?=try{value()}catch(failure:RuntimeException){if(failure.javaClass.enclosingClass==owner&&failure.javaClass.simpleName=="PredicateFailure"&&failure is java.util.function.Supplier<*>) {val code=failure.get();if(code is String)throw PredicateFailure(code)};throw failure}
    private fun attempt(value:()->Any?):Any?=try{rec("accepted" to true,"value" to value(),"error" to null)}catch(failure:PredicateFailure){rec("accepted" to false,"value" to null,"error" to rec("code" to "E_PREDICATE","message" to failure.sourceCode))}
    private fun rec(vararg pairs: Pair<String,Any?>): Map<String,Any?> = linkedMapOf(*pairs)
    private fun arr(vararg values: Any?): List<Any?> = values.toList()
    private fun list(v: Any?): List<*> = v as? List<*> ?: error("native collection")
    private fun truth(v: Any?): Boolean = v as? Boolean ?: error("native boolean")
    private fun integral(v:Any?):Boolean=when(v){is java.math.BigInteger->v>=java.math.BigInteger.valueOf(Long.MIN_VALUE)&&v<=java.math.BigInteger.ONE.shiftLeft(64).subtract(java.math.BigInteger.ONE);is Long,is Int,is Short,is Byte->true;else->false}
    private fun integerData(v:Any?):java.math.BigInteger{require(integral(v));return if(v is java.math.BigInteger)v else java.math.BigInteger.valueOf((v as Number).toLong())}
    private fun integer(v: Any?): Long = integerData(v).longValueExact()
    private fun floating(v:Any?):Boolean=v is Double||v is Float
    private fun real(v:Any?):Double{require(integral(v)||floating(v));return (v as Number).toDouble().also{require(it.isFinite())}}
    private data class RepresentedReal(val n:java.math.BigInteger,val d:java.math.BigInteger)
    private fun exactReal(v:Any?):RepresentedReal{
        if(integral(v))return RepresentedReal(integerData(v),java.math.BigInteger.ONE)
        if(floating(v)){val value=java.math.BigDecimal(real(v));val n=value.unscaledValue();val scale=value.scale();return if(scale<0)RepresentedReal(n.multiply(java.math.BigInteger.TEN.pow(-scale)),java.math.BigInteger.ONE)else RepresentedReal(n,java.math.BigInteger.TEN.pow(scale))}
        if(v is Map<*,*>&&v.size==2&&v.containsKey("numerator")&&v.containsKey("denominator")){val n=java.math.BigInteger.valueOf(integer(v["numerator"]));val d=integerData(v["denominator"]);require(d.signum()>0&&n.abs().gcd(d)==java.math.BigInteger.ONE);return RepresentedReal(n,d)}
        error("native finite represented-real operand")
    }
    private fun exactOrder(a:RepresentedReal,b:RepresentedReal):Int=a.n.multiply(b.d).compareTo(b.n.multiply(a.d))
    private fun order(a:Any?,b:Any?,exact:Boolean):Int{if(exact||a is Map<*,*>&&b is Map<*,*>&&a.containsKey("numerator")&&b.containsKey("numerator"))return exactOrder(exactReal(a),exactReal(b));if(integral(a)&&integral(b))return integerData(a).compareTo(integerData(b));if(floating(a)&&floating(b)){val x=real(a);val y=real(b);return if(x<y)-1 else if(x>y)1 else 0};error("native numeric comparison operand")}
    private fun get(v: Any?, path: String): Any? {
        if(path.isEmpty()) return v
        require(path.startsWith("/"))
        var x = v
        for(encoded in path.substring(1).split("/")) {
            val key = encoded.replace("~1","/").replace("~0","~")
            x = when(val row=x) { is Map<*,*> -> { require(row.containsKey(key)); row[key] }; is List<*> -> row[key.toInt()]; else -> error("native path") }
        }
        return x
    }
    private fun at(v: Any?, k: Any?): Any? = when(v) { is List<*> -> v[Math.toIntExact(integer(k))]; is Map<*,*> -> { require(v.containsKey(k)); v[k] }; else -> error("native index") }
    private fun unicodeKeyCompare(a:String,b:String):Int{var i=0;var j=0;while(i<a.length&&j<b.length){val x=a.codePointAt(i);val y=b.codePointAt(j);if(x!=y)return x.compareTo(y);i+=Character.charCount(x);j+=Character.charCount(y)};return if(i==a.length){if(j==b.length)0 else -1}else 1}
    private fun keys(v:Any?):List<String>{val m=v as? Map<*,*>?:error("native keys operand");return m.keys.map{it as? String?:error("native record key")}.sortedWith(Comparator { a,b -> unicodeKeyCompare(a,b) })}
    private fun entries(v:Any?):List<Any?> = keys(v).map{arr(it,at(v,it))}
    private fun computedObject(v:Any?):Map<String,Any?>{val out=linkedMapOf<String,Any?>();for(row in list(v)){val p=list(row);require(p.size==2);val k=p[0] as? String?:error("native computed object key");require(!out.containsKey(k));out[k]=p[1]};return out}
    private fun merge(replace:Boolean,vararg values:Any?):Map<String,Any?>{val out=linkedMapOf<String,Any?>();for(v in values){val m=v as? Map<*,*>?:error("native merge operand");for((key,value) in m){val k=key as? String?:error("native merge key");require(replace||!out.containsKey(k)||equal(out[k],value));out[k]=value}};return out}
    private fun iterate(initial:Any?,maximum:Any?,condition:(Any?,Long)->Any?,body:(Any?,Long)->Any?):Map<String,Any?>{val max=integer(maximum);require(max>=0);var state=initial;var index=0L;while(true){val running=truth(condition(state,index));if(!running||index==max)return rec("state" to state,"iterations" to index,"complete" to !running);state=body(state,index);index=Math.addExact(index,1L)}}
    private fun length(v: Any?): Long = when(v) { is List<*> -> v.size.toLong(); is Map<*,*> -> v.size.toLong(); is String -> v.codePointCount(0,v.length).toLong(); else -> error("native extent") }
    private fun equal(a: Any?,b: Any?): Boolean = when { a is Number||b is Number->when{integral(a)&&integral(b)->integerData(a)==integerData(b);floating(a)&&floating(b)->real(a)==real(b);else->false}; a is List<*> && b is List<*> -> a.size==b.size&&a.indices.all{equal(a[it],b[it])}; a is Map<*,*> && b is Map<*,*> -> a.keys==b.keys&&a.keys.all{equal(a[it],b[it])}; else -> a==b }
    private fun canonicalValue(v:Any?):Any?=when(v){is String->java.text.Normalizer.normalize(v,java.text.Normalizer.Form.NFC);is List<*>->v.map{canonicalValue(it)};is Map<*,*>->{val out=linkedMapOf<String,Any?>();for((k,value) in v){require(k is String);val name=java.text.Normalizer.normalize(k,java.text.Normalizer.Form.NFC);require(!out.containsKey(name));out[name]=canonicalValue(value)};out};else->v}
    private fun canonicalEqual(a:Any?,b:Any?):Boolean=equal(canonicalValue(a),canonicalValue(b))
    private fun patternType(v:Any?,typ:String):Boolean=when(typ){"any"->true;"number"->integral(v)||floating(v)&&(v as Number).toDouble().isFinite();"integer"->integral(v);"string"->v is String;"boolean"->v is Boolean;"array"->v is List<*>;"object"->v is Map<*,*>;"null"->v==null;else->v is Map<*,*>&&(v["type"]==typ||v["nativeType"]==typ)}
    private fun matchPattern(p:Any?,v:Any?,bindings:MutableMap<String,Any?>):Boolean{
        if(p is Map<*,*>){val name=p["\$var"];if(name is String){require(name.isNotEmpty());val typ=p["\$type"];if(typ is String&&!patternType(v,typ))return false;if(bindings.containsKey(name))return equal(bindings[name],v);bindings[name]=v;return true}}
        if(p is List<*>&&v is List<*>)return p.size==v.size&&p.indices.all{matchPattern(p[it],v[it],bindings)}
        if(p is Map<*,*>&&v is Map<*,*>){if(p["\$subset"]!=true&&p.keys.count{it!="\$subset"}!=v.size)return false;for((key,value)in p){if(key=="\$subset")continue;if(!v.containsKey(key)||!matchPattern(value,v[key],bindings))return false};return true}
        return equal(p,v)
    }
    private fun matchResult(value:Any?,pattern:Any?):Any?{val bindings=linkedMapOf<String,Any?>();val matched=matchPattern(pattern,value,bindings);if(!matched)bindings.clear();return rec("matched" to matched,"bindings" to bindings)}
    private fun cmp(op: String,a: Any?,b: Any?,exact:Boolean): Boolean = when(op) { "eq" -> canonicalEqual(a,b); "ne" -> !canonicalEqual(a,b); "in" -> list(b).any{equal(it,a)}; "lt" -> order(a,b,exact)<0; "le" -> order(a,b,exact)<=0; "gt" -> order(a,b,exact)>0; "ge" -> order(a,b,exact)>=0; else -> error("native compare") }
    private fun math(op: String,a: Any?,b: Any?): Long = when(op) { "add" -> Math.addExact(integer(a),integer(b)); "sub" -> Math.subtractExact(integer(a),integer(b)); "mul" -> Math.multiplyExact(integer(a),integer(b)); else -> error("native integer operation") }
    private fun fold(v: Any?, initial: Any?, f:(Any?,Long,Any?)->Any?): Any? { var acc=initial;list(v).forEachIndexed{i,x->acc=f(x,i.toLong(),acc)};return acc }
    private fun map(v: Any?,f:(Any?,Long)->Any?): List<Any?> = list(v).mapIndexed{i,x->f(x,i.toLong())}
    private fun filter(v: Any?,f:(Any?,Long)->Any?): List<Any?> = list(v).filterIndexed{i,x->truth(f(x,i.toLong()))}
    private fun range(a: Any?,b: Any?): List<Any?> { val lo=integer(a);val hi=integer(b);require(lo<=hi);Math.toIntExact(Math.subtractExact(hi,lo));return (lo until hi).toList() }
    private fun concat(vararg v: Any?): Any? = if(v.all{it is String})v.joinToString("") else v.flatMap{list(it)}
    private fun sort(v:Any?,key:(Any?,Long)->Any?,unique:Boolean): List<Any?> { data class Row(val value:Any?,val ordinal:Int,val key:Long);val rows=list(v).mapIndexed{i,x->Row(x,i,integer(key(x,i.toLong())))}.sortedWith(compareBy<Row>{it.key}.thenBy{it.ordinal});return (if(unique)rows.distinctBy{it.key}else rows).map{it.value} }
"#;
fn quoted(s:&str)->String{let mut out=String::from("\"");for c in s.chars(){match c{'"'=>out.push_str("\\\""),'\\'=>out.push_str("\\\\"),'$'=>out.push_str("\\$"),'\n'=>out.push_str("\\n"),'\r'=>out.push_str("\\r"),'\t'=>out.push_str("\\t"),c if c.is_control()=>out.push_str(&format!("\\u{:04x}",c as u32)),c=>out.push(c)}}out.push('"');out}
fn literal(v:&Value)->Result<String,String>{Ok(match v{Value::Null=>"null".into(),Value::Bool(b)=>b.to_string(),Value::String(s)=>quoted(s),Value::Number(n)=>if let Some(v)=n.as_i64(){if v==i64::MIN{"Long.MIN_VALUE".into()}else{format!("{v}L")}}else if let Some(v)=n.as_u64(){format!("java.math.BigInteger({})",quoted(&v.to_string()))}else{let v=n.as_f64().filter(|v|v.is_finite()).ok_or("E_TYPE: Kotlin finite binary64 literal")?;let bits=v.to_bits()as i64;format!("Double.fromBits({})",if bits==i64::MIN{"Long.MIN_VALUE".into()}else{format!("{bits}L")})},Value::Array(a)=>format!("arr({})",a.iter().map(literal).collect::<Result<Vec<_>,_>>()?.join(",")),Value::Object(o)=>format!("rec({})",o.iter().map(|(k,v)|Ok(format!("{} to {}",quoted(k),literal(v)?))).collect::<Result<Vec<_>,String>>()?.join(","))})}
struct Emit{names:BTreeMap<String,String>,serial:u64}
impl Emit{
 fn fresh(&mut self)->String{self.serial+=1;format!("v{}",self.serial)}
 fn expr(&mut self,n:&Value,env:&BTreeMap<String,String>,d:usize)->Result<String,String>{
  if d>256{return Err("E_RESOURCE: Kotlin source depth".into());}let op=n["op"].as_str().ok_or("E_TYPE: Kotlin expression")?;let depth=d+1;
  Ok(match op{
   "const"=>literal(&n["value"])?,
   "input"=>format!("get(input,{})",quoted(n["path"].as_str().unwrap_or(""))),
   "var"=>env.get(n["name"].as_str().ok_or("E_SCOPE: Kotlin variable")?).ok_or("E_SCOPE: Kotlin variable missing")?.clone(),
   "get"=>{if n.get("default").is_some(){return Err("E_UNSUPPORTED: default Kotlin path".into());}format!("get({}, {})",self.expr(&n["value"],env,depth)?,quoted(n["path"].as_str().ok_or("E_TYPE: Kotlin path")?))},
   "at"=>format!("at({}, {})",self.expr(&n["value"],env,depth)?,self.expr(&n["key"],env,depth)?),
   "length"=>format!("length({})",self.expr(&n["value"],env,depth)?),
   "keys"|"entries"=>format!("{op}({})",self.expr(&n["value"],env,depth)?),
   "object"=>format!("computedObject({})",self.expr(&n["entries"],env,depth)?),
   "merge"=>{let args=n["args"].as_array().ok_or("E_TYPE: Kotlin object merge operands")?.iter().map(|v|self.expr(v,env,depth)).collect::<Result<Vec<_>,_>>()?.join(",");format!("merge({}{})",n["replace"]==true,if args.is_empty(){String::new()}else{format!(",{args}")})},
   "match"=>format!("matchResult({}, {})",self.expr(&n["value"],env,depth)?,literal(&n["pattern"])?),
   "range"=>format!("range({}, {})",self.expr(&n["start"],env,depth)?,self.expr(&n["end"],env,depth)?),
   "array"|"concat"=>{let v=if op=="array"{&n["items"]}else{&n["args"]};let a=v.as_array().ok_or("E_TYPE: Kotlin array")?.iter().map(|x|self.expr(x,env,depth)).collect::<Result<Vec<_>,_>>()?.join(",");format!("{}({a})",if op=="array"{"arr"}else{"concat"})},
   "record"=>{let a=n["fields"].as_object().ok_or("E_TYPE: Kotlin record")?.iter().map(|(k,v)|Ok(format!("{} to ({})",quoted(k),self.expr(v,env,depth)?))).collect::<Result<Vec<_>,String>>()?.join(",");format!("rec({a})")},
   "if"=>format!("(if (truth({})) ({}) else ({}))",self.expr(&n["condition"],env,depth)?,self.expr(&n["then"],env,depth)?,self.expr(&n["else"],env,depth)?),
   "attempt"=>format!("attempt {{ {} }}",self.expr(&n["value"],env,depth)?),
   "assert"=>{let code=match n.get("code"){None=>"required owned constraint",Some(v)=>v.as_str().ok_or("E_TYPE: Kotlin owned predicate identifier")?};format!("run {{ if(!truth({}))throw PredicateFailure({}); {} }}",self.expr(&n["condition"],env,depth)?,quoted(code),self.expr(&n["value"],env,depth)?)},
   "iterate"=>{let initial=self.expr(&n["initial"],env,depth)?;let maximum=self.expr(&n["maximum"],env,depth)?;
    let state=n["stateName"].as_str().unwrap_or("state");let index=n["indexName"].as_str().unwrap_or("iteration");if state.is_empty()||index.is_empty()||state==index{return Err("E_TYPE: distinct iterate state/index bindings".into());}
    let mut scope=env.clone();let s=self.fresh();let i=self.fresh();scope.insert(state.into(),s.clone());scope.insert(index.into(),i.clone());let condition=self.expr(&n["condition"],&scope,depth)?;let body=self.expr(&n["body"],&scope,depth)?;
    format!("iterate({initial},{maximum},{{ {s},{i} -> {condition} }},{{ {s},{i} -> {body} }})")},
   "compare"|"integer"=>{let a=n["args"].as_array().filter(|v|v.len()==2).ok_or("E_TYPE: Kotlin binary operands")?;let operator=n["operator"].as_str().ok_or("E_TYPE: Kotlin op")?;let left=self.expr(&a[0],env,depth)?;let right=self.expr(&a[1],env,depth)?;if op=="compare"{if !matches!(operator,"eq"|"ne"|"in")&&n.get("numeric").is_some()&&n["numeric"]!="exact-real"{return Err("E_TYPE: Kotlin comparison numeric policy".into());}format!("cmp({}, {left}, {right}, {})",quoted(operator),n["numeric"]=="exact-real")}else{format!("math({}, {left}, {right})",quoted(operator))}},
   "and"|"or"=>{let a=n["items"].as_array().ok_or("E_TYPE: Kotlin logic")?.iter().map(|v|Ok(format!("truth({})",self.expr(v,env,depth)?))).collect::<Result<Vec<_>,String>>()?;if a.is_empty(){(op=="and").to_string()}else{format!("({})",a.join(if op=="and"{" && "}else{" || "}))}},
   "not"=>format!("(!truth({}))",self.expr(&n["value"],env,depth)?),
   "let"=>{let mut env=env.clone();let mut out=String::from("run {");for b in n["bindings"].as_array().ok_or("E_TYPE: Kotlin lexical block")?{let value=self.expr(&b["value"],&env,depth)?;let alias=self.fresh();out.push_str(&format!("val {alias}:Any? = {value};"));env.insert(b["name"].as_str().ok_or("E_TYPE: Kotlin name")?.into(),alias);}out.push_str(&self.expr(&n["body"],&env,depth)?);out.push('}');out},
   "fold"|"map"|"filter"|"sort"|"unique"=>{
    let values=self.expr(&n["value"],env,depth)?;let initial=if op=="fold"{Some(self.expr(&n["initial"],env,depth)?)}else{None};let item=self.fresh();let i=self.fresh();let mut env=env.clone();env.insert(n["itemName"].as_str().unwrap_or("item").into(),item.clone());env.insert(n["indexName"].as_str().unwrap_or("index").into(),i.clone());
    if op=="fold"{let acc=self.fresh();let init=initial.ok_or("E_INTEGRITY: Kotlin original fold initializer")?;env.insert(n["accumulatorName"].as_str().unwrap_or("acc").into(),acc.clone());format!("fold({values},{init}) {{ {item},{i},{acc} -> {} }}",self.expr(&n["body"],&env,depth)?)}
    else if matches!(op,"sort"|"unique"){if n["order"]!="numeric"{return Err("E_UNSUPPORTED: Kotlin sort order".into());}format!("sort({values},{{ {item},{i} -> {} }},{})",self.expr(&n["key"],&env,depth)?,op=="unique")}
    else{format!("{op}({values}) {{ {item},{i} -> {} }}",self.expr(&n["body"],&env,depth)?)}
   },
   "call"=>{let f=self.names.get(n["name"].as_str().ok_or("E_SCOPE: Kotlin call")?).ok_or("E_DEPENDENCY: Kotlin call")?.clone();let a=n["args"].as_array().ok_or("E_TYPE: Kotlin call args")?.iter().map(|v|self.expr(v,env,depth)).collect::<Result<Vec<_>,_>>()?;format!("{f}(input{})",if a.is_empty(){String::new()}else{format!(",{}",a.join(","))})},
   other=>return Err(format!("E_UNSUPPORTED: Kotlin lowering for {other}"))
  })
 }
}
pub fn compile(host:&dyn HostSemantics,program:&Value,class:&str)->Result<String,String>{compile_ports(host,program,class,&BTreeMap::new())}
pub fn compile_ports(host:&dyn HostSemantics,program:&Value,class:&str,ports:&BTreeMap<String,String>)->Result<String,String>{
 host.pure_closed(program)?;
 let functions=required(program,"functions")?.as_object().ok_or("E_TYPE: Kotlin native functions")?;
 let mut em=Emit{names:functions.keys().enumerate().map(|(i,k)|(k.clone(),format!("mechanism{i}"))).collect(),serial:0};
 let mut code=format!("object {class} {{\n{RUNTIME}\n");
 for(name,f)in functions{let id=em.names[name].clone();let mut env=BTreeMap::new();let mut args=vec!["input:Any?".into()];for p in f["parameters"].as_array().ok_or("E_TYPE: Kotlin parameters")?{let alias=em.fresh();env.insert(p.as_str().ok_or("E_TYPE: Kotlin parameter")?.into(),alias.clone());args.push(format!("{alias}:Any?"));}let body=if let Some(target)=ports.get(name){if args.len()!=2||!target.bytes().all(|b|b.is_ascii_alphanumeric()||b==b'_'){return Err("E_TYPE: exact one-record Kotlin source port".into());}let arg=args[1].strip_suffix(":Any?").ok_or("E_INTEGRITY: Kotlin port argument")?;format!("sourcePort({target}::class.java) {{ {target}.solve({arg}) }}")}else{em.expr(&f["body"],&env,0)?};code.push_str(&format!("private fun {id}({}):Any? = {body}\n",args.join(",")));}
 let body=em.expr(&program["body"],&BTreeMap::new(),0)?;code.push_str(&format!("@JvmStatic fun solve(input:Any?):Any? = {body}\n}}\n"));Ok(code)
}
