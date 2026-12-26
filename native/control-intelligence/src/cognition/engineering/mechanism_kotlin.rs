//! Compile owned native source programs directly to ordinary Kotlin/JVM.
use super::{analysis,required};use serde_json::Value;use std::collections::BTreeMap;
const RUNTIME:&str=r#"
    private fun rec(vararg pairs: Pair<String,Any?>): Map<String,Any?> = linkedMapOf(*pairs)
    private fun arr(vararg values: Any?): List<Any?> = values.toList()
    private fun list(v: Any?): List<*> = v as? List<*> ?: error("native collection")
    private fun truth(v: Any?): Boolean = v as? Boolean ?: error("native boolean")
    private fun integer(v: Any?): Long = when(v) { is Long -> v; is Int -> v.toLong(); is Short -> v.toLong(); is Byte -> v.toLong(); else -> error("native signed integer") }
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
    private fun length(v: Any?): Long = when(v) { is List<*> -> v.size.toLong(); is Map<*,*> -> v.size.toLong(); is String -> v.codePointCount(0,v.length).toLong(); else -> error("native extent") }
    private fun equal(a: Any?,b: Any?): Boolean = when { a is Number && b is Number -> integer(a)==integer(b); a is List<*> && b is List<*> -> a.size==b.size&&a.indices.all{equal(a[it],b[it])}; a is Map<*,*> && b is Map<*,*> -> a.keys==b.keys&&a.keys.all{equal(a[it],b[it])}; else -> a==b }
    private fun cmp(op: String,a: Any?,b: Any?): Boolean = when(op) { "eq" -> equal(a,b); "ne" -> !equal(a,b); "in" -> list(b).any{equal(it,a)}; "lt" -> integer(a)<integer(b); "le" -> integer(a)<=integer(b); "gt" -> integer(a)>integer(b); "ge" -> integer(a)>=integer(b); else -> error("native compare") }
    private fun math(op: String,a: Any?,b: Any?): Long = when(op) { "add" -> Math.addExact(integer(a),integer(b)); "sub" -> Math.subtractExact(integer(a),integer(b)); "mul" -> Math.multiplyExact(integer(a),integer(b)); else -> error("native integer operation") }
    private fun fold(v: Any?, initial: Any?, f:(Any?,Long,Any?)->Any?): Any? { var acc=initial;list(v).forEachIndexed{i,x->acc=f(x,i.toLong(),acc)};return acc }
    private fun map(v: Any?,f:(Any?,Long)->Any?): List<Any?> = list(v).mapIndexed{i,x->f(x,i.toLong())}
    private fun filter(v: Any?,f:(Any?,Long)->Any?): List<Any?> = list(v).filterIndexed{i,x->truth(f(x,i.toLong()))}
    private fun range(a: Any?,b: Any?): List<Any?> { val lo=integer(a);val hi=integer(b);require(lo<=hi);Math.toIntExact(Math.subtractExact(hi,lo));return (lo until hi).toList() }
    private fun concat(vararg v: Any?): Any? = if(v.all{it is String})v.joinToString("") else v.flatMap{list(it)}
    private fun sort(v:Any?,key:(Any?,Long)->Any?,unique:Boolean): List<Any?> { data class Row(val value:Any?,val ordinal:Int,val key:Long);val rows=list(v).mapIndexed{i,x->Row(x,i,integer(key(x,i.toLong())))}.sortedWith(compareBy<Row>{it.key}.thenBy{it.ordinal});return (if(unique)rows.distinctBy{it.key}else rows).map{it.value} }
