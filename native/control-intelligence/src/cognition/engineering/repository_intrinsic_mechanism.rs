//! General source-independent computational production search inside a real
//! source architecture. New operations combine actual typed source/input terms
//! rather than depending upon pre-existing callable behavior for the target.
//! No output values are introduced as constants; only algebraic identities.
use super::*;
fn intrinsic(code:Value,values:Vec<Value>,op:&str,args:&[&Term])->Term{
 let alternatives=args.iter().enumerate().flat_map(|(slot,t)|t.alternatives.iter().filter_map({let code=&code;move |alt|{let mut body=code.clone();if body["args"].is_array(){body["args"][slot]=alt.clone();Some(body)}else if body["items"].is_array(){body["items"][slot]=alt.clone();Some(body)}else if slot==0&&body.get("value").is_some(){body["value"]=alt.clone();Some(body)}else{None}}})).take(4).collect();
 Term{code,values,cost:1+args.iter().map(|t|t.cost).sum::<usize>(),sources:args.iter().flat_map(|t|t.sources.iter().copied()).collect(),description:json!({"inventedIntrinsicMechanism":op,"derivedOperandRoles":args.iter().map(|t|&t.description).collect::<Vec<_>>(),"operatorBasis":"owned pure typed evaluator"}),ambiguous:args.iter().any(|t|t.ambiguous),alternatives}
}
fn int_relation(op:&str,a:i64,b:i64)->Option<i64>{match op{"add"=>a.checked_add(b),"sub"=>a.checked_sub(b),"mul"=>a.checked_mul(b),"div"=>a.checked_div(b),"rem"=>a.checked_rem(b),"and"=>Some(a&b),"or"=>Some(a|b),"xor"=>Some(a^b),_=>None}}
fn integer(t:&Term)->bool{t.values.iter().all(|v|v.as_i64().is_some())}
fn boolean(t:&Term)->bool{t.values.iter().all(Value::is_boolean)}
fn string(t:&Term)->bool{t.values.iter().all(Value::is_string)}
fn arrays(t:&Term)->bool{t.values.iter().all(Value::is_array)}
fn productive(t:&Term)->bool{t.values.windows(2).any(|p|p[0]!=p[1])}
fn target_vectors(rows:&[Value],out:&mut BTreeSet<String>){out.insert(key(rows));if let Some(first)=rows.first().and_then(Value::as_object){for k in first.keys(){if rows.iter().all(|r|r.get(k).is_some()){target_vectors(&rows.iter().map(|r|r[k].clone()).collect::<Vec<_>>(),out);}}}}
fn add(pool:&mut BTreeMap<String,Term>,new:Term,limit:usize,targets:&BTreeSet<String>)->Result<(),String>{let k=key(&new.values);if !pool.contains_key(&k)&&pool.len()>=limit&&!targets.contains(&k){return Ok(());}if !pool.contains_key(&k)&&pool.len()>=limit&&targets.contains(&k){let removable=pool.iter().filter(|(k,t)|!targets.contains(*k)&&t.cost>1).max_by_key(|(_,t)|t.cost).map(|(k,_)|k.clone());if let Some(k)=removable{pool.remove(&k);}else{return Ok(());}}keep(pool,new,limit)}
fn shape_code(op:&str,operator:&str,args:&[&Term])->Value{json!({"op":op,"operator":operator,"args":args.iter().map(|t|t.code.clone()).collect::<Vec<_>>()})}
/// Inverse joins avoid blind quadratic scans for exact missing integer roles.
/// The result vector is used only to select expressions, never as a literal.
fn relational_joins(pool:&mut BTreeMap<String,Term>,targets:&[Value],limit:usize,target_keys:&BTreeSet<String>,remaining:&mut usize,c:&AtomicBool)->Result<(),String>{
 let bank=pool.clone();let mut wanted=vec![];fn vectors(rows:&[Value],out:&mut Vec<Vec<Value>>){if rows.iter().all(|v|v.as_i64().is_some()){out.push(rows.to_vec());}if let Some(first)=rows.first().and_then(Value::as_object){for k in first.keys(){if rows.iter().all(|r|r.get(k).is_some()){vectors(&rows.iter().map(|r|r[k].clone()).collect::<Vec<_>>(),out);}}}}vectors(targets,&mut wanted);
 for ys in wanted{for a in bank.values().filter(|t|integer(t)){for op in ["add","sub","mul"]{if c.load(Ordering::Acquire){return Err("E_CANCELLED: intrinsic source relation join".into());}if *remaining==0{return Ok(());}*remaining-=1;
  let required=a.values.iter().zip(&ys).map(|(x,y)|{let (x,y)=(x.as_i64()?,y.as_i64()?);match op{"add"=>y.checked_sub(x),"sub"=>x.checked_sub(y),"mul" if x!=0&&y.checked_rem(x)==Some(0)=>y.checked_div(x),_=>None}.map(|v|json!(v))}).collect::<Option<Vec<_>>>();let Some(required)=required else{continue;};let Some(b)=bank.get(&key(&required))else{continue;};if matches!(op,"add"|"mul")&&a.code.to_string()>b.code.to_string(){continue;}let args=[a,b];add(pool,intrinsic(shape_code("integer",op,&args),ys.clone(),op,&args),limit,target_keys)?;
 }}}
 Ok(())
}
#[derive(Clone)]enum Scoped{State,Item(String),Index,Invariant(Term),Binary(&'static str,Box<Scoped>,Box<Scoped>)}
impl Scoped{
 fn code(&self)->Value{match self{Self::State=>json!({"op":"var","name":"intrinsic_feedback"}),Self::Item(p)=>{let v=json!({"op":"var","name":"intrinsic_element"});if p.is_empty(){v}else{json!({"op":"get","value":v,"path":p})}},Self::Index=>json!({"op":"var","name":"intrinsic_position"}),Self::Invariant(t)=>t.code.clone(),Self::Binary(op,a,b)=>json!({"op":"integer","operator":op,"args":[a.code(),b.code()]})}}
 fn evaluate(&self,state:i64,item:&Value,index:usize,row:usize)->Option<i64>{match self{Self::State=>Some(state),Self::Item(p)=>item.pointer(p)?.as_i64(),Self::Index=>i64::try_from(index).ok(),Self::Invariant(t)=>t.values[row].as_i64(),Self::Binary(op,a,b)=>int_relation(op,a.evaluate(state,item,index,row)?,b.evaluate(state,item,index,row)?)}}
 fn has_state(&self)->bool{match self{Self::State=>true,Self::Binary(_,a,b)=>a.has_state()||b.has_state(),_=>false}}
 fn has_item(&self)->bool{match self{Self::Item(_)=>true,Self::Binary(_,a,b)=>a.has_item()||b.has_item(),_=>false}}
 fn cost(&self)->usize{match self{Self::Invariant(t)=>t.cost,Self::Binary(_,a,b)=>1+a.cost()+b.cost(),_=>1}}
 fn provenance(&self,sources:&mut BTreeSet<usize>,ambiguous:&mut bool){match self{Self::Invariant(t)=>{sources.extend(t.sources.iter().copied());*ambiguous|=t.ambiguous;},Self::Binary(_,a,b)=>{a.provenance(sources,ambiguous);b.provenance(sources,ambiguous);},_=>{}}}
}
/// Form recursive transition expressions in lexical scope rather than select
/// a predefined aggregation. Source roles, per-item typed projections and the
/// accumulator participate in the same generic binary production grammar.
fn intrinsic_feedback_search(pool:&mut BTreeMap<String,Term>,targets:&BTreeSet<String>,limit:usize,remaining:&mut usize,c:&AtomicBool)->Result<(),String>{
 let mut bank=pool.values().cloned().collect::<Vec<_>>();bank.sort_by_key(|t|(t.cost,t.code.to_string()));let seeds=bank.iter().filter(|t|integer(t)).take(12).cloned().collect::<Vec<_>>();
 for sequence in bank.iter().filter(|t|arrays(t)).take(8){let items=sequence.values.iter().flat_map(|v|v.as_array().unwrap()).collect::<Vec<_>>();if items.len()<3||!sequence.values.iter().any(|v|v.as_array().unwrap().len()>1){continue;}
  let mut paths=BTreeSet::new();fields(items[0],"",&mut paths);let mut atoms=vec![Scoped::State,Scoped::Index];for p in paths{if items.iter().all(|v|v.pointer(&p).is_some_and(|x|x.as_i64().is_some())){atoms.push(Scoped::Item(p));}}if !atoms.iter().any(Scoped::has_item){continue;}atoms.extend(seeds.iter().cloned().map(Scoped::Invariant));let mut frontier=vec![];
  for a in &atoms{for b in &atoms{if !a.has_state()&&!b.has_state()&&!a.has_item()&&!b.has_item(){continue;}for op in ["add","sub","mul","xor","and","or"]{if matches!(op,"add"|"mul"|"xor"|"and"|"or")&&a.code().to_string()>b.code().to_string(){continue;}frontier.push(Scoped::Binary(op,Box::new(a.clone()),Box::new(b.clone())));}}}
  frontier.sort_by_key(|t|(t.cost(),t.code().to_string()));frontier.truncate(128);let basic=frontier.clone();for t in basic.iter().take(24){for a in atoms.iter().take(8){for op in ["add","sub","mul","xor"]{let expr=Scoped::Binary(op,Box::new(t.clone()),Box::new(a.clone()));if expr.has_item()&&expr.has_state(){frontier.push(expr);}}}}
  for expression in frontier.into_iter().filter(|x|x.has_item()&&x.has_state()){for seed in &seeds{if c.load(Ordering::Acquire){return Err("E_CANCELLED: intrinsic recurrence search".into());}let cost=items.len().max(1);if *remaining<cost{return Ok(());}*remaining-=cost;
    let mut values=vec![];for (row,seq) in sequence.values.iter().enumerate(){let mut state=seed.values[row].as_i64().unwrap();let mut valid=true;for(index,item) in seq.as_array().unwrap().iter().enumerate(){if let Some(next)=expression.evaluate(state,item,index,row){state=next;}else{valid=false;break;}}if !valid{break;}values.push(json!(state));}if values.len()!=sequence.values.len(){continue;}
    // Retain every fitting role, not just exact whole-output observations,
    // but do not flood unrelated dataflow from complex recursive candidates.
    if !targets.contains(&key(&values)){continue;}
    let body=expression.code();let code=json!({"op":"fold","value":sequence.code,"initial":seed.code,"itemName":"intrinsic_element","indexName":"intrinsic_position","accumulatorName":"intrinsic_feedback","body":body});let mut sources=sequence.sources.union(&seed.sources).copied().collect();let mut ambiguous=sequence.ambiguous||seed.ambiguous;expression.provenance(&mut sources,&mut ambiguous);
    add(pool,Term{code,values,cost:2+sequence.cost+seed.cost+expression.cost(),sources,description:json!({"inventedIntrinsicMechanism":"lexically scoped recurrent transition","collection":sequence.description,"stateSeed":seed.description,"derivedTransitionExpression":body,"transitionBasis":"generic typed integer relations in lexical scope"}),ambiguous,alternatives:vec![]},limit,targets)?;
  }}
 }
 Ok(())
}
/// Bounded intrinsic expansion of typed value vectors and source closures.
/// Every retained selected expression is subsequently executed as one actual
/// linked program by the normal source-system freeze and independent replay.
pub(super) fn expand(pool:&mut BTreeMap<String,Term>,outputs:&[Value],limit:usize,work:usize,c:&AtomicBool)->Result<usize,String>{
 let mut targets=BTreeSet::new();target_vectors(outputs,&mut targets);let mut remaining=work;
 for v in [json!(0),json!(1),json!(-1),json!(true),json!(false),json!(""),json!([])]{let values=vec![v.clone();outputs.len()];let t=Term{code:json!({"op":"const","value":v}),values,cost:1,sources:BTreeSet::new(),description:json!({"intrinsicAlgebraIdentity":v}),ambiguous:false,alternatives:vec![]};add(pool,t,limit,&targets)?;}
 let mut recurrence_work=remaining/3;let allotted=recurrence_work;intrinsic_feedback_search(pool,&targets,limit,&mut recurrence_work,c)?;remaining-=allotted-recurrence_work;
 for _ in 0..3{
  relational_joins(pool,outputs,limit,&targets,&mut remaining,c)?;if desired(outputs,pool).is_some_and(|t|!t.ambiguous&&contains_invention(&t.description)){break;}
  let mut bank=pool.values().cloned().collect::<Vec<_>>();bank.sort_by_key(|t|(t.cost,usize::from(!productive(t)),t.code.to_string()));bank.truncate(128);
  for a in &bank{if c.load(Ordering::Acquire){return Err("E_CANCELLED: intrinsic source expansion".into());}if remaining==0{break;}remaining-=1;
   if string(a)||arrays(a)||a.values.iter().all(Value::is_object){let values=a.values.iter().map(|v|json!(match v{Value::String(s)=>s.chars().count(),Value::Array(a)=>a.len(),Value::Object(o)=>o.len(),_=>0})).collect();add(pool,intrinsic(json!({"op":"length","value":a.code}),values,"length",&[a]),limit,&targets)?;}
   if boolean(a){let values=a.values.iter().map(|v|json!(!v.as_bool().unwrap())).collect();add(pool,intrinsic(json!({"op":"not","value":a.code}),values,"not",&[a]),limit,&targets)?;}
   for b in &bank{if remaining==0{break;}remaining-=1;let args=[a,b];let canonical=a.code.to_string()<=b.code.to_string();
    if integer(a)&&integer(b){for op in ["add","sub","mul","div","rem","and","or","xor"]{if remaining==0{break;}remaining-=1;if matches!(op,"add"|"mul"|"and"|"or"|"xor")&&!canonical{continue;}let values=a.values.iter().zip(&b.values).map(|(x,y)|int_relation(op,x.as_i64().unwrap(),y.as_i64().unwrap()).map(|v|json!(v))).collect::<Option<Vec<_>>>();if let Some(values)=values{add(pool,intrinsic(shape_code("integer",op,&args),values,op,&args),limit,&targets)?;}}}
    if boolean(a)&&boolean(b)&&canonical{for op in ["and","or"]{let values=a.values.iter().zip(&b.values).map(|(x,y)|json!(if op=="and"{x==true&&y==true}else{x==true||y==true})).collect();add(pool,intrinsic(json!({"op":op,"items":[a.code,b.code]}),values,op,&args),limit,&targets)?;}}
    if (string(a)&&string(b))||(arrays(a)&&arrays(b)){let values=a.values.iter().zip(&b.values).map(|(x,y)|if let(Some(s),Some(t))=(x.as_str(),y.as_str()){json!(format!("{s}{t}"))}else{json!(x.as_array().unwrap().iter().chain(y.as_array().unwrap()).collect::<Vec<_>>())}).collect();add(pool,intrinsic(json!({"op":"concat","args":[a.code,b.code]}),values,"concat",&args),limit,&targets)?;}
    if canonical&&(integer(a)&&integer(b)||boolean(a)&&boolean(b)||string(a)&&string(b)||arrays(a)&&arrays(b)){let values=a.values.iter().zip(&b.values).map(|(x,y)|json!(x==y)).collect();add(pool,intrinsic(shape_code("compare","eq",&args),values,"eq",&args),limit,&targets)?;}
    if integer(a)&&integer(b){let values=a.values.iter().zip(&b.values).map(|(x,y)|json!(x.as_i64().unwrap()<y.as_i64().unwrap())).collect();add(pool,intrinsic(shape_code("compare","lt",&args),values,"lt",&args),limit,&targets)?;}
   }
  }
  if remaining==0||desired(outputs,pool).is_some_and(|t|!t.ambiguous&&contains_invention(&t.description)){break;}
 }
 Ok(work-remaining)
}
pub(super) fn contains_invention(v:&Value)->bool{match v{Value::Object(o)=>o.contains_key("inventedIntrinsicMechanism")||o.values().any(contains_invention),Value::Array(a)=>a.iter().any(contains_invention),_=>false}}
#[cfg(test)]
mod tests{
 use super::*;
 fn seed(name:&str,values:Vec<Value>)->Term{Term{code:json!({"op":"input","path":format!("/{name}")}),values,cost:1,sources:BTreeSet::new(),description:json!({"originalInputField":name}),ambiguous:false,alternatives:vec![]}}
 #[test]fn target_relation_invents_new_arithmetic_over_arbitrary_roles_without_literal_labels(){
  let mut pool=BTreeMap::new();for t in [seed("unfamiliar_a",vec![json!(2),json!(4),json!(7),json!(9)]),seed("unfamiliar_b",vec![json!(3),json!(8),json!(5),json!(1)])]{keep(&mut pool,t,128).unwrap();}
  let outputs=vec![json!({"arbitrary_result":6}),json!({"arbitrary_result":32}),json!({"arbitrary_result":35}),json!({"arbitrary_result":9})];expand(&mut pool,&outputs,128,1000,&AtomicBool::new(false)).unwrap();let t=desired(&outputs,&pool).unwrap();assert!(contains_invention(&t.description));assert_eq!(t.code["fields"]["arbitrary_result"]["operator"],"mul");assert!(t.sources.is_empty());
 }
}
