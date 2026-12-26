//! Typed keyed aggregate invention over actual source-derived relation values.
//! New programs are constructed from lexical grouping, measure projection,
//! fold and scalar algebra. The observed outputs constrain candidate roles;
//! no application template or target output literal is used.
use super::*;
use super::super::finite_domain_program_synthesis::{and,arr,at,bind,c,cat,cmp,filter,fold,g,iff,int,len,map,rec,v};
#[derive(Clone)]struct Group{key:Vec<Value>,rows:Vec<Value>,expected:Value,example:usize}
#[derive(Clone)]struct Measure{code:Value,values:Vec<Vec<Value>>,cost:usize}
#[derive(Clone)]struct Aggregate{code:Value,values:Vec<Value>,cost:usize,alternatives:Vec<Value>}
#[derive(Clone,Copy,Debug,Eq,PartialEq)]enum Order{Encounter,Reverse,NumericAscending,NumericDescending}
struct Meter<'a>{left:usize,c:&'a AtomicBool}
impl Meter<'_>{fn charge(&mut self,n:usize)->Result<bool,String>{if self.c.load(Ordering::Acquire){return Err("E_CANCELLED: original keyed relation synthesis".into());}if n>self.left{return Ok(false);}self.left-=n;Ok(true)}}
fn scalar(x:&Value)->bool{x.is_string()||x.is_boolean()||x.as_i64().is_some()||x.is_null()}
fn pget(x:Value,path:&str)->Value{if path.is_empty(){x}else{g(x,path)}}
fn numeric(x:&Value)->bool{x.as_i64().is_some()}
fn target_arrays(outputs:&[Value])->Vec<Vec<Value>>{
 fn visit(rows:&[Value],out:&mut Vec<Vec<Value>>){if out.len()>=16||rows.is_empty(){return;}if rows.iter().all(Value::is_array)&&rows.iter().flat_map(|x|x.as_array().unwrap()).any(|x|x.is_object()||scalar(x)){out.push(rows.to_vec());}
 if let Some(o)=rows[0].as_object(){for k in o.keys(){if rows.iter().all(|v|v.get(k).is_some()){visit(&rows.iter().map(|v|v[k].clone()).collect::<Vec<_>>(),out);}}}}
 let mut out=vec![];visit(outputs,&mut out);out
}
fn grouped(base:&Term,targets:&[Value],keys:&[String],order:Order,m:&mut Meter)->Result<Option<Vec<Group>>,String>{
 let mut out=vec![];let mut combined=false;let mut counts=BTreeSet::new();
 for (example,(relation,target)) in base.values.iter().zip(targets).enumerate(){
  let Some(rows)=relation.as_array()else{return Ok(None);};let Some(want)=target.as_array()else{return Ok(None);};
  if rows.len()>4096||!m.charge(rows.len().saturating_mul(keys.len().max(1)))?{return Ok(None);}
  let mut groups=Vec::<(Vec<Value>,Vec<Value>)>::new();let mut index=BTreeMap::<String,usize>::new();
  for row in rows{let Some(key)=keys.iter().map(|p|row.pointer(p).filter(|x|scalar(x)).cloned()).collect::<Option<Vec<_>>>()else{return Ok(None);};
   let pin=json!(key).to_string();let at=*index.entry(pin).or_insert_with(||{groups.push((key,vec![]));groups.len()-1});groups[at].1.push(row.clone());}
  if groups.len()!=want.len(){return Ok(None);}combined|=groups.iter().any(|(_,rows)|rows.len()>1);counts.insert(groups.len());
  match order{Order::Encounter=>{},Order::Reverse=>groups.reverse(),Order::NumericAscending|Order::NumericDescending=>{if keys.len()!=1||groups.iter().any(|(k,_)|!numeric(&k[0])){return Ok(None);}groups.sort_by_key(|(k,_)|k[0].as_i64().unwrap());if matches!(order,Order::NumericDescending){groups.reverse();}}}
  for ((key,rows),expected) in groups.into_iter().zip(want){out.push(Group{key,rows,expected:expected.clone(),example});}
 }
 let distinct_keys=out.iter().map(|g|json!(g.key).to_string()).collect::<BTreeSet<_>>().len();let sizes=out.iter().map(|g|g.rows.len()).collect::<BTreeSet<_>>().len();
 if out.len()<4||!combined||counts.len()<2&&distinct_keys<2&&sizes<2{return Ok(None);}Ok(Some(out))
}
fn seed_fields(groups:&[Group])->Vec<Measure>{
 let mut paths=BTreeSet::new();fields(&groups[0].rows[0],"",&mut paths);let mut out=vec![];
 for p in paths.into_iter().take(24){let Some(values)=groups.iter().map(|g|g.rows.iter().map(|x|x.pointer(&p).filter(|v|scalar(v)).cloned()).collect::<Option<Vec<_>>>()).collect::<Option<Vec<_>>>()else{continue;};out.push(Measure{code:pget(v("measure_row"),&p),values,cost:1+usize::from(!p.is_empty())});}
 out
}
fn row_numeric(op:&str,a:i64,b:i64)->Option<i64>{match op{"add"=>a.checked_add(b),"sub"=>a.checked_sub(b),"mul"=>a.checked_mul(b),"div"=>a.checked_div(b),"rem"=>a.checked_rem_euclid(b),_=>None}}
fn expand_measures(mut rows:Vec<Measure>,objective:&str,m:&mut Meter)->Result<Vec<Measure>,String>{
 let mut base=rows.clone();let prose=objective.split('{').next().unwrap_or(objective).to_ascii_lowercase();let original_tokens=prose.split(|c:char|!c.is_alphanumeric()&&c!='-'&&c!='_').filter(|x|!x.is_empty()).collect::<BTreeSet<_>>();
 let desired=super::super::repository_autodiscovery::words(&prose);
 base.sort_by_key(|a|(std::cmp::Reverse(super::super::repository_autodiscovery::words(a.code["path"].as_str().unwrap_or("")).intersection(&desired).count()),a.cost,a.code.to_string()));
 let mut seen=rows.iter().map(|a|json!(a.values).to_string()).collect::<BTreeSet<_>>();
 let n=base.iter().map(|t|t.values.iter().map(Vec::len).sum::<usize>()).next().unwrap_or(0);
 let add=|rows:&mut Vec<Measure>,seen:&mut BTreeSet<String>,q:Measure|{if rows.len()<64&&seen.insert(json!(q.values).to_string()){rows.push(q);}};
 for a in base.iter().filter(|a|a.values.iter().flatten().all(numeric)).take(8){
  for z in base.iter().filter(|a|a.values.iter().flatten().all(numeric)).take(8){for op in ["add","sub","mul"]{
   if rows.len()>=40{break;}if matches!(op,"add"|"mul")&&a.code.to_string()>z.code.to_string(){continue;}if !m.charge(n.max(1))?{return Ok(rows);}
   let values=a.values.iter().zip(&z.values).map(|(ag,zg)|ag.iter().zip(zg).map(|(x,y)|row_numeric(op,x.as_i64()?,y.as_i64()?).map(|v|json!(v))).collect::<Option<Vec<_>>>()).collect::<Option<Vec<_>>>();
   if let Some(values)=values{add(&mut rows,&mut seen,Measure{code:int(op,a.code.clone(),z.code.clone()),values,cost:a.cost+z.cost+1});}
  }}
 }
 for a in &base{
  let is_integer=a.values.iter().flatten().all(numeric);
  let distinct=a.values.iter().flatten().map(Value::to_string).collect::<BTreeSet<_>>();
  let mut constants=vec![json!(0),json!(1),json!(true),json!(false)];
  for value in distinct.iter().take(16){if let Ok(x)=serde_json::from_str::<Value>(value){let label=x.as_str().map(str::to_lowercase).unwrap_or_else(||x.to_string());if original_tokens.contains(label.as_str()){constants.push(x);}}}
  for literal in constants{for oper in if is_integer&&numeric(&literal){vec!["eq","ne","lt","le","gt","ge"]}else{vec!["eq","ne"]}{
   if rows.len()>=64{return Ok(rows);}if !m.charge(n.max(1))?{return Ok(rows);}
   let values=a.values.iter().map(|group|group.iter().map(|x|Some(json!(match oper{"eq"=>x==&literal,"ne"=>x!=&literal,"lt"=>x.as_i64()?<literal.as_i64()?,"le"=>x.as_i64()?<=literal.as_i64()?,"gt"=>x.as_i64()?>literal.as_i64()?,"ge"=>x.as_i64()?>=literal.as_i64()?,_=>return None}))).collect::<Option<Vec<_>>>()).collect::<Option<Vec<_>>>();
   if let Some(values)=values{add(&mut rows,&mut seen,Measure{code:cmp(oper,a.code.clone(),c(literal.clone())),values,cost:a.cost+2});}
  }}
 }
 Ok(rows)
}