"#;
fn quoted(s:&str)->String{let mut out=String::from("\"");for c in s.chars(){match c{'"'=>out.push_str("\\\""),'\\'=>out.push_str("\\\\"),'$'=>out.push_str("\\$"),'\n'=>out.push_str("\\n"),'\r'=>out.push_str("\\r"),'\t'=>out.push_str("\\t"),c if c.is_control()=>out.push_str(&format!("\\u{:04x}",c as u32)),c=>out.push(c)}}out.push('"');out}
fn literal(v:&Value)->Result<String,String>{Ok(match v{Value::Null=>"null".into(),Value::Bool(b)=>b.to_string(),Value::String(s)=>quoted(s),Value::Number(n)=>{let n=n.as_i64().ok_or("E_TYPE: Kotlin source signed integer")?;if n==i64::MIN{"Long.MIN_VALUE".into()}else{format!("{n}L")}},Value::Array(a)=>format!("arr({})",a.iter().map(literal).collect::<Result<Vec<_>,_>>()?.join(",")),Value::Object(o)=>format!("rec({})",o.iter().map(|(k,v)|Ok(format!("{} to {}",quoted(k),literal(v)?))).collect::<Result<Vec<_>,String>>()?.join(","))})}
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
   "range"=>format!("range({}, {})",self.expr(&n["start"],env,depth)?,self.expr(&n["end"],env,depth)?),
   "array"|"concat"=>{let v=if op=="array"{&n["items"]}else{&n["args"]};let a=v.as_array().ok_or("E_TYPE: Kotlin array")?.iter().map(|x|self.expr(x,env,depth)).collect::<Result<Vec<_>,_>>()?.join(",");format!("{}({a})",if op=="array"{"arr"}else{"concat"})},
   "record"=>{let a=n["fields"].as_object().ok_or("E_TYPE: Kotlin record")?.iter().map(|(k,v)|Ok(format!("{} to ({})",quoted(k),self.expr(v,env,depth)?))).collect::<Result<Vec<_>,String>>()?.join(",");format!("rec({a})")},
   "if"=>format!("(if (truth({})) ({}) else ({}))",self.expr(&n["condition"],env,depth)?,self.expr(&n["then"],env,depth)?,self.expr(&n["else"],env,depth)?),
   "compare"|"integer"=>{let a=n["args"].as_array().filter(|v|v.len()==2).ok_or("E_TYPE: Kotlin binary operands")?;format!("{}({}, {}, {})",if op=="compare"{"cmp"}else{"math"},quoted(n["operator"].as_str().ok_or("E_TYPE: Kotlin op")?),self.expr(&a[0],env,depth)?,self.expr(&a[1],env,depth)?)},
   "and"|"or"=>{let a=n["items"].as_array().ok_or("E_TYPE: Kotlin logic")?.iter().map(|v|Ok(format!("truth({})",self.expr(v,env,depth)?))).collect::<Result<Vec<_>,String>>()?;if a.is_empty(){(op=="and").to_string()}else{format!("({})",a.join(if op=="and"{" && "}else{" || "}))}},
   "not"=>format!("(!truth({}))",self.expr(&n["value"],env,depth)?),
   "let"=>{let mut env=env.clone();let mut out=String::from("run {");for b in n["bindings"].as_array().ok_or("E_TYPE: Kotlin lexical block")?{let value=self.expr(&b["value"],&env,depth)?;let alias=self.fresh();out.push_str(&format!("val {alias}:Any? = {value};"));env.insert(b["name"].as_str().ok_or("E_TYPE: Kotlin name")?.into(),alias);}out.push_str(&self.expr(&n["body"],&env,depth)?);out.push('}');out},
   "fold"|"map"|"filter"|"sort"|"unique"=>{
    let values=self.expr(&n["value"],env,depth)?;let item=self.fresh();let i=self.fresh();let mut env=env.clone();env.insert(n["itemName"].as_str().unwrap_or("item").into(),item.clone());env.insert(n["indexName"].as_str().unwrap_or("index").into(),i.clone());
    if op=="fold"{let acc=self.fresh();let init=self.expr(&n["initial"],&env,depth)?;env.insert(n["accumulatorName"].as_str().unwrap_or("acc").into(),acc.clone());format!("fold({values},{init}) {{ {item},{i},{acc} -> {} }}",self.expr(&n["body"],&env,depth)?)}
    else if matches!(op,"sort"|"unique"){if n["order"]!="numeric"{return Err("E_UNSUPPORTED: Kotlin sort order".into());}format!("sort({values},{{ {item},{i} -> {} }},{})",self.expr(&n["key"],&env,depth)?,op=="unique")}
    else{format!("{op}({values}) {{ {item},{i} -> {} }}",self.expr(&n["body"],&env,depth)?)}
   },
   "call"=>{let f=self.names.get(n["name"].as_str().ok_or("E_SCOPE: Kotlin call")?).ok_or("E_DEPENDENCY: Kotlin call")?.clone();let a=n["args"].as_array().ok_or("E_TYPE: Kotlin call args")?.iter().map(|v|self.expr(v,env,depth)).collect::<Result<Vec<_>,_>>()?;format!("{f}(input{})",if a.is_empty(){String::new()}else{format!(",{}",a.join(","))})},
   other=>return Err(format!("E_UNSUPPORTED: Kotlin lowering for {other}"))
  })
 }
}
pub(super) fn compile(program:&Value,class:&str)->Result<String,String>{compile_ports(program,class,&BTreeMap::new())}
pub(super) fn compile_ports(program:&Value,class:&str,ports:&BTreeMap<String,String>)->Result<String,String>{
 analysis::pure_closed(program)?;
 let functions=required(program,"functions")?.as_object().ok_or("E_TYPE: Kotlin native functions")?;
 let mut em=Emit{names:functions.keys().enumerate().map(|(i,k)|(k.clone(),format!("mechanism{i}"))).collect(),serial:0};
 let mut code=format!("object {class} {{\n{RUNTIME}\n");
 for(name,f)in functions{let id=em.names[name].clone();let mut env=BTreeMap::new();let mut args=vec!["input:Any?".into()];for p in f["parameters"].as_array().ok_or("E_TYPE: Kotlin parameters")?{let alias=em.fresh();env.insert(p.as_str().ok_or("E_TYPE: Kotlin parameter")?.into(),alias.clone());args.push(format!("{alias}:Any?"));}let body=if let Some(target)=ports.get(name){if args.len()!=2||!target.bytes().all(|b|b.is_ascii_alphanumeric()||b==b'_'){return Err("E_TYPE: exact one-record Kotlin source port".into());}let arg=args[1].strip_suffix(":Any?").ok_or("E_INTEGRITY: Kotlin port argument")?;format!("{target}.solve({arg})")}else{em.expr(&f["body"],&env,0)?};code.push_str(&format!("private fun {id}({}):Any? = {body}\n",args.join(",")));}
 let body=em.expr(&program["body"],&BTreeMap::new(),0)?;code.push_str(&format!("@JvmStatic fun solve(input:Any?):Any? = {body}\n}}\n"));Ok(code)
}
