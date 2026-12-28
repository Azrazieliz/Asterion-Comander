//! Original Python object/member state reconstruction. Classes are not
//! discarded merely because the ordinary pure top-level linker cannot
//! execute object identity and mutation directly. Exact source receiver
//! reads, writes, nested calls and constructor initialization are lowered
//! into explicit carried state, preserving independently resolved original
//! source dependencies. The transformed source is isolated diagnostic
//! machinery; any repair is reified at the exact original class bytes.
use super::*;
use super::super::{analysis,nonempty,python_source,python_syntax,repository_probes,source_projection,transfer_learning::Budget};
#[path="repository_object_state_contracts.rs"]
mod repository_object_state_contracts;
use repository_object_state_contracts as state_contracts;
#[path="repository_object_state_reify.rs"]
mod repository_object_state_reify;
#[path="repository_object_joint_repair.rs"]
mod joint_repair;
#[path="repository_object_collection_effect.rs"]
mod repository_object_collection_effect;
#[path="repository_owned_resources.rs"]
mod repository_owned_resources;
use repository_owned_resources::{Resources,STORE as SOURCE_RESOURCE_STORE};
#[path="repository_owned_callbacks.rs"]
mod repository_owned_callbacks;
use repository_owned_callbacks::BoundAlias;
#[path="repository_shared_object_identity.rs"]
mod repository_shared_object_identity;
#[path="repository_source_inheritance.rs"]
mod repository_source_inheritance;
type R<T>=Result<T,String>;
fn k(v:&Value)->&str{v["_type"].as_str().unwrap_or("")}
fn sha(s:&str)->String{python_source::raw_digest(s)}
fn esc(s:&str)->String{s.replace('~',"~0").replace('/',"~1")}
fn halt(b:&mut Budget,c:&AtomicBool)->R<()>{if c.load(Ordering::Acquire){Err("E_CANCELLED: original object protocol investigation".into())}else{b.spend(1,1)}}
fn span(source:&str,node:&Value)->Option<(usize,usize)>{
 let a=python_source::offset(source,&node["lineno"],&node["col_offset"]).ok()?;
 let z=python_source::offset(source,&node["end_lineno"],&node["end_col_offset"]).ok()?;
 (a<z&&source.get(a..z).is_some()).then_some((a,z))
}
fn text<'a>(source:&'a str,node:&Value)->Option<&'a str>{let(a,z)=span(source,node)?;source.get(a..z)}
fn quote(s:&str)->String{json!(s).to_string()}
fn name(v:&Value)->Option<&str>{(k(v)=="Name").then(||v["id"].as_str()).flatten()}
fn children<'a>(v:&'a Value,source:&str)->Vec<&'a Value>{
 fn located<'a>(v:&'a Value,source:&str,out:&mut Vec<&'a Value>){
  if v["_type"].is_string()&&span(source,v).is_some(){out.push(v);return;}
  match v{Value::Object(o)=>for x in o.values(){located(x,source,out)},Value::Array(a)=>for x in a{located(x,source,out)},_=>{}}
 }
 let mut out=vec![];if let Some(fields)=v.as_object(){for value in fields.values(){located(value,source,&mut out);}}
 out.sort_by_key(|r|span(source,r).unwrap().0);out
}
fn walk(v:&Value,f:&mut impl FnMut(&Value)){f(v);match v{Value::Object(o)=>for x in o.values(){walk(x,f)},Value::Array(a)=>for x in a{walk(x,f)},_=>{}}}
fn production(path:&str)->bool{
 path.ends_with(".py")&&!path.split('/').any(|p|matches!(p,"test"|"tests"|"__pycache__")||p.starts_with("test_")||p.ends_with("_test.py")||p=="conftest.py")
}
fn doc(node:&Value)->Option<String>{
 node["body"].as_array()?.first().filter(|r|k(r)=="Expr"&&k(&r["value"])=="Constant")?["value"]["value"].as_str().map(str::to_owned)
}
#[derive(Clone,Debug,Eq,PartialEq,Ord,PartialOrd)]
struct ClassRef{module:usize,name:String,import:Option<String>}
#[derive(Clone)]
struct Module{path:String,module_name:String,source:String,body:Vec<Value>}
#[derive(Clone)]
struct Method{symbol:String,definition:Value,receiver:String,arguments:Vec<String>,signature:String,shapes:BTreeMap<String,Value>,defaults:BTreeMap<String,Value>,docstring:Option<String>,synthetic:String,property:bool}
#[derive(Clone,Default)]
struct Member{shape:Option<Value>,nested:Option<ClassRef>,constructor:bool,writes:BTreeSet<String>,reads:BTreeSet<String>,sites:Vec<(String,(usize,usize))>}
#[derive(Clone)]
struct Class{reference:ClassRef,definition:Value,methods:BTreeMap<String,Method>,members:BTreeMap<String,Member>,static_values:BTreeMap<String,String>,state_name:String}
fn dotted(v:&Value)->Option<Vec<String>>{match k(v){"Name"=>Some(vec![name(v)?.into()]),"Attribute"=>{let mut p=dotted(&v["value"])?;p.push(v["attr"].as_str()?.into());Some(p)},_=>None}}
fn module_for(modules:&[Module],identity:&str)->Option<usize>{
 let found=modules.iter().enumerate().filter(|(_,r)|r.module_name==identity).map(|(i,_)|i).collect::<Vec<_>>();
 match found.as_slice(){[i]=>Some(*i),_=>None}
}
fn class_names(module:&Module)->BTreeSet<String>{module.body.iter().filter(|r|k(r)=="ClassDef").filter_map(|r|r["name"].as_str().map(str::to_owned)).collect()}
fn resolve_class_path(modules:&[Module],current:usize,parts:&[String],active:&mut BTreeSet<(usize,String)>)->BTreeSet<(usize,String)>{
 let mut candidates=BTreeSet::new();let Some(first)=parts.first()else{return candidates;};let key=(current,first.clone());if !active.insert(key.clone()){return candidates;}
 if parts.len()==1&&class_names(&modules[current]).contains(first){candidates.insert((current,first.clone()));}
 for row in &modules[current].body{match k(row){
  "ImportFrom"=>{
   let unresolved=row["module"].as_str().unwrap_or("");let level=row["level"].as_u64().unwrap_or(0);
   let Ok(import)=repository::resolve_module(&modules[current].module_name,&modules[current].path,unresolved,level)else{continue;};
   for a in row["names"].as_array().into_iter().flatten(){let Some(symbol)=a["name"].as_str()else{continue;};if a["asname"].as_str().unwrap_or(symbol)!=first.as_str(){continue;}
    if let Some(module)=module_for(modules,&import){let mut exported=vec![symbol.to_owned()];exported.extend_from_slice(&parts[1..]);candidates.extend(resolve_class_path(modules,module,&exported,active));}
    if parts.len()>1{if let Some(module)=module_for(modules,&format!("{import}.{symbol}")){candidates.extend(resolve_class_path(modules,module,&parts[1..],active));}}
   }
  },
  "Import"=>for a in row["names"].as_array().into_iter().flatten(){
   let Some(import)=a["name"].as_str()else{continue;};let prefix=if let Some(alias)=a["asname"].as_str(){vec![alias]}else{import.split('.').collect::<Vec<_>>()};
   if parts.len()<=prefix.len()||!parts.iter().zip(&prefix).all(|(x,z)|x.as_str()==*z){continue;}
   if let Some(module)=module_for(modules,import){candidates.extend(resolve_class_path(modules,module,&parts[prefix.len()..],active));}
   // A package import binds its namespace; source submodule name may
   // appear in the qualified access rather than the import statement.
   for consumed in prefix.len()+1..parts.len(){let suffix=parts[prefix.len()..consumed].join(".");if let Some(module)=module_for(modules,&format!("{import}.{suffix}")){candidates.extend(resolve_class_path(modules,module,&parts[consumed..],active));}}
  },
  "Assign"|"AnnAssign"=>{
   let targets=if k(row)=="Assign"{row["targets"].as_array().map(|a|a.iter().collect::<Vec<_>>()).unwrap_or_default()}else{vec![&row["target"]]};
   if targets.iter().any(|t|name(t)==Some(first.as_str())){if let Some(mut alias)=dotted(&row["value"]){alias.extend_from_slice(&parts[1..]);candidates.extend(resolve_class_path(modules,current,&alias,active));}}
  },_=>{}
 }}active.remove(&key);candidates
}
fn resolve_class(modules:&[Module],current:usize,expression:&Value)->Option<ClassRef>{
 let parts=dotted(expression)?;let mut candidates=resolve_class_path(modules,current,&parts,&mut BTreeSet::new());
 if candidates.len()!=1{return None;}let(module,name)=candidates.pop_first()?;
 Some(ClassRef{module,name,import:(module!=current).then(||modules[module].module_name.clone())})
}
fn literal(v:&Value)->Option<Value>{
 match k(v){
  "Constant"=>{let x=v.get("value")?;(!x.is_object()&&!x.is_array()).then(||x.clone())},
  "List"|"Tuple"=>Some(Value::Array(v["elts"].as_array()?.iter().map(literal).collect::<Option<Vec<_>>>()?)),
  "Dict"=>{let keys=v["keys"].as_array()?;let values=v["values"].as_array()?;if keys.len()!=values.len(){return None;}Some(Value::Object(keys.iter().zip(values).map(|(k,v)|Some((literal(k)?.as_str()?.to_owned(),literal(v)?))).collect::<Option<serde_json::Map<_,_>>>()?))},
  "UnaryOp" if k(&v["op"])=="USub"=>literal(&v["operand"])?.as_i64()?.checked_neg().map(|n|json!(n)),
  _=>None
 }
}
fn infer_expr(v:&Value,params:&BTreeMap<String,Value>)->Option<Value>{
 if let Some(n)=name(v){return params.get(n).cloned();}
 if let Some(x)=literal(v){return Some(super::super::repository_system_invention::shape(&[x]));}
 match k(v){"List"|"ListComp"=>Some(json!({"kind":"array","items":{"kind":"any"}})),"Dict"|"DictComp"=>Some(json!({"kind":"record","fields":{},"additional":true})),_=>None}
}
fn attr<'a>(node:&'a Value,receiver:&str)->Option<&'a str>{(k(node)=="Attribute"&&name(&node["value"])==Some(receiver)).then(||node["attr"].as_str()).flatten()}
fn fresh(source:&str,seed:&str)->String{let mut n=format!("__asterion_owned_{seed}");while source.contains(&n){n.push('_');}n}
/// Admit only an exact standard contextlib generator-decorator import
/// here. Arbitrary original source function decorators are handled in the
/// lexical runtime; forcing them through hidden heap arguments would alter
/// their public signature and is not a class protocol proof.
fn source_context_decorator(module:&Module,node:&Value)->Option<String>{
 let decorator=node["decorator_list"].as_array().filter(|a|a.len()==1)?.first()?;let desired=if k(node)=="AsyncFunctionDef"{"asynccontextmanager"}else{"contextmanager"};
 let mut matched=false;for row in &module.body{match k(row){
  "ImportFrom" if row["module"]=="contextlib"&&row["level"].as_u64().unwrap_or(0)==0=>for alias in row["names"].as_array().into_iter().flatten(){if alias["name"]==desired&&name(decorator)==alias["asname"].as_str().or_else(||alias["name"].as_str()){matched=true;}},
  "Import"=>for alias in row["names"].as_array().into_iter().flatten(){if alias["name"]=="contextlib"&&k(decorator)=="Attribute"&&decorator["attr"]==desired&&name(&decorator["value"])==alias["asname"].as_str().or_else(||alias["name"].as_str()){matched=true;}},
  _=>{},
 }}
 matched.then(||text(&module.source,decorator).map(str::to_owned)).flatten()
}
fn parse_method(module:&Module,class:&str,node:&Value)->Option<Method>{
 if !matches!(k(node),"FunctionDef"|"AsyncFunctionDef"){return None;}
 let decorators=node["decorator_list"].as_array()?;let property=decorators.len()==1&&name(&decorators[0])==Some("property");
 if !decorators.is_empty()&&!property&&source_context_decorator(module,node).is_none(){return None;}
 if property{let mut rebound=false;for statement in &module.body{match k(statement){"FunctionDef"|"AsyncFunctionDef"|"ClassDef"=>rebound|=statement["name"]=="property","Import"|"ImportFrom"=>for alias in statement["names"].as_array().into_iter().flatten(){let raw=alias["name"].as_str().unwrap_or("");rebound|=alias["asname"].as_str().unwrap_or(raw)=="property"||raw=="*";},_=>walk(statement,&mut |part|{if name(part)==Some("property")&&k(&part["ctx"])=="Store"{rebound=true;}})}}if rebound{return None;}}
 let symbol=node["name"].as_str()?.to_owned();if k(node)=="AsyncFunctionDef"&&(symbol=="__init__"||property){return None;}let args=&node["args"];
 if !args["vararg"].is_null()||!args["kwarg"].is_null(){return None;}
 let position=args["posonlyargs"].as_array()?.iter().chain(args["args"].as_array()?.iter()).collect::<Vec<_>>();
 let receiver=position.first()?["arg"].as_str()?.to_owned();
 let defaults=args["defaults"].as_array()?;if defaults.len()>position.len().saturating_sub(1){return None;}
 let mut names=vec![];let mut signature=vec![];let mut shapes=BTreeMap::new();let mut known_defaults=BTreeMap::new();
 for(i,a)in position.iter().enumerate().skip(1){
  let n=a["arg"].as_str()?.to_owned();let mut term=n.clone();
  if !a["annotation"].is_null(){if let Some(t)=source_projection::python_annotation(&a["annotation"],0){shapes.insert(n.clone(),t);}}
  if i>=position.len()-defaults.len(){let d=&defaults[i-(position.len()-defaults.len())];term.push_str(" = ");term.push_str(text(&module.source,d)?);if let Some(v)=literal(d){known_defaults.insert(n.clone(),v.clone());shapes.entry(n.clone()).or_insert_with(||super::super::repository_system_invention::shape(&[v]));}}
  names.push(n);signature.push(term);
  if i+1==args["posonlyargs"].as_array()?.len(){signature.push("/".into());}
 }
 let kw=args["kwonlyargs"].as_array()?;let kw_defaults=args["kw_defaults"].as_array()?;if kw.len()!=kw_defaults.len(){return None;}if property&&(position.len()!=1||!kw.is_empty()){return None;}
 if !kw.is_empty(){signature.push("*".into());}
 for(a,d)in kw.iter().zip(kw_defaults){
  let n=a["arg"].as_str()?.to_owned();let mut term=n.clone();if !a["annotation"].is_null(){if let Some(t)=source_projection::python_annotation(&a["annotation"],0){shapes.insert(n.clone(),t);}}
  if !d.is_null(){term.push_str(" = ");term.push_str(text(&module.source,d)?);if let Some(v)=literal(d){known_defaults.insert(n.clone(),v.clone());shapes.entry(n.clone()).or_insert_with(||super::super::repository_system_invention::shape(&[v]));}}
  names.push(n);signature.push(term);
 }
 let synthetic=fresh(&module.source,&format!("{}_{}",class,symbol));
 Some(Method{symbol,definition:node.clone(),receiver,arguments:names,signature:signature.join(", "),shapes,defaults:known_defaults,docstring:doc(node),synthetic,property})
}
fn inventory(modules:&[Module],b:&mut Budget,c:&AtomicBool)->R<BTreeMap<(usize,String),Class>>{
 let mut classes=BTreeMap::new();
 for (i,module) in modules.iter().enumerate(){for node in &module.body{
  halt(b,c)?;if k(node)!="ClassDef"||node["decorator_list"].as_array().is_none_or(|x|!x.is_empty()){continue;}
  // All source-resolved bases are handled through the source-owned C3
  // shared receiver route; external metaclasses and unresolved bases do
  // not silently acquire a fabricated local class body.
  if node["bases"].as_array().is_none_or(|xs|xs.iter().any(|v|name(v)!=Some("object")&&resolve_class(modules,i,v).is_none()))||node["keywords"].as_array().is_some_and(|x|!x.is_empty()){continue;}
  let Some(symbol)=node["name"].as_str()else{continue;};let mut methods=BTreeMap::new();let mut static_values=BTreeMap::new();let mut member=BTreeMap::<String,Member>::new();
  for statement in node["body"].as_array().into_iter().flatten(){
   if let Some(m)=parse_method(module,symbol,statement){methods.insert(m.symbol.clone(),m);continue;}
   if k(statement)=="Assign"{
    let Some(target)=statement["targets"].as_array().filter(|r|r.len()==1).and_then(|r|name(&r[0]))else{continue;};
    if let Some(value)=literal(&statement["value"]).filter(|v|!v.is_object()&&!v.is_array()){
     if let Some(raw)=text(&module.source,&statement["value"]){static_values.insert(target.into(),raw.into());member.entry(target.into()).or_default().shape=Some(super::super::repository_system_invention::shape(&[value]));}
    }
   }
  }
  // An empty source class can still establish a meaningful receiver
  // identity or an inherited constructor and must remain in the graph.
  for m in methods.values(){
   walk(&m.definition["body"],&mut |n|{
    if let Some(field)=attr(n,&m.receiver){
     if methods.contains_key(field){return;}
     let row=member.entry(field.into()).or_default();
     if k(&n["ctx"])=="Store"{row.writes.insert(m.symbol.clone());if m.symbol=="__init__"{row.constructor=true;}}
     else{row.reads.insert(m.symbol.clone());}
     if let Some(range)=span(&module.source,n){row.sites.push((m.symbol.clone(),range));}
    }
    if matches!(k(n),"Assign"|"AnnAssign"){
     let target=if k(n)=="Assign"{n["targets"].as_array().filter(|a|a.len()==1).map(|a|&a[0])}else{Some(&n["target"])};
     if let Some(field)=target.and_then(|t|attr(t,&m.receiver)){
      let row=member.entry(field.into()).or_default();let value=&n["value"];
      let explicit=if k(n)=="AnnAssign"{source_projection::python_annotation(&n["annotation"],0)}else{None};
      let shape=explicit.or_else(||infer_expr(value,&m.shapes));
      if row.shape.is_none()||row.shape.as_ref().is_some_and(|s|s["kind"]=="array"&&s["items"]["kind"]=="any"){if shape.is_some(){row.shape=shape;}}
      if k(value)=="Call"{if let Some(reference)=resolve_class(modules,i,&value["func"]){row.nested=Some(reference);row.shape=Some(json!({"kind":"record","fields":{},"additional":true}));}}
      if let Some(parameter)=name(value){
       let signature=&m.definition["args"];for key in ["posonlyargs","args","kwonlyargs"]{for a in signature[key].as_array().into_iter().flatten(){if a["arg"]==parameter{if let Some(reference)=resolve_class(modules,i,&a["annotation"]){row.nested=Some(reference);row.shape=Some(json!({"kind":"record","fields":{},"additional":true}));}}}}
      }
     }
    }
   });
  }
  // Recover actual collection member type from independently typed source
  // operations when constructor begins with an empty state value.
  for m in methods.values(){walk(&m.definition["body"],&mut |n|{
   if k(n)!="Call"||k(&n["func"])!="Attribute"{return;}
   let Some(field)=attr(&n["func"]["value"],&m.receiver)else{return;};
   if n["func"]["attr"]=="append"{if let Some(arg)=n["args"].as_array().and_then(|a|a.first()){if let Some(shape)=infer_expr(arg,&m.shapes){let row=member.entry(field.into()).or_default();if row.shape.as_ref().is_none_or(|s|s["kind"]=="array"&&s["items"]["kind"]=="any"){row.shape=Some(json!({"kind":"array","items":shape}));}}}}
  });}
  let reference=ClassRef{module:i,name:symbol.into(),import:None};
  let state_name=fresh(&module.source,&format!("{}_state",symbol));
  let mut class=Class{reference,definition:node.clone(),methods,members:member,static_values,state_name};
  repository_owned_resources::enrich_shapes(modules,&mut class);
  classes.insert((i,symbol.into()),class);
 }}
 let hierarchy=repository_source_inheritance::hierarchy(modules,&classes);
 classes.retain(|key,_|hierarchy.contains_key(key));
 Ok(classes)
}
struct Lower<'a>{modules:&'a[Module],classes:&'a BTreeMap<(usize,String),Class>,class:&'a Class,method:&'a Method,imports:BTreeSet<(String,String)>,serial:usize,state:String,expression_maps:Vec<Value>,resources:Resources,bound_aliases:BTreeMap<String,BoundAlias>}
impl Lower<'_>{
 fn module(&self)->&Module{&self.modules[self.class.reference.module]}
 fn source(&self)->&str{&self.module().source}
 fn temp(&mut self,role:&str)->String{self.serial+=1;fresh(self.source(),&format!("{}_{}_{}_{}",self.class.reference.name,self.method.symbol,role,self.serial))}
 fn indent(lines:&mut Vec<String>,depth:usize,s:&str){lines.push(format!("{}{s}","    ".repeat(depth)));}
 fn state_field(&self,field:&str)->String{format!("{}[{}]",self.state,quote(field))}
 fn update_field(&self,field:&str,value:&str)->String{format!("{} = {{**{}, {}: ({value})}}",self.state,self.state,quote(field))}
 fn class_at(&self,r:&ClassRef)->Option<&Class>{self.classes.get(&(r.module,r.name.clone()))}
 fn method_call(&self,func:&Value)->Option<(ClassRef,String,Option<String>)>{
  if k(func)=="Name"{return self.bound_alias_call(func);}
  if k(func)!="Attribute"{return None;}
  let method=func["attr"].as_str()?.to_owned();
  if name(&func["value"])==Some(self.method.receiver.as_str())&&self.class.methods.get(&method).is_some_and(|m|!m.property){return Some((self.class.reference.clone(),method,None));}
  let field=attr(&func["value"],&self.method.receiver)?;
  let nested=self.class.members.get(field)?.nested.clone()?;
  if self.class_at(&nested)?.methods.get(&method).is_some_and(|m|!m.property){Some((nested,method,Some(field.into())))}else{None}
 }
 fn altered_constructor(&self,func:&Value)->Option<ClassRef>{let r=resolve_class(self.modules,self.class.reference.module,func)?;self.class_at(&r).filter(|c|c.methods.contains_key("__init__")).map(|_|r)}
 fn operation_name(&mut self,r:&ClassRef,method:&str)->R<String>{
  let name=self.class_at(r).and_then(|c|c.methods.get(method)).map(|m|m.synthetic.clone()).ok_or("E_SCOPE: original owned object method unavailable")?;
  if r.module!=self.class.reference.module{
   let import=r.import.clone().ok_or("E_SCOPE: exact source module import for nested object")?;
   self.imports.insert((import,name.clone()));
  }
  Ok(name)
 }
 fn args(&mut self,call:&Value,pre:&mut Vec<String>)->R<Vec<String>>{
  let mut args=vec![];
  for a in call["args"].as_array().ok_or("E_TYPE: actual original object arguments")?{
   if k(a)=="Starred"{return Err("E_SCOPE: object argument unpacking unresolved".into());}
   let value=self.expression(a,pre)?;let tmp=self.temp("actual_argument");pre.push(format!("{tmp} = ({value})"));args.push(tmp);
  }
  for a in call["keywords"].as_array().ok_or("E_TYPE: actual object keyword arguments")?{
   let key=a["arg"].as_str().ok_or("E_SCOPE: dynamic object keyword unpacking unresolved")?;
   let value=self.expression(&a["value"],pre)?;let tmp=self.temp("actual_keyword_argument");pre.push(format!("{tmp} = ({value})"));args.push(format!("{key}={tmp}"));
  }
  Ok(args)
 }
 fn property_read(&self,v:&Value)->Option<String>{if k(&v["ctx"])!="Load"{return None;}let field=attr(v,&self.method.receiver)?;self.class.methods.get(field).filter(|m|m.property).map(|m|m.symbol.clone())}
 fn effectful_expression(&self,v:&Value)->bool{
  let mut found=false;walk(v,&mut |node|{if self.resource_candidate(node)||self.property_read(node).is_some()||k(node)=="Call"&&(self.method_call(&node["func"]).is_some()||self.altered_constructor(&node["func"]).is_some()||self.collection_effect_call(node)){found=true;}});
  found
 }
 fn eager_value(&mut self,v:&Value,pre:&mut Vec<String>)->R<String>{
  let value=self.expression(v,pre)?;let tmp=self.temp("eager_operand");pre.push(format!("{tmp} = ({value})"));Ok(tmp)
 }
 fn expression(&mut self,v:&Value,pre:&mut Vec<String>)->R<String>{
  if self.effectful_expression(v){
   match k(v){
    "BinOp" if self.resource_candidate(v)=>{
     return self.resource_expression(v,pre)?.ok_or("E_SCOPE: original lexical path expression".into());
    },
    "BinOp"=>{
     let operator=match k(&v["op"]){"Add"=>"+","Sub"=>"-","Mult"=>"*","Div"=>"/","FloorDiv"=>"//","Mod"=>"%","BitOr"=>"|",_=>return Err("E_SCOPE: original stateful binary operand order unresolved".into())};
     let a=self.eager_value(&v["left"],pre)?;let z=self.eager_value(&v["right"],pre)?;return Ok(format!("({a}) {operator} ({z})"));
    },
    "Compare"=>{
     let comparisons=v["comparators"].as_array().filter(|a|!a.is_empty()).ok_or("E_SCOPE: original stateful comparison operands")?;
     let operators=v["ops"].as_array().filter(|a|a.len()==comparisons.len()).ok_or("E_SCOPE: original stateful comparison operators")?;
     let mut left=self.eager_value(&v["left"],pre)?;let result=self.temp("chained_comparison_result");
     for(i,(right,operator))in comparisons.iter().zip(operators).enumerate(){
      let op=match k(operator){"Eq"=>"==","NotEq"=>"!=","Lt"=>"<","LtE"=>"<=","Gt"=>">","GtE"=>">=","In"=>"in","NotIn"=>"not in","Is"=>"is","IsNot"=>"is not",_=>return Err("E_SCOPE: original stateful comparison operator unresolved".into())};
      let mut branch=vec![];let right=self.eager_value(right,&mut branch)?;branch.push(format!("{result} = ({left}) {op} ({right})"));
      if i==0{pre.extend(branch);}else{pre.push(format!("{}if {result}:","    ".repeat(i-1)));pre.extend(branch.into_iter().map(|line|format!("{}{line}","    ".repeat(i))));}
      // Each comparator operand is evaluated once. Its value is reused as
      // the next comparison's left operand only when the prefix succeeds.
      left=right;
     }
     return Ok(result);
    },
    "BoolOp"=>{
     let operands=v["values"].as_array().filter(|a|a.len()>=2).ok_or("E_SCOPE: original stateful Boolean operands")?;
     let and=match k(&v["op"]){"And"=>true,"Or"=>false,_=>return Err("E_SCOPE: original stateful Boolean connective unresolved".into())};
     let result=self.temp("short_circuit_operand");let first=self.eager_value(&operands[0],pre)?;pre.push(format!("{result} = {first}"));
     for (i,operand) in operands[1..].iter().enumerate(){
      let mut branch=vec![];let selected=self.eager_value(operand,&mut branch)?;branch.push(format!("{result} = {selected}"));
      let indentation="    ".repeat(i);pre.push(if and{format!("{indentation}if {result}:")}else{format!("{indentation}if not ({result}):")});pre.extend(branch.into_iter().map(|line|format!("{indentation}    {line}")));
     }
     return Ok(result);
    },
    "IfExp"=>{
     let condition=self.eager_value(&v["test"],pre)?;let result=self.temp("conditional_expression_result");
     let mut yes=vec![];let selected=self.eager_value(&v["body"],&mut yes)?;yes.push(format!("{result} = {selected}"));
     let mut no=vec![];let selected=self.eager_value(&v["orelse"],&mut no)?;no.push(format!("{result} = {selected}"));
     pre.push(format!("if {condition}:"));pre.extend(yes.into_iter().map(|line|format!("    {line}")));
     pre.push("else:".into());pre.extend(no.into_iter().map(|line|format!("    {line}")));return Ok(result);
    },
    "Dict"=>{
     let keys=v["keys"].as_array().ok_or("E_SCOPE: original stateful dictionary keys")?;let values=v["values"].as_array().filter(|r|r.len()==keys.len()).ok_or("E_SCOPE: original stateful dictionary values")?;
     let result=self.temp("ordered_dictionary_construction");pre.push(format!("{result} = {{}}"));
     for (key,value)in keys.iter().zip(values){
      if key.is_null(){let value=self.eager_value(value,pre)?;pre.push(format!("{result} = {{**{result}, **({value})}}"));}
      else{let key=self.eager_value(key,pre)?;let value=self.eager_value(value,pre)?;pre.push(format!("{result} = {{**{result}, {key}: {value}}}"));}
     }
     return Ok(result);
    },
    "UnaryOp"=>{
     let operator=match k(&v["op"]){"Not"=>"not ","USub"=>"-","UAdd"=>"+",_=>return Err("E_SCOPE: original unary state operation unresolved".into())};
     let a=self.eager_value(&v["operand"],pre)?;return Ok(format!("{operator}({a})"));
    },
    "Call" if !self.resource_candidate(v)&&self.method_call(&v["func"]).is_none()&&self.altered_constructor(&v["func"]).is_none()&&!self.collection_effect_call(v)=>{
     // An ordinary source-owned helper remains an ordinary source call;
     // evaluate its explicit argument operands in original source order.
     if self.effectful_expression(&v["func"]){return Err("E_SCOPE: original dynamic callable identity unresolved".into());}
     let function=self.expression(&v["func"],pre)?;let args=self.args(v,pre)?;return Ok(format!("{function}({})",args.join(", ")));
    },
    "Subscript"=>{let a=self.eager_value(&v["value"],pre)?;let z=self.eager_value(&v["slice"],pre)?;return Ok(format!("{a}[{z}]"));},
    "List"|"Tuple"=>{
     let mut values=vec![];for row in v["elts"].as_array().ok_or("E_SCOPE: original object collection operands")?{if k(row)=="Starred"{return Err("E_SCOPE: original stateful starred collection construction requires exact iterable expansion".into());}values.push(self.eager_value(row,pre)?);}
     return Ok(if k(v)=="List"{format!("[{}]",values.join(", "))}else{format!("({},)",values.join(", "))});
    },
    "Call"|"Attribute"=>{},
    _=>return Err("E_SCOPE: original stateful nested expression needs explicit conditional/evaluation-order lowering".into())
   }
  }
  let (a,z)=span(self.source(),v).ok_or("E_SCOPE: exact original object expression span")?;
  let before_prelude=pre.len();let mut edits=vec![];self.expression_edits(v,pre,&mut edits,false)?;
  let original=self.source().get(a..z).ok_or("E_SCOPE: original object source expression bytes")?.to_owned();
  let mut out=original.clone();edits.sort_by_key(|e|(std::cmp::Reverse(e.0),std::cmp::Reverse(e.1)));
  let mut edge=z;for(start,end,replacement)in edits{if start<a||end>edge||start>end{return Err("E_INTEGRITY: original object expression edit overlap".into());}out.replace_range(start-a..end-a,&replacement);edge=start;}
  if pre.len()==before_prelude{self.expression_maps.push(json!({"actualOriginalExpressionSpan":[a,z],"actualOriginalExpression":original.to_owned(),"actualLoweredExpression":out}));}
  Ok(out)
 }
 fn expression_edits(&mut self,v:&Value,pre:&mut Vec<String>,edits:&mut Vec<(usize,usize,String)>,lazy:bool)->R<()>{
  let lazy=lazy||matches!(k(v),"BoolOp"|"IfExp"|"ListComp"|"DictComp"|"SetComp"|"GeneratorExp"|"Lambda")||k(v)=="Compare"&&v["comparators"].as_array().is_some_and(|r|r.len()>1);
  if self.resource_candidate(v){
   if lazy{return Err("E_SCOPE: original virtual resource in lazily evaluated expression needs explicit state/control threading".into());}
   let result=self.resource_expression(v,pre)?.ok_or("E_SCOPE: source resource candidate did not lower")?;
   let(a,z)=span(self.source(),v).ok_or("E_SCOPE: exact source resource expression span")?;
   edits.push((a,z,result));return Ok(());
  }
  if self.resources.handles(v){return Err("E_SCOPE: original lexical file handle escapes admitted stream operation".into());}
  if self.custom_context_alias(v){return Err("E_SCOPE: original entered source context object escapes its explicit lexical identity".into());}
  if self.bound_alias_escape(v){return Err("E_SCOPE: original bound callable escapes its admitted lexical invocation".into());}
  if k(v)=="Call"{
   if self.collection_effect_call(v){
    if lazy{return Err("E_SCOPE: original collection mutation in lazy expression requires conditional state threading".into());}
    let result=self.collection_effect_expression(v,pre)?.ok_or("E_SCOPE: original owned collection mutation lowered without result")?;
    let(a,z)=span(self.source(),v).ok_or("E_SCOPE: exact source collection mutation expression")?;edits.push((a,z,result));return Ok(());
   }
   if let Some((owner,method,field))=self.method_call(&v["func"]){
    if lazy{return Err("E_SCOPE: stateful original method in lazy expression requires conditional state threading".into());}
    if field.is_some()&&v["args"].as_array().into_iter().flatten().chain(v["keywords"].as_array().into_iter().flatten().map(|r|&r["value"])).any(|a|self.effectful_expression(a)){return Err("E_SCOPE: nested receiver identity during state-mutating argument evaluation unresolved".into());}
    let args=self.args(v,pre)?;let target=self.operation_name(&owner,&method)?;let result=self.temp("method_result");
    let mut state=field.as_ref().map(|f|self.state_field(f)).unwrap_or_else(||self.state.clone());
    if field.is_some(){
     let carried=self.temp("nested_virtual_source_state");
     pre.push(format!("{carried} = {state}"));
     pre.push(format!("if {} in {}:",quote(SOURCE_RESOURCE_STORE),self.state));
     pre.push(format!("    {carried} = {{**{carried}, {}: {}}}",quote(SOURCE_RESOURCE_STORE),self.state_field(SOURCE_RESOURCE_STORE)));
     state=carried;
    }
    let args=std::iter::once(state).chain(args).collect::<Vec<_>>().join(", ");
    pre.push(format!("{result} = {target}({args})"));
    if let Some(field)=field{
     pre.push(self.update_field(&field,&format!("{result}['state']")));
     pre.push(format!("if {} in {result}['state']:",quote(SOURCE_RESOURCE_STORE)));
     pre.push(format!("    {}",self.update_field(SOURCE_RESOURCE_STORE,&format!("{result}['state'][{}]",quote(SOURCE_RESOURCE_STORE)))));
    }else{pre.push(format!("{} = {result}['state']",self.state));}
    self.propagate_owned_exception(&result,pre);
    let(a,z)=span(self.source(),v).ok_or("E_SCOPE: exact original nested method call")?;edits.push((a,z,format!("{result}['result']")));return Ok(());
   }
   if let Some(owner)=self.altered_constructor(&v["func"]){
    if lazy{return Err("E_SCOPE: original object construction in lazy expression unresolved".into());}
    let mut args=self.args(v,pre)?;let target=self.operation_name(&owner,"__init__")?;
    let owner_class=self.class_at(&owner).ok_or("E_SCOPE: original nested source constructor")?;
    let seed=constructor_resource_seed(owner_class,&self.modules[owner.module].source);
    args.push(format!("{seed}={}.get({}, None)",self.state,quote(SOURCE_RESOURCE_STORE)));
    let result=self.temp("constructed_object");pre.push(format!("{result} = {target}({})",args.join(", ")));
    pre.push(format!("if {} in {result}['state']:",quote(SOURCE_RESOURCE_STORE)));
    pre.push(format!("    {}",self.update_field(SOURCE_RESOURCE_STORE,&format!("{result}['state'][{}]",quote(SOURCE_RESOURCE_STORE)))));
    self.propagate_owned_exception(&result,pre);
    let(a,z)=span(self.source(),v).ok_or("E_SCOPE: exact original constructor call span")?;edits.push((a,z,format!("{result}['state']")));return Ok(());
   }
  }
  if let Some(property)=self.property_read(v){
   if lazy{return Err("E_SCOPE: original property getter in unsupported lazy expression requires conditional state threading".into());}
   let owner=self.class.reference.clone();let operation=self.operation_name(&owner,&property)?;let result=self.temp("owned_property_result");
   pre.push(format!("{result} = {operation}({})",self.state));pre.push(format!("{} = {result}['state']",self.state));
   self.propagate_owned_exception(&result,pre);
   let(a,z)=span(self.source(),v).ok_or("E_SCOPE: exact source property getter access")?;edits.push((a,z,format!("{result}['result']")));return Ok(());
  }
  if let Some(field)=attr(v,&self.method.receiver){
   if self.class.methods.contains_key(field){return Err("E_SCOPE: bound original methods cannot escape the explicit source state protocol".into());}
   let(a,z)=span(self.source(),v).ok_or("E_SCOPE: exact original receiver member span")?;edits.push((a,z,self.state_field(field)));return Ok(());
  }
  if name(v)==Some(self.method.receiver.as_str()){return Err("E_SCOPE: original receiver identity escapes explicit source state semantics".into());}
  // Preserve actual source lexical evaluation order. Only ordinary member
  // reads are rewritten inside lazy subexpressions; stateful calls abstain.
  let kids=children(v,self.source());for child in kids{self.expression_edits(child,pre,edits,lazy)?;}Ok(())
 }
 fn write_target(&mut self,target:&Value,value:&str,depth:usize,lines:&mut Vec<String>)->R<()>{
  if self.write_context_target(target,value,depth,lines)?{return Ok(());}
  if let Some(field)=attr(target,&self.method.receiver){if self.class.methods.get(field).is_some_and(|m|m.property){return Err("E_SCOPE: original property setter/descriptors require their own source effect semantics".into());}Self::indent(lines,depth,&self.update_field(field,value));return Ok(());}
  if k(target)=="Subscript"{
   if let Some(field)=attr(&target["value"],&self.method.receiver){
    let key_name=self.temp("member_key");let value_name=self.temp("member_value");
    Self::indent(lines,depth,&format!("{value_name} = ({value})"));
    let mut pre=vec![];let key=self.expression(&target["slice"],&mut pre)?;for p in pre{Self::indent(lines,depth,&p);}
    Self::indent(lines,depth,&format!("{key_name} = ({key})"));
    let state=self.state_field(field);let ty=self.class.members.get(field).and_then(|m|m.shape.as_ref()).and_then(|s|s["kind"].as_str()).ok_or("E_SCOPE: original mutable member collection type unresolved")?;
    let replacement=match ty{
     "record"=>format!("{{**{state}, {key_name}: {value_name}}}"),
     "array"=>{
      let index=self.temp("normalized_member_index");let guard=self.temp("checked_member_index");let i=self.temp("member_array_ordinal");
      Self::indent(lines,depth,&format!("{index} = {key_name} if {key_name} >= 0 else len({state}) + {key_name}"));
      Self::indent(lines,depth,&format!("if {index} < 0 or {index} >= len({state}):"));
      Self::indent(lines,depth+1,"raise IndexError('original member index out of range')");
      Self::indent(lines,depth,&format!("{guard} = {state}[{index}]"));
      format!("[{value_name} if {i} == {index} else {state}[{i}] for {i} in range(len({state}))]")
     },
     _=>return Err("E_SCOPE: original member subscript mutation representation unresolved".into())
    };
    Self::indent(lines,depth,&self.update_field(field,&replacement));return Ok(());
   }
  }
  if !matches!(k(target),"Name"|"Tuple"|"List"){return Err("E_SCOPE: original assignment target outside explicit source member/local scope".into());}
  let target=text(self.source(),target).ok_or("E_SCOPE: original local assignment span")?;
  Self::indent(lines,depth,&format!("{target} = ({value})"));Ok(())
 }
 fn collection_mutation(&mut self,call:&Value,depth:usize,lines:&mut Vec<String>)->R<bool>{
  let mut pre=vec![];let Some(_)=self.collection_effect_expression(call,&mut pre)?else{return Ok(false);};
  for p in pre{Self::indent(lines,depth,&p);}Ok(true)
 }
 fn statement(&mut self,v:&Value,depth:usize,lines:&mut Vec<String>)->R<()>{
  match k(v){
   "Assign"|"AnnAssign"=>{
    let target=if k(v)=="Assign"{let targets=v["targets"].as_array().filter(|xs|xs.len()==1).ok_or("E_SCOPE: original chained object assignment aliases")?;&targets[0]}else{&v["target"]};
    if v["value"].is_null(){return Ok(());}
    if self.bound_alias_target(target,&v["value"]){return Ok(());}
    if self.bound_alias_escape(target){return Err("E_SCOPE: original bound callable lexical alias is reassigned".into());}
    if self.handle_alias_assignment(target,&v["value"])?{
     let value=text(self.source(),&v["value"]).ok_or("E_SCOPE: original file handle alias")?.to_owned();
     self.write_target(target,&value,depth,lines)?;return Ok(());
    }
    if let Some(other)=attr(&v["value"],&self.method.receiver){
     let mutable=self.class.members.get(other).and_then(|r|r.shape.as_ref()).is_none_or(|s|matches!(s["kind"].as_str(),Some("record"|"array"|"any")));
     if mutable&&attr(target,&self.method.receiver).is_some(){return Err("E_SCOPE: aliased mutable original member identities require explicit alias-preserving state".into());}
    }
    let mut pre=vec![];let result=self.expression(&v["value"],&mut pre)?;for p in pre{Self::indent(lines,depth,&p);}
    self.write_target(target,&result,depth,lines)?;
   },
   "AugAssign"=>{
    let operator=match k(&v["op"]){"Add"=>"+","Sub"=>"-","Mult"=>"*",_=>return Err("E_SCOPE: original augmented object operator unresolved".into())};
    if attr(&v["target"],&self.method.receiver).is_none()&&!self.resource_context_target(&v["target"])&&k(&v["target"])!="Name"{return Err("E_SCOPE: augmented indexed source object assignment requires exact alias/order evidence".into());}
    let mut pre=vec![];let left=self.expression(&v["target"],&mut pre)?;for p in pre{Self::indent(lines,depth,&p);}
    let previous=self.temp("prior_member");Self::indent(lines,depth,&format!("{previous} = ({left})"));
    let mut pre=vec![];let right=self.expression(&v["value"],&mut pre)?;for p in pre{Self::indent(lines,depth,&p);}
    self.write_target(&v["target"],&format!("{previous} {operator} ({right})"),depth,lines)?;
   },
   "Return"=>{
    let mut pre=vec![];let value=if v["value"].is_null(){"None".into()}else if self.method.symbol=="__enter__"&&name(&v["value"])==Some(self.method.receiver.as_str()){"{'$python-owned-context-self': True}".into()}else{self.expression(&v["value"],&mut pre)?};
    for p in pre{Self::indent(lines,depth,&p);}
    // Evaluate the source return value once before context exit mutates the
    // namespace. Return and normal exit both close the entered resource.
    let result=self.temp("source_return_value");Self::indent(lines,depth,&format!("{result} = ({value})"));
    self.resource_cleanup(depth,lines)?;
    Self::indent(lines,depth,&format!("return {{'state': {}, 'result': {result}}}",self.state));
   },
   "If"=>{
    let mut pre=vec![];let condition=self.expression(&v["test"],&mut pre)?;for p in pre{Self::indent(lines,depth,&p);}
    Self::indent(lines,depth,&format!("if ({condition}):"));self.block(&v["body"],depth+1,lines)?;
    if v["orelse"].as_array().is_some_and(|r|!r.is_empty()){Self::indent(lines,depth,"else:");self.block(&v["orelse"],depth+1,lines)?;}
   },
   "With"=>self.resource_with(v,depth,lines)?,
   "Try"=>{
    Self::indent(lines,depth,"try:");self.block(&v["body"],depth+1,lines)?;
    for handler in v["handlers"].as_array().ok_or("E_SCOPE: original source exception handlers")?{
     let header=if handler["type"].is_null(){"except:".to_owned()}else{
      let ty=text(self.source(),&handler["type"]).ok_or("E_SCOPE: exact source exception handler identity")?;
      if let Some(name)=handler["name"].as_str(){format!("except {ty} as {name}:")}else{format!("except {ty}:")}
     };
     Self::indent(lines,depth,&header);self.block(&handler["body"],depth+1,lines)?;
    }
    if v["orelse"].as_array().is_some_and(|a|!a.is_empty()){Self::indent(lines,depth,"else:");self.block(&v["orelse"],depth+1,lines)?;}
    if v["finalbody"].as_array().is_some_and(|a|!a.is_empty()){Self::indent(lines,depth,"finally:");self.block(&v["finalbody"],depth+1,lines)?;}
   },

   "While"=>{
    let mut pre=vec![];let condition=self.expression(&v["test"],&mut pre)?;
    if pre.is_empty(){
     Self::indent(lines,depth,&format!("while ({condition}):"));self.block(&v["body"],depth+1,lines)?;
     if v["orelse"].as_array().is_some_and(|a|!a.is_empty()){Self::indent(lines,depth,"else:");self.block(&v["orelse"],depth+1,lines)?;}
    }else{
     // These actual original condition operands may mutate receiver or
     // resource state. Evaluate them inside every iteration, not once.
     let exhausted=self.temp("source_while_condition_exhausted");Self::indent(lines,depth,&format!("{exhausted} = False"));
     Self::indent(lines,depth,"while True:");
     for p in pre{Self::indent(lines,depth+1,&p);}
     Self::indent(lines,depth+1,&format!("if not ({condition}):"));
     Self::indent(lines,depth+2,&format!("{exhausted} = True"));Self::indent(lines,depth+2,"break");
     self.block(&v["body"],depth+1,lines)?;
     if v["orelse"].as_array().is_some_and(|a|!a.is_empty()){Self::indent(lines,depth,&format!("if {exhausted}:"));self.block(&v["orelse"],depth+1,lines)?;}
    }
   },
   "For"=>{
    let mut pre=vec![];let iter=self.expression(&v["iter"],&mut pre)?;for p in pre{Self::indent(lines,depth,&p);}
    let target=text(self.source(),&v["target"]).ok_or("E_SCOPE: original object loop target")?.to_owned();
    Self::indent(lines,depth,&format!("for {target} in ({iter}):"));self.block(&v["body"],depth+1,lines)?;
    if v["orelse"].as_array().is_some_and(|a|!a.is_empty()){Self::indent(lines,depth,"else:");self.block(&v["orelse"],depth+1,lines)?;}
   },
   "Expr"=>{
    if k(&v["value"])=="Constant"&&v["value"]["value"].is_string(){return Ok(());}
    if k(&v["value"])=="Call"&&self.collection_mutation(&v["value"],depth,lines)?{return Ok(());}
    let mut pre=vec![];let _=self.expression(&v["value"],&mut pre)?;
    if pre.is_empty(){return Err("E_SCOPE: unattributed original object expression statement effect".into());}
    for p in pre{Self::indent(lines,depth,&p);}
   },
   "Delete"=>{let targets=v["targets"].as_array().ok_or("E_SCOPE: original source deletion targets")?;for target in targets{self.delete_owned(target,depth,lines)?;}},
   "Assert"=>{
    let mut pre=vec![];let condition=self.expression(&v["test"],&mut pre)?;for p in pre{Self::indent(lines,depth,&p);}
    let message=if v["msg"].is_null(){"Original source assertion".into()}else{literal(&v["msg"]).and_then(|v|v.as_str().map(str::to_owned)).ok_or("E_SCOPE: dynamic original source assertion message")?};
    Self::indent(lines,depth,&format!("if not ({condition}):"));Self::indent(lines,depth+1,&format!("raise AssertionError({})",quote(&message)));
   },
   "Raise"=>{
    if !v["cause"].is_null(){return Err("E_SCOPE: original exception cause chain remains unresolved".into());}
    if v["exc"].is_null(){Self::indent(lines,depth,"raise");}
    else if k(&v["exc"])=="Call"{
     let exception=&v["exc"];let function=text(self.source(),&exception["func"]).ok_or("E_SCOPE: exact original exception type")?.to_owned();
     let mut pre=vec![];let args=self.args(exception,&mut pre)?;for p in pre{Self::indent(lines,depth,&p);}
     Self::indent(lines,depth,&format!("raise {function}({})",args.join(", ")));
    }else{
     let mut pre=vec![];let error=self.expression(&v["exc"],&mut pre)?;for p in pre{Self::indent(lines,depth,&p);}
     Self::indent(lines,depth,&format!("raise {error}"));
    }
   },
   "Break"=>Self::indent(lines,depth,"break"),
   "Continue"=>Self::indent(lines,depth,"continue"),
   "Pass"=>Self::indent(lines,depth,"pass"),
   _=>return Err(format!("E_SCOPE: original object control statement {} requires deeper source lowering",k(v))),
  }
  Ok(())
 }
 fn block(&mut self,v:&Value,depth:usize,lines:&mut Vec<String>)->R<()>{
  let start=lines.len();for s in v.as_array().ok_or("E_SCOPE: original object statement block")?{self.statement(s,depth,lines)?;}
  if lines.len()==start{Self::indent(lines,depth,"pass");}Ok(())
 }
}
#[derive(Clone)]struct SyntheticMethod{symbol:String,source:String,maps:Vec<Value>}
fn constructor_resource_seed(class:&Class,source:&str)->String{fresh(source,&format!("{}_virtual_source_seed",class.reference.name))}
fn lower_class(modules:&[Module],classes:&BTreeMap<(usize,String),Class>,class:&Class)->(Vec<SyntheticMethod>,BTreeSet<(String,String)>,Vec<Value>){
 let mut generated=vec![];let mut imports=BTreeSet::new();let mut blockers=vec![];
 for m in class.methods.values(){
  let mut lower=Lower{modules,classes,class,method:m,imports:BTreeSet::new(),serial:0,state:class.state_name.clone(),expression_maps:vec![],resources:Resources::for_method(modules,class,m),bound_aliases:repository_owned_callbacks::bound_aliases(&modules[class.reference.module],class,m)};
  let mut lines=vec![];
  let source_seed=constructor_resource_seed(class,&modules[class.reference.module].source);
  let signature=if m.symbol=="__init__"{
   let only_kw=m.definition["args"]["kwonlyargs"].as_array().is_some_and(|a|!a.is_empty());
   if m.signature.is_empty(){format!("*, {source_seed}=None")}else if only_kw{format!("{}, {source_seed}=None",m.signature)}else{format!("{}, *, {source_seed}=None",m.signature)}
  }else if m.signature.is_empty(){class.state_name.clone()}else{format!("{}, {}",class.state_name,m.signature)};
  lines.push(format!("def {}({signature}):",m.synthetic));
  if m.symbol=="__init__"{
   let initial=class.static_values.iter().map(|(k,v)|format!("{}: ({v})",quote(k))).collect::<Vec<_>>().join(", ");
   Lower::indent(&mut lines,1,&format!("{} = {{{initial}}}",class.state_name));
   Lower::indent(&mut lines,1,&format!("if {source_seed} is not None:"));
   Lower::indent(&mut lines,2,&lower.update_field(SOURCE_RESOURCE_STORE,&source_seed));
  }
  match lower.block(&m.definition["body"],1,&mut lines).and_then(|_|lower.resource_cleanup(1,&mut lines)){
   Ok(())=>{
    Lower::indent(&mut lines,1,&format!("return {{'state': {}, 'result': None}}",class.state_name));
    imports.extend(lower.imports);generated.push(SyntheticMethod{symbol:m.synthetic.clone(),source:lines.join("\n")+"\n",maps:lower.expression_maps});
   },
   Err(e)=>blockers.push(json!({"actualOriginalMemberMethod":m.symbol,"actualOriginalMemberSourceSpan":span(&modules[class.reference.module].source,&m.definition),"actualStatefulSourceLoweringUnresolved":e}))
  }
 }
 (generated,imports,blockers)
}