type Bank=BTreeMap<String,Aggregate>;
fn retain(bank:&mut Bank,t:Aggregate,targets:&BTreeSet<String>){
 let pin=key(&t.values);if let Some(old)=bank.get_mut(&pin){if t.cost<old.cost{*old=t;}else if t.cost==old.cost&&t.code!=old.code&&!old.alternatives.contains(&t.code)&&old.alternatives.len()<3{old.alternatives.push(t.code);}return;}
 if bank.len()>=256{if !targets.contains(&pin){return;}let removable=bank.iter().filter(|(k,_)|!targets.contains(*k)).max_by_key(|(_,t)|t.cost).map(|(k,_)|k.clone());let Some(r)=removable else{return;};bank.remove(&r);}
 bank.insert(pin,t);
}
fn target_paths(values:&[Value],out:&mut Vec<Vec<Value>>){out.push(values.to_vec());if let Some(o)=values[0].as_object(){for k in o.keys(){if values.iter().all(|x|x.get(k).is_some()){target_paths(&values.iter().map(|x|x[k].clone()).collect::<Vec<_>>(),out);}}}}
fn aggregates(groups:&[Group],measures:&[Measure],keys:&[String],inputs:&[Value],targets:&BTreeSet<String>,m:&mut Meter)->Result<Bank,String>{
 let mut bank=Bank::new();let rows=g(v("aggregate_group"),"/rows");let group_key=g(v("aggregate_group"),"/key");
 let mut insert=|code:Value,values:Vec<Value>,cost:usize|retain(&mut bank,Aggregate{code,values,cost,alternatives:vec![]},targets);
 insert(group_key.clone(),groups.iter().map(|g|json!(g.key)).collect(),1);
 for i in 0..keys.len(){insert(at(group_key.clone(),c(json!(i))),groups.iter().map(|g|g.key[i].clone()).collect(),2);}
 insert(len(rows.clone()),groups.iter().map(|g|json!(g.rows.len())).collect(),2);
 for literal in [json!(0),json!(1),json!(-1),json!(false),json!(true),Value::Null,json!([])]{insert(c(literal.clone()),vec![literal;groups.len()],1);}
 let mut paths=BTreeSet::new();fields(&inputs[0],"",&mut paths);
 for p in paths.into_iter().take(32){if let Some(v)=groups.iter().map(|g|inputs[g.example].pointer(&p).filter(|v|scalar(v)).cloned()).collect::<Option<Vec<_>>>(){insert(json!({"op":"input","path":p}),v,1);}}
 for a in measures{
  let total=a.values.iter().map(Vec::len).sum::<usize>();if !m.charge(total.max(1))?{break;}
  let projected=map(rows.clone(),"measure_row",a.code.clone());
  insert(projected.clone(),a.values.iter().map(|x|json!(x)).collect(),a.cost+2);
  insert(at(projected.clone(),c(json!(0))),a.values.iter().map(|x|x[0].clone()).collect(),a.cost+3);
  insert(at(projected.clone(),int("sub",len(projected.clone()),c(json!(1)))),a.values.iter().map(|x|x.last().unwrap().clone()).collect(),a.cost+4);
  let unique=fold(projected.clone(),arr(vec![]),"distinct_item","distinct_acc",iff(cmp("in",v("distinct_item"),v("distinct_acc")),v("distinct_acc"),cat(v("distinct_acc"),arr(vec![v("distinct_item")]))));
  let distinct=a.values.iter().map(|group|{let mut seen=BTreeSet::new();group.iter().filter(|x|seen.insert(x.to_string())).cloned().collect::<Vec<_>>()}).collect::<Vec<_>>();
  insert(unique.clone(),distinct.iter().map(|x|json!(x)).collect(),a.cost+5);insert(len(unique),distinct.iter().map(|x|json!(x.len())).collect(),a.cost+6);
  if a.values.iter().flatten().all(numeric){
   if let Some(values)=a.values.iter().map(|group|group.iter().try_fold(0i64,|sum,x|sum.checked_add(x.as_i64()?)).map(|n|json!(n))).collect::<Option<Vec<_>>>(){
    insert(fold(projected.clone(),c(json!(0)),"numeric_item","numeric_acc",int("add",v("numeric_acc"),v("numeric_item"))),values,a.cost+4);
   }
   for (op,minimum) in [("lt",true),("gt",false)]{
    let values=a.values.iter().map(|x|json!(if minimum{x.iter().map(|n|n.as_i64().unwrap()).min().unwrap()}else{x.iter().map(|n|n.as_i64().unwrap()).max().unwrap()})).collect();
    insert(fold(projected.clone(),at(projected.clone(),c(json!(0))),"extremum_item","extremum_acc",iff(cmp(op,v("extremum_item"),v("extremum_acc")),v("extremum_item"),v("extremum_acc"))),values,a.cost+5);
   }
  }
  if a.values.iter().flatten().all(Value::is_boolean){
   let true_rows=filter(projected.clone(),"bool_measure","bool_position",v("bool_measure"));
   insert(len(true_rows),a.values.iter().map(|x|json!(x.iter().filter(|v|**v==true).count())).collect(),a.cost+4);
   for (op,seed) in [("and",true),("or",false)]{
    let code=json!({"op":op,"items":[v("bool_acc"),v("bool_item")]});
    insert(fold(projected.clone(),c(json!(seed)),"bool_item","bool_acc",code),a.values.iter().map(|x|json!(if seed{x.iter().all(|v|v==&true)}else{x.iter().any(|v|v==&true)})).collect(),a.cost+3);
   }
  }
 }
 Ok(bank)
}
fn direct(bank:&Bank,want:&[Value],m:&mut Meter)->Result<Option<Aggregate>,String>{
 let mut best=bank.get(&key(want)).cloned();
 if want.iter().all(numeric)&&best.as_ref().is_none_or(|x|x.cost>3){
  let terms=bank.values().filter(|t|t.values.iter().all(numeric)).collect::<Vec<_>>();
  let mut ordered=terms;ordered.sort_by_key(|t|(t.cost,t.code.to_string()));ordered.truncate(80);
  for a in &ordered{for op in ["add","sub","mul"]{if !m.charge(want.len().max(1))?{return Ok(best);}
   let required=a.values.iter().zip(want).map(|(x,y)|{let (x,y)=(x.as_i64()?,y.as_i64()?);match op{"add"=>y.checked_sub(x),"sub"=>x.checked_sub(y),"mul" if x!=0&&y.checked_rem(x)==Some(0)=>y.checked_div(x),_=>None}.map(|z|json!(z))}).collect::<Option<Vec<_>>>();
   let Some(required)=required else{continue;};let Some(z)=bank.get(&key(&required))else{continue;};if matches!(op,"add"|"mul")&&a.code.to_string()>z.code.to_string(){continue;}
   let cost=1+a.cost+z.cost;let code=int(op,a.code.clone(),z.code.clone());let candidate=Aggregate{code:code.clone(),values:want.to_vec(),cost,alternatives:vec![]};
   if best.as_ref().is_none_or(|old|cost<old.cost){best=Some(candidate);}else if let Some(old)=&mut best{if cost==old.cost&&code!=old.code&&!old.alternatives.contains(&code)&&old.alternatives.len()<3{old.alternatives.push(code);}}
  }}
  for a in &ordered{for z in &ordered{let cost=1+a.cost+z.cost;if best.as_ref().is_some_and(|x|x.cost<cost){continue;}
   for op in ["div","rem"]{if !m.charge(want.len().max(1))?{return Ok(best);}
    let exact=a.values.iter().zip(&z.values).zip(want).all(|((x,y),w)|row_numeric(op,x.as_i64().unwrap(),y.as_i64().unwrap())==w.as_i64());if !exact{continue;}
    let code=int(op,a.code.clone(),z.code.clone());let candidate=Aggregate{code:code.clone(),values:want.to_vec(),cost,alternatives:vec![]};
    if best.as_ref().is_none_or(|old|cost<old.cost){best=Some(candidate);}else if let Some(old)=&mut best{if cost==old.cost&&code!=old.code&&!old.alternatives.contains(&code)&&old.alternatives.len()<3{old.alternatives.push(code);}}
   }
  }}
 }
 if let Some(o)=want.first().and_then(Value::as_object){if want.iter().all(|x|x.as_object().is_some_and(|p|p.keys().eq(o.keys()))){
  let mut fields=BTreeMap::new();let mut alternatives=vec![];let mut cost=1;
  for k in o.keys(){let values=want.iter().map(|v|v[k].clone()).collect::<Vec<_>>();let Some(t)=direct(bank,&values,m)?else{return Ok(best);};cost+=t.cost;fields.insert(k.clone(),t.code);alternatives.extend(t.alternatives.into_iter().map(|v|(k.clone(),v)));}
  let candidate=Aggregate{code:json!({"op":"record","fields":fields}),values:want.to_vec(),cost,alternatives:alternatives.into_iter().take(3).map(|(k,v)|{let mut f=fields.clone();f.insert(k,v);json!({"op":"record","fields":f})}).collect()};
  if best.as_ref().is_none_or(|x|x.cost>candidate.cost){best=Some(candidate);}
 }}
 Ok(best)
}
fn compile_group(base:Value,keys:&[String],order:Order,body:Value)->Value{
 let key=arr(keys.iter().map(|p|pget(v("relation_row"),p)).collect());let current=v("relation_groups");
 let groups=filter(current.clone(),"keyed_group","group_index",cmp("eq",g(v("keyed_group"),"/key"),v("row_key")));
 let updated=map(current.clone(),"keyed_group",iff(cmp("eq",g(v("keyed_group"),"/key"),v("row_key")),rec(vec![("key",v("row_key")),("rows",cat(g(v("keyed_group"),"/rows"),arr(vec![v("relation_row")])))]),v("keyed_group")));
 let append=cat(current.clone(),arr(vec![rec(vec![("key",v("row_key")),("rows",arr(vec![v("relation_row")]))])]));
 let partition=fold(base,arr(vec![]),"relation_row","relation_groups",bind(vec![("row_key",key)],iff(cmp("gt",len(groups),c(json!(0))),updated,append)));
 let sorted=match order{Order::Encounter=>partition,Order::Reverse=>fold(partition,arr(vec![]),"reverse_group","reverse_groups",cat(arr(vec![v("reverse_group")]),v("reverse_groups"))),Order::NumericAscending|Order::NumericDescending=>{
  let sorted=json!({"op":"sort","value":partition,"order":"numeric","key":at(g(v("item"),"/key"),c(json!(0)))});
  if matches!(order,Order::NumericDescending){fold(sorted,arr(vec![]),"reverse_group","reverse_groups",cat(arr(vec![v("reverse_group")]),v("reverse_groups")))}else{sorted}
 }};
 map(sorted,"aggregate_group",body)
}
fn order_penalty(order:Order,objective:&str)->usize{
 let prose=objective.split('{').next().unwrap_or(objective).to_ascii_lowercase();let words=super::super::repository_autodiscovery::words(&prose);
 if words.contains("descending"){if order==Order::NumericDescending{0}else{3}}
 else if words.contains("ascending")||words.contains("sorted"){if order==Order::NumericAscending{0}else{3}}
 else if words.contains("reverse"){if order==Order::Reverse{0}else{3}}
 else if order==Order::Encounter{0}else{2}
}
fn key_support(groups:&[Group],key_fields:&[String])->usize{
 let mut paths=BTreeSet::new();fields(&groups[0].expected,"",&mut paths);let mut score=0;
 for i in 0..key_fields.len(){for p in &paths{if groups.iter().all(|g|g.expected.pointer(p)==Some(&g.key[i])){
  score+=100+usize::from(p.rsplit('/').next()==key_fields[i].rsplit('/').next())*20;break;
 }}}
 score
}
struct GroupPlan<'a>{base:&'a Term,target:&'a Vec<Value>,keys:Vec<String>,order:Order,groups:Vec<Group>,score:usize}
pub(super) fn expand(pool:&mut BTreeMap<String,Term>,inputs:&[Value],outputs:&[Value],objective:&str,limit:usize,work:usize,cancel:&AtomicBool)->Result<usize,String>{
 let targets=target_arrays(outputs);if targets.is_empty(){return Ok(0);}let mut meter=Meter{left:work,c:cancel};
 let mut bases=pool.values().filter(|t|t.values.iter().all(Value::is_array)&&t.values.iter().flat_map(|v|v.as_array().unwrap()).any(|v|v.is_object()||scalar(v))).cloned().collect::<Vec<_>>();
 bases.sort_by_key(|t|(t.cost,t.code.to_string()));bases.truncate(8);
 // Cheap cardinality and group-key agreement precede expensive measure
 // algebra. Keep competing actual source partitions, not a single guessed
 // relation role; allocate bounded work among their ranked hypotheses.
 let initial=work/3;let mut partition_meter=Meter{left:initial,c:cancel};let mut plans=vec![];
 'partitions:for base in &bases{let all=base.values.iter().flat_map(|v|v.as_array().unwrap()).collect::<Vec<_>>();if all.len()<4||all.len()>4096{continue;}
  let mut paths=BTreeSet::new();fields(all[0],"",&mut paths);let mut keys=paths.into_iter().filter(|p|all.iter().all(|v|v.pointer(p).is_some_and(scalar))).take(12).map(|p|vec![p]).collect::<Vec<_>>();
  let singles=keys.clone();for i in 0..singles.len(){for j in i+1..singles.len(){keys.push(vec![singles[i][0].clone(),singles[j][0].clone()]);}}
  for target in &targets{for key_fields in &keys{for order in [Order::Encounter,Order::Reverse,Order::NumericAscending,Order::NumericDescending]{
   if partition_meter.left==0{break 'partitions;}let Some(groups)=grouped(base,target,key_fields,order,&mut partition_meter)?else{continue;};
   let score=key_support(&groups,key_fields);
   if plans.iter().any(|p:&GroupPlan|p.base.code==base.code&&p.target==target&&p.keys.as_slice()==key_fields.as_slice()&&p.order==order){continue;}
   plans.push(GroupPlan{base,target,keys:key_fields.clone(),order,groups,score});
   plans.sort_by_key(|p|(std::cmp::Reverse(p.score),p.keys.len(),order_penalty(p.order,objective),p.base.cost,p.keys.clone()));plans.truncate(8);
  }}}
 }
 meter.left=meter.left.saturating_sub(initial-partition_meter.left);
 let total=plans.len();for (i,plan) in plans.into_iter().enumerate(){if meter.left==0{break;}let share=(meter.left/(total-i).min(3)).max(1);let mut local=Meter{left:share,c:cancel};
  let GroupPlan{base,target,keys:key_fields,order,groups,..}=plan;
  let wanted=groups.iter().map(|g|g.expected.clone()).collect::<Vec<_>>();let mut tw=vec![];target_paths(&wanted,&mut tw);let target_keys=tw.iter().map(|v|key(v)).collect::<BTreeSet<_>>();
  // Reserve enough work for direct output solving; don't let measure
  // enumeration consume all of a promising partition's allocation.
  let measure_share=share/3;let mut measure_meter=Meter{left:measure_share,c:cancel};
  let measures=expand_measures(seed_fields(&groups),objective,&mut measure_meter)?;local.left-=measure_share-measure_meter.left;
  let aggregate_share=local.left/2;let mut aggregate_meter=Meter{left:aggregate_share,c:cancel};
  let bank=aggregates(&groups,&measures,&key_fields,inputs,&target_keys,&mut aggregate_meter)?;local.left-=aggregate_share-aggregate_meter.left;
  let body=direct(&bank,&wanted,&mut local)?;meter.left-=share-local.left;
  let Some(body)=body else{continue;};
  let code=compile_group(base.code.clone(),&key_fields,order,body.code.clone());
  let alternatives=body.alternatives.iter().map(|v|compile_group(base.code.clone(),&key_fields,order,v.clone())).chain(base.alternatives.iter().map(|v|compile_group(v.clone(),&key_fields,order,body.code.clone()))).take(4).collect::<Vec<_>>();
  let order_cost=order_penalty(order,objective);
  let term=Term{code,values:target.clone(),cost:base.cost+body.cost+key_fields.len()+5+order_cost,sources:base.sources.clone(),description:json!({"inventedIntrinsicMechanism":"typed keyed relational grouping and synthesized aggregate algebra","actualSourceRelation":base.description,"derivedGroupingKeyProjections":key_fields,"derivedGroupOrdering":format!("{order:?}"),"derivedLexicalAggregateBody":body.code,"actualObservedGroupCount":groups.len(),"actualScopedMeasureObservationClasses":bank.len(),"independentOriginalEvidenceUsed":false,"actualWholeNativeProgramReplayStillRequired":true}),ambiguous:base.ambiguous||!alternatives.is_empty(),alternatives};
  let pin=key(&term.values);if pool.len()>=limit&&!pool.contains_key(&pin){continue;}keep(pool,term,limit)?;
 }
 Ok(work-meter.left)
}
