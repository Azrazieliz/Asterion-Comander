//! Typed source-template anti-unification. Unlike exact lexical-template
//! matching, this learns the common control/dataflow of heterogeneous
//! implementations while exposing their actual disagreements as operands.
//! It never turns an observed implementation into an expected answer.
use serde_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet};
use super::sha;

type Env=BTreeMap<String,String>;
#[derive(Clone,Default)]
struct Context{types:BTreeMap<String,String>,scopes:BTreeMap<String,Env>}
fn esc(k:&str)->String{k.replace('~',"~0").replace('/',"~1")}
fn child(p:&str,k:&str)->String{format!("{p}/{}",esc(k))}
fn expr(v:&Value)->bool{v["op"].is_string()||v["$hole"].is_string()}
fn hole(v:&Value)->bool{v["$hole"].is_string()}
fn typ(v:&Value,s:&Env)->String{
 if hole(v){return v["type"].as_str().unwrap_or("any").into();}
 let fixed=match v["op"].as_str().unwrap_or(""){
  "integer"|"length"|"bytes.length"|"text.byte-length"=>"integer",
  "arithmetic"=>"number","compare"|"and"|"or"|"not"=>"boolean",
  "array"|"range"|"map"|"filter"|"keys"|"entries"|"sort"|"unique"|"group"|"text.chars"|"linear.solve"=>"array",
  "record"|"object"|"merge"|"iterate"|"match"|"attempt"|"bytes.concat"=>"object",
  "normalize"|"identity"|"text.slice"|"bytes.sha256"|"chunk.digest"=>"string",
  "digest"=>if v["bytes"]==true{"array"}else{"string"},
  "rational"=>if v["float"]==true{"number"}else{"object"},
  "var"=>return s.get(v["name"].as_str().unwrap_or("")).cloned().unwrap_or_else(||"any".into()),
  "let"=>{let mut local=s.clone();for b in v["bindings"].as_array().into_iter().flatten(){if let Some(n)=b["name"].as_str(){local.insert(n.into(),typ(&b["value"],&local));}}return typ(&v["body"],&local);},
  "if"=>{let a=typ(&v["then"],s);let b=typ(&v["else"],s);return join(&a,&b).unwrap_or("any").into();},
  "fold"=>{let initial=typ(&v["initial"],s);let mut local=s.clone();locals(v,&mut local,&initial);let result=typ(&v["body"],&local);return if initial==result{initial}else{"any".into()};},
  "assert"|"patch"=>return typ(&v["value"],s),
  "concat"=>return v["args"].as_array().and_then(|a|a.first()).map(|x|typ(x,s)).unwrap_or_else(||"any".into()),
  _=>"any"
 };fixed.into()
}
fn join<'a>(a:&'a str,b:&'a str)->Option<&'a str>{
 if a==b{Some(a)}else if matches!((a,b),("integer","number")|("number","integer")){Some("number")}
 else if a=="any"||b=="any"{Some("any")}else{None}
}
fn locals(v:&Value,env:&mut Env,carried:&str){match v["op"].as_str(){
 Some("map"|"filter"|"group"|"fold")=>{
  env.insert(v["itemName"].as_str().unwrap_or("item").into(),"any".into());
  env.insert(v["indexName"].as_str().unwrap_or("index").into(),"integer".into());
  if v["op"]=="fold"{env.insert(v["accumulatorName"].as_str().unwrap_or("acc").into(),carried.into());}
 },
 Some("sort"|"unique")=>{env.insert("item".into(),"any".into());},
 Some("iterate")=>{env.insert(v["stateName"].as_str().unwrap_or("state").into(),carried.into());env.insert(v["indexName"].as_str().unwrap_or("iteration").into(),"integer".into());},
 _=>{}}
}
/// Replace only original abstract binder identifiers. Their path-based
/// identities continue to match when either implementation gained a
/// private intermediate binding in a different subtree.
fn binder_names(v:&Value,p:&str,m:&mut BTreeMap<String,String>)->Option<()>{
 if hole(v){return Some(());}
 if v["op"]=="let"{
  for (i,b) in v["bindings"].as_array()?.iter().enumerate(){let n=b["name"].as_str()?;let decl=format!("{p}/bindings/{i}/name");
   if !n.starts_with("__abstract_")||m.insert(n.into(),format!("__abstract_lexical_{}",&sha(&decl)[..20])).is_some(){return None;}}
 }
 let fields:&[&str]=match v["op"].as_str(){Some("map"|"filter"|"group")=>&["itemName","indexName"],Some("fold")=>&["itemName","indexName","accumulatorName"],Some("iterate")=>&["stateName","indexName"],_=>&[]};
 for field in fields{let name=v[*field].as_str()?;
  if !name.starts_with("__abstract_")||m.insert(name.into(),format!("__abstract_lexical_{}",&sha(&child(p,field))[..20])).is_some(){return None;}}
 match v{Value::Array(a)=>for(i,x)in a.iter().enumerate(){binder_names(x,&format!("{p}/{i}"),m)?;},Value::Object(o)=>for(k,x)in o{binder_names(x,&child(p,k),m)?;},_=>{}}
 Some(())
}
fn normalize(v:&Value)->Option<Value>{
 let mut names=BTreeMap::new();binder_names(v,"",&mut names)?;
 fn rewrite(v:&Value,n:&BTreeMap<String,String>)->Value{match v{
  Value::String(s)=>json!(n.get(s).unwrap_or(s)),Value::Array(a)=>Value::Array(a.iter().map(|x|rewrite(x,n)).collect()),
  Value::Object(o)=>Value::Object(o.iter().map(|(k,x)|(n.get(k).unwrap_or(k).clone(),rewrite(x,n))).collect()),
  _=>v.clone()
 }}
 Some(rewrite(v,&names))
}
/// Type and lexical environments at every candidate template position.
/// Divergent operands can depend only on an original jointly available
/// binder. We never move a local variable out of its declaration scope.
fn context(v:&Value,p:&str,env:&Env,out:&mut Context,depth:u32)->Option<()>{
 if depth>128{return None;}
 if expr(v){out.types.insert(p.into(),typ(v,env));out.scopes.insert(p.into(),env.clone());}
 if hole(v){return Some(());}
 match v["op"].as_str(){
  Some("let")=>{
   let mut local=env.clone();for(i,b)in v["bindings"].as_array()?.iter().enumerate(){context(&b["value"],&format!("{p}/bindings/{i}/value"),&local,out,depth+1)?;local.insert(b["name"].as_str()?.into(),typ(&b["value"],&local));}
   return context(&v["body"],&child(p,"body"),&local,out,depth+1);
  },
  Some("map"|"filter"|"group"|"sort"|"unique"|"fold"|"iterate")=>{
   let mut local=env.clone();let carried=typ(&v["initial"],env);locals(v,&mut local,&carried);
   for(k,x)in v.as_object()?{let s=if matches!(k.as_str(),"body"|"condition"|"key"){&local}else{env};context(x,&child(p,k),s,out,depth+1)?;}return Some(());
  },_=>{}
 }
 match v{Value::Array(a)=>for(i,x)in a.iter().enumerate(){context(x,&format!("{p}/{i}"),env,out,depth+1)?;},Value::Object(o)=>for(k,x)in o{context(x,&child(p,k),env,out,depth+1)?;},_=>{}}
 Some(())
}
fn free(v:&Value,local:&BTreeSet<String>,out:&mut BTreeSet<String>)->Option<()>{
 if hole(v){for(k,_)in v["bind"].as_object()?{if !local.contains(k){out.insert(k.clone());}}return Some(());}
 if v["op"]=="var"{let name=v["name"].as_str()?;if !local.contains(name){out.insert(name.into());}return Some(());}
 if v["op"]=="let"{
  let mut local=local.clone();for b in v["bindings"].as_array()?{free(&b["value"],&local,out)?;local.insert(b["name"].as_str()?.into());}return free(&v["body"],&local,out);
 }
 if matches!(v["op"].as_str(),Some("map"|"filter"|"group"|"sort"|"unique"|"fold"|"iterate")){
  let mut local_env=Env::new();locals(v,&mut local_env,"any");let mut child_local=local.clone();child_local.extend(local_env.into_keys());
  for(k,x)in v.as_object()?{free(x,if matches!(k.as_str(),"body"|"condition"|"key"){&child_local}else{local},out)?;}return Some(());
 }
 match v{Value::Array(a)=>for x in a{free(x,local,out)?;},Value::Object(o)=>for x in o.values(){free(x,local,out)?;},_=>{}}
 Some(())
}
fn dependencies(v:&Value,scope:&Env)->Option<Env>{
 let mut names=BTreeSet::new();free(v,&BTreeSet::new(),&mut names)?;
 names.into_iter().map(|n|Some((n.clone(),scope.get(&n)?.clone()))).collect()
}
#[derive(Clone,Default)]
struct Merge{holes:BTreeMap<String,(String,String,Env)>,operations:usize}
impl Merge{
 fn disagreement(&mut self,a:&Value,b:&Value,p:&str,ac:&Context,bc:&Context)->Option<Value>{
  let ta=ac.types.get(p)?;let tb=bc.types.get(p)?;let t=join(ta,tb)?.to_owned();let ae=ac.scopes.get(p)?;let be=bc.scopes.get(p)?;
  let mut bind=dependencies(a,ae)?;for(k,v)in dependencies(b,be)?{if bind.insert(k,v.clone()).is_some_and(|prior|prior!=v){return None;}}
  // Implicit collection variables may shadow one another under
  // separate sort/unique expressions; they have no path-stable binder
  // identity in the retained grammar. Preserve the shared operation or
  // abstract its closed outer region instead of equating such operands.
  if bind.iter().any(|(k,v)|!k.starts_with("__abstract_lexical_")||ae.get(k)!=Some(v)||be.get(k)!=Some(v)){return None;}
  // Same pair of exact donor operands means the same hole, but equality
  // in merely one donor is not imposed on the other donor or new tasks.
  let key=json!([a,b,t,bind]).to_string();let n=self.holes.len();let (id,kind,bind)=self.holes.entry(key).or_insert_with(||(format!("q{n}"),t,bind)).clone();
  Some(json!({"$hole":id,"type":kind,"bind":bind}))
 }
 fn walk(&mut self,a:&Value,b:&Value,p:&str,ac:&Context,bc:&Context,root:bool)->Option<Value>{
  if expr(a)||expr(b){
   if !expr(a)||!expr(b){return None;}
   if hole(a)||hole(b)||a["op"]!=b["op"]||a["operator"]!=b["operator"]{
    return if root{None}else{self.disagreement(a,b,p,ac,bc)};
   }
   let snapshot=self.clone();let merged=self.container(a,b,p,ac,bc);
   if let Some(value)=merged{if a["op"]!="var"{self.operations+=1;}return Some(value);}
   *self=snapshot;return if root{None}else{self.disagreement(a,b,p,ac,bc)};
  }
  self.container(a,b,p,ac,bc)
 }
 fn container(&mut self,a:&Value,b:&Value,p:&str,ac:&Context,bc:&Context)->Option<Value>{
  match (a,b){
   (Value::Object(a),Value::Object(b)) if a.keys().eq(b.keys())=>Some(Value::Object(a.iter().map(|(k,x)|Some((k.clone(),self.walk(x,b.get(k)?,&child(p,k),ac,bc,false)?))).collect::<Option<_>>()?)),
   (Value::Array(a),Value::Array(b)) if a.len()==b.len()=>Some(Value::Array(a.iter().zip(b).enumerate().map(|(i,(x,y))|self.walk(x,y,&format!("{p}/{i}"),ac,bc,false)).collect::<Option<_>>()?)),
   _ if a==b=>Some(a.clone()),_=>None
  }
 }
}
#[derive(Clone)]
pub(super) struct Kernel{pub template:Value,pub operations:usize,pub holes:usize}
/// No source values enter the new production. Both donors must actually
/// specialize it, including repeated operand identities and lexical scope.
pub(super) fn intersect(left:&Value,right:&Value,kind:&str)->Option<Kernel>{
 let a=normalize(left)?;let b=normalize(right)?;
 if a==b||a["op"]!=b["op"]||!a["op"].is_string(){return None;}
 let mut ac=Context::default();let mut bc=Context::default();context(&a,"",&Env::new(),&mut ac,0)?;context(&b,"",&Env::new(),&mut bc,0)?;
 let mut merge=Merge::default();let mut template=merge.walk(&a,&b,"",&ac,&bc,true)?;
 if merge.operations<2||merge.holes.is_empty()||merge.holes.len()>12{return None;}
 // Preserve the typed root contract; the structural analyzer may have an
 // unknown result due to genuine original dynamic operators. Do not claim
 // an incompatible inferred value to be a suitable common result.
 if [ac.types.get("")?,bc.types.get("")?].iter().any(|t|join(t,kind).is_none()){return None;}
 super::namespace_abstract_binders(&mut template);
 if !is_specialization(&template,left,kind)||!is_specialization(&template,right,kind){return None;}
 Some(Kernel{template,operations:merge.operations,holes:merge.holes.len()})
}
/// Exact projection replay for durable witnesses. No claimed witness may
/// establish an independently qualified common production unless its
/// source-value-free original template is an actual scoped specialization.
pub(super) fn is_specialization(common:&Value,original:&Value,kind:&str)->bool{
 let Some(c)=normalize(common)else{return false;};let Some(o)=normalize(original)else{return false;};
 let mut cc=Context::default();let mut oc=Context::default();
 if context(&c,"",&Env::new(),&mut cc,0).is_none()||context(&o,"",&Env::new(),&mut oc,0).is_none(){return false;}
 if oc.types.get("").is_none_or(|t|join(t,kind).is_none()){return false;}
 fn replay(c:&Value,o:&Value,p:&str,cc:&Context,oc:&Context,subs:&mut BTreeMap<String,Value>)->Option<()>{
  if hole(c){
   if !expr(o){return None;}let id=c["$hole"].as_str()?;let t=c["type"].as_str()?;let observed=oc.types.get(p)?;
   // A generalized number admits integer, and a generalized any admits
   // any original type. Unknown originals never justify narrowing.
   if t!="any"&&t!=observed.as_str()&&!(t=="number"&&observed=="integer"){return None;}
   let scope=oc.scopes.get(p)?;let common_scope=cc.scopes.get(p)?;
   let allowed=c["bind"].as_object()?;for(k,v)in allowed{if !k.starts_with("__abstract_lexical_"){return None;}let x=v.as_str()?;if scope.get(k).map(String::as_str)!=Some(x)||common_scope.get(k).map(String::as_str)!=Some(x){return None;}}
   let dependencies=dependencies(o,scope)?;if dependencies.iter().any(|(k,v)|allowed.get(k).and_then(Value::as_str)!=Some(v)){return None;}
   if subs.insert(id.into(),o.clone()).is_some_and(|previous|previous!=*o){return None;}return Some(());
  }
  match(c,o){
   (Value::Array(a),Value::Array(b))if a.len()==b.len()=>{for(i,(x,y))in a.iter().zip(b).enumerate(){replay(x,y,&format!("{p}/{i}"),cc,oc,subs)?;}},
   (Value::Object(a),Value::Object(b))if a.keys().eq(b.keys())=>{for(k,x)in a{replay(x,b.get(k)?,&child(p,k),cc,oc,subs)?;}},
   _ if c==o=>{},_=>return None
  }Some(())
 }
 replay(&c,&o,"",&cc,&oc,&mut BTreeMap::new()).is_some()
}

/// Alpha identity also forgets the order in which the source analyzer
/// happened to allocate operand names. This suppresses rediscovery of an
/// equivalent existing production.
pub(super) fn structural_identity(value:&Value)->Option<String>{
 let mut value=normalize(value)?;
 fn walk(v:&mut Value,ids:&mut BTreeMap<String,String>){if hole(v){let old=v["$hole"].as_str().unwrap_or("").to_owned();let next=ids.len();v["$hole"]=json!(ids.entry(old).or_insert_with(||format!("h{next}")));return;}match v{Value::Array(a)=>for x in a{walk(x,ids)},Value::Object(o)=>for x in o.values_mut(){walk(x,ids)},_=>{}}}
 walk(&mut value,&mut BTreeMap::new());Some(sha(&value.to_string()))
}
