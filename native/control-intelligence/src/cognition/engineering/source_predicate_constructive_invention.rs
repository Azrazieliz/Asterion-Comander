//! Construct missing executable software from the actual semantics of an
//! original Boolean source postcondition, rather than learning its output
//! samples, looking up a known application family, or enumerating guesses.
//! Symbolic projection eliminates the output unknowns exposed by the linked
//! source. Equations across arbitrary nested output fields, conditional
//! control flow and acquired source computations become a dependency DAG.
//! The original independently executed predicate remains the authority.
use super::*;
#[path="source_predicate_affine_invention.rs"] mod affine_invention;
#[path="source_predicate_dynamic_matrix_invention.rs"] mod dynamic_matrix_invention;
#[path="source_predicate_collection_invention.rs"] mod collection_invention;
#[path="source_predicate_conditional_invention.rs"] mod conditional_invention;
#[path="source_predicate_recursive_inversion.rs"] mod recursive_inversion;
pub(super) fn isolate_unit_integer_equation(eq:&Value,path:&str)->Option<Value>{affine_invention::isolate_unit(eq,path)}

type R<T>=Result<T,String>;
fn cn(value:Value)->Value{json!({"op":"const","value":value})}
fn reference(path:&str)->Value{json!({"op":"input","path":path})}
fn variable(name:&str)->Value{json!({"op":"var","name":name})}
fn get(value:Value,path:&str)->Value{
 if path.is_empty(){value}else{json!({"op":"get","value":value,"path":path})}
}
fn split_path(path:&str)->Option<Vec<String>>{
 if path.is_empty(){return Some(vec![]);}
 Some(path.strip_prefix('/')?.split('/').map(|s|s.replace("~1","/").replace("~0","~")).collect())
}
fn pointer_parts(parts:&[String])->String{parts.iter().map(|s|format!("/{}",esc(s))).collect::<Vec<_>>().join("")}
fn output_path(value:&Value)->Option<String>{
 if value["op"]!="input"{return None;}
 let path=value["path"].as_str()?;
 if path=="/output"||path.starts_with("/output/"){Some(path.to_owned())}else{None}
}
fn source_dependent(value:&Value,all_inputs:bool)->bool{
 if value["op"]=="const"{return false;}
 if value["op"]=="input"{return all_inputs||value["path"].as_str().is_none_or(|p|p.is_empty()||p=="/output"||p.starts_with("/output/"));}
 match value{Value::Object(o)=>o.values().any(|v|source_dependent(v,all_inputs)),Value::Array(a)=>a.iter().any(|v|source_dependent(v,all_inputs)),_=>false}
}
/// Pure source projection over ordinary nested records and source values.
/// Unlike string rewriting this never interprets a literal as an AST node.
fn project(mut base:Value,path:&str)->R<Value>{
 let parts=split_path(path).ok_or("E_SCOPE: original predicate projection path")?;
 for (i,key) in parts.iter().enumerate(){
  base=match base["op"].as_str(){
   Some("input")=>return Ok(reference(&format!("{}{}",base["path"].as_str().unwrap_or(""),pointer_parts(&parts[i..])))),
   Some("record")=>match base["fields"].get(key){Some(value)=>value.clone(),None=>return Err("E_TYPE: predicate projects absent source record role".into())},
   Some("array")=>match key.parse::<usize>().ok().filter(|i|i.to_string()==*key).and_then(|i|base["items"].get(i)){Some(value)=>value.clone(),None=>return Err("E_TYPE: predicate projects absent source array role".into())},
   Some("const")=>match base["value"].pointer(&pointer_parts(&parts[i..])){Some(v)=>return Ok(cn(v.clone())),None=>return Err("E_TYPE: predicate projects absent source literal role".into())},
   Some("get")if base.get("default").is_none()=>return Ok(get(base["value"].clone(),&format!("{}{}",base["path"].as_str().unwrap_or(""),pointer_parts(&parts[i..])))),
   _=>return Ok(get(base,&pointer_parts(&parts[i..])))
  };

 }
 Ok(base)
}

