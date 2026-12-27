//! Type-directed construction basis from the owned WP09 pure interpreter.
//! This is language infrastructure, not an application/template generator:
//! a new goal may compose scalar operations, lexical collection bindings,
//! reductions, record projections and generic control. Only exact original
//! input/output *shapes* determine the admitted types and field paths.
//! The program search still has to discover an implementation from original
//! fit values and independently assess it on unseen original outcomes.
use serde_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet};
type R<T>=Result<T,String>;
const OWNED_PROGRAM_SOURCE:&[u8]=include_bytes!("../../../../shared/asterion-files/native/src/native_program.rs");
fn sha(s:&str)->String{asterion_store::persistence::hash(s.as_bytes())}
fn hole(id:&str,t:&str)->Value{json!({"$hole":id,"type":t,"bind":{}})}
fn bound_hole(id:&str,t:&str,bindings:&BTreeMap<String,String>)->Value{json!({"$hole":id,"type":t,"bind":bindings})}
fn var(n:&str)->Value{json!({"op":"var","name":n})}
fn c(v:Value)->Value{json!({"op":"const","value":v})}
fn typ(s:&Value)->Option<&'static str>{
 if s["nullable"]==true{return Some("any");}
 match s["kind"].as_str(){Some("record")=>Some("object"),Some("array")=>Some("array"),Some("integer")=>Some("integer"),Some("number")=>Some("number"),Some("boolean")=>Some("boolean"),Some("string")=>Some("string"),Some("null")=>Some("null"),Some("union")=>{let mut kinds=s["variants"].as_array()?.iter().map(typ).collect::<Option<BTreeSet<_>>>()?;if kinds.len()==1{kinds.pop_first()}else if kinds.is_empty(){None}else{Some("any")}},_=>None}
}
fn escape(s:&str)->String{s.replace('~',"~0").replace('/',"~1")}
fn gather(s:&Value,types:&mut BTreeSet<String>,arrays:&mut BTreeMap<String,Value>,records:&mut BTreeMap<String,Value>,depth:u8){
 if depth>8{return;}if let Some(t)=typ(s){types.insert(t.to_owned());}
 if s["nullable"]==true{let mut nonnull=s.clone();nonnull.as_object_mut().unwrap().remove("nullable");types.insert("null".into());gather(&nonnull,types,arrays,records,depth+1);return;}
 if s["kind"]=="union"{for variant in s["variants"].as_array().into_iter().flatten(){gather(variant,types,arrays,records,depth+1);}return;}
 if s["kind"]=="array"{let item=&s["item"];if typ(item).is_some(){arrays.insert(sha(&item.to_string()),item.clone());gather(item,types,arrays,records,depth+1);}}
 if s["kind"]=="record"{records.insert(sha(&s.to_string()),s.clone());for x in s["fields"].as_object().into_iter().flatten().map(|(_,x)|x){gather(x,types,arrays,records,depth+1);}}
}
fn properties(s:&Value,path:&str,out:&mut BTreeMap<(String,String),Value>,depth:u8){
 if depth>6||s["optional"]==true||s["nullable"]==true{return;}
 if !path.is_empty(){if let Some(t)=typ(s){out.insert((path.to_owned(),t.to_owned()),s.clone());}}
 if s["kind"]=="record"{for(k,v)in s["fields"].as_object().into_iter().flatten(){properties(v,&format!("{path}/{}",escape(k)),out,depth+1);}}else if s["kind"]=="union"{for key in super::native_skill::common_record_keys(s){if let Some(role)=super::native_skill::total_port_shape(s,&[key.clone()]){properties(&role,&format!("{path}/{}",escape(&key)),out,depth+1);}}}
}
struct Basis{productions:Vec<Value>,roots:Vec<String>,seen:BTreeSet<String>,source:String}
impl Basis{
 fn add(&mut self,t:&str,node:Value,requires:BTreeMap<String,String>){
  let Some(op)=node["op"].as_str()else{return;};
  // Every admitted intrinsic must have an actual opcode in the exact
  // owned runtime source. There are no fabricated remote mechanisms.
  if !self.source.contains(&format!("\"{op}\"")){return;}
  let signature=sha(&json!([t,node,requires]).to_string());if self.seen.insert(signature.clone())&&self.productions.len()<192{
   self.productions.push(json!({"id":format!("owned-native-intrinsic-{}",&signature[..24]),"resultType":t,"template":node,"requires":requires,"sourceRoots":self.roots}));
  }
 }
 fn p(&mut self,t:&str,node:Value){self.add(t,node,BTreeMap::new());}
 fn variable(&mut self,name:&str,t:&str){self.add(t,var(name),BTreeMap::from([(name.to_owned(),t.to_owned())]));}
 fn variable_fields(&mut self,name:&str,shape:&Value){
  let Some(t)=typ(shape)else{return;};self.variable(name,t);
  let mut fields=BTreeMap::new();properties(shape,"",&mut fields,0);
  for((path,kind),_)in fields.into_iter().take(10){self.add(&kind,json!({"op":"get","value":var(name),"path":path}),BTreeMap::from([(name.to_owned(),t.to_owned())]));}
 }
}
pub(super) fn augment(grammar:&Value,mapping:&Value)->R<Value>{
 let mut types=BTreeSet::new();let mut arrays=BTreeMap::new();let mut records=BTreeMap::new();
 for r in mapping["inputRoles"].as_array().into_iter().flatten(){gather(&r["shape"],&mut types,&mut arrays,&mut records,0);}
 gather(&mapping["outputShape"],&mut types,&mut arrays,&mut records,0);
 if types.is_empty(){return Ok(grammar.clone());}
 let source_sha=asterion_store::persistence::hash(OWNED_PROGRAM_SOURCE);
 let source_root=format!("owned-wp09-pure-language:{source_sha}");
 let fit=mapping["fitTable"]["sourceId"].as_str().ok_or("E_EVIDENCE: intrinsic grammar original shape observation")?;
 let input_shape_roles=mapping["inputRoles"].as_array().into_iter().flatten().map(|r|json!({"role":r["role"],"shape":r["shape"]})).collect::<Vec<_>>();
 let shape_root=format!("original-observed-interface-types:{}",sha(&json!([fit,mapping["fitTable"]["sourceSha256"],input_shape_roles,mapping["outputShape"]]).to_string()));
 let mut basis=Basis{productions:Vec::new(),roots:vec![source_root.clone(),fit.to_owned(),shape_root.clone()],seen:BTreeSet::new(),
   source:String::from_utf8_lossy(OWNED_PROGRAM_SOURCE).into_owned()};
 // Generic boolean control and neutral values. No threshold, output value
 // or task-specific constant is extracted from original expected labels.
 types.insert("boolean".into());basis.p("boolean",c(json!(true)));basis.p("boolean",c(json!(false)));
 if types.contains("null"){basis.p("null",c(Value::Null));}
 if types.contains("any"){
  // A finite actual observed source type alternative may require generic
  // conditional dispatch. Use owned raw typed matching; no held label or
  // scenario-specific value is added to the construction vocabulary.
  for kind in types.clone().into_iter().filter(|k|matches!(k.as_str(),"integer"|"number"|"boolean"|"string"|"object"|"array"|"null")){
   basis.p("boolean",json!({"op":"get","value":{"op":"match","value":hole("variant","any"),"pattern":{"$var":"observed_variant","$type":kind}},"path":"/matched"}));
  }
 }
 basis.p("boolean",json!({"op":"not","value":hole("condition","boolean")}));
 for op in ["and","or"]{basis.p("boolean",json!({"op":op,"items":[hole("a","boolean"),hole("b","boolean")]}));}
 if types.contains("integer")||types.contains("number")||types.contains("array")||types.contains("string"){types.insert("integer".into());}
 if types.contains("integer"){
  for v in [0,1,-1]{basis.p("integer",c(json!(v)));}
  for op in ["add","sub","mul","div","rem","and","or","xor","shl","shr"]{
   basis.p("integer",json!({"op":"integer","operator":op,"args":[hole("a","integer"),hole("b","integer")]}));
  }
  for op in ["lt","le","gt","ge"]{basis.p("boolean",json!({"op":"compare","operator":op,"numeric":"exact-real","args":[hole("a","integer"),hole("b","integer")]}));}
 }
 if types.contains("number"){
  for op in ["add","sub","mul","div","min","max","pow"]{basis.p("number",json!({"op":"arithmetic","operator":op,"args":[hole("a","number"),hole("b","number")]}));}
  for op in ["abs","neg","floor","ceil","sqrt","sin","cos","exp","log"]{basis.p("number",json!({"op":"arithmetic","operator":op,"args":[hole("a","number")]}));}
  for op in ["lt","le","gt","ge"]{basis.p("boolean",json!({"op":"compare","operator":op,"numeric":"exact-real","args":[hole("a","number"),hole("b","number")]}));}
 }
 for t in types.clone(){
  basis.p(&t,json!({"op":"if","condition":hole("condition","boolean"),"then":hole("then",&t),"else":hole("else",&t)}));
  for op in ["eq","ne"]{basis.p("boolean",json!({"op":"compare","operator":op,"args":[hole("a",&t),hole("b",&t)]}));}
 }
 if types.contains("string"){basis.p("string",c(json!("")));basis.p("string",json!({"op":"concat","args":[hole("a","string"),hole("b","string")]}));
   basis.p("integer",json!({"op":"length","value":hole("text","string")}));
   basis.p("array",json!({"op":"text.chars","value":hole("text","string")}));
 }
 if types.contains("object"){
  basis.p("object",c(json!({})));basis.p("object",json!({"op":"merge","args":[hole("a","object"),hole("b","object")]}));
  basis.p("integer",json!({"op":"length","value":hole("record","object")}));basis.p("array",json!({"op":"keys","value":hole("record","object")}));
  let mut keys=BTreeMap::new();for shape in records.values(){properties(shape,"",&mut keys,0);}
  for((path,kind),_)in keys.into_iter().take(16){basis.p(&kind,json!({"op":"get","value":hole("record","object"),"path":path}));if types.contains("any"){basis.p(&kind,json!({"op":"get","value":hole("variant_record","any"),"path":path}));}}
 }
 if types.contains("array"){
  basis.p("array",c(json!([])));basis.p("array",json!({"op":"concat","args":[hole("a","array"),hole("b","array")]}));
  basis.p("integer",json!({"op":"length","value":hole("array","array")}));
  basis.p("array",json!({"op":"range","start":hole("a","integer"),"end":hole("b","integer")}));
 }
 // Lexically scoped general higher-order operators for actual collection
 // item types. Body and key expressions are typed holes, not named task
 // implementations. Generic field projections derive only from observed
 // item schemas, enabling novel joins/aggregations/transforms in search.
 for(shape_pin,item)in arrays.iter().take(4){
  let Some(t)=typ(item)else{continue;};
  let suffix=&shape_pin[..10];let name=format!("intrinsic_item_{suffix}");let index=format!("intrinsic_index_{suffix}");
  let scope=BTreeMap::from([(name.clone(),t.to_owned()),(index.clone(),"integer".to_owned())]);
  basis.variable_fields(&name,item);basis.variable(&index,"integer");basis.variable_fields("item",item);
  basis.p("array",json!({"op":"array","items":[hole("item",t)]}));basis.p(t,json!({"op":"at","value":hole("array","array"),"key":hole("index","integer")}));
  basis.p("boolean",json!({"op":"compare","operator":"in","args":[hole("item",t),hole("array","array")]}));
  basis.p("array",json!({"op":"filter","value":hole("source","array"),"itemName":name,"indexName":index,"body":bound_hole("predicate","boolean",&scope)}));
  for result in types.iter().filter(|x|x.as_str()!="array").take(5){
   basis.p("array",json!({"op":"map","value":hole("source","array"),"itemName":name,"indexName":index,"body":bound_hole("projection",result,&scope)}));
  }
  for accumulator in types.iter().filter(|x|matches!(x.as_str(),"integer"|"number"|"array"|"object"|"boolean"|"string")).take(6){
   let acc=format!("intrinsic_acc_{suffix}_{accumulator}");let mut bound=scope.clone();bound.insert(acc.clone(),accumulator.clone());basis.variable(&acc,accumulator);
   basis.p(accumulator,json!({"op":"fold","value":hole("source","array"),"initial":hole("initial",accumulator),"itemName":name,"indexName":index,
     "accumulatorName":acc,"body":bound_hole("transition",accumulator,&bound)}));
  }
  // Existing key-based ordering/grouping operations. The learned key
  // expression may project any actually observed item property.
  let ordering=BTreeMap::from([("item".to_owned(),t.to_owned())]);
  basis.p("array",json!({"op":"sort","value":hole("source","array"),"order":"canonical","key":bound_hole("key","any",&ordering)}));
  basis.p("array",json!({"op":"unique","value":hole("source","array"),"order":"canonical","key":bound_hole("key","any",&ordering)}));
  basis.p("array",json!({"op":"group","value":hole("source","array"),"itemName":name,"indexName":index,"key":bound_hole("key","any",&scope)}));
 }
 let mut out=grammar.clone();let productions=out["productions"].as_array_mut().ok_or("E_TYPE: actual acquired grammar productions")?;
 let mut existing=productions.iter().map(|p|json!([p["resultType"],p["template"],p["requires"]]).to_string()).collect::<BTreeSet<_>>();
 let mut added=0usize;
 for p in basis.productions{let key=json!([p["resultType"],p["template"],p["requires"]]).to_string();if existing.insert(key){productions.push(p);added+=1;}}
 if added>0{
  out["sourceDigests"][source_root.as_str()]=json!(source_sha);
  out["sourceDigests"][shape_root.as_str()]=json!(sha(&json!([input_shape_roles,mapping["outputShape"]]).to_string()));
  out["sourceDigests"][fit]=mapping["fitTable"]["sourceSha256"].clone();
 }
 Ok(out)
}