fn read_modules(snapshot:&Value,memory:u64,b:&mut Budget,c:&AtomicBool)->R<Vec<Module>>{
 let mut out=vec![];let mut resident=0u64;
 for f in snapshot["files"].as_array().ok_or("E_SCOPE: original object source files")?{
  let Some(path)=f["path"].as_str().filter(|p|production(p))else{continue;};let Some(source)=f["source"].as_str()else{continue;};
  let Some(module_name)=f["module"].as_str().map(str::to_owned).or_else(||repository::implicit_python_module(path))else{continue;};
  halt(b,c)?;
  if f.get("sha256").is_some()&&f["sha256"]!=sha(source){return Err("E_INTEGRITY: original object source bytes changed".into());}
  let ast=match python_syntax::module(source,memory/8){Ok(v)=>v,Err(_)=>continue};
  resident=resident.saturating_add(resident_bytes(&ast)?.saturating_mul(2)).saturating_add(source.len()as u64);
  if resident>memory/3{return Err("E_RESOURCE: native original class source AST inventory memory".into());}
  if let Some(body)=ast["body"].as_array(){out.push(Module{path:path.into(),module_name,source:source.into(),body:body.clone()});}
 }
 out.sort_by(|a,z|a.path.cmp(&z.path));Ok(out)
}
struct Protocol{snapshot:Value,maps:BTreeMap<(usize,String),Vec<Value>>,blockers:Vec<Value>,generated:BTreeSet<(usize,String)>}
fn lower_repository(snapshot:&Value,modules:&[Module],classes:&BTreeMap<(usize,String),Class>,memory:u64,b:&mut Budget,c:&AtomicBool)->R<Protocol>{
 let mut revised=snapshot.clone();let mut generated=BTreeSet::new();let mut maps=BTreeMap::new();let mut blockers=vec![];
 let mut source_methods=BTreeMap::<usize,Vec<SyntheticMethod>>::new();let mut imports=BTreeMap::<usize,BTreeSet<(String,String)>>::new();
 for class in classes.values(){
  halt(b,c)?;let (methods,needed,failed)=lower_class(modules,classes,class);
  for m in methods{generated.insert((class.reference.module,m.symbol.clone()));source_methods.entry(class.reference.module).or_default().push(m);}
  imports.entry(class.reference.module).or_default().extend(needed);
  blockers.extend(failed.into_iter().map(|f|json!({"actualOriginalObjectClass":class.reference.name,"actualOriginalSourcePath":modules[class.reference.module].path,"actualLoweringFailure":f})));
 }
 let mut retained=0u64;
 for (index,methods) in source_methods{
  let original=&modules[index];let mut text=original.source.clone();text.push_str("\n\n");
  for (module,method) in imports.remove(&index).unwrap_or_default(){text.push_str(&format!("from {module} import {method}\n"));}
  for m in methods{
   let base=text.len();text.push_str(&m.source);text.push('\n');
   let mut exact=vec![];
   for mut row in m.maps{
    let Some(expression)=row["actualLoweredExpression"].as_str()else{continue;};
    if expression.is_empty(){continue;}
    let occurrences=m.source.match_indices(expression).map(|(i,_)|i).collect::<Vec<_>>();
    if let [at]=occurrences.as_slice(){row["actualSyntheticExpressionSpan"]=json!([base+*at,base+*at+expression.len()]);exact.push(row);}
   }
   maps.insert((index,m.symbol),exact);
  }
  retained=retained.saturating_add(text.len()as u64);
  if retained>memory/3{return Err("E_RESOURCE: derived owned object source overlay memory".into());}
  let f=revised["files"].as_array_mut().ok_or("E_SCOPE: source object overlay inventory")?.iter_mut().find(|f|f["path"]==original.path).ok_or("E_INTEGRITY: original owned object module disappeared")?;
  f["source"]=json!(text);if f.get("sha256").is_some(){f["sha256"]=json!(sha(&text));}
  if let Some(o)=f.as_object_mut(){o.remove("syntax");o.remove("ast");}
 }
 revised["revision"]=json!(format!("isolated-original-object-protocol:{}",digest("control.owned-object-source-overlay",&json!(generated))?));
 revised["nativeSourceResourceOverlay"]=json!(true);
 Ok(Protocol{snapshot:revised,maps,blockers,generated})
}
struct LinkedMethod{original:String,entry:Value,linked:Value,program:Value,argument_shape:Value,source_contracts:Vec<Value>,state_contracts:Vec<Value>}
fn method_shape(m:&Method)->Value{
 json!({"kind":"record","fields":m.arguments.iter().map(|p|(p.clone(),m.shapes.get(p).cloned().unwrap_or_else(||json!({"kind":"any"})))).collect::<BTreeMap<_,_>>(),"additional":false})
}
fn method_contracts(objective:&str,module:&Module,class:&Class,m:&Method)->R<Vec<Value>>{
 let mut projection_fields=method_shape(m)["fields"].as_object().cloned().unwrap_or_default();
 for(k,v)in &class.members{if let Some(shape)=&v.shape{projection_fields.entry(k.clone()).or_insert_with(||shape.clone());}}
 let projection=json!({"schema":"asterion.control.source-input-projection/1","sourceLanguage":"python","shape":{"kind":"record","fields":projection_fields,"additional":false}});
 if source_projection::validate(&projection).is_err(){return Ok(vec![]);}
 let entry=json!({"language":"python","path":module.path,"symbol":m.symbol,"type":class.reference.name});
 let mut contracts=super::super::repository_probe_objective::derive(objective,&entry,&projection)?;
 if let Some(text)=&m.docstring{
  let mut original=super::super::repository_probe_objective::derive(text,&entry,&projection)?;
  if original.is_empty(){let attributed=format!("{} {}",m.symbol,text);original=super::super::repository_probe_objective::derive(&attributed,&entry,&projection)?;}
  for mut row in original{
   row["actualOriginalProductionMethodDocstring"]=json!({"sourcePath":module.path,"originalSourceSha256":sha(&module.source),"actualSourceMethodSpan":span(&module.source,&m.definition),"text":text});
   contracts.push(row);
  }
 }
 Ok(contracts)
}
fn link_methods(protocol:&Protocol,modules:&[Module],class:&Class,objective:&str,memory:u64,b:&mut Budget,c:&AtomicBool)->R<(BTreeMap<String,LinkedMethod>,Vec<Value>)>{
 let mut result=BTreeMap::new();let mut blockers=vec![];
 for m in class.methods.values(){
  halt(b,c)?;
  if !protocol.generated.contains(&(class.reference.module,m.synthetic.clone())){continue;}
  let entry=json!({"language":"python","path":modules[class.reference.module].path,"module":modules[class.reference.module].module_name,"symbol":m.synthetic});
  match repository::import(&json!({"snapshot":protocol.snapshot,"entry":entry,"nativeSourceResourceOverlay":true,"grant":{"memoryBytes":memory}}),c){
   Ok(linked)if linked["state"]=="linked"&&analysis::pure_closed(&linked["program"]).is_ok()=>{
    let contracts=method_contracts(objective,&modules[class.reference.module],class,m)?;
    let mut state_contracts=state_contracts::derive(objective,&modules[class.reference.module],class,m)?;
    state_contracts.extend(repository_owned_resources::persistence_contracts(modules,class,m,objective)?);
    result.insert(m.symbol.clone(),LinkedMethod{original:m.symbol.clone(),entry,program:linked["program"].clone(),linked,argument_shape:method_shape(m),source_contracts:contracts,state_contracts});
   },
   Ok(v)=>blockers.push(json!({"actualOriginalMethod":m.symbol,"actualSourceObjectLinkageState":v["state"]})),
   Err(e)if e.starts_with("E_CANCELLED")=>return Err(e),
   Err(e)=>blockers.push(json!({"actualOriginalMethod":m.symbol,"actualOriginalObjectLinkageUnresolved":e}))
  }
 }
 Ok((result,blockers))
}
fn constructor_inputs(m:&Method,linked:&LinkedMethod,limit:u64,memory:u64,c:&AtomicBool,fresh:bool)->R<Vec<Value>>{
 let identity=json!({"actualOriginalConstructor":linked.entry,"actualOriginalConstructorArgumentShape":linked.argument_shape});
 let probes=repository_probes::probes(&linked.argument_shape,&identity,&[],memory,c)?;
 let mut out=vec![];if m.defaults.len()==m.arguments.len(){out.push(json!(m.defaults));}
 for row in probes.iter().filter(|r|if fresh{r["partition"]=="final-evaluation"||r["partition"]=="finite-domain-probe"}else{r["partition"]!="final-evaluation"}).take(limit as usize){let x=row["input"].clone();if !out.contains(&x){out.push(x);}}
 if m.arguments.is_empty()&&!out.contains(&json!({})){out.push(json!({}));}Ok(out)
}
fn method_inputs(m:&Method,linked:&LinkedMethod,limit:u64,memory:u64,c:&AtomicBool,fresh:bool)->R<Vec<Value>>{
 constructor_inputs(m,linked,limit,memory,c,fresh)
}
fn object_state_shape(class:&Class)->Value{
 let fields=class.members.iter().filter(|(_,r)|r.constructor||!r.writes.is_empty()).map(|(k,r)|(k.clone(),r.shape.clone().unwrap_or_else(||json!({"kind":"any"})))).collect::<BTreeMap<_,_>>();
 let optional=class.members.iter().filter(|(_,r)|!r.constructor&&!r.writes.is_empty()).map(|(k,_)|k.clone()).collect::<Vec<_>>();
 json!({"kind":"record","fields":fields,"additional":true,"optionalFields":optional})
}
fn actual_member_changes(before:&Value,after:&Value)->Vec<Value>{
 let keys=before.as_object().into_iter().flat_map(|o|o.keys()).chain(after.as_object().into_iter().flat_map(|o|o.keys())).cloned().collect::<BTreeSet<_>>();
 keys.into_iter().filter(|k|before.get(k)!=after.get(k)).map(|k|json!({"actualMember":k,"before":before.get(&k),"after":after.get(&k)})).collect()
}
fn method_input(class:&Class,state:&Value,args:&Value)->Option<Value>{
 let mut fields=args.as_object()?.clone();fields.insert(class.state_name.clone(),state.clone());Some(Value::Object(fields))
}
fn contract_input(state:&Value,args:&Value)->Value{
 let mut out=state.as_object().cloned().unwrap_or_default();if let Some(a)=args.as_object(){out.extend(a.clone());}Value::Object(out)
}
struct Study{initial:Vec<Value>,transitions:Vec<Value>,pending:usize}
fn run_constructor(class:&Class,linked:&BTreeMap<String,LinkedMethod>,protocol:&Protocol,modules:&[Module],classes:&BTreeMap<(usize,String),Class>,limit:u64,memory:u64,b:&mut Budget,c:&AtomicBool,active:&mut BTreeSet<(usize,String)>,fresh:bool)->R<Vec<Value>>{
 let Some(m)=class.methods.get("__init__")else{
  let values=class.static_values.iter().filter_map(|(field,_)|class.definition["body"].as_array().into_iter().flatten().find(|n|k(n)=="Assign"&&n["targets"].as_array().is_some_and(|a|a.len()==1&&name(&a[0])==Some(field.as_str()))).and_then(|v|literal(&v["value"])).map(|v|(field.clone(),v))).collect::<BTreeMap<_,_>>();
  return Ok(vec![json!({"actualOriginalConstructorInputs":{},"actualNativeInitialObjectState":values,"actualSourceDefaultObjectInitialization":true})]);
 };
 let Some(constructor)=linked.get("__init__")else{return Ok(vec![]);};
 let id=(class.reference.module,class.reference.name.clone());if !active.insert(id.clone()){return Ok(vec![]);}
 let result=(||->R<Vec<Value>>{
  let mut inputs=constructor_inputs(m,constructor,limit,memory/8,c,fresh)?;
  // Actual imported member-object constructor parameters receive an
  // independently executed original nested constructor state instead of
  // an invented dictionary merely to make the source method run.
  let signature=&m.definition["args"];
  for key in ["posonlyargs","args","kwonlyargs"]{for a in signature[key].as_array().into_iter().flatten(){
   let Some(parameter)=a["arg"].as_str()else{continue;};if parameter==m.receiver{continue;}
   let Some(reference)=resolve_class(modules,class.reference.module,&a["annotation"])else{continue;};
   let Some(other)=classes.get(&(reference.module,reference.name.clone()))else{continue;};
   let (other_linked,_)=link_methods(protocol,modules,other,"",memory/4,b,c)?;
   let values=run_constructor(other,&other_linked,protocol,modules,classes,limit,memory/2,b,c,active,fresh)?;
   let Some(value)=values.first().and_then(|r|r.get("actualNativeInitialObjectState"))else{inputs.clear();break;};
   for input in &mut inputs{input[parameter]=value.clone();}
  }}
  let mut result=vec![];let mut seen=BTreeSet::new();
  for input in inputs{
   halt(b,c)?;
   let mut seeded=input.clone();
   seeded[constructor_resource_seed(class,&modules[class.reference.module].source)]=Value::Null;
   match b.run(&constructor.program,&seeded,c){
    Ok(v)if v["output"]["state"].is_object()&&v["output"]["exception"].is_null()=>{
     if seen.insert(v["output"]["state"].to_string()){result.push(json!({"actualOriginalConstructorInputs":input,"actualNativeInitialObjectState":v["output"]["state"],"actualOriginalConstructorResult":v["output"]["result"],"actualSourceConstructorExecutionReceipt":v["receipt"]}));}
    },
    Ok(v)if !v["output"]["exception"].is_null()=>{
     result.push(json!({"actualOriginalConstructorInputs":input,"actualOriginalConstructorSucceeded":false,"actualOriginalConstructorException":v["output"]["exception"],"actualOriginalConstructorStateAtUnwind":v["output"]["state"],"actualSourceConstructorExecutionReceipt":v["receipt"]}));
    },
    Err(e)if e.starts_with("E_CANCELLED")||e.starts_with("E_RESOURCE")=>return Err(e),
    _=>{}
   }
  }
  Ok(result)
 })();active.remove(&id);result
}
fn study(q:&Value,objective:&str,class:&Class,linked:&BTreeMap<String,LinkedMethod>,mut initial:Vec<Value>,memory:u64,b:&mut Budget,c:&AtomicBool,fresh:bool)->R<Study>{
 let limit=q["grant"]["maxOwnedObjectProtocolTransitions"].as_u64().unwrap_or(128);
 let argument_limit=q["grant"]["maxOwnedObjectArgumentsPerMethod"].as_u64().unwrap_or(8);
 let wanted=words(objective);let mut method_args=BTreeMap::new();let mut order=vec![];
 for(m,entry)in linked{
  if m=="__init__"||m.starts_with("__"){continue;}
  let Some(method)=class.methods.get(m)else{continue;};
  let semantic=words(m).intersection(&wanted).count()+words(method.docstring.as_deref().unwrap_or("")).intersection(&wanted).count();
  let effect=class.members.values().filter(|v|v.writes.contains(m)).count();
  let args=method_inputs(method,entry,argument_limit,memory/8,c,fresh)?;
  if !args.is_empty(){method_args.insert(m.clone(),args);order.push((std::cmp::Reverse(semantic),std::cmp::Reverse(effect),m.clone()));}
 }
 order.sort();if fresh{order.reverse();}
 let mut frontier=std::collections::VecDeque::new();let mut seen=BTreeSet::new();
 for row in &initial{let value=row["actualNativeInitialObjectState"].clone();if !value.is_object(){continue;}let args=row["actualOriginalConstructorInputs"].clone();if seen.insert(value.to_string()){frontier.push_back((value,args));}}
 let mut rows=vec![];let mut spent=0u64;
 if let Some(constructor)=linked.get("__init__"){
  for row in &initial{let data=&row["actualNativeInitialObjectState"];let args=&row["actualOriginalConstructorInputs"];if !data.is_object()||!args.is_object(){continue;}
   let blank=json!({});let returns=super::super::repository_probe_objective::assess(&constructor.source_contracts,&json!({"state":"observed-completion","input":args,"output":row["actualOriginalConstructorResult"]}));
   let state_relations=state_contracts::assess_with_result(&constructor.state_contracts,&blank,args,data,&row["actualOriginalConstructorResult"]);
   rows.push(json!({"actualOriginalClass":class.reference.name,"actualOriginalMethod":"__init__","actualOriginalConstructorStateOrigin":true,"actualMethodArguments":args,"actualOriginalPreState":blank,"actualOriginalPostState":data,"actualOriginalMethodResult":row["actualOriginalConstructorResult"],"actualOriginalMemberChanges":actual_member_changes(&blank,data),"actualNativeSourceExecutionReceipt":row["actualSourceConstructorExecutionReceipt"],"actualOriginalSourceContractAssessments":returns,"actualOriginalStateTransitionContractAssessments":state_relations,"actualOriginalNativeSourceStateOperationSucceeded":true}));
  }
 }
 let mut reopened=vec![];let mut seen_reopens=BTreeSet::new();
 let constructor=linked.get("__init__").and_then(|entry|{
  let prefix=format!("__asterion_owned_{}_virtual_source_seed",class.reference.name);
  let name=entry.linked["originalEntryBinding"]["parameters"].as_array()?.iter().filter_map(Value::as_str).find(|n|n.starts_with(&prefix))?.to_owned();
  Some((entry,name))
 });
 'outer: while let Some((state,constructor_args))=frontier.pop_front(){
  // Reconstruct independent object identity using the same original source
  // constructor and retained input namespace, rather than copying an
  // already-mutated object as a fabricated persistence observation.
  if let Some((entry,seed))=&constructor{
   if let Some(store)=state.get(SOURCE_RESOURCE_STORE).filter(|v|v["files"].as_object().is_some_and(|o|!o.is_empty())&&v["handles"].as_object().is_some_and(|o|o.is_empty())){
    let key=json!([constructor_args,store["files"],store["directories"]]).to_string();
    if spent<limit&&seen_reopens.insert(key){
     match halt(b,c){Ok(())=>{},Err(e)if e.starts_with("E_RESOURCE")=>{frontier.push_front((state,constructor_args));break 'outer;},Err(e)=>return Err(e)}
     spent+=1;let mut input=constructor_args.clone();input[seed]=store.clone();
     match b.run(&entry.program,&input,c){
      Ok(v)if v["output"]["state"].is_object()&&v["output"]["exception"].is_null()=>{
       let next=v["output"]["state"].clone();
       reopened.push(json!({"actualOriginalConstructorInputs":constructor_args,"actualNativeInitialObjectState":next,"actualReopenedFromPersistentNamespace":true,"actualOriginalNamespaceBeforeReopen":store,"actualOriginalNamespaceAfterReopen":next[SOURCE_RESOURCE_STORE],"actualOriginalNamespaceContentPreserved":next[SOURCE_RESOURCE_STORE]["files"]==store["files"],"actualSourceConstructorExecutionReceipt":v["receipt"]}));
       if next!=state&&seen.insert(next.to_string()){frontier.push_back((next,constructor_args.clone()));}
      },
      Err(e)if e.starts_with("E_CANCELLED")=>return Err(e),
      Err(e)if e.starts_with("E_RESOURCE")=>{frontier.push_front((state,constructor_args));break 'outer;},
      Err(e)=>reopened.push(json!({"actualOriginalConstructorInputs":constructor_args,"actualReopenedFromPersistentNamespace":false,"actualOriginalNamespaceBeforeReopen":store,"actualOriginalReopenFailure":e})),
      Ok(v)if !v["output"]["exception"].is_null()=>reopened.push(json!({"actualOriginalConstructorInputs":constructor_args,"actualReopenedFromPersistentNamespace":false,"actualOriginalNamespaceBeforeReopen":store,"actualOriginalReopenFailure":v["output"]["exception"],"actualOriginalStateAtUnwind":v["output"]["state"],"actualSourceConstructorExecutionReceipt":v["receipt"]})),
      _=>{},
     }
    }
   }
  }
  for (_,_,method) in &order{
   let entry=&linked[method];
   let prospective_args=state_contracts::argument_witnesses(&entry.state_contracts,&state,&method_args[method],&entry.argument_shape,fresh);
   for args in &prospective_args{
    if spent>=limit{frontier.push_front((state,constructor_args));break 'outer;}
    match halt(b,c){Ok(())=>{},Err(e)if e.starts_with("E_RESOURCE")=>{frontier.push_front((state,constructor_args));break 'outer;},Err(e)=>return Err(e)}
    spent+=1;
    let Some(input)=method_input(class,&state,args)else{continue;};
    let actual=b.run(&entry.program,&input,c);
    let assessment_input=contract_input(&state,args);
    match actual{
     Ok(v)if v["output"]["state"].is_object()&&v["output"]["exception"].is_null()=>{
      let next=v["output"]["state"].clone();
      let observations=super::super::repository_probe_objective::assess(&entry.source_contracts,&json!({"state":"observed-completion","input":assessment_input,"output":v["output"]["result"]}));
      let state_assessments=state_contracts::assess_with_result(&entry.state_contracts,&state,args,&next,&v["output"]["result"]);
      rows.push(json!({"actualOriginalClass":class.reference.name,"actualOriginalMethod":entry.original,"actualMethodArguments":args,"actualOriginalPreState":state,"actualOriginalPostState":next,"actualOriginalMethodResult":v["output"]["result"],"actualOriginalMemberChanges":actual_member_changes(&state,&next),"actualNativeSourceExecutionReceipt":v["receipt"],"actualOriginalSourceContractAssessments":observations,"actualOriginalStateTransitionContractAssessments":state_assessments,"actualOriginalNativeSourceStateOperationSucceeded":true}));
      if next!=state&&seen.insert(next.to_string()){frontier.push_back((next,constructor_args.clone()));}
     },
     Ok(v)if v["output"]["state"].is_object()&&!v["output"]["exception"].is_null()=>{
      let next=v["output"]["state"].clone();let exception=v["output"]["exception"].clone();
      let detail=format!("PYTHON_DECLARED_RAISE:{}",exception);
      let observations=super::super::repository_probe_objective::assess(&entry.source_contracts,&json!({"state":"observed-noncompletion","input":assessment_input,"blocker":{"detail":detail}}));
      rows.push(json!({"actualOriginalClass":class.reference.name,"actualOriginalMethod":entry.original,"actualMethodArguments":args,"actualOriginalPreState":state,"actualOriginalPostStateAtExceptionalUnwind":next,"actualOriginalSourceException":exception,"actualOriginalMemberChangesBeforeException":actual_member_changes(&state,&next),"actualNativeSourceExecutionReceipt":v["receipt"],"actualOriginalNativeSourceStateOperationSucceeded":false,"actualOriginalNativeSourceFailure":detail,"actualOriginalSourceContractAssessments":observations}));
      if next!=state&&seen.insert(next.to_string()){frontier.push_back((next,constructor_args.clone()));}
     },
     Err(e)if e.starts_with("E_CANCELLED")=>return Err(e),
     Err(e)if e.starts_with("E_RESOURCE")=>{frontier.push_front((state,constructor_args));break 'outer;},
     Err(e)=>{
      let observations=super::super::repository_probe_objective::assess(&entry.source_contracts,&json!({"state":"observed-noncompletion","input":assessment_input,"blocker":{"detail":e}}));
      rows.push(json!({"actualOriginalClass":class.reference.name,"actualOriginalMethod":entry.original,"actualMethodArguments":args,"actualOriginalPreState":state,"actualOriginalNativeSourceStateOperationSucceeded":false,"actualOriginalNativeSourceFailure":e,"actualOriginalSourceContractAssessments":observations}));
     },
     _=>{}
    }
    match b.memory(&json!({"actualNativeObjectSourceStates":frontier,"actualNativeObjectProtocolRows":rows,"actualResourceReopenObservations":reopened})){Ok(())=>{},Err(e)if e.starts_with("E_RESOURCE")=>{frontier.push_front((state,constructor_args));break 'outer;},Err(e)=>return Err(e)}
   }
  }
 }
 initial.extend(reopened);
 Ok(Study{initial,transitions:rows,pending:frontier.len()})
}
fn edit_distance(a:&str,z:&str)->usize{
 let a=a.chars().collect::<Vec<_>>();let z=z.chars().collect::<Vec<_>>();let mut last=(0..=z.len()).collect::<Vec<_>>();
 for(i,x)in a.iter().enumerate(){let mut next=vec![i+1];for(j,y)in z.iter().enumerate(){next.push((last[j]+usize::from(x!=y)).min(next[j]+1).min(last[j+1]+1));}last=next;}last[z.len()]
}
#[derive(Clone)]
struct SourceEdit{path:String,start:usize,end:usize,before:String,after:String,reason:Value}
fn member_repairs(class:&Class,module:&Module,study:&Study)->Vec<SourceEdit>{
 let initialized=class.members.iter().filter(|(k,v)|v.constructor||class.static_values.contains_key(*k)).map(|(k,_)|k).collect::<Vec<_>>();
 let mut out=vec![];
 for (field,role) in &class.members{
  if role.reads.is_empty()||role.constructor||!role.writes.is_empty()||class.static_values.contains_key(field){continue;}
  let failed=study.transitions.iter().any(|r|r["actualOriginalNativeSourceStateOperationSucceeded"]==false&&r["actualOriginalMethod"].as_str().is_some_and(|m|role.reads.contains(m))&&r["actualOriginalPreState"].get(field).is_none());
  if !failed{continue;}
  let mut candidates=initialized.iter().filter(|k|k.as_str()!=field).map(|k|{
   let shared=words(k).intersection(&words(field)).count();let dist=edit_distance(k,field);let shape=class.members[*k].shape.as_ref().zip(role.shape.as_ref()).is_some_and(|(a,z)|control_source_compiler::value_projection::implies(a,z).unwrap_or(false));
   ((usize::from(shape),shared,std::cmp::Reverse(dist)),(*k).clone())
  }).filter(|(score,_)|score.0>0||score.1>0||score.2.0<=1).collect::<Vec<_>>();
  candidates.sort_by_key(|r|(std::cmp::Reverse(r.0),r.1.clone()));
  let Some((score,replacement))=candidates.first()else{continue;};if candidates.get(1).is_some_and(|r|r.0==*score){continue;}
  for(method,(a,z))in &role.sites{
   if !role.reads.contains(method){continue;}let Some(start)=z.checked_sub(field.len())else{continue;};
   if start<*a||module.source.get(start..*z)!=Some(field.as_str()){continue;}
   out.push(SourceEdit{path:module.path.clone(),start,end:*z,before:field.clone(),after:replacement.clone(),reason:json!({"kind":"actual-original-receiver-state-role-reconstruction","actualOriginalUninitializedMember":field,"actualOriginalInitializedCandidate":replacement,"actualOriginalAffectedMethod":method,"actualActualSourceFailureObserved":true,"actualOriginalOwnerIntentIndependentlyEstablished":false})});
  }
 }
 out
}
fn reverse_expression(class:&Class,method:&Method,text:&str)->Option<String>{
 let mut source=text.to_owned();
 for (member,_) in &class.members{
  for quote_style in [quote(member),format!("'{}'",member)]{
   source=source.replace(&format!("{}[{quote_style}]",class.state_name),&format!("{}.{}",method.receiver,member));
  }
 }
 if source.contains(&class.state_name)||source.contains("__asterion_owned_"){return None;}
 Some(source)
}
fn causal_method_repairs(q:&Value,class:&Class,module:&Module,protocol:&Protocol,linked:&BTreeMap<String,LinkedMethod>,study:&Study,memory:u64,b:&mut Budget,c:&AtomicBool)->R<Vec<SourceEdit>>{
 let mut repairs=vec![];
 for (symbol,method) in linked{
  let Some(original)=class.methods.get(symbol)else{continue;};
  let mut cases=vec![];let mut contradicted=0;
  for row in study.transitions.iter().filter(|r|r["actualOriginalMethod"]==*symbol&&r["actualOriginalNativeSourceStateOperationSucceeded"]==true){
   let Some(input)=original_operation_input(class,method,symbol,&row["actualOriginalPreState"],&row["actualMethodArguments"])else{continue;};
   let prior=json!({"state":row["actualOriginalPostState"],"result":row["actualOriginalMethodResult"]});
   let mut assessments=row["actualOriginalSourceContractAssessments"].as_array().into_iter().flatten().filter_map(|r|r.get("expected")).collect::<Vec<_>>();assessments.extend(row["actualOriginalStateTransitionContractAssessments"].as_array().into_iter().flatten().filter(|r|r["active"]==true).filter_map(|r|r.get("expectedReturnValue")));
   let Some(expected_state)=state_contracts::expected_state(row["actualOriginalStateTransitionContractAssessments"].as_array().map(Vec::as_slice).unwrap_or(&[]),&row["actualOriginalPostState"])else{continue;};
   let expected=if let Some(first)=assessments.first(){
    if assessments.iter().any(|r|*r!=*first){continue;}
    json!({"state":expected_state,"result":first})
   }else{json!({"state":expected_state,"result":row["actualOriginalMethodResult"]})};
   contradicted+=usize::from(expected!=prior);
   cases.push(json!({"id":digest("control.actual-original-object-method-development",&json!({"source":method.entry,"input":input,"expectation":expected}))?,"input":input,"output":prior,"nativeExecutionReceipt":row["actualNativeSourceExecutionReceipt"],"state":"observed-completion","partition":"fit","observedOriginalSource":true,"objectiveAssessment":[{"expected":expected,"actualOriginalOwnerOrProductionDocumentContract":row["actualOriginalSourceContractAssessments"],"actualOriginalOwnerOrSourceStateTransitionContract":row["actualOriginalStateTransitionContractAssessments"]}]}));
  }
  if contradicted==0{continue;}
  let report=json!({"actualReferenceDirectedCausalFit":true,"cases":cases,"actualOriginalObjectStateResultPreservationConstraint":true});
  let mut child=match b.investigation_slice(4){Ok(v)=>v,Err(_)=>continue};
  let plans=super::super::repository_objective_repair::reference_directed_causal_plans(&method.program,&report,&q["grant"],memory,&mut child,c);
  b.settle_investigation(&child)?;
  let plans=match plans{Ok(v)=>v,Err(e)if e.starts_with("E_CANCELLED")=>return Err(e),Err(_)=>continue};
  for plan in plans{
   halt(b,c)?;
   let native=super::super::repository_objective_repair::materialize(&method.program,&json!(plan))?;
   let source=match super::super::repository_objective_repair::materialize_verified_transfer(&protocol.snapshot,&method.entry,&method.linked,&native,memory,c){Ok(v)=>v,Err(e)if e.starts_with("E_CANCELLED")=>return Err(e),Err(_)=>continue};
   let proposal=&source["sourceProposal"];
   if proposal["sourcePath"]!=module.path{continue;}
   let patch=&proposal["patch"];
   let Some(start)=patch["startByte"].as_u64().map(|n|n as usize)else{continue;};
   let Some(end)=patch["endByte"].as_u64().map(|n|n as usize)else{continue;};
   let Some(after)=patch["after"].as_str()else{continue;};
   let Some(maps)=protocol.maps.get(&(class.reference.module,original.synthetic.clone()))else{continue;};
   let mut matching=maps.iter().filter(|row|{
    let range=&row["actualSyntheticExpressionSpan"];
    range[0].as_u64().is_some_and(|a|a as usize<=start)&&range[1].as_u64().is_some_and(|z|z as usize>=end)
   }).collect::<Vec<_>>();
   matching.sort_by_key(|row|row["actualSyntheticExpressionSpan"][1].as_u64().unwrap_or(0)-row["actualSyntheticExpressionSpan"][0].as_u64().unwrap_or(0));
   let Some(row)=matching.first()else{continue;};
   let base=row["actualSyntheticExpressionSpan"][0].as_u64().unwrap()as usize;
   let Some(lowered)=row["actualLoweredExpression"].as_str()else{continue;};
   let Some(exact_original)=row["actualOriginalExpression"].as_str()else{continue;};
   if reverse_expression(class,original,lowered).as_deref()!=Some(exact_original){continue;}
   if lowered.get(start-base..end-base)!=patch["before"].as_str(){continue;}
   let mut replacement=lowered.to_owned();replacement.replace_range(start-base..end-base,after);
   let Some(reverse)=reverse_expression(class,original,&replacement)else{continue;};
   let a=row["actualOriginalExpressionSpan"][0].as_u64().unwrap_or(0)as usize;let z=row["actualOriginalExpressionSpan"][1].as_u64().unwrap_or(0)as usize;
   if module.source.get(a..z)!=Some(exact_original){continue;}
   repairs.push(SourceEdit{path:module.path.clone(),start:a,end:z,before:exact_original.into(),after:reverse,reason:json!({"kind":"actual-original-object-method-causal-source-invention","actualOriginalClass":class.reference.name,"actualOriginalMethod":symbol,"actualOriginalContractContradictions":contradicted,"actualOriginalSourceCausalMechanismEdits":plan,"actualIsolatedFunctionalSourceCandidate":source["actualRelinkedProgramDigest"],"actualExactOriginalReceiverExpressionReconstruction":true})});
  }
 }
 Ok(repairs)
}
fn original_operation_input(class:&Class,method:&LinkedMethod,symbol:&str,state:&Value,args:&Value)->Option<Value>{
 if symbol!="__init__"{return method_input(class,state,args);}
 let mut fields=args.as_object()?.clone();let prefix=format!("__asterion_owned_{}_virtual_source_seed",class.reference.name);
 if let Some(seed)=method.linked["originalEntryBinding"]["parameters"].as_array().into_iter().flatten().filter_map(Value::as_str).find(|n|n.starts_with(&prefix)){fields.insert(seed.to_owned(),Value::Null);}
 Some(Value::Object(fields))
}
fn validate_repair(q:&Value,objective:&str,original:&Value,class:&Class,class_path:&str,prior_linked:&BTreeMap<String,LinkedMethod>,observation:&Study,transaction:&joint_repair::Transaction,memory:u64,b:&mut Budget,c:&AtomicBool)->R<Option<Value>>{
 let revised=joint_repair::apply(original,transaction)?;let modules=read_modules(&revised,memory,b,c)?;let classes=inventory(&modules,b,c)?;
 let Some(index)=modules.iter().position(|m|m.path==class_path)else{return Ok(None);};
 let Some(new_class)=classes.get(&(index,class.reference.name.clone()))else{return Ok(None);};
 let protocol=lower_repository(&revised,&modules,&classes,memory,b,c)?;let (linked,_)=link_methods(&protocol,&modules,new_class,objective,memory/4,b,c)?;
 let mut observations=vec![];let mut improvements=0usize;let mut regressions=0usize;
 for row in &observation.transitions{
  halt(b,c)?;
  let Some(method)=row["actualOriginalMethod"].as_str().and_then(|n|linked.get(n))else{if row["actualOriginalNativeSourceStateOperationSucceeded"]==true{regressions+=1;}continue;};
  let Some(input)=original_operation_input(new_class,method,&method.original,&row["actualOriginalPreState"],&row["actualMethodArguments"])else{continue;};
  let before=row["actualOriginalNativeSourceStateOperationSucceeded"]==true;
  match b.run(&method.program,&input,c){
   Ok(actual)if actual["output"]["state"].is_object()&&actual["output"]["exception"].is_null()=>{
    let expectation=super::super::repository_probe_objective::assess(&method.source_contracts,&json!({"state":"observed-completion","input":contract_input(&row["actualOriginalPreState"],&row["actualMethodArguments"]),"output":actual["output"]["result"]}));
    let prior_contradictions=row["actualOriginalSourceContractAssessments"].as_array().into_iter().flatten().filter(|r|r["matched"]==false).collect::<Vec<_>>();
    let repaired_contract=!prior_contradictions.is_empty()&&prior_contradictions.iter().all(|old|expectation.iter().any(|r|r["contractId"]==old["contractId"]&&r["matched"]==true));
    let state_assessments=state_contracts::assess_with_result(&method.state_contracts,&row["actualOriginalPreState"],&row["actualMethodArguments"],&actual["output"]["state"],&actual["output"]["result"]);
    let(state_preserved,state_repaired)=state_contracts::compare_candidate(row["actualOriginalStateTransitionContractAssessments"].as_array().map(Vec::as_slice).unwrap_or(&[]),&state_assessments,&row["actualOriginalPostState"],&actual["output"]["state"]);
    let derived_return_repaired=state_contracts::return_repaired(row["actualOriginalStateTransitionContractAssessments"].as_array().map(Vec::as_slice).unwrap_or(&[]),&state_assessments);
    let prior_contract_regression=row["actualOriginalSourceContractAssessments"].as_array().into_iter().flatten().filter(|r|r["matched"]==true).any(|old|!expectation.iter().any(|r|r["contractId"]==old["contractId"]&&r["matched"]==true));
    let preserved=!prior_contract_regression&&(!before||state_preserved&&(actual["output"]["result"]==row["actualOriginalMethodResult"]||repaired_contract||derived_return_repaired));
    if !preserved{regressions+=1;}
    if preserved&&(!before&&!expectation.iter().any(|r|r["matched"]==false)&&!state_assessments.iter().any(|r|r["matched"]==false)||before&&state_preserved&&(repaired_contract||state_repaired)){improvements+=1;}
    observations.push(json!({"actualOriginalMethod":method.original,"actualOriginalPreState":row["actualOriginalPreState"],"actualSourceArguments":row["actualMethodArguments"],"actualPriorSourceExecutionSucceeded":before,"actualReopenedOriginalCandidateSourceOutput":actual["output"],"actualCandidateSourceReceipt":actual["receipt"],"actualKnownOriginalSourceBehaviorPreserved":preserved,"actualCandidateSourceContractAssessments":expectation,"actualCandidateStateTransitionContractAssessments":state_assessments}));
   },
   Ok(actual)if actual["output"]["state"].is_object()&&!actual["output"]["exception"].is_null()=>{
    let detail=format!("PYTHON_DECLARED_RAISE:{}",actual["output"]["exception"]);
    let expectation=super::super::repository_probe_objective::assess(&method.source_contracts,&json!({"state":"observed-noncompletion","input":contract_input(&row["actualOriginalPreState"],&row["actualMethodArguments"]),"blocker":{"detail":detail}}));
    let prior=row["actualOriginalSourceContractAssessments"].as_array().map(Vec::as_slice).unwrap_or(&[]);
    let repaired=prior.iter().any(|r|r["matched"]==false)&&prior.iter().filter(|r|r["matched"]==false).all(|old|expectation.iter().any(|r|r["contractId"]==old["contractId"]&&r["matched"]==true));
    let regression=prior.iter().filter(|r|r["matched"]==true).any(|old|!expectation.iter().any(|r|r["contractId"]==old["contractId"]&&r["matched"]==true));
    let exact=!before&&row["actualOriginalSourceException"]==actual["output"]["exception"]&&row["actualOriginalPostStateAtExceptionalUnwind"]==actual["output"]["state"];
    let unchanged_unwind=actual["output"]["state"]==row["actualOriginalPreState"]||!before&&actual["output"]["state"]==row["actualOriginalPostStateAtExceptionalUnwind"];let preserved=!regression&&(exact||repaired&&unchanged_unwind);
    if !preserved{regressions+=1;}else if repaired{improvements+=1;}
    observations.push(json!({"actualOriginalMethod":method.original,"actualOriginalPreState":row["actualOriginalPreState"],"actualSourceArguments":row["actualMethodArguments"],"actualPriorSourceExecutionSucceeded":before,"actualReopenedOriginalCandidateSourceOutput":actual["output"],"actualCandidateSourceReceipt":actual["receipt"],"actualKnownOriginalSourceBehaviorPreserved":preserved,"actualCandidateSourceContractAssessments":expectation,"actualCandidateStateTransitionContractAssessments":[]}));
   },
   Err(e)if e.starts_with("E_CANCELLED")||e.starts_with("E_RESOURCE")=>return Err(e),
   Err(e)=>{if before||row["actualOriginalSourceException"].is_object()||row["actualOriginalNativeSourceFailure"].as_str()!=Some(e.as_str()){regressions+=1;}},
   _=>{if before{regressions+=1;}}
  }
 }
 if improvements==0||regressions!=0{return Ok(None);}
 // The fitted original observations do not constitute independent evidence.
 // Reopen the candidate constructor, explore a distinct prospective
 // argument partition and fresh reachable state trajectory, and compare
 // the original operation at exactly those newly reached concrete inputs.
 let mut fresh_rows=vec![];let mut fresh_improvements=0usize;let mut fresh_regressions=0usize;let mut fresh_contracts=0usize;
 let mut prospective=q.clone();let requested=q["grant"]["maxOwnedObjectProtocolTransitions"].as_u64().unwrap_or(128);prospective["grant"]["maxOwnedObjectProtocolTransitions"]=json!(requested.div_ceil(2));
 // Fresh observation and differential comparison share the existing grant.
 // Do not let trajectory expansion consume every unit of comparison work.
 let mut fresh_budget=b.investigation_slice(2)?;
 let fresh_result=(||->R<Study>{let initial=run_constructor(new_class,&linked,&protocol,&modules,&classes,q["grant"]["maxOwnedObjectConstructorInputs"].as_u64().unwrap_or(8),memory/2,&mut fresh_budget,c,&mut BTreeSet::new(),true)?;study(&prospective,objective,new_class,&linked,initial,memory/2,&mut fresh_budget,c,true)})();
 b.settle_investigation(&fresh_budget)?;let fresh=fresh_result?;
 let fit_keys=observation.transitions.iter().map(|r|json!([r["actualOriginalMethod"],r["actualOriginalPreState"],r["actualMethodArguments"]]).to_string()).collect::<BTreeSet<_>>();
 for row in fresh.transitions{
  let key=json!([row["actualOriginalMethod"],row["actualOriginalPreState"],row["actualMethodArguments"]]).to_string();if fit_keys.contains(&key){continue;}
  halt(b,c)?;
  let Some(method_name)=row["actualOriginalMethod"].as_str()else{continue;};let Some(previous)=prior_linked.get(method_name)else{continue;};let Some(input)=original_operation_input(class,previous,method_name,&row["actualOriginalPreState"],&row["actualMethodArguments"])else{continue;};
  let candidate_succeeded=row["actualOriginalNativeSourceStateOperationSucceeded"]==true;
  let new_state_assessments=row["actualOriginalStateTransitionContractAssessments"].as_array().map(Vec::as_slice).unwrap_or(&[]);
  let new_return_assessments=row["actualOriginalSourceContractAssessments"].as_array().map(Vec::as_slice).unwrap_or(&[]);
  fresh_contracts+=new_state_assessments.iter().filter(|r|r["active"]==true&&r["matched"].is_boolean()).count();
  match b.run(&previous.program,&input,c){
   Ok(prior)if prior["output"]["state"].is_object()&&prior["output"]["exception"].is_null()=>{
    if !candidate_succeeded{
     let old=super::super::repository_probe_objective::assess(&previous.source_contracts,&json!({"state":"observed-completion","input":contract_input(&row["actualOriginalPreState"],&row["actualMethodArguments"]),"output":prior["output"]["result"]}));
     let repaired=old.iter().any(|r|r["matched"]==false)&&old.iter().filter(|r|r["matched"]==false).all(|a|new_return_assessments.iter().any(|z|z["contractId"]==a["contractId"]&&z["matched"]==true));let regression=old.iter().filter(|r|r["matched"]==true).any(|a|!new_return_assessments.iter().any(|z|z["contractId"]==a["contractId"]&&z["matched"]==true));
     if repaired&&!regression&&row["actualOriginalPostStateAtExceptionalUnwind"]==row["actualOriginalPreState"]{fresh_improvements+=1;fresh_rows.push(json!({"actualFreshSourceTrajectory":row,"actualOriginalNativeSourceBehaviorAtFreshCandidateState":prior["output"],"actualIndependentlyGeneratedExceptionRelationRepaired":true,"actualOriginalStateAndReturnBehaviorPreserved":true}));}else{fresh_regressions+=1;}continue;
    }
    let old_state_assessments=state_contracts::assess_with_result(&previous.state_contracts,&row["actualOriginalPreState"],&row["actualMethodArguments"],&prior["output"]["state"],&prior["output"]["result"]);
    let old_returns=super::super::repository_probe_objective::assess(&previous.source_contracts,&json!({"state":"observed-completion","input":contract_input(&row["actualOriginalPreState"],&row["actualMethodArguments"]),"output":prior["output"]["result"]}));
    let(preserved,state_fixed)=state_contracts::compare_candidate(&old_state_assessments,new_state_assessments,&prior["output"]["state"],&row["actualOriginalPostState"]);
    let return_fixed=(old_returns.iter().any(|r|r["matched"]==false)&&old_returns.iter().filter(|r|r["matched"]==false).all(|old|new_return_assessments.iter().any(|r|r["contractId"]==old["contractId"]&&r["matched"]==true)))||state_contracts::return_repaired(&old_state_assessments,new_state_assessments);
    let return_regression=old_returns.iter().filter(|r|r["matched"]==true).any(|old|!new_return_assessments.iter().any(|r|r["contractId"]==old["contractId"]&&r["matched"]==true));
    if !preserved||return_regression||prior["output"]["result"]!=row["actualOriginalMethodResult"]&&!return_fixed{fresh_regressions+=1;}
    if state_fixed||return_fixed{fresh_improvements+=1;}
    fresh_rows.push(json!({"actualFreshSourceTrajectory":row,"actualOriginalNativeSourceBehaviorAtFreshCandidateState":prior["output"],"actualOriginalNativeSourceExecutionReceipt":prior["receipt"],"actualIndependentlyGeneratedStateRelationRepaired":state_fixed,"actualIndependentlyGeneratedReturnRelationRepaired":return_fixed,"actualOriginalStateAndReturnBehaviorPreserved":preserved&&!return_regression}));
   },
   Err(e)if e.starts_with("E_CANCELLED")||e.starts_with("E_RESOURCE")=>return Err(e),
   Err(e)=>if candidate_succeeded{if new_state_assessments.iter().any(|r|r["matched"]==false)||new_return_assessments.iter().any(|r|r["matched"]==false){fresh_regressions+=1;}else{fresh_improvements+=1;}fresh_rows.push(json!({"actualFreshSourceTrajectory":row,"actualOriginalNativeSourceFailureAtFreshCandidateState":e}));},
   Ok(prior)if !prior["output"]["exception"].is_null()=>{
    let detail=format!("PYTHON_DECLARED_RAISE:{}",prior["output"]["exception"]);
    let old_returns=super::super::repository_probe_objective::assess(&previous.source_contracts,&json!({"state":"observed-noncompletion","input":contract_input(&row["actualOriginalPreState"],&row["actualMethodArguments"]),"blocker":{"detail":detail}}));
    let regression=old_returns.iter().filter(|r|r["matched"]==true).any(|old|!new_return_assessments.iter().any(|r|r["contractId"]==old["contractId"]&&r["matched"]==true));
    let repaired=old_returns.iter().any(|r|r["matched"]==false)&&old_returns.iter().filter(|r|r["matched"]==false).all(|old|new_return_assessments.iter().any(|r|r["contractId"]==old["contractId"]&&r["matched"]==true));
    let exact=!candidate_succeeded&&prior["output"]["exception"]==row["actualOriginalSourceException"]&&prior["output"]["state"]==row["actualOriginalPostStateAtExceptionalUnwind"];
    if regression||candidate_succeeded&&(new_state_assessments.iter().any(|r|r["matched"]==false)||new_return_assessments.iter().any(|r|r["matched"]==false))||!candidate_succeeded&&!exact&&!repaired{fresh_regressions+=1;}else if repaired||candidate_succeeded{fresh_improvements+=1;}
    fresh_rows.push(json!({"actualFreshSourceTrajectory":row,"actualOriginalNativeSourceFailureAtFreshCandidateState":prior["output"]["exception"],"actualOriginalStateAtExceptionalUnwind":prior["output"]["state"],"actualOriginalSourceExceptionReceipt":prior["receipt"],"actualOriginalExceptionContractPreserved":!regression&&(exact||repaired)}));
   },
   _=>{}
  }
 }
 let fresh_persistence_reopens=fresh.initial.iter().filter(|r|r.get("actualReopenedFromPersistentNamespace").is_some()).cloned().collect::<Vec<_>>();
 let resource_repair=transaction.reason["actualOriginalResourceCodecMismatchObserved"]==true;
 if fresh_regressions>0||resource_repair&&(fresh_improvements==0||!fresh_persistence_reopens.iter().any(|r|r["actualReopenedFromPersistentNamespace"]==true)){return Ok(None);}
 let coverage=joint_repair::coverage(observation,&observations,&fresh_rows,transaction);
 let mut paths=BTreeSet::new();for edit in &transaction.edits{paths.insert(edit.path.clone());}
 let mut source_edits=vec![];for path in paths{
  let old=original["files"].as_array().unwrap().iter().find(|r|r["path"]==path).ok_or("E_INTEGRITY: original joint repair source preimage absent")?;
  let new=revised["files"].as_array().unwrap().iter().find(|r|r["path"]==path).ok_or("E_INTEGRITY: actual joint repair source output absent")?;
  let before=old["source"].as_str().ok_or("Original joint repair source preimage bytes")?;let after=new["source"].as_str().ok_or("Actual joint repair source output bytes")?;
  let patches=transaction.edits.iter().filter(|e|e.path==path).map(|e|json!({"startByte":e.start,"endByte":e.end,"before":e.before,"after":e.after,"actualIndependentSourceReason":e.reason})).collect::<Vec<_>>();
  let start=transaction.edits.iter().filter(|e|e.path==path).map(|e|e.start).min().ok_or("E_INTEGRITY: original joint source patch start missing")?;
  let end=transaction.edits.iter().filter(|e|e.path==path).map(|e|e.end).max().ok_or("E_INTEGRITY: original joint source patch end missing")?;
  let original_span=before.get(start..end).ok_or("E_INTEGRITY: original joint source aggregate patch preimage")?;
  let delta=transaction.edits.iter().filter(|e|e.path==path).try_fold(0isize,|d,e|{let a=isize::try_from(e.after.len()).ok()?;let z=isize::try_from(e.before.len()).ok()?;d.checked_add(a.checked_sub(z)?) }).ok_or("E_RESOURCE: original joint source patch length")?;
  let next_end=end.checked_add_signed(delta).ok_or("E_INTEGRITY: original joint aggregate patch length changed")?;
  let changed_span=after.get(start..next_end).ok_or("E_INTEGRITY: actual joint aggregate patch result")?;
  source_edits.push(json!({"path":path,"beforeSha256":sha(before),"afterSha256":sha(after),"replacementSource":after,"patches":patches,"patch":{"startByte":start,"endByte":end,"before":original_span,"after":changed_span}}));
 }
 let mut proposal=json!({"sourceEdits":source_edits,"candidateSnapshot":revised,"actualExactOriginalSourceRepair":true,"actualAtomicMultiSiteSourceTransaction":transaction.edits.len()>1,"actualRepairedOwnedObjectSourceReopened":true,"actualActivationAuthorized":false});
 if let [file]=source_edits.as_slice(){for key in ["path","beforeSha256","afterSha256","replacementSource"]{proposal[key]=file[key].clone();}proposal["patch"]=file["patch"].clone();}
 Ok(Some(json!({"actualNativeObjectProtocolSourceRepair":transaction.reason,"actualSourceRepairCandidateDigest":digest("control.original-object-protocol-source-repair",&proposal)?,"actualSourceTransaction":proposal,"actualOriginalSourceBehaviorImprovementObservations":observations,"actualPreviouslyRejectedSourceTransitionsReopened":improvements,"actualPreviouslySuccessfulSourceTransitionRegressions":regressions,"actualFreshProspectiveSourceTrajectoryObservations":fresh_rows,"actualFreshOriginalNamespaceReopenObservations":fresh_persistence_reopens,"actualFreshProspectiveStateContractAssessments":fresh_contracts,"actualFreshProspectiveSourceImprovements":fresh_improvements,"actualFreshProspectiveSourceRegressions":fresh_regressions,"actualFreshProspectiveSourceTrajectoryIndependentFromFitInputs":!fresh_rows.is_empty(),"actualFreshIndependentObjectStateTransitionCompetenceWitnessed":fresh_contracts>0&&!fresh_rows.is_empty(),"actualOriginalSourceRepairCompletenessLedger":coverage,"actualAllObservedIndependentSourceContradictionsResolved":coverage["actualAllObservedIndependentSourceContradictionsResolved"],"actualOwnerIntentIndependentlyEstablished":false,"actualHostCompilationEstablished":false,"actualExistingAuthoredTestsOpened":false})))
}

fn repair_observed_signature(candidate:&Value)->R<String>{
 let mut fit=candidate["actualOriginalSourceBehaviorImprovementObservations"].as_array().into_iter().flatten().map(|r|json!([r["actualOriginalMethod"],r["actualOriginalPreState"],r["actualSourceArguments"],r["actualReopenedOriginalCandidateSourceOutput"],r["actualKnownOriginalSourceBehaviorPreserved"]]).to_string()).collect::<Vec<_>>();fit.sort();
 let mut fresh=candidate["actualFreshProspectiveSourceTrajectoryObservations"].as_array().into_iter().flatten().map(|r|{let row=&r["actualFreshSourceTrajectory"];json!([row["actualOriginalMethod"],row["actualOriginalPreState"],row["actualMethodArguments"],row["actualOriginalPostState"],row["actualOriginalMethodResult"],row["actualOriginalNativeSourceStateOperationSucceeded"]]).to_string()}).collect::<Vec<_>>();fresh.sort();
 digest("control.original.object.repair.observed-behavior",&json!({"fit":fit,"fresh":fresh}))
}
fn select_repair(repairs:&[Value])->R<Option<Value>>{
 let complete=repairs.iter().filter(|r|r["actualAllObservedIndependentSourceContradictionsResolved"]==true).collect::<Vec<_>>();
 if complete.len()==1{return Ok(complete.first().map(|r|(*r).clone()));}if complete.is_empty(){return Ok(None);}
 let signatures=complete.iter().map(|r|repair_observed_signature(r)).collect::<R<BTreeSet<_>>>()?;if signatures.len()!=1{return Ok(None);}
 let mut ranked=complete;ranked.sort_by_key(|r|{
  let cost=r["actualSourceTransaction"]["sourceEdits"].as_array().into_iter().flatten().flat_map(|f|f["patches"].as_array().into_iter().flatten()).map(|p|edit_distance(p["before"].as_str().unwrap_or(""),p["after"].as_str().unwrap_or(""))).sum::<usize>();
  (cost,r["actualSourceTransaction"]["sourceEdits"].as_array().map(Vec::len).unwrap_or(0))
 });
 let mut candidate=(*ranked[0]).clone();candidate["actualObservationallyEquivalentSourceRepairAlternatives"]=json!(ranked.len());candidate["actualExactSourceMinimalChangePreferenceAmongObservedEquivalentAlternatives"]=json!(true);candidate["actualGeneralSemanticEquivalenceProven"]=json!(false);Ok(Some(candidate))
}
pub(super) fn investigate(q:&Value,objective:&str,discovery:&Value,c:&AtomicBool)->R<Option<Value>>{
 let snapshot=&q["snapshot"];let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(128<<20);
 let mut b=Budget::new(q)?;
 let modules=read_modules(snapshot,memory,&mut b,c)?;if modules.is_empty(){return Ok(None);}
 let classes=inventory(&modules,&mut b,c)?;if classes.is_empty(){return Ok(None);}
 let wanted=words(objective);
 let mut targets=classes.values().map(|class|{
  let class_score=words(&class.reference.name).intersection(&wanted).count();
  let method_score=class.methods.values().map(|m|words(&m.symbol).intersection(&wanted).count()+words(m.docstring.as_deref().unwrap_or("")).intersection(&wanted).count()).max().unwrap_or(0);
  let member_score=class.members.keys().map(|n|words(n).intersection(&wanted).count()).max().unwrap_or(0);
  (class_score*100+method_score*20+member_score*10,class)
 }).collect::<Vec<_>>();
 targets.sort_by_key(|r|(std::cmp::Reverse(r.0),r.1.reference.module,r.1.reference.name.clone()));
 let strongest=targets.first().map_or(0,|t|t.0);let mut reports=vec![];let mut candidates=vec![];
 // A source-proven context/file protocol is not an alias-only investigation:
 // the latter may return a partial structural report without executing any
 // original persistent operation. Give the relevant resource route its
 // actual execution grant rather than spending it on an inapplicable path.
 let resource_target=targets.iter().filter(|(score,_)|strongest==0||*score==strongest).any(|(_,class)|repository_owned_resources::has_file_protocol(&modules,class));
 if let Some(shared)=repository_shared_object_identity::investigate(q,objective,discovery,&modules,&classes,memory,&mut b,c)?{
  let executed=shared["actualOriginalNativeInterleavedInstanceTransitions"].as_array().is_some_and(|a|!a.is_empty())||shared["actualOriginalNativeRootOrchestrations"].as_array().is_some_and(|a|!a.is_empty());
  if executed||!resource_target||repository_source_inheritance::hierarchy(&modules,&classes).values().any(|order|order.len()>1)||shared.get("actualNativeObjectSourceRepairCandidate").is_some(){return Ok(Some(shared));}
 }
 let protocol=lower_repository(snapshot,&modules,&classes,memory,&mut b,c)?;
 for(score,class)in targets{
  if strongest>0&&score<strongest{continue;}
  let (linked,blockers)=link_methods(&protocol,&modules,class,objective,memory/4,&mut b,c)?;
  // Reserve source invention and candidate re-opening work before broad
  // trajectory exploration. The child grant is settled on actual native
  // work; no new execution allowance or arbitrary capability ceiling.
  let mut exploration=if q["diagnoseOnly"]==true{b.investigation_slice(1)?}else{b.investigation_slice(3)?};
  let observation_result=(||->R<Study>{let initial=run_constructor(class,&linked,&protocol,&modules,&classes,q["grant"]["maxOwnedObjectConstructorInputs"].as_u64().unwrap_or(8),memory/2,&mut exploration,c,&mut BTreeSet::new(),false)?;study(q,objective,class,&linked,initial,memory/2,&mut exploration,c,false)})();
  b.settle_investigation(&exploration)?;
  let observation=match observation_result{Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")=>{reports.push(json!({"actualOriginalSourceObjectClass":class.reference.name,"actualOriginalSourcePath":modules[class.reference.module].path,"actualNativeOriginalObjectExplorationResourceBoundary":e,"actualOriginalObjectSourceLinkageBlockers":blockers}));continue;},Err(e)=>return Err(e)};
  let member_evidence=class.members.iter().map(|(name,role)|json!({"originalMember":name,"actualOriginalMemberTypeHypothesis":role.shape,"actualOriginalConstructorWrite":role.constructor,"actualOriginalMethodReaders":role.reads,"actualOriginalMethodWriters":role.writes,"actualOriginalImportedOwnedObjectRole":role.nested.as_ref().map(|r|json!({"originalSourcePath":modules[r.module].path,"originalClass":r.name}))})).collect::<Vec<_>>();
  let mut report=json!({"actualOriginalSourceObjectClass":class.reference.name,"actualOriginalSourcePath":modules[class.reference.module].path,"actualOriginalClassDocstring":doc(&class.definition),"actualOriginalMemberStateRoles":member_evidence,"actualOriginalExecutableMethodBoundaries":linked.values().map(|m|json!({"actualOriginalMethod":m.original,"actualOriginalSourcePropertyGetter":class.methods.get(&m.original).is_some_and(|r|r.property),"actualOriginalStateInputRole":class.state_name,"actualSyntheticSourceEntry":m.entry,"actualOriginalMethodArgumentShape":m.argument_shape,"actualOriginalNativeMethodProgramDigest":m.linked["programDigest"],"actualActualOriginalSourceMethodContracts":m.source_contracts,"actualOriginalIndependentStateTransitionContracts":m.state_contracts})).collect::<Vec<_>>(),"actualOriginalSourceStateProjection":object_state_shape(class),"actualOriginalNativeInitialObjectStates":observation.initial,"actualOriginalNativeObjectStateTransitions":observation.transitions,"actualPendingSourceObjectStateFrontier":observation.pending,"actualOriginalObjectSourceLinkageBlockers":blockers,"actualSourceStatefulIdentityAliasingIndependentlyEstablished":false,"actualHostCompilationEstablished":false});
  if q["diagnoseOnly"]!=true{
   let mut edits=member_repairs(class,&modules[class.reference.module],&observation);
   edits.extend(repository_object_state_reify::candidates(class,&modules[class.reference.module],&linked,&observation));
   edits.extend(repository_owned_resources::persistence_candidates(class,&modules[class.reference.module],&linked,&observation));
   let direct_count=edits.len();let mut total=edits.len();let mut all_edits=edits.clone();
   let mut repairs=vec![];let mut seen_edits=BTreeSet::new();
   for phase in 0..2{
    if phase==1{
     if select_repair(&repairs)?.is_some(){report["actualSourceCausalSearchDeferredAfterCompleteDirectReopenedSourceCandidate"]=json!(true);break;}
     let causal=match causal_method_repairs(q,class,&modules[class.reference.module],&protocol,&linked,&observation,memory/4,&mut b,c){Ok(v)=>v,Err(e)if e.starts_with("E_CANCELLED")=>return Err(e),Err(e)=>{report["actualSourceMethodCausalConstructionUnresolved"]=json!(e);vec![]}};total+=causal.len();all_edits.extend(causal);
    }
    let mut composition_budget=match b.investigation_slice(4){Ok(v)=>v,Err(e)=>{report["actualOriginalJointRepairCompositionResourceBoundary"]=json!(e);break;}};
    let composed=joint_repair::candidates(&all_edits,&observation,&mut composition_budget,c);b.settle_investigation(&composition_budget)?;
    let hypotheses=match composed{Ok(v)=>v,Err(e)if e.starts_with("E_CANCELLED")=>return Err(e),Err(e)=>{report["actualOriginalJointRepairCompositionUnresolved"]=json!(e);vec![]}};
    let hypothesis_count=hypotheses.len();for (ordinal,transaction) in hypotheses.into_iter().enumerate(){
     let pin=json!(transaction.edits.iter().map(|e|json!([e.path,e.start,e.end,e.after])).collect::<Vec<_>>()).to_string();if !seen_edits.insert(pin){continue;}
     let divisor=if ordinal+1<hypothesis_count{2}else{1};let mut candidate_budget=match b.investigation_slice(divisor){Ok(v)=>v,Err(e)=>{report["actualSourceRepairCandidateEvaluationResourceBoundary"]=json!(e);break;}};
     let evaluation=validate_repair(q,objective,snapshot,class,&modules[class.reference.module].path,&linked,&observation,&transaction,memory/2,&mut candidate_budget,c);b.settle_investigation(&candidate_budget)?;
     let candidate=match evaluation{Ok(v)=>v,Err(e)if e.starts_with("E_CANCELLED")=>return Err(e),Err(e)if e.starts_with("E_RESOURCE")=>{report["actualSourceRepairCandidateEvaluationResourceBoundary"]=json!(e);continue;},Err(_)=>None};if let Some(v)=candidate{repairs.push(v);}
    }
   }
   report["actualOriginalObjectMemberRepairHypothesisCount"]=json!(total);report["actualDirectOriginalSourceStateReificationHypotheses"]=json!(direct_count);
   report["actualNativeObjectSourceRepairCandidates"]=json!(repairs);
   if let Some(candidate)=select_repair(&repairs)?{candidates.push(candidate);}
  }
  reports.push(report);
 }
 if reports.is_empty(){return Ok(None);}
 let mut result=json!({"schema":"asterion.control.repository-original-owned-object-protocol/1","state":"native-original-owned-object-state-investigated","originalObjective":objective,"entryDiscovery":discovery,"actualOriginalObjectClassInventories":reports,"actualOriginalResourceProtocolSelectedOverAliasOnlyRoute":resource_target,"actualOriginalResourceExecutionIsolation":"explicit value namespace; no host filesystem effects","actualOriginalOwnedObjectSourceLoweringBlockers":protocol.blockers,"actualExistingAuthoredTestLabelsOpened":false,"actualOriginalRepositoryModified":false,"actualSourceMethodProgramsDerivedFromExactOriginalSource":true,"actualOwnerIntentIndependentlyEstablished":false,"actualHostCompilationEstablished":false,"publicationAuthorized":false,"externalEffectsAuthorized":false,"receipt":b.receipt()});
 if candidates.len()==1{result["state"]="native-frozen-original-owned-object-source-repair-candidate".into();result["actualNativeObjectSourceRepairCandidate"]=candidates.remove(0);}
 Ok(Some(result))
}