fn has_fixed_item(v:&Value)->bool{
 if v["op"]=="const"{return false;}
 if v["op"]=="var"&&v["name"]=="item"{return true;}
 match v{Value::Object(o)=>o.values().any(has_fixed_item),Value::Array(a)=>a.iter().any(has_fixed_item),_=>false}
}
struct Normalizer<'a>{functions:&'a serde_json::Map<String,Value>,active:BTreeSet<String>,serial:u64,all_inputs:bool,work:&'a mut Budget,cancel:&'a AtomicBool,recursive:Option<&'a mut recursive_inversion::Context>,recursive_input_shape:Option<&'a Value>,recursive_output_shape:Option<&'a Value>}
impl Normalizer<'_>{
 fn tick(&mut self,depth:usize)->R<()>{
  if self.cancel.load(Ordering::Acquire){return Err("E_CANCELLED: predicate constructive inversion".into());}
  if depth>256{return Err("E_RESOURCE: predicate expression nesting needs a deeper evaluation grant".into());}
  self.work.spend(1,1)
 }
 fn fresh(&mut self)->String{self.serial=self.serial.saturating_add(1);format!("predicate_constructive_local_{}",self.serial)}
 fn walk(&mut self,v:&Value,env:&BTreeMap<String,Value>,depth:usize)->R<Value>{
  self.tick(depth)?;
  let next=depth+1;
  match v["op"].as_str(){
   Some("const"|"input")=>return Ok(v.clone()),
   Some("var")=>return env.get(v["name"].as_str().unwrap_or("")).cloned().ok_or("E_SCOPE: predicate unresolved source variable".into()),
   Some("get")if v.get("default").is_none()=>return project(self.walk(&v["value"],env,next)?,v["path"].as_str().ok_or("E_TYPE: source predicate get path")?),
   Some("let")=>{
    let mut local=env.clone();
    for row in v["bindings"].as_array().ok_or("E_TYPE: original predicate let bindings")?{
     let name=row["name"].as_str().ok_or("E_TYPE: original predicate variable name")?;
     let value=self.walk(&row["value"],&local,next)?;
     self.work.memory(&value)?;local.insert(name.into(),value);
    }
    return self.walk(&v["body"],&local,next);
   },
   Some("if")if self.recursive.is_some()=>{
    let condition=self.walk(&v["condition"],env,next)?;
    self.recursive.as_deref_mut().unwrap().push_guard(condition.clone(),true);let yes=self.walk(&v["then"],env,next);self.recursive.as_deref_mut().unwrap().pop_guard();let yes=yes?;
    self.recursive.as_deref_mut().unwrap().push_guard(condition.clone(),false);let no=self.walk(&v["else"],env,next);self.recursive.as_deref_mut().unwrap().pop_guard();let no=no?;
    return Ok(json!({"op":"if","condition":condition,"then":yes,"else":no}));
   },
   Some("call")=>{
    let name=v["name"].as_str().ok_or("E_TYPE: predicate source call name")?;
    let args=v["args"].as_array().ok_or("E_TYPE: predicate source call args")?.iter().map(|a|self.walk(a,env,next)).collect::<R<Vec<_>>>()?;
    let call=json!({"op":"call","name":name,"args":args});
    // A wholly known executable sub-computation needs no inlining. Preserve
    // recursive algorithms and complex computational operators exactly.
    if !self.all_inputs&&!args.iter().any(|v|source_dependent(v,false)){return Ok(call);}
    if self.recursive.as_ref().is_some_and(|engine|engine.contains(name)){
     let input=self.recursive_input_shape.ok_or("E_INTEGRITY: original recursive source input role contract")?;let output=self.recursive_output_shape.ok_or("E_INTEGRITY: original recursive source output role contract")?;
     return self.recursive.as_deref_mut().unwrap().specialize(name,&args,input,output,self.functions,self.work,self.cancel);
    }
    if !self.active.insert(name.into()){return Err("E_SCOPE: recursive predicate inversion depends on unresolved output".into());}
    let result=(||->R<Value>{
     let function=self.functions.get(name).ok_or("E_SCOPE: original predicate source definition missing")?;
     let params=function["parameters"].as_array().ok_or("E_TYPE: original predicate source parameters")?;
     if params.len()!=args.len(){return Err("E_TYPE: original predicate source parameter arity".into());}
     let bindings=params.iter().zip(args.iter()).map(|(p,a)|Ok((p.as_str().ok_or("E_TYPE: source formal not a name")?.to_owned(),a.clone()))).collect::<R<BTreeMap<_,_>>>()?;
     let body=function["body"].clone();
     let result=self.walk(&body,&bindings,next)?;
     self.work.memory(&result)?;
     Ok(result)
    })();
    self.active.remove(name);
    return result;
   },
   Some("map"|"filter"|"fold"|"group"|"sort"|"unique"|"iterate")=>{
    // Fresh names prevent substituted source closures from being captured by
    // any nested loop binding. Non-body fields retain the enclosing scope.
    let op=v["op"].as_str().unwrap();
    let mut out=v.as_object().unwrap().clone();
    let mut body_env=env.clone();
    if op=="iterate"{
     let state=v["stateName"].as_str().unwrap_or("state");let index=v["indexName"].as_str().unwrap_or("iteration");
     let state_new=self.fresh();let index_new=self.fresh();
     if state==index{return Err("E_SCOPE: competing source iteration variable binding".into());}
     body_env.insert(state.into(),variable(&state_new));body_env.insert(index.into(),variable(&index_new));
     out.insert("stateName".into(),json!(state_new));out.insert("indexName".into(),json!(index_new));
    }else if matches!(op,"sort"|"unique"){
     // These operations have a fixed item binding in the native grammar.
     // A source variable named item is shadowed inside their key expression.
     body_env.insert("item".into(),variable("item"));
     if env.values().any(has_fixed_item){return Err("E_SCOPE: source fixed collection binding would capture an outer reference".into());}
    }else{
     let item=v["itemName"].as_str().unwrap_or("item");let index=v["indexName"].as_str().unwrap_or("index");
     if item==index{return Err("E_SCOPE: competing source collection variable binding".into());}
     let item_new=self.fresh();let index_new=self.fresh();
     body_env.insert(item.into(),variable(&item_new));body_env.insert(index.into(),variable(&index_new));
     out.insert("itemName".into(),json!(item_new));out.insert("indexName".into(),json!(index_new));
     if op=="fold"{
      let acc=v["accumulatorName"].as_str().unwrap_or("acc");
      if acc==item||acc==index{return Err("E_SCOPE: competing source accumulation variables".into());}
      let acc_new=self.fresh();body_env.insert(acc.into(),variable(&acc_new));out.insert("accumulatorName".into(),json!(acc_new));
     }
    }
    for (key,value) in v.as_object().unwrap(){
     if matches!(key.as_str(),"itemName"|"indexName"|"accumulatorName"|"stateName"){continue;}
     let scope=if matches!(key.as_str(),"body"|"key"|"predicate"|"condition"|"until"|"step"){&body_env}else{env};
     out.insert(key.clone(),self.walk(value,scope,next)?);
    }
    return Ok(Value::Object(out));
   },
   _=>{}
  }
  Ok(match v{
   Value::Object(o)=>Value::Object(o.iter().map(|(k,x)|Ok((k.clone(),self.walk(x,env,next)?))).collect::<R<serde_json::Map<_,_>>>()?),
   Value::Array(a)=>Value::Array(a.iter().map(|x|self.walk(x,env,next)).collect::<R<Vec<_>>>()?),
   _=>v.clone()
  })
 }
}

