//! Construct variable-length output collections from original quantified
//! source relations. A cardinality equation and universal indexed element
//! obligations establish a source-owned domain and pointwise computational
//! mechanism. Derive a reusable runtime map over the actual input domain;
//! no fixed sample length, application family or candidate output is used.
use super::*;
#[path="source_predicate_joint_collection_invention.rs"] mod joint_collections;

fn conjunction(v:&Value,out:&mut Vec<Value>){if v["op"]=="and"{if let Some(items)=v["items"].as_array(){for i in items{conjunction(i,out);}return;}}out.push(v.clone());}
fn var_name(v:&Value,name:&str)->bool{v["op"]=="var"&&v["name"]==name}
fn contains_var(v:&Value,name:&str)->bool{if v["op"]=="const"{return false;}if var_name(v,name){return true;}match v{Value::Object(o)=>o.values().any(|v|contains_var(v,name)),Value::Array(a)=>a.iter().any(|v|contains_var(v,name)),_=>false}}
fn exact_size_relation(v:&Value)->Option<(String,Value)>{
 if v["op"]!="compare"||v["operator"]!="eq"{return None;}
 let args=v["args"].as_array().filter(|a|a.len()==2)?;
 for(left,right)in [(&args[0],&args[1]),(&args[1],&args[0])]{
  if left["op"]!="length"{continue;}
  let Some(path)=output_path(&left["value"])else{continue;};
  if right["op"]=="length"{let domain=&right["value"];if !source_dependent(domain,false){return Some((path,domain.clone()));}}
  else if !source_dependent(right,false)&&(matches!(right["op"].as_str(),Some("input"|"get"|"integer"|"if"))||integer_literal(right).is_some()){
   // An original scalar cardinality defines a native zero-based index
   // domain, permitting source-invented recurrences even with no supplied
   // collection (e.g. a typed requested sequence length).
   return Some((path,json!({"op":"range","start":cn(json!(0)),"end":right})));
  }
 }None
}
fn array_access(v:&Value)->Option<(&Value,&Value)>{
 if v["op"]=="at"{return Some((&v["value"],&v["key"]));}
 if v["op"]=="source.value"&&v["operator"]=="index"{let args=v["args"].as_array().filter(|a|a.len()==2)?;return Some((&args[0],&args[1]));}None
}
fn ordinal(v:&Value,index:&str,alias:Option<&str>)->bool{var_name(v,index)||alias.is_some_and(|s|var_name(v,s))}
fn integer_literal(v:&Value)->Option<i64>{v["value"].as_i64().filter(|_|v["op"]=="const")}
/// Conservative path-sensitive lower bound over the actual zero-based
/// source index. Conditional predicate branches establish which earlier
/// result roles exist. Unknown guards add no invented bound.
fn minimum_ordinal(v:&Value,index:&str,alias:Option<&str>,truth:bool,minimum:i64)->i64{
 if v["op"]=="not"{return minimum_ordinal(&v["value"],index,alias,!truth,minimum);}
 if (v["op"]=="and"&&truth)||(v["op"]=="or"&&!truth){return v["items"].as_array().into_iter().flatten().fold(minimum,|m,x|minimum_ordinal(x,index,alias,truth,m));}
 if v["op"]!="compare"{return minimum;}
 let Some(args)=v["args"].as_array().filter(|a|a.len()==2)else{return minimum;};
 let(mut operation,constant)=if ordinal(&args[0],index,alias){(v["operator"].as_str().unwrap_or(""),integer_literal(&args[1]))}
 else if ordinal(&args[1],index,alias){(match v["operator"].as_str(){Some("lt")=>"gt",Some("le")=>"ge",Some("gt")=>"lt",Some("ge")=>"le",Some("eq")=>"eq",Some("ne")=>"ne",_=>""},integer_literal(&args[0]))}else{return minimum;};
 let Some(n)=constant else{return minimum;};
 if !truth{operation=match operation{"lt"=>"ge","le"=>"gt","gt"=>"le","ge"=>"lt","eq"=>"ne","ne"=>"eq",_=>""};}
 let implied=match operation{"eq"|"ge"=>n,"gt"=>n.saturating_add(1),"ne" if n==minimum=>minimum.saturating_add(1),_=>minimum};
 minimum.max(implied)
}
/// Original prior output index must be provably non-negative and strictly
/// earlier than the current source index on this branch. A constant prior
/// index or any positive fixed lookback may therefore be used; future or
/// unproved dynamic dependencies remain unresolved.
fn causal_ordinal(v:&Value,index:&str,alias:Option<&str>,minimum:i64)->bool{
 if let Some(n)=integer_literal(v){return n>=0&&n<minimum;}
 if v["op"]!="integer"{return false;}
 let Some(args)=v["args"].as_array().filter(|a|a.len()==2)else{return false;};
 if !ordinal(&args[0],index,alias){return false;}
 match(v["operator"].as_str(),integer_literal(&args[1])){
  (Some("sub"),Some(lag))=>lag>0&&minimum>=lag,
  (Some("add"),Some(offset))=>offset<0&&offset.checked_neg().is_some_and(|lag|minimum>=lag),
  _=>false
 }
}
fn collection_element(v:&Value,array:&str,index:&str,index_alias:Option<&str>)->Option<String>{
 if let Some((base,key))=array_access(v){if output_path(base).as_deref()==Some(array)&&ordinal(key,index,index_alias){return Some("/output".into());}}
 if v["op"]=="get"&&v.get("default").is_none(){let root=collection_element(&v["value"],array,index,index_alias)?;let path=v["path"].as_str()?;if path.is_empty()||path.starts_with('/'){return Some(format!("{root}{path}"));}}
 None
}
/// Normalize a universally quantified original relation to an item contract.
/// Other output roles are not aliases for an element: if they are needed, the
/// pointwise construction remains unresolved rather than binding them by name.
fn item_contract(v:&Value,array:&str,item:&str,index:&str,new_item:&str,new_index:&str,ordinal_binder:bool,prefix:&str,minimum:i64)->Option<Value>{
 let alias=ordinal_binder.then_some(item);
 if let Some(path)=collection_element(v,array,index,alias){return Some(reference(&path));}
 if let Some((base,key))=array_access(v){if output_path(base).as_deref()==Some(array){
  if !causal_ordinal(key,index,alias,minimum){return None;}
  let key=item_contract(key,array,item,index,new_item,new_index,ordinal_binder,prefix,minimum)?;
  // Complete original prefix access is constructed from prior rows, not
  // a candidate-supplied historical value. Keep explicit native bounds.
  let position=variable("predicate_collection_prior_position");let prior=variable(prefix);
  return Some(json!({"op":"let","bindings":[{"name":"predicate_collection_prior_position","value":key}],"body":{"op":"assert","condition":{"op":"and","items":[{"op":"compare","operator":"ge","args":[position,cn(json!(0))]},{"op":"compare","operator":"lt","args":[position,{"op":"length","value":prior}]}]},"code":"E_ORIGINAL_SOURCE_NONCAUSAL_COLLECTION_DEPENDENCY","value":{"op":"at","value":prior,"key":position}}}));
 }}
 if v["op"]=="const"{return Some(v.clone());}
 if v["op"]=="input"{if output_path(v).is_some(){return None;}return Some(v.clone());}
 if var_name(v,item){return Some(variable(if ordinal_binder{new_index}else{new_item}));}if var_name(v,index){return Some(variable(new_index));}
 if v["op"]=="if"{
  let condition=item_contract(&v["condition"],array,item,index,new_item,new_index,ordinal_binder,prefix,minimum)?;
  let yes=item_contract(&v["then"],array,item,index,new_item,new_index,ordinal_binder,prefix,minimum_ordinal(&v["condition"],index,alias,true,minimum))?;
  let no=item_contract(&v["else"],array,item,index,new_item,new_index,ordinal_binder,prefix,minimum_ordinal(&v["condition"],index,alias,false,minimum))?;
  return Some(json!({"op":"if","condition":condition,"then":yes,"else":no}));
 }
 // Nested quantified scopes need explicit alpha-conversion. They are kept
 // unresolved rather than admitting accidental captured binders.
 if matches!(v["op"].as_str(),Some("map"|"filter"|"fold"|"group"|"sort"|"unique"|"iterate"|"let")){return None;}
 Some(match v{Value::Object(o)=>Value::Object(o.iter().map(|(k,x)|Some((k.clone(),item_contract(x,array,item,index,new_item,new_index,ordinal_binder,prefix,minimum)?))).collect::<Option<serde_json::Map<_,_>>>()?),Value::Array(a)=>Value::Array(a.iter().map(|x|item_contract(x,array,item,index,new_item,new_index,ordinal_binder,prefix,minimum)).collect::<Option<Vec<_>>>()?),_=>v.clone()})
}
fn item_rewrite(v:&Value,known:&BTreeMap<String,String>)->Option<Value>{
 if v["op"]=="const"{return Some(v.clone());}
 if v["op"]=="input"{let path=v["path"].as_str()?;if path=="/input"||path.starts_with("/input/"){return Some(v.clone());}return lookup(known,path);}
 // The output dependency tree is local to the new map invocation; maintain
 // original input references for the later outer constructive rewrite.
 Some(match v{Value::Object(o)=>Value::Object(o.iter().map(|(k,x)|Some((k.clone(),item_rewrite(x,known)?))).collect::<Option<serde_json::Map<_,_>>>()?),Value::Array(a)=>Value::Array(a.iter().map(|x|item_rewrite(x,known)).collect::<Option<Vec<_>>>()?),_=>v.clone()})
}
fn item_equations(contract:&Value,shape:&Value,b:&mut Budget,c:&AtomicBool)->R<Option<(Value,Value)>>{
 let mut eq=equations(contract,true,b,c)?;
 // Coupled original integer equalities can define each row with the same
 // symbolic elimination mechanism as a top-level record.
 let (linear,proof)=match b.investigation_slice(4){Ok(mut child)=>{let actual=affine_invention::eliminate(contract,shape,&mut child,c);b.settle_investigation(&child)?;match actual{Ok(v)=>v,Err(e)if e.starts_with("E_CANCELLED")||e.starts_with("E_INTEGRITY")=>return Err(e),Err(e)=>(Equations::default(),json!({"actualOriginalItemAffineDerivationUnresolved":e}))}},Err(e)=>(Equations::default(),json!({"actualOriginalItemAffineDerivationUnresolved":e}))};
 eq.merge(linear);let mut known=BTreeMap::<String,String>::new();let mut binds=Vec::new();let mut witnesses=Vec::new();
 loop{let mut changed=false;for(path,alternatives)in &eq.assignments{if lookup(&known,path).is_some()||shape_at(shape,path).is_none(){continue;}for rhs in alternatives{
   if c.load(Ordering::Acquire){return Err("E_CANCELLED: original pointwise output construction".into());}b.spend(1,1)?;
   let Some(expression)=item_rewrite(rhs,&known)else{continue;};let name=format!("predicate_collection_local_{}",binds.len());
   binds.push(json!({"name":name,"value":expression}));witnesses.push(json!({"originalItemOutputPath":path,"actualEntailedOriginalItemEquation":rhs,"actualNewItemExpression":expression,"actualPriorItemDependencies":known}));known.insert(path.clone(),name);changed=true;break;
 }}if !changed{break;}}
 let Some(body)=result_value("/output",shape,&known)else{return Ok(None);};if binds.is_empty(){return Ok(None);}
 Ok(Some((json!({"op":"let","bindings":binds,"body":body}),json!({"actualOriginalItemEquationBindings":witnesses,"actualOriginalCoupledItemEquationDerivation":proof,"actualAllTypedItemFieldsConstructed":true}))))
}
pub(super) fn derive(symbolic:&Value,output_shape:&Value,b:&mut Budget,c:&AtomicBool)->R<(Equations,Value)>{
 let mut clauses=Vec::new();conjunction(symbolic,&mut clauses);
 let mut sizes=BTreeMap::<String,Vec<(Value,Value)>>::new();
 for clause in &clauses{if let Some((path,domain))=exact_size_relation(clause){
  if shape_at(output_shape,&path).is_some_and(|s|s["kind"]=="array"){
   let rows=sizes.entry(path).or_default();if !rows.iter().any(|(v,_)|v==&domain){rows.push((domain,clause.clone()));}
  }
 }}
 let mut eq=Equations::default();let mut reports=Vec::new();
 for(path,domains)in sizes{
  if c.load(Ordering::Acquire){return Err("E_CANCELLED: original quantified collection discovery".into());}b.spend(1,1)?;
  let Some(shape)=shape_at(output_shape,&path)else{continue;};if domains.len()!=1{reports.push(json!({"actualOriginalOutputCollectionPath":path,"actualCompetingCardinalitySourceDomains":domains,"actualOriginalUniqueCollectionDomainUnresolved":true}));continue;}
  let (domain,size_witness)=&domains[0];let item_name="predicate_collection_item";let index_name="predicate_collection_index";let prefix_name="predicate_collection_completed_prefix";
  let mut item_clauses=Vec::new();let mut originals=Vec::new();
  for clause in &clauses{
   // Native fold is the existing executable universal relation form;
   // preserve its original source identity and accumulator semantics.
   if clause["op"]!="fold"||clause["initial"]!=cn(json!(true)){continue;}
   let traversal=&clause["value"];
   let ordinal_binder=traversal["op"]=="range"&&traversal["start"]==cn(json!(0))&&traversal.get("step").is_none()&&(traversal==domain||traversal["end"]["op"]=="length"&&traversal["end"]["value"]==*domain);
   if traversal!=domain&&!ordinal_binder{continue;}
   let acc=clause["accumulatorName"].as_str().unwrap_or("acc");let item=clause["itemName"].as_str().unwrap_or("item");let index=clause["indexName"].as_str().unwrap_or("index");
   if acc==item||acc==index||item==index{continue;}
   let mut conditions=Vec::new();let fold_body=&clause["body"];
   if fold_body["op"]=="if"&&var_name(&fold_body["condition"],acc)&&fold_body["else"]==cn(json!(false)){conditions.push(variable(acc));conjunction(&fold_body["then"],&mut conditions);}
   else{conjunction(fold_body,&mut conditions);}
   if !conditions.iter().any(|v|var_name(v,acc)){continue;}
   let non_acc=conditions.iter().filter(|v|!var_name(v,acc)).collect::<Vec<_>>();
   if non_acc.is_empty()||non_acc.iter().any(|v|contains_var(v,acc)){continue;}
   // Each universal relation is used only if every conjunct can be
   // meaningfully projected onto the same original indexed output row.
   let lower=non_acc.iter().fold(0i64,|m,v|minimum_ordinal(v,index,ordinal_binder.then_some(item),true,m));
   let Some(rewritten)=non_acc.into_iter().map(|v|item_contract(v,&path,item,index,item_name,index_name,ordinal_binder,prefix_name,lower)).collect::<Option<Vec<_>>>()else{continue;};
   if !rewritten.iter().any(|v|source_dependent(v,false)){continue;}
   item_clauses.extend(rewritten);originals.push(clause.clone());
  }
  if item_clauses.is_empty(){continue;}
  let relation=json!({"op":"and","items":item_clauses});
  let Some((body,proof))=item_equations(&relation,&shape["items"],b,c)?else{reports.push(json!({"actualOriginalOutputCollectionPath":path,"actualOriginalCollectionItemRelation":relation,"actualCompleteOriginalItemConstructionUnresolved":true}));continue;};
  let recurrence=contains_var(&body,prefix_name);
  let mechanism=if recurrence{json!({"op":"fold","value":domain,"itemName":item_name,"indexName":index_name,"accumulatorName":prefix_name,"initial":{"op":"array","items":[]},"body":{"op":"concat","args":[variable(prefix_name),{"op":"array","items":[body]}]}})}else{json!({"op":"map","value":domain,"itemName":item_name,"indexName":index_name,"body":body})};
  b.memory(&mechanism)?;eq.add(path.clone(),mechanism.clone());reports.push(json!({"actualOriginalOutputCollectionPath":path,"actualExactOriginalCardinalityEquation":size_witness,"actualOriginalUniversalSourceRelations":originals,"actualOriginalDerivedItemContract":relation,"actualOriginalDerivedItemMechanism":proof,"actualNewSourceCollectionAlgorithm":mechanism,"actualOriginalCausalPrefixStateDependency":recurrence,"actualOriginalPriorOutputAccessRequiresProvenEarlierIndex":true,"actualOriginalConstructedRowsRetainedAsDynamicState":recurrence,"actualFixedFittingCollectionLengthUsed":false,"actualOriginalPostconditionStillRequiresVerification":true}));
 }
 let (joint,joint_proof)=match b.investigation_slice(2){Ok(mut child)=>{let actual=joint_collections::derive(symbolic,output_shape,&mut child,c);b.settle_investigation(&child)?;match actual{Ok(v)=>v,Err(e)if e.starts_with("E_CANCELLED")||e.starts_with("E_INTEGRITY")=>return Err(e),Err(e)=>(Equations::default(),json!({"actualOriginalJointCollectionConstructionUnresolved":e}))}},Err(e)=>(Equations::default(),json!({"actualOriginalJointCollectionConstructionUnresolved":e}))};eq.merge(joint);let constructed=!eq.assignments.is_empty();Ok((eq,json!({"actualOriginalQuantifiedCollectionMechanisms":reports,"actualOriginalVariableLengthOutputConstruction":constructed,"actualOriginalJointCollectionMechanisms":joint_proof,"actualOriginalSourceBehaviorIndependentlyQualified":false})))
}
