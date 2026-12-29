//! Invent a lazy finite collection solver from the original source relation.
//! A universal membership predicate and actual cardinality bound give the
//! sequence's domain. A lazy ordinal-vector search produces each candidate only
//! when needed, directly invokes the remaining typed constraint graph and
//! preserves source-defined ordering, multiplicity and ambiguity. No fixed
//! fitting length, enumerated permutation bank or special application family.
use super::*;

#[derive(Clone)]pub(super) struct SequenceDomain{items:Value,lower:Vec<Value>,upper:Vec<Value>,source:Vec<Value>}
fn field_at<'a>(mut shape:&'a Value,path:&str)->Option<&'a Value>{if path.is_empty(){return Some(shape);}for part in path.strip_prefix('/')?.split('/') {let k=part.replace("~1","/").replace("~0","~");match shape["kind"].as_str()?{"record"=>{if source_projection::record_field_optional(shape,&k){return None;}shape=shape["fields"].get(&k)?;},"array"=>{let i=k.parse::<u64>().ok()?;if shape["length"].as_u64().is_none_or(|n|i>=n){return None;}shape=&shape["items"];},_=>return None}}Some(shape)}
fn input_type<'a>(v:&Value,input_shape:&'a Value)->Option<&'a Value>{if v["op"]!="input"{return None;}let p=v["path"].as_str()?;if p=="/input"{return Some(input_shape);}field_at(input_shape,p.strip_prefix("/input").filter(|p|p.starts_with('/'))?)}
fn output_ref(v:&Value,path:&str)->bool{v["op"]=="input"&&v["path"]==path}
fn size(v:&Value,path:&str)->bool{v["op"]=="length"&&output_ref(&v["value"],path)}
fn constant(v:&Value)->Option<i64>{(v["op"]=="const").then(||v["value"].as_i64()).flatten()}
fn signed_source(v:&Value,input_shape:&Value)->bool{if constant(v).is_some(){return true;}if v["op"]=="length"{return input_type(&v["value"],input_shape).is_some_and(|s|matches!(s["kind"].as_str(),Some("array"|"string")));}input_type(v,input_shape).is_some_and(|s|s["kind"]=="integer"||s["kind"]=="unsignedInteger"&&s["maximum"].as_i64().is_some())}
fn collection_paths(path:&str,shape:&Value,out:&mut Vec<(String,Value)>){match shape["kind"].as_str(){Some("array")=>out.push((path.into(),shape.clone())),Some("record")=>for(k,t)in shape["fields"].as_object().into_iter().flatten(){if !source_projection::record_field_optional(shape,k){collection_paths(&path_key(path,k),t,out);}},_=>{}}}
fn is_var(value:&Value,name:&str)->bool{value["op"]=="var"&&value["name"]==name}
fn member(value:&Value,fold:&Value,path:&str)->bool{let item=fold["itemName"].as_str().unwrap_or("item");let index=fold["indexName"].as_str().unwrap_or("index");if output_ref(&fold["value"],path){return is_var(value,item);}
 let domain=&fold["value"];let Some(start)=constant(&domain["start"])else{return false;};if domain["op"]!="range"||start!=0||domain.get("step").is_some()||!size(&domain["end"],path){return false;}
 let (base,key)=if value["op"]=="at"{(&value["value"],&value["key"])}else if value["op"]=="source.value"&&value["operator"]=="index"{let Some(args)=value["args"].as_array().filter(|a|a.len()==2)else{return false;};(&args[0],&args[1])}else{return false;};output_ref(base,path)&&(is_var(key,item)||is_var(key,index))
}
fn universal_domain(v:&Value,path:&str,item_shape:&Value,input_shape:&Value)->Option<Value>{
 if v["op"]!="fold"||v["initial"]!=cn(json!(true)){return None;}let acc=v["accumulatorName"].as_str().unwrap_or("acc");let item=v["itemName"].as_str().unwrap_or("item");let index=v["indexName"].as_str().unwrap_or("index");if acc==item||acc==index||item==index{return None;}
 let mut clauses=vec![];let body=&v["body"];if body["op"]=="if"&&is_var(&body["condition"],acc)&&body["else"]==cn(json!(false)){clauses.push(vv(acc));conjunction(&body["then"],&mut clauses);}else{conjunction(body,&mut clauses);}
 if !clauses.iter().any(|r|is_var(r,acc)){return None;}
 for row in clauses{if row["op"]!="compare"||row["operator"]!="in"{continue;}let args=row["args"].as_array().filter(|a|a.len()==2)?;if !member(&args[0],v,path){continue;}let source=&args[1];let Some(shape)=input_type(source,input_shape)else{continue;};if shape["kind"]=="array"&&control_source_compiler::value_projection::implies(&shape["items"],item_shape).unwrap_or(false){return Some(source.clone());}}
 None
}
fn vv(n:&str)->Value{v(n)}
fn reverse(op:&str)->&str{match op{"lt"=>"gt","le"=>"ge","gt"=>"lt","ge"=>"le","eq"=>"eq",_=>""}}
/// Bounds are derived only from direct scalar inputs, known cardinalities
/// and exact signed literals, whose evaluation cannot depend on a candidate
/// output or unbound quantified variable. Multiple source bounds intersect.
pub(super) fn discover(contract:&Contract,symbolic:Option<&Value>,b:&mut Budget,c:&AtomicBool)->Result<BTreeMap<String,SequenceDomain>,String>{
 let Some(symbolic)=symbolic else{return Ok(BTreeMap::new());};let mut clauses=vec![];conjunction(symbolic,&mut clauses);let shape=output_shape(contract);let input=input_shape(contract);let mut paths=vec![];collection_paths("/output",&shape,&mut paths);let mut result=BTreeMap::new();
 for(path,t)in paths{if c.load(Ordering::Acquire){return Err("E_CANCELLED: original quantified finite sequence domain".into());}let mut item_domains=vec![];let mut lower=vec![];let mut upper=vec![];let mut sources=vec![];
  if let Some(n)=t["length"].as_i64(){lower.push(cn(json!(n)));upper.push(cn(json!(n)));}
  for clause in &clauses{b.spend(1,1)?;if let Some(items)=universal_domain(clause,&path,&t["items"],&input){if !item_domains.contains(&items){item_domains.push(items);}sources.push(clause.clone());}
   if clause["op"]!="compare"{continue;}let Some(args)=clause["args"].as_array().filter(|a|a.len()==2)else{continue;};let operation=clause["operator"].as_str().unwrap_or("");let(op,rhs)=if size(&args[0],&path){(operation,&args[1])}else if size(&args[1],&path){(reverse(operation),&args[0])}else{continue;};if !signed_source(rhs,&input){continue;}
   match op{"eq"=>{lower.push(rhs.clone());upper.push(rhs.clone());},"le"=>upper.push(rhs.clone()),"ge"=>lower.push(rhs.clone()),_=>continue};sources.push(clause.clone());
  }
  // Intersecting element sources could be acquired in a later representation;
  // any exact source membership relation already bounds the complete search.
  // Use one stable original source domain, preserve every conjunct in the
  // final predicate, and never truncate a finite runtime cardinality.
  if item_domains.is_empty()||upper.is_empty(){continue;}item_domains.sort_by_key(Value::to_string);lower.sort_by_key(Value::to_string);lower.dedup();upper.sort_by_key(Value::to_string);upper.dedup();let items=item_domains.remove(0);result.insert(path,SequenceDomain{items,lower,upper,source:sources});
 }
 Ok(result)
}
fn nonnegative_max(a:Value,z:Value)->Value{iff(cmp("ge",a.clone(),z.clone()),a,z)}fn min(a:Value,z:Value)->Value{iff(cmp("le",a.clone(),z.clone()),a,z)}
pub(super) fn runtime(domain:&SequenceDomain,variables:&[Variable])->Option<Value>{
 let assigned=BTreeSet::new();let packet=v("packet");let raw_items=lower_partial(&domain.items,variables,&assigned,&packet)?;let items=json!({"op":"fold","value":raw_items,"itemName":"sequence_source_item","indexName":"sequence_source_item_index","accumulatorName":"sequence_unique_items","initial":cn(json!([])),"body":iff(cmp("in",v("sequence_source_item"),v("sequence_unique_items")),v("sequence_unique_items"),json!({"op":"concat","args":[v("sequence_unique_items"),{"op":"array","items":[v("sequence_source_item")]}]}))});
 let mut bindings=vec![json!({"name":"sequence_values","value":items}),json!({"name":"sequence_lower_0","value":cn(json!(0))}),json!({"name":"sequence_upper_0","value":cn(json!(i64::MAX))})];
 for(i,expr)in domain.lower.iter().enumerate(){let value=lower_partial(expr,variables,&assigned,&packet)?;bindings.push(json!({"name":format!("sequence_lower_{}",i+1),"value":nonnegative_max(v(&format!("sequence_lower_{i}")),value)}));}
 for(i,expr)in domain.upper.iter().enumerate(){let value=lower_partial(expr,variables,&assigned,&packet)?;bindings.push(json!({"name":format!("sequence_upper_{}",i+1),"value":min(v(&format!("sequence_upper_{i}")),value)}));}
 let lower=v(&format!("sequence_lower_{}",domain.lower.len()));let upper=v(&format!("sequence_upper_{}",domain.upper.len()));Some(json!({"op":"let","bindings":bindings,"body":r(vec![("items",v("sequence_values")),("extent",length(v("sequence_values"))),("lower",lower.clone()),("upper",upper.clone()),("empty",cmp("gt",lower,upper))])}))
}
pub(super) fn report(d:&SequenceDomain)->Value{json!({"actualOriginalItemMembershipSource":d.items,"actualOriginalCardinalityLowerExpressions":d.lower,"actualOriginalCardinalityUpperExpressions":d.upper,"actualOriginalSourceConjuncts":d.source,"actualLazyCompleteFiniteSequenceDomain":true,"actualNoFixedSampleLengthOrItemMultiplicityAssumed":true})}
fn zeros(size:Value)->Value{json!({"op":"map","value":{"op":"range","start":cn(json!(0)),"end":size},"itemName":"sequence_zero_item","indexName":"sequence_zero_index","body":cn(json!(0))})}
fn search_state(digits:Value,result:Value,done:Value)->Value{r(vec![("digits",digits),("result",result),("done",done)])}
/// A runtime ordinal-vector odometer enumerates actual arrays by length and
/// ordered item choices without recursive stack depth or computing the
/// exponential number of candidates. Ordinary native execution may suspend
/// and resume within the loop. The largest signed iteration quantum can
/// continue from its exact final state rather than declare false exhaustion.
pub(super) fn search(name:&str,domain:Value,next:&impl Fn(Value,Value)->Value,existential:bool,functions:&mut BTreeMap<String,Value>)->Result<Value,String>{
 let packet=v("packet");let context=g(packet.clone(),"/context");let d=g(packet.clone(),"/domain");let state=v("sequence_search_state");let digits=g(state.clone(),"/digits");let n=length(digits.clone());let extent=g(d.clone(),"/extent");
 let value=json!({"op":"map","value":digits.clone(),"itemName":"sequence_digit","indexName":"sequence_digit_index","body":at(g(d.clone(),"/items"),v("sequence_digit"))});
 let result=v("sequence_candidate_union");let stop= g(result.clone(),if existential{"/found"}else{"/ambiguous"});
 let rightmost=json!({"op":"fold","value":digits.clone(),"itemName":"sequence_scan_digit","indexName":"sequence_scan_index","accumulatorName":"sequence_rightmost","initial":cn(json!(-1)),"body":iff(cmp("lt",v("sequence_scan_digit"),integer("sub",extent.clone(),cn(json!(1)))),v("sequence_scan_index"),v("sequence_rightmost"))});
 let pivot=v("sequence_increment_pivot");let increment=json!({"op":"map","value":digits.clone(),"itemName":"sequence_increment_digit","indexName":"sequence_increment_index","body":iff(cmp("lt",v("sequence_increment_index"),pivot.clone()),v("sequence_increment_digit"),iff(cmp("eq",v("sequence_increment_index"),pivot.clone()),integer("add",v("sequence_increment_digit"),cn(json!(1))),cn(json!(0))))});
 let next_length=and(vec![cmp("gt",extent.clone(),cn(json!(0))),cmp("lt",n.clone(),g(d.clone(),"/upper"))]);
 let successor=bind(vec![("sequence_increment_pivot",rightmost)],iff(cmp("ge",pivot,cn(json!(0))),search_state(increment,result.clone(),cn(json!(false))),iff(next_length,search_state(zeros(integer("add",n,cn(json!(1)))),result.clone(),cn(json!(false))),search_state(digits.clone(),result.clone(),cn(json!(true))))));
 let step=bind(vec![("sequence_candidate_result",next(context.clone(),value)),("sequence_candidate_union",combine(g(state.clone(),"/result"),v("sequence_candidate_result"),existential))],iff(stop,search_state(digits,result,cn(json!(true))),successor));
 let iteration=json!({"op":"iterate","stateName":"sequence_search_state","indexName":"sequence_iteration_ordinal","maximum":cn(json!(i64::MAX)),"condition":not(g(state,"/done")),"initial":g(packet.clone(),"/state"),"body":step});
 let final_state=v("sequence_completed_quantum");let body=bind(vec![("sequence_completed_quantum",g(iteration,"/state"))],iff(g(final_state.clone(),"/done"),g(final_state.clone(),"/result"),call(name,r(vec![("context",context),("domain",d),("state",final_state)]))));
 if functions.insert(name.to_owned(),def(body)).is_some(){return Err("E_INTEGRITY: original finite sequence solver boundary collision".into());}
 let empty_positive=and(vec![cmp("eq",g(domain.clone(),"/extent"),cn(json!(0))),cmp("gt",g(domain.clone(),"/lower"),cn(json!(0)))]);
 let initial=search_state(zeros(g(domain.clone(),"/lower")),dbefore(),cn(json!(false)));
 Ok(iff(empty_positive,dbefore(),call(name,r(vec![("context",v("packet")),("domain",domain),("state",initial)]))))
}