#[derive(Clone,Default)]
struct Equations{assignments:BTreeMap<String,Vec<Value>>}
impl Equations{
 fn add(&mut self,path:String,rhs:Value){let list=self.assignments.entry(path).or_default();if !list.contains(&rhs){list.push(rhs);}}
 fn merge(&mut self,other:Self){for (p,values)in other.assignments{for v in values{self.add(p.clone(),v);}}}
}
/// Extract only equalities entailed by the original Boolean expression.
/// Conditional predicates define conditional programs, not unconditional
/// branch assignments; disjunction contributes only common entailed facts.
fn equations(v:&Value,positive:bool,b:&mut Budget,c:&AtomicBool)->R<Equations>{
 if c.load(Ordering::Acquire){return Err("E_CANCELLED: predicate equation extraction".into());}b.spend(1,1)?;
 let mut out=Equations::default();
 let op=v["op"].as_str().unwrap_or("");
 if op=="not"{return equations(&v["value"],!positive,b,c);}
 if (op=="and"&&positive)||(op=="or"&&!positive){
  for item in v["items"].as_array().into_iter().flatten(){out.merge(equations(item,positive,b,c)?);}
  return Ok(out);
 }
 if op=="if"{
  let bool_literal=|x:&Value|if x["op"]=="const"{x["value"].as_bool()}else{None};
  // A branch incapable of satisfying the predicate is infeasible in
  // every admitted model. The other branch's equations hold necessarily.
  if bool_literal(&v["then"])==Some(!positive){
   out.merge(equations(&v["condition"],false,b,c)?);
   out.merge(equations(&v["else"],positive,b,c)?);
   return Ok(out);
  }
  if bool_literal(&v["else"])==Some(!positive){
   out.merge(equations(&v["condition"],true,b,c)?);
   out.merge(equations(&v["then"],positive,b,c)?);
   return Ok(out);
  }
  let yes=equations(&v["then"],positive,b,c)?;
  let no=equations(&v["else"],positive,b,c)?;
  for(path,ys)in &yes.assignments{
   if let Some(ns)=no.assignments.get(path){
    for y in ys{for n in ns{b.spend(1,1)?;out.add(path.clone(),json!({"op":"if","condition":v["condition"],"then":y,"else":n}));}}
   }
  }
  return Ok(out);
 }
 if (op=="or"&&positive)||(op=="and"&&!positive){
  let mut items=v["items"].as_array().into_iter().flatten();
  if let Some(first)=items.next(){
   out=equations(first,positive,b,c)?;
   for item in items{
    let next=equations(item,positive,b,c)?;
    out.assignments.retain(|p,values|{
     values.retain(|x|next.assignments.get(p).is_some_and(|ys|ys.contains(x)));!values.is_empty()
    });
   }
  }
  return Ok(out);
 }
 if op=="compare"&&matches!(v["operator"].as_str(),Some("eq"|"ne")){
  if let Some(args)=v["args"].as_array().filter(|x|x.len()==2){
   let a=&args[0];let z=&args[1];
   let equality=positive==(v["operator"]=="eq");
   if let Some(val)=a["value"].as_bool().filter(|_|a["op"]=="const"){out.merge(equations(z,val==equality,b,c)?);}
   if let Some(val)=z["value"].as_bool().filter(|_|z["op"]=="const"){out.merge(equations(a,val==equality,b,c)?);}
   if equality{
    if let Some(path)=output_path(a){out.add(path,z.clone());}
    if let Some(path)=output_path(z){out.add(path,a.clone());}
   }
  }
 }else if let Some(path)=output_path(v){out.add(path,cn(json!(positive)));}
 Ok(out)
}

fn shape_at<'a>(mut shape:&'a Value,path:&str)->Option<&'a Value>{
 let parts=split_path(path.strip_prefix("/output")?)?;
 for part in parts{
  if shape["kind"]=="record"{if source_projection::record_field_optional(shape,&part){return None;}shape=shape["fields"].get(&part)?;}
  else if shape["kind"]=="array"{let n=shape["length"].as_u64()?;let i=part.parse::<u64>().ok()?;if i>=n||i.to_string()!=part{return None;}shape=&shape["items"];}
  else{return None;}
 }
 Some(shape)
}
fn lookup(known:&BTreeMap<String,String>,path:&str)->Option<Value>{
 let (base,name)=known.iter().filter(|(p,_)|p.as_str()==path||path.strip_prefix(p.as_str()).is_some_and(|tail|tail.starts_with('/'))).max_by_key(|(p,_)|p.len())?;
 Some(get(variable(name),path.strip_prefix(base.as_str())?))
}
fn rewrite(v:&Value,known:&BTreeMap<String,String>)->Option<Value>{
 if v["op"]=="const"{return Some(v.clone());}
 if v["op"]=="input"{
  let path=v["path"].as_str()?;
  if path=="/input"||path.starts_with("/input/"){return Some(reference(path.strip_prefix("/input")?));}
  return lookup(known,path);
 }
 Some(match v{
  Value::Object(o)=>Value::Object(o.iter().map(|(k,x)|Some((k.clone(),rewrite(x,known)?))).collect::<Option<serde_json::Map<_,_>>>()?),
  Value::Array(a)=>Value::Array(a.iter().map(|x|rewrite(x,known)).collect::<Option<Vec<_>>>()?),
  _=>v.clone()
 })
}
fn result_value(path:&str,shape:&Value,known:&BTreeMap<String,String>)->Option<Value>{
 if let Some(value)=lookup(known,path){return Some(value);}
 if shape["kind"]=="array"{let n=usize::try_from(shape["length"].as_u64()?).ok()?;return Some(json!({"op":"array","items":(0..n).map(|i|result_value(&format!("{path}/{i}"),&shape["items"],known)).collect::<Option<Vec<_>>>()?}));}
 if shape["kind"]!="record"{return None;}
 let fields=shape["fields"].as_object()?;
 if fields.keys().any(|k|source_projection::record_field_optional(shape,k)){return None;}
 Some(json!({"op":"record","fields":fields.iter().map(|(k,s)|Some((k.clone(),result_value(&format!("{path}/{}",esc(k)),s,known)?))).collect::<Option<BTreeMap<_,_>>>()?}))
}

pub(super) fn normalize_original_source(program_value:&Value,b:&mut Budget,c:&AtomicBool)->R<Option<Value>>{
 let (functions,entry)=mechanism_linker::link(program_value,"control.complete-source-symbolic-inversion")?;
 let linked=program(json!({"op":"call","name":entry,"args":[{"op":"input","path":""}]}),&functions);
 let empty=serde_json::Map::new();let functions=linked["functions"].as_object().unwrap_or(&empty);
 let mut normalizer=Normalizer{functions,active:BTreeSet::new(),serial:0,all_inputs:true,work:b,cancel:c,recursive:None,recursive_input_shape:None,recursive_output_shape:None};
 match normalizer.walk(&linked["body"],&BTreeMap::new(),0){
  Ok(v)=>{b.memory(&v)?;Ok(Some(v))},
  Err(e)if e.starts_with("E_CANCELLED")||e.starts_with("E_RESOURCE")=>Err(e),
  Err(_)=>Ok(None)
 }
}
fn materialize_equations(eq:&Equations,output_shape:&Value,b:&mut Budget,c:&AtomicBool)->R<Option<(Value,Value)>>{
 let mut known=BTreeMap::<String,String>::new();
 let mut binds=vec![];
 let mut provenance=vec![];let mut shared_joint_rows=BTreeMap::<String,String>::new();let mut shared_recursive_calls=BTreeMap::<String,String>::new();
 loop{
  let mut changed=false;
  for(path,alternatives)in &eq.assignments{
   if lookup(&known,path).is_some()||shape_at(output_shape,path).is_none(){continue;}
   for rhs in alternatives{
    if c.load(Ordering::Acquire){return Err("E_CANCELLED: original output equation materialization".into());}b.spend(1,1)?;
    // A direct self-reference cannot bind an unknown output field.
    let Some(mut expression)=rewrite(rhs,&known)else{continue;};
    if expression["op"]=="map"&&expression["itemName"]=="predicate_joint_column_projection"&&expression["indexName"]=="predicate_joint_column_projection_index"{
     let stream=expression["value"].clone();let pin=digest("control.original-joint-collection-row-stream",&stream)?;
     let shared=if let Some(name)=shared_joint_rows.get(&pin){name.clone()}else{let name=format!("predicate_constructed_joint_row_stream_{}",shared_joint_rows.len());b.memory(&stream)?;binds.push(json!({"name":name,"value":stream}));shared_joint_rows.insert(pin,name.clone());name};
     expression["value"]=variable(&shared);
    }
    if expression["op"]=="get"&&expression["value"]["op"]=="call"&&expression["value"]["name"].as_str().is_some_and(|n|n.starts_with("recursive_constructive_")){
     let call=expression["value"].clone();let pin=digest("control.original-recursive-constructive-shared-call",&call)?;let shared=if let Some(name)=shared_recursive_calls.get(&pin){name.clone()}else{let name=format!("predicate_constructed_recursive_call_{}",shared_recursive_calls.len());binds.push(json!({"name":name,"value":call}));shared_recursive_calls.insert(pin,name.clone());name};expression["value"]=variable(&shared);
    }
    let name=format!("predicate_constructed_output_{}",binds.len());
    binds.push(json!({"name":name,"value":expression}));
    provenance.push(json!({"actualOutputPath":path,"actualEntailedSourceEquationRhs":rhs,"actualSynthesizedExpression":expression,"actualDependencyBindingsBeforeConstruction":known}));
    known.insert(path.clone(),name);changed=true;break;
   }
  }
  if !changed{break;}
 }
 let Some(body)=result_value("/output",output_shape,&known)else{return Ok(None);};
 if binds.is_empty(){return Ok(None);}
 Ok(Some((json!({"op":"let","bindings":binds,"body":body}),json!(provenance))))
}
/// A complete output structure is required before materialization. Unknown
/// constraints and absent output fields never become arbitrary defaults.
pub(super) fn construct(post:&Value,input_shape:&Value,output_shape:&Value,b:&mut Budget,c:&AtomicBool)->R<Option<(Value,Value)>>{
 analysis::pure_closed(post)?;
 let empty=serde_json::Map::new();let functions=post["functions"].as_object().unwrap_or(&empty);
 let mut normalizer=Normalizer{functions,active:BTreeSet::new(),serial:0,all_inputs:false,work:b,cancel:c,recursive:None,recursive_input_shape:None,recursive_output_shape:None};
 let symbolic=match normalizer.walk(&post["body"],&BTreeMap::new(),0){
  Ok(v)=>v,Err(e)if e.starts_with("E_CANCELLED")||e.starts_with("E_RESOURCE")=>return Err(e),Err(e)if e=="E_SCOPE: recursive predicate inversion depends on unresolved output"=>return recursive_inversion::construct(post,input_shape,output_shape,b,c),Err(_)=>return Ok(None)
 };
 b.memory(&symbolic)?;
 let mut eq=equations(&symbolic,true,b,c)?;let (linear,linear_proof)=match b.investigation_slice(3){Ok(mut child)=>{let actual=affine_invention::eliminate(&symbolic,output_shape,&mut child,c);b.settle_investigation(&child)?;match actual{Ok(v)=>v,Err(e)if e.starts_with("E_CANCELLED")||e.starts_with("E_INTEGRITY")=>return Err(e),Err(e)=>(Equations::default(),json!({"actualOriginalCoupledAffineConstraintConstructionUnresolved":e}))}},Err(e)=>(Equations::default(),json!({"actualOriginalCoupledAffineConstraintConstructionUnresolved":e}))};eq.merge(linear);let (collections,collection_proof)=match b.investigation_slice(3){Ok(mut child)=>{let actual=collection_invention::derive(&symbolic,output_shape,&mut child,c);b.settle_investigation(&child)?;match actual{Ok(v)=>v,Err(e)if e.starts_with("E_CANCELLED")||e.starts_with("E_INTEGRITY")=>return Err(e),Err(e)=>(Equations::default(),json!({"actualOriginalQuantifiedCollectionConstructionUnresolved":e}))}},Err(e)=>(Equations::default(),json!({"actualOriginalQuantifiedCollectionConstructionUnresolved":e}))};eq.merge(collections);
 let direct=materialize_equations(&eq,output_shape,b,c)?;
 let mut actual_functions=functions.iter().map(|(k,v)|(k.clone(),v.clone())).collect::<BTreeMap<_,_>>();
 let (body,provenance,conditional_proof,dynamic_matrix_proof)=if let Some((body,proof))=direct{(body,proof,Value::Null,Value::Null)}else{
  // Coefficients computed from original input can invalidate every static
  // pivot. Construct a new runtime solver instead of expanding a lookup
  // table or requiring explicit finite output examples. The old conditional
  // and finite-source relation mechanisms remain independent alternatives.
  let dynamic=match b.investigation_slice(3){Ok(mut child)=>{let actual=dynamic_matrix_invention::construct(&symbolic,output_shape,&mut child,c);b.settle_investigation(&child)?;match actual{Ok(v)=>v,Err(e)if e.starts_with("E_CANCELLED")||e.starts_with("E_INTEGRITY")=>return Err(e),Err(_)=>None}},Err(_)=>None};
  if let Some((body,new_functions,proof))=dynamic{
   for(name,value)in new_functions{if actual_functions.insert(name,value).is_some(){return Err("E_INTEGRITY: new original dynamic matrix callable namespace collision".into());}}
   (body,Value::Null,Value::Null,proof)
  }else{
   let conditional=match b.investigation_slice(2){Ok(mut child)=>{let actual=conditional_invention::construct(&symbolic,output_shape,&mut child,c);b.settle_investigation(&child)?;match actual{Ok(v)=>v,Err(e)if e.starts_with("E_CANCELLED")||e.starts_with("E_INTEGRITY")=>return Err(e),Err(_)=>None}},Err(_)=>None};
   let Some((body,new_functions,proof))=conditional else{return Ok(None);};
   for(name,value)in new_functions{if actual_functions.insert(name,value).is_some(){return Err("E_INTEGRITY: new original conditional callable namespace collision".into());}}
   (body,Value::Null,proof,Value::Null)
  }
 };
 let p=program(body,&actual_functions);
 analysis::pure_closed(&p)?;
 b.memory(&p)?;
 let proof=json!({"actualOriginalLinkedPostconditionDigest":digest("control.source-predicate-constructive-postcondition",post)?,"actualOriginalSymbolicPredicate":symbolic,"actualExplicitSourceOutputEquationGraph":provenance,"actualOriginalCoupledAffineConstraintConstruction":linear_proof,"actualOriginalQuantifiedCollectionConstruction":collection_proof,"actualOriginalConditionalAlgorithmConstruction":conditional_proof,"actualOriginalInputDependentMatrixAlgorithmConstruction":dynamic_matrix_proof,"actualGeneratedConstructiveProgramDigest":digest("control.source-predicate-constructive-core",&p)?,"actualAllOutputRolesConstructed":true,"actualOriginalPostconditionStillRequiresExecution":true,"actualIndependentAuthoredOuterObjectiveEvidenceEstablished":false,"actualDevelopmentLabelSearchUsed":false});
 b.memory(&proof)?;
 Ok(Some((p,proof)))
}
