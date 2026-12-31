//! Explore original source behavior where owner-authored tests are absent.
//! The exact typed source projection drives new boundary/pairwise inputs;
//! the original linked implementation, never a synthesized candidate,
//! supplies observed outputs. These are behavior observations, not proof
//! that the original implementation is correct.
use super::{analysis,digest,repository,required,resident_bytes};
use crate::cognition::continuation;
use serde_json::{json,Value};use std::{collections::{BTreeMap,BTreeSet},sync::atomic::{AtomicBool,Ordering}};
fn pin(q:&Value)->Result<String,String>{let mut identity=json!({"snapshot":required(q,"snapshot")?,"entries":required(q,"entries")?});for key in ["targetedObjectiveProbes","includeRepositoryAuthoredEvidence","sourceDerivedStructuralProbes","typedProbeCoverage","sourceAuthoredFitOnly"]{if let Some(value)=q.get(key){identity[key]=value.clone();}}if q["probeObjective"].as_str().is_some_and(|s|!s.trim().is_empty()){identity["probeObjective"]=q["probeObjective"].clone();}digest("control.repository.probe.source-input",&identity)}
fn suspended(state:&Value,blocker:Value)->Result<Value,String>{Ok(json!({"schema":"asterion.control.original-source-behavior-probes/1","state":"suspended","complete":false,"objectiveComplete":false,
"checkpoint":{"state":state,"digest":digest("control.repository.probe.cursor",state)?},"blocker":blocker,"progress":{"entry":state["index"],"input":state["at"],"stage":state["phase"],"observedEntries":state["reports"].as_array().map_or(0,Vec::len)},"publicationAuthorized":false,"externalEffectsAuthorized":false}))}
fn distinct(rows:&mut Vec<Value>,seen:&mut BTreeSet<String>,v:Value){if seen.insert(v.to_string()){rows.push(v);}}
fn check_mem(v:&Value,memory:u64)->Result<(),String>{let need=resident_bytes(v)?.saturating_mul(2);if need>memory{Err(format!("E_RESOURCE: source probe generation requires {need} bytes"))}else{Ok(())}}
fn samples(shape:&Value,literals:&[Value],memory:u64,depth:usize,c:&AtomicBool)->Result<Vec<Value>,String>{
 if c.load(Ordering::Acquire){return Err("E_CANCELLED: original source probe values".into());}if depth>256{return Err("E_RESOURCE: original source probe shape nesting".into());}
 let mut out=vec![];let mut seen=BTreeSet::new();let mut used=0u64;
 macro_rules! admit{($value:expr)=>{{let value:Value=$value;let key=value.to_string();if !seen.contains(&key){
  let charge=resident_bytes(&value)?.saturating_mul(2).saturating_add(key.capacity()as u64).saturating_add(160);
  used=used.saturating_add(charge);if used>memory{return Err(format!("E_RESOURCE: source probe generation requires at least {used} bytes"));}
  seen.insert(key);out.push(value);
 }}}}
 match shape["kind"].as_str(){
  Some("integer")=>{let min=shape["minimum"].as_i64().unwrap_or(i64::MIN);let max=shape["maximum"].as_i64().unwrap_or(i64::MAX);if min>max{return Err("E_TYPE: original integer projection".into());}
   for n in [0,1,-1,min,max,min.saturating_add(1),max.saturating_sub(1),min/2,max/2,2,-2,7,-7,42]{if n>=min&&n<=max{admit!(json!(n));}}},
  Some("unsignedInteger")=>{let min=shape["minimum"].as_u64().unwrap_or(0);let max=shape["maximum"].as_u64().unwrap_or(u64::MAX);for n in [0,1,2,min,max,min.saturating_add(1),max.saturating_sub(1),max/2,7,42]{if n>=min&&n<=max{admit!(json!(n));}}},
  Some("number")=>out=vec![json!(0),json!(1),json!(-1),json!(0.5),json!(-0.5),json!(1.25),json!(1000.0)],
  Some("boolean")=>out=vec![json!(false),json!(true)],
  Some("string")=>out=["","a","A"," ","αβ","hello world","line\nbreak"," punctuation! ","0123"].into_iter().map(|v|json!(v)).collect(),
  Some("null")=>out.push(Value::Null),
  Some("any")=>out=vec![Value::Null,json!(false),json!(true),json!(0),json!(-1),json!(1.25),json!(""),json!("value"),json!([]),json!([1,"value"]),json!({}),json!({"value":true})],
  Some("union")=>for shape in shape["options"].as_array().ok_or("E_TYPE: original union options")?{for value in samples(shape,literals,memory,depth+1,c)?{admit!(value);}},
  Some("array") if shape["length"].is_u64()=>{let n=shape["length"].as_u64().filter(|n|*n>0&&*n<=4096).ok_or("E_TYPE: exact original array size")? as usize;let values=samples(&shape["items"],literals,memory,depth+1,c)?;let first=values.first().ok_or("E_TYPE: fixed original array item domain empty")?;let base=vec![first.clone();n];admit!(json!(base));for value in &values{// Every admitted object was charged before growing the retained pairwise set.
 admit!(json!(vec![value.clone();n]));}for pos in (0..n).filter(|i|*i<8||*i+1==n){for value in &values{let mut row=base.clone();row[pos]=value.clone();admit!(json!(row));// Every admitted object was charged before growing the retained pairwise set.
 }}if values.len()>1{admit!(json!((0..n).map(|i|values[i%values.len()].clone()).collect::<Vec<_>>()));}},
  Some("array")=>{let data=samples(&shape["items"],literals,memory,depth+1,c)?;out.push(json!([]));for value in &data{admit!(json!([value]));}
   if let Some(first)=data.first(){for value in &data{admit!(json!([first,value]));admit!(json!([value,first]));admit!(json!([value,value]));}}
   if data.len()>2{admit!(json!(data.iter().take(6).collect::<Vec<_>>()));admit!(json!(data.iter().rev().take(6).collect::<Vec<_>>()));}},
  Some("record")=>{
   let fields=shape["fields"].as_object().ok_or("E_TYPE: original record projection")?;let mut values=BTreeMap::new();let mut base=serde_json::Map::new();
   for (name,shape)in fields{let v=samples(shape,literals,memory,depth+1,c)?;let first=v.first().ok_or("E_TYPE: empty original record field domain")?;base.insert(name.clone(),first.clone());values.insert(name.clone(),v);}
   admit!(Value::Object(base.clone()));
   // Exact source optional lookup fields warrant omission probes separately
   // from their present null and non-null values. Always preserve nominal
   // declared record admission; do not omit required source witness keys.
   if let Some(optional)=shape["optionalFields"].as_array(){
    let mut all=base.clone();for name in optional.iter().filter_map(Value::as_str){let mut row=base.clone();row.remove(name);admit!(Value::Object(row));all.remove(name);}admit!(Value::Object(all));
   }
   // Vary every field boundary independently, then cover each pair of
   // fields at every generated value combination, not a single toy input.
   for (name,v) in &values{for x in v{let mut row=base.clone();row.insert(name.clone(),x.clone());admit!(Value::Object(row));}
    // Every admitted object was charged before growing the retained pairwise set.
 }
   let fields:Vec<_>=values.iter().collect();
   // Under a record field pair, every two distinct values result in a
   // distinct whole record. If even the smallest possible retained record
   // exceeds the grant for this subset, materializing the cross product
   // cannot help; report the mathematical lower bound before expanding it.
   let mut distinct_counts=vec![];for (_,domain)in &fields{
    distinct_counts.push(domain.iter().map(Value::to_string).collect::<BTreeSet<_>>().len()as u64);
   }
   let minimum_row=fields.iter().fold(1088u64,|sum,(k,_)|sum.saturating_add(320+k.len()as u64));
   for i in 0..fields.len(){for j in i+1..fields.len(){
    let lower=distinct_counts[i].saturating_mul(distinct_counts[j]).saturating_mul(minimum_row).saturating_mul(2);
    if lower>memory{return Err(format!("E_RESOURCE: original pairwise sample-domain lower bound {lower} bytes exceeds grant {memory}"));}
    for x in fields[i].1{for y in fields[j].1{if c.load(Ordering::Acquire){return Err("E_CANCELLED: source probe pair coverage".into());}
     let mut row=base.clone();row.insert(fields[i].0.clone(),x.clone());row.insert(fields[j].0.clone(),y.clone());admit!(Value::Object(row));
    }}// Every admitted object was charged before growing the retained pairwise set.

   }}
  },
  _=>return Err("E_UNSUPPORTED: original source does not establish a finite typed probe domain".into())
 }
 // Add exact scalar thresholds and branch labels observed in the original
 // linked program, alongside the generic boundaries. Type-check every
 // prospective value against its original input shape before execution.
 // Preserve finite boolean and record/array sampling; the recursion above
 // already propagates these source values to typed child fields.
 if matches!(shape["kind"].as_str(),Some("integer"|"unsignedInteger"|"number"|"string"|"any")){
  seen.extend(out.iter().map(Value::to_string));
  for original in literals{
   let mut candidates=vec![original.clone()];
   if let Some(value)=original.as_i64(){if let Some(n)=value.checked_sub(1){candidates.push(json!(n));}if let Some(n)=value.checked_add(1){candidates.push(json!(n));}}
   else if let Some(value)=original.as_u64(){if let Some(n)=value.checked_sub(1){candidates.push(json!(n));}if let Some(n)=value.checked_add(1){candidates.push(json!(n));}}
   else if let Some(value)=original.as_str(){if !value.is_empty(){candidates.push(json!(format!("{value}_")));}}
   for value in candidates{if super::source_projection::matches_value_shape(shape,&value)?{admit!(value);}}
  }
 }
 // Every admitted object was charged before growing the retained pairwise set.
 let retained=out.iter().try_fold(64u64,|sum,row|->Result<u64,String>{Ok(sum.saturating_add(resident_bytes(row)?))})?.saturating_mul(2);
 if retained>memory{return Err(format!("E_RESOURCE: original retained sample domain requires at least {retained} bytes"));}Ok(out)
}
pub(super) fn original_literals(program:&Value,c:&AtomicBool)->Result<Vec<Value>,String>{
 let (nodes,_)=analysis::inspect_nodes(program,None)?;let mut values=vec![];let mut seen=BTreeSet::new();
 for node in nodes{if c.load(Ordering::Acquire){return Err("E_CANCELLED: original source literal discovery".into());}
  if node.operation=="const"{let v=&program.pointer(&node.path).ok_or("E_INVARIANT: original source literal")?["value"];
   if v.is_boolean()||v.is_string()||v.is_number()||v.is_null(){distinct(&mut values,&mut seen,v.clone());}
  }
 }Ok(values)
}
pub(super) fn typed_input_samples(projection:&Value,program:&Value,memory:u64,c:&AtomicBool)->Result<Vec<Value>,String>{
 super::source_projection::validate(projection)?;let literals=original_literals(program,c)?;
 samples(&projection["shape"],&literals,memory,0,c)
}
/// A diagnostic explicitly targeted at original requirements need not
/// rebuild the entire pairwise behavioral domain. Construct one typed
/// seed and let the existing condition solver derive feasible witnesses
/// and exact boundary points before source execution. This does not claim
/// unconstrained behavior coverage and is never the default repair dataset.
fn objective_seed(shape:&Value,literals:&[Value],memory:u64,c:&AtomicBool)->Result<Value,String>{
 if shape["kind"]=="record"{let mut fields=serde_json::Map::new();for(name,child)in shape["fields"].as_object().ok_or("E_TYPE: objective seed record fields")?{fields.insert(name.clone(),objective_seed(child,literals,memory,c)?);}return Ok(Value::Object(fields));}
 samples(shape,literals,memory,0,c)?.into_iter().next().ok_or("E_TYPE: empty typed source objective seed".into())
}
/// A fully declared structural source type already establishes a useful
/// prospective input domain, even if code provenance only observed the
/// first array field. Build shape-complete typed variations without expanding
/// the entire nested Cartesian domain or fabricating intended requirements.
/// Detect compositions whose independent full field products recursively
/// expand inside another variable-size input collection. A finite set of
/// representatives does not imply exhaustive behavior of an unbounded type.
fn nested_collections(shape:&Value,collections:usize)->bool{
 match shape["kind"].as_str(){
  Some("array")=>{let dynamic=usize::from(shape["length"].is_null());collections+dynamic>1||nested_collections(&shape["items"],collections+dynamic)},
  Some("record")=>shape["fields"].as_object().is_some_and(|fs|fs.values().any(|f|nested_collections(f,collections))),
  Some("union")=>shape["options"].as_array().is_some_and(|fs|fs.iter().any(|f|nested_collections(f,collections))),_=>false,
 }
}
fn typed_source_strategy(language:&Value,contracts_empty:bool,structural:bool,targeted:bool,shape:&Value,policy:&str)->Result<(bool,bool,bool),String>{
 if !matches!(policy,"automatic"|"representative"|"expanded-pairwise"){return Err("E_INPUT: typedProbeCoverage must be automatic, representative or expanded-pairwise".into());}
 let trusted=contracts_empty&&structural&&matches!(language.as_str(),Some("typescript"|"c"|"cpp"));
 let nested=nested_collections(shape,0);let representative=trusted&&match policy{"representative"=>true,"expanded-pairwise"=>false,_=>targeted||nested};Ok((trusted,nested,representative))
}
fn representative_typed(shape:&Value,literals:&[Value],memory:u64,c:&AtomicBool,depth:usize)->Result<Vec<Value>,String>{
 if c.load(Ordering::Acquire){return Err("E_CANCELLED: typed original structural source witnesses".into());}if depth>128{return Err("E_RESOURCE: typed structural source shape nesting".into());}
 let mut rows=vec![];let mut seen=BTreeSet::new();let max_rows=128usize;let mut used=0u64;
 let mut add=|value:Value|->Result<(),String>{if rows.len()>=max_rows{return Ok(());}if !super::source_projection::matches_value_shape(shape,&value)?{return Ok(());}let key=value.to_string();if !seen.insert(key){return Ok(());}let cost=resident_bytes(&value)?.saturating_mul(4);if used.saturating_add(cost)<=memory/4{used=used.saturating_add(cost);rows.push(value);}Ok(())};
 match shape["kind"].as_str(){
  Some("record")=>{let fields=shape["fields"].as_object().ok_or("E_TYPE: original typed structural fields")?;let mut base=serde_json::Map::new();let mut domains=vec![];
   for(name,field)in fields{let values=representative_typed(field,literals,memory,c,depth+1)?;let first=values.first().ok_or("E_TYPE: typed source field has no representative")?;if !super::source_projection::record_field_optional(shape,name){base.insert(name.clone(),first.clone());}domains.push((name,values));}
   add(json!(base))?;
   // First preserve coverage of every field and both presence/absence
   // before widening pairwise combinations.
   let per_field=if domains.len()==1{max_rows-1}else{(max_rows/2/domains.len().max(1)).clamp(4,24)};
   for (name,values)in &domains{for value in values.iter().take(per_field){let mut r=base.clone();r.insert((*name).clone(),value.clone());add(Value::Object(r))?;}}
   for(i,(name,values))in domains.iter().enumerate(){for(other,alternates)in domains.iter().skip(i+1){for a in values.iter().take(3){for b in alternates.iter().take(3){let mut r=base.clone();r.insert((*name).clone(),a.clone());r.insert((*other).clone(),b.clone());add(Value::Object(r))?;}}}}
  },Some("array")=>{let values=representative_typed(&shape["items"],literals,memory,c,depth+1)?;let first=values.first().ok_or("E_TYPE: original typed collection item representative")?;
   if let Some(size)=shape["length"].as_u64(){let n=size as usize;let base=vec![first.clone();n];add(json!(base))?;for value in values.iter().take(12){for pos in [0,n/2,n.saturating_sub(1)]{let mut row=base.clone();if pos<n{row[pos]=value.clone();}add(json!(row))?;}add(json!(vec![value.clone();n]))?;}add(json!((0..n).map(|i|values[i%values.len()].clone()).collect::<Vec<_>>()))?;}
   else{add(json!([]))?;for value in values.iter().take(32){add(json!([value]))?;add(json!([value,first]))?;add(json!([first,value]))?;}add(json!(values.iter().take(8).collect::<Vec<_>>()))?;}
  },_=>for value in samples(shape,literals,memory,depth+1,c)?.into_iter().take(32){add(value)?;}
 }drop(add);if rows.is_empty(){return Err("E_RESOURCE: typed source representative shape exceeds available memory".into())}Ok(rows)
}
pub(super) fn probes(shape:&Value,identity:&Value,literals:&[Value],memory:u64,c:&AtomicBool)->Result<Vec<Value>,String>{
 let raw=samples(shape,literals,memory,0,c)?;let mut rows=vec![];
 for input in raw{let id=digest("control.repository.probe.original-input",&json!({"identity":identity,"input":input}))?;rows.push((id,input));}
 rows.sort_by(|a,b|a.0.cmp(&b.0));let n=rows.len();let result=rows.into_iter().enumerate().map(|(i,(id,input))|{
  let part=if n<4{"finite-domain-probe"}else{match i%4{0|1=>"fit",2=>"candidate-selection",_=>"final-evaluation"}};
  json!({"id":id,"input":input,"partition":part,"independentlyAuthored":false,"observedOriginalSource":true})
 }).collect::<Vec<_>>();check_mem(&json!(result),memory)?;Ok(result)
}
// Construct satisfying conjunctions and exact in-condition boundary witnesses
// from the declared objective before observing any source output. Pairwise
// generic sampling alone cannot guarantee either property.
fn field_shape<'a>(shape:&'a Value,path:&[Value])->Option<&'a Value>{
 let mut node=shape;for key in path{node=node["fields"].get(key.as_str()?)?;}Some(node)
}
fn assign_field(input:&mut Value,path:&[Value],value:Value)->Option<()>{
 let (last,parents)=path.split_last()?;let mut node=input;for key in parents{node=node.get_mut(key.as_str()?)?;}
 node.as_object_mut()?.insert(last.as_str()?.to_owned(),value);Some(())
}
fn remove_field(input:&mut Value,path:&[Value])->Option<()>{
 let (last,parents)=path.split_last()?;let mut node=input;for key in parents{let Some(next)=node.get_mut(key.as_str()?)else{return Some(());};node=next;}
 node.as_object_mut()?.remove(last.as_str()?);Some(())
}
fn condition_value_matches(condition:&Value,value:&Value)->bool{
 super::repository_probe_objective::condition_with_source_policy(condition,value,&condition["value"])
}
fn boundary_values(condition:&Value)->Vec<Value>{
 let value=&condition["value"];
 if condition["numericPolicy"]=="finite-ecmascript-number"{
  let Some(num)=value.as_f64().filter(|n|n.is_finite())else{return vec![]};let candidates=match condition["operator"].as_str(){Some("eq"|"ge"|"le")=>vec![num],Some("gt")=>vec![num.next_up(),num+1.],Some("lt")=>vec![num.next_down(),num-1.],Some("ne")=>vec![num.next_down(),num.next_up(),num-1.,num+1.],_=>vec![]};
  return candidates.into_iter().filter(|n|n.is_finite()).map(|n|json!(n)).filter(|n|condition_value_matches(condition,n)).collect();}
 match condition["operator"].as_str(){
  Some("eq"|"ge"|"le")=>vec![value.clone()],
  Some("gt")=>value.as_i64().and_then(|n|n.checked_add(1)).map(|n|json!(n)).into_iter().collect(),
  Some("lt")=>value.as_i64().and_then(|n|n.checked_sub(1)).map(|n|json!(n)).into_iter().collect(),
  Some("ne")=>if let Some(n)=value.as_i64(){[n.checked_sub(1),n.checked_add(1)].into_iter().flatten().map(|n|json!(n)).collect()}
   else if let Some(b)=value.as_bool(){vec![json!(!b)]}else if let Some(s)=value.as_str(){vec![json!(format!("{s}_"))]}else{vec![]},
  _=>vec![]
 }
}
fn allocate_witness(rows:&mut Vec<Value>,identity:&Value,input:Value,contract:&Value,condition:Option<&Value>)->Result<(),String>{
 let id=digest("control.repository.probe.original-input",&json!({"identity":identity,"input":input}))?;
 let allocation=json!({"origin":if condition.is_some(){"original declared condition boundary witness before source execution"}else{"original declared condition witness before source execution"},"contractId":contract["id"],"condition":condition,"independentlyAuthored":false});
 let index=match rows.iter().position(|row|row["id"]==id){
  Some(i)=>i,None=>{rows.push(json!({"id":id,"input":input,"partition":"fit","originalProspectivePartition":"objective-witness","independentlyAuthored":false,"observedOriginalSource":true}));rows.len()-1}
 };
 let row=&mut rows[index];
 if !matches!(row["partition"].as_str(),Some("fit"|"finite-domain-probe")){
  row["originalProspectivePartition"]=row["partition"].clone();row["partition"]=json!("fit");
 }
 if row["coverageAllocation"].is_null(){row["coverageAllocation"]=allocation;}else{
  if row["additionalCoverageAllocations"].is_null(){row["additionalCoverageAllocations"]=json!([]);}
  row["additionalCoverageAllocations"].as_array_mut().ok_or("E_INVARIANT: objective witness allocation")?.push(allocation);
 }
 Ok(())
}
// A relational objective may couple source fields, so independently
// selecting each field's first value is not a satisfying witness. Search the
// finite representative typed domains with incremental constraint checks.
fn relational_witness(default:&Value,projection:&Value,conditions:&[Value],literals:&[Value],fixed:Option<(&Value,Value)>,memory:u64,c:&AtomicBool)->Result<Option<Value>,String>{
 let mut initial=default.clone();
 // Missing keys are structural facts, not synthetic null scalar values.
 // Reject a relational group that simultaneously needs a missing key's value.
 for absent in conditions.iter().filter(|v|v["operator"]=="absent"){
  let path=&absent["path"];
  if conditions.iter().any(|other|other["operator"]!="absent"&&(&other["path"]==path||other["valueExpression"]["path"]==*path)){return Ok(None);}
  let Some(keys)=path.as_array()else{return Ok(None);};if remove_field(&mut initial,keys).is_none(){return Ok(None);}
 }
 let active=conditions.iter().filter(|v|v["operator"]!="absent").cloned().collect::<Vec<_>>();let conditions=&active;
 let mut paths=BTreeMap::<String,Value>::new();let mut degree=BTreeMap::<String,usize>::new();
 for cond in conditions{
  for path in std::iter::once(&cond["path"]).chain(cond.get("valueExpression").map(|v|&v["path"])){
   let key=path.to_string();paths.entry(key.clone()).or_insert_with(||path.clone());*degree.entry(key).or_default()+=1;
  }
 }
 let mut domains=vec![];
 for (key,path)in paths{
  let Some(p)=path.as_array()else{return Err("E_INVARIANT: relational objective field path".into());};
  let Some(shape)=field_shape(&projection["shape"],p)else{return Ok(None);};
  let values=if let Some((wanted,value))=&fixed{if *wanted==&path{
   if !super::source_projection::matches_value_shape(shape,value)?{return Ok(None);}vec![value.clone()]
  }else{samples(shape,literals,memory,0,c)?}}else{samples(shape,literals,memory,0,c)?};
  let values=values.into_iter().filter(|v|conditions.iter().filter(|r|r["path"]==path&&r.get("valueExpression").is_none()).all(|r|condition_value_matches(r,v))).collect::<Vec<_>>();
  if values.is_empty(){return Ok(None);}
  domains.push((key,path,values));
 }
 domains.sort_by(|a,b|a.2.len().cmp(&b.2.len()).then_with(||degree[&b.0].cmp(&degree[&a.0])).then_with(||a.0.cmp(&b.0)));
 let size=resident_bytes(&json!(domains))?.saturating_mul(2);if size>memory{return Err(format!("E_RESOURCE: relational objective witness domains require {size} bytes"));}
 let mut input=initial;let mut assigned=BTreeSet::<String>::new();let mut positions=vec![0usize;domains.len()];let mut at=0usize;
 loop{
  if c.load(Ordering::Acquire){return Err("E_CANCELLED: relational objective witness construction".into());}
  if at==domains.len(){return Ok(Some(input));}
  let (key,path,values)=&domains[at];
  if positions[at]>=values.len(){positions[at]=0;assigned.remove(key);if at==0{return Ok(None);}at-=1;assigned.remove(&domains[at].0);continue;}
  let value=values[positions[at]].clone();positions[at]+=1;
  if assign_field(&mut input,path.as_array().unwrap(),value).is_none(){return Ok(None);}assigned.insert(key.clone());
  let consistent=conditions.iter().all(|cond|{
   let ready=assigned.contains(&cond["path"].to_string())&&cond.get("valueExpression").is_none_or(|v|assigned.contains(&v["path"].to_string()));
   !ready||super::repository_probe_objective::condition_covers(cond,&input)
  });
  if consistent{at+=1;}else{assigned.remove(key);}
 }
}
fn value_at_path<'a>(input:&'a Value,path:&Value)->Option<&'a Value>{
 let mut node=input;for key in path.as_array()?{node=node.get(key.as_str()?)?;}Some(node)
}
fn objective_witnesses(rows:&mut Vec<Value>,projection:&Value,identity:&Value,contracts:&[Value],literals:&[Value],memory:u64,c:&AtomicBool)->Result<(),String>{
 let Some(default)=rows.first().map(|r|r["input"].clone())else{return Ok(());};
 for contract in contracts{
  if c.load(Ordering::Acquire){return Err("E_CANCELLED: objective boundary allocation".into());}
  let Some(conditions)=contract["contract"]["conditions"].as_array()else{continue;};
  let covers=|input:&Value|super::repository_probe_objective::covers(contract,input);
  if conditions.iter().any(|r|r.get("valueExpression").is_some()){
   let Some(baseline)=relational_witness(&default,projection,conditions,literals,None,memory,c)?else{continue;};
   if !covers(&baseline)||!super::source_projection::matches(projection,&baseline)?{continue;}
   if !rows.iter().any(|row|covers(&row["input"])&&matches!(row["partition"].as_str(),Some("fit"|"finite-domain-probe"))){
    let input=rows.iter().find(|row|covers(&row["input"])).map(|row|row["input"].clone()).unwrap_or_else(||baseline.clone());
    allocate_witness(rows,identity,input,contract,None)?;
   }
   for condition in conditions{
    let mut boundary=condition.clone();
    if let Some(expression)=condition.get("valueExpression"){let Some(value)=value_at_path(&baseline,&expression["path"])else{continue;};boundary["value"]=value.clone();}
    for value in boundary_values(&boundary){
     if let Some(input)=relational_witness(&baseline,projection,conditions,literals,Some((&condition["path"],value)),memory,c)?{
      if covers(&input)&&super::source_projection::matches(projection,&input)?{allocate_witness(rows,identity,input,contract,Some(condition))?;}
     }
    }
   }
   check_mem(&json!(rows),memory)?;continue;
  }
  let mut by_field:BTreeMap<Vec<String>,Vec<&Value>>=BTreeMap::new();
  for condition in conditions{
   let path=condition["path"].as_array().ok_or("E_INVARIANT: objective field path")?;
   by_field.entry(path.iter().map(|v|v.as_str().unwrap_or("").to_owned()).collect()).or_default().push(condition);
  }
  let mut baseline=default.clone();let mut feasible=true;
  for (key,group) in &by_field{
   let path=key.iter().cloned().map(Value::String).collect::<Vec<_>>();
   let Some(shape)=field_shape(&projection["shape"],&path)else{feasible=false;break;};
   if group.iter().any(|cond|cond["operator"]=="absent"){
    if group.iter().any(|cond|cond["operator"]!="absent")||remove_field(&mut baseline,&path).is_none(){feasible=false;break;}
    continue;
   }
   let available=samples(shape,literals,memory,0,c)?;
   let Some(value)=available.into_iter().find(|value|group.iter().all(|cond|condition_value_matches(cond,value)))else{feasible=false;break;};
   if assign_field(&mut baseline,&path,value).is_none(){feasible=false;break;}
  }
  if !feasible||!covers(&baseline)||!super::source_projection::matches(projection,&baseline)?{continue;}
  if !rows.iter().any(|row|covers(&row["input"])&&matches!(row["partition"].as_str(),Some("fit"|"finite-domain-probe"))){
   let input=rows.iter().find(|row|covers(&row["input"])).map(|row|row["input"].clone()).unwrap_or_else(||baseline.clone());
   allocate_witness(rows,identity,input,contract,None)?;
  }
  for condition in conditions{
   let path=condition["path"].as_array().ok_or("E_INVARIANT: objective boundary path")?;
   for value in boundary_values(condition){
    let mut input=baseline.clone();
    if assign_field(&mut input,path,value).is_some()&&covers(&input)&&super::source_projection::matches(projection,&input)?{
     allocate_witness(rows,identity,input,contract,Some(condition))?;
    }
   }
  }
  check_mem(&json!(rows),memory)?;
 }
 Ok(())
}
/// Add joint witnesses derived from a re-opened production reference's
/// exact input predicates. These are prospective typed input coordinates;
/// none contains an output label. Distinct reserved inputs remain reserved.
pub(super) fn source_predicate_witnesses(rows:&mut Vec<Value>,projection:&Value,identity:&Value,groups:&Value,literals:&[Value],memory:u64,c:&AtomicBool)->Result<(),String>{
 let Some(default)=rows.first().map(|r|r["input"].clone())else{return Ok(());};
 let mut seen=rows.iter().filter_map(|v|v["id"].as_str().map(str::to_owned)).collect::<BTreeSet<_>>();
 let mut retained=rows.iter().try_fold(0u64,|sum,row|->Result<u64,String>{Ok(sum.saturating_add(resident_bytes(row)?.saturating_mul(2)))})?;
 let mut admit=|input:Value,group:&Value,partition:&str|->Result<bool,String>{
  if !super::source_projection::matches(projection,&input)?{return Ok(false);}
  let id=digest("control.repository.probe.original-input",&json!({"identity":identity,"input":input}))?;
  if seen.contains(&id){return Ok(false);}
  let provenance=digest("control.repository.original-source-predicate-witness-group",group)?;
  let row=json!({"id":id,"input":input,"partition":partition,"independentlyAuthored":false,"observedOriginalSource":true,"actualProspectiveOriginalPredicateGroupDigest":provenance,"noExpectedOutputProvided":true});
  let cost=resident_bytes(&row)?.saturating_mul(2);if retained.saturating_add(cost)>memory{return Ok(false);}
  retained+=cost;seen.insert(id);rows.push(row);Ok(true)
 };
 for group in groups.as_array().into_iter().flatten(){
  if c.load(Ordering::Acquire){return Err("E_CANCELLED: production source relational witness allocation".into());}
  let Some(conditions)=group["conditions"].as_array().filter(|v|!v.is_empty())else{continue;};
  let seed=match relational_witness(&default,projection,conditions,literals,None,memory/4,c){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")=>continue,Err(e)=>return Err(e)};
  let Some(baseline)=seed else{continue;};
  if !conditions.iter().all(|cond|super::repository_probe_objective::condition_covers(cond,&baseline)){continue;}
  admit(baseline.clone(),group,"fit")?;
  // Re-solve the complete conjunction at every original scalar boundary,
  // rather than varying the fields independently and leaving it infeasible.
  for condition in conditions{
   let mut bound=condition.clone();if let Some(expression)=condition.get("valueExpression"){let Some(value)=value_at_path(&baseline,&expression["path"])else{continue;};bound["value"]=value.clone();}
   for value in boundary_values(&bound){let input=match relational_witness(&baseline,projection,conditions,literals,Some((&condition["path"],value)),memory/4,c){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")=>continue,Err(e)=>return Err(e)};
    if let Some(input)=input{if conditions.iter().all(|cond|super::repository_probe_objective::condition_covers(cond,&input)){let p=digest("control.repository.original-predicate-prospective-partition",&input)?;let partition=if p.as_bytes().last().is_some_and(|v|matches!(*v,b'0'..=b'7')){"candidate-selection"}else{"final-evaluation"};admit(input,group,partition)?;}}
   }
  }
 }
 Ok(())
}
/// A relative requirement is evaluated against independently observed
/// original source executions, not a guessed expected literal. Pair only
/// inputs whose exact typed reference transformation is representable.
fn allocate_reference_pairs(rows:&mut Vec<Value>,projection:&Value,identity:&Value,contracts:&[Value],memory:u64,c:&AtomicBool)->Result<(),String>{
 let relative=contracts.iter().filter(|r|r["contract"].get("expectedReferenceObservation").is_some()).collect::<Vec<_>>();if relative.is_empty(){return Ok(());}
 let mut ids=rows.iter().enumerate().filter_map(|(i,r)|Some((r["id"].as_str()?.to_owned(),i))).collect::<BTreeMap<_,_>>();let base_count=rows.len();
 for i in 0..base_count{
  if c.load(Ordering::Acquire){return Err("E_CANCELLED: source-relative original witness pairing".into());}
  let input=rows[i]["input"].clone();let mut pairs=vec![];let mut excluded=vec![];
  for rule in &relative{
   if !super::repository_probe_objective::covers(rule,&input){continue;}
   let transformed=super::repository_probe_objective::reference_input(rule,&input);
   let Some(reference)=transformed else{excluded.push(json!({"contractId":rule["id"],"reason":"original reference arithmetic outside represented input domain"}));continue;};
   if reference==input||!super::source_projection::matches(projection,&reference)?{excluded.push(json!({"contractId":rule["id"],"reason":"original reference input outside qualified source witness projection"}));continue;}
   let id=digest("control.repository.probe.original-input",&json!({"identity":identity,"input":reference}))?;
   if !ids.contains_key(&id){
    let j=rows.len();rows.push(json!({"id":id,"input":reference,"partition":"fit","originalProspectivePartition":"source-relative-original-reference","observedOriginalSource":true,"independentlyAuthored":false,"sourceRelativeReferenceInput":true}));ids.insert(id.clone(),j);
   }
   pairs.push(json!({"contractId":rule["id"],"referenceProbeId":id,"referenceInput":reference,"originalReferenceTransform":rule["contract"]["expectedReferenceObservation"],"allOtherInputFieldsPreserved":true}));
  }
  if !pairs.is_empty(){rows[i]["sourceRelativeReferenceRequirements"]=json!(pairs);}
  if !excluded.is_empty(){rows[i]["sourceRelativeReferenceExcluded"]=json!(excluded);}
  if i%16==0{check_mem(&json!(rows),memory)?;}
 }check_mem(&json!(rows),memory)?;Ok(())
}
/// Freeze paired reference outcomes from the original source before any
/// candidate is generated. A generic native failure is not an output or a
/// reliable behavioral comparison, and cannot be counted as conformance.
fn evaluate_reference_pairs(results:&mut Value)->Result<(usize,usize,usize),String>{
 let rows=results.as_array_mut().ok_or("E_CHECKPOINT: source-relative original observations")?;
 if !rows.iter().any(|r|r.get("sourceRelativeReferenceRequirements").is_some()||r.get("sourceRelativeReferenceExcluded").is_some()){return Ok((0,0,0));}
 let reference_ids=rows.iter().flat_map(|r|r["sourceRelativeReferenceRequirements"].as_array().into_iter().flatten()).filter_map(|pair|pair["referenceProbeId"].as_str().map(str::to_owned)).collect::<BTreeSet<_>>();
 let observations=rows.iter().filter_map(|r|{let id=r["id"].as_str()?;reference_ids.contains(id).then(||(id.to_owned(),json!({"state":r["state"],"output":r["output"],"nativeExecutionReceipt":r["nativeExecutionReceipt"]})))}).collect::<BTreeMap<_,_>>();
 let mut qualified=0usize;let mut excluded=0usize;let mut unqualified=0usize;
 for row in rows{
  excluded+=row["sourceRelativeReferenceExcluded"].as_array().map_or(0,Vec::len);
  let requirements=row["sourceRelativeReferenceRequirements"].as_array().cloned().unwrap_or_default();
  for pair in requirements{
   let reference=pair["referenceProbeId"].as_str().and_then(|id|observations.get(id));
   let known_target=row["state"]=="observed-completion"||super::repository_probe_objective::source_declared_exception(row).is_some();
   let Some(reference)=reference.filter(|r|r["state"]=="observed-completion"&&known_target)else{
    if row["sourceRelativeReferenceUnqualified"].is_null(){row["sourceRelativeReferenceUnqualified"]=json!([]);}
    row["sourceRelativeReferenceUnqualified"].as_array_mut().unwrap().push(json!({"contractId":pair["contractId"],"referenceProbeId":pair["referenceProbeId"],"reason":"native original source comparison outcome unavailable or unqualified"}));unqualified+=1;continue;
   };
   let matched=row["state"]=="observed-completion"&&row["output"]==reference["output"];
   let assessment=json!({"contractId":pair["contractId"],"expected":reference["output"],"observed":row["output"],"matched":matched,"sourceRequirementDerived":true,"sourceRelativeOriginalReferenceObservation":true,"referenceProbeId":pair["referenceProbeId"],"referenceInput":pair["referenceInput"],"referenceOriginalExecutionReceipt":reference["nativeExecutionReceipt"],"independentOfCurrentNativeObjectiveGeneration":false});
   if row["objectiveAssessment"].is_null(){row["objectiveAssessment"]=json!([]);}
   row["objectiveAssessment"].as_array_mut().ok_or("E_CHECKPOINT: source-relative objective assessment")?.push(assessment);qualified+=1;
  }
 }Ok((qualified,excluded,unqualified))
}
fn source_identity(linked:&Value,entry:&Value)->Value{json!({"entry":entry,"snapshotDigest":linked["snapshotDigest"],"closureDigest":linked["closureDigest"],"programDigest":linked["programDigest"],"sourceClosure":linked["sourceClosure"]})}
fn finish_entry(state:&mut Value,status:&str)->Result<(),String>{
 let mut current=state["current"].take();let mut assessments=vec![];
 let (relative_pairs,relative_excluded,relative_unqualified)=evaluate_reference_pairs(&mut current["results"])?;
 let status=if current["sourceDerivedStructureEvidence"]["strategy"]=="original-source-authored-fit-before-counterfactuals"&&current["results"].as_array().is_some_and(|r|r.is_empty()){ "no-qualified-original-authored-observations" }else if relative_unqualified>0&&status=="observed"{"source-relative-reference-incomplete"}else{status};
 if let Some(contracts)=current["objectiveContracts"].as_array(){for contract in contracts{
  let id=&contract["id"];let mut covered=0usize;let mut violations=0usize;
  for row in current["results"].as_array().into_iter().flatten(){for eval in row["objectiveAssessment"].as_array().into_iter().flatten(){if eval["contractId"]==*id{covered+=1;if eval["matched"]==false{violations+=1;}}}}
  assessments.push(json!({"contract":contract,"coveredCases":covered,"observedContradictions":violations,"allCoveredCasesMatched":covered>0&&violations==0,"fullIntendedCorrectnessEstablished":false}));
 }}
 let report=json!({"objectiveAssessments":assessments,"entry":current["identity"]["entry"],"identity":current["identity"],"inputProjection":current["projection"],"nominalOriginalInputProjection":current["nominalProjection"],"sourceAccessWitnessAuthority":current["sourceAccessWitnessAuthority"],"repositoryAuthoredExtraction":current["repositoryAuthoredExtraction"],"sourceDerivedStructureEvidence":current["sourceDerivedStructureEvidence"],"sourceRelativePairedObservations":relative_pairs,"sourceRelativeExcludedOutsideReferenceDomain":relative_excluded,"sourceRelativeUnqualifiedReferenceObservations":relative_unqualified,"status":status,"cases":current["results"],"probeFailure":current["probeFailure"],"sourceScalarLiterals":current["sourceScalarLiterals"],"objectiveScalarBoundaries":current["objectiveScalarBoundaries"],"caseOrigin":"typed original input domain and linked source scalar boundary probes executed against exact source, not expected original requirements","independentlyAuthored":false});
 state["reports"].as_array_mut().ok_or("E_CHECKPOINT: source probe reports")?.push(report);
 let index=state["index"].as_u64().unwrap_or(0);state["index"]=json!(index+1);state["at"]=json!(0);state["phase"]=json!("link");Ok(())
}
pub(super) fn run(q:&Value,c:&AtomicBool)->Result<Value,String>{
 let identity=pin(q)?;let entries=q["entries"].as_array().filter(|v|!v.is_empty()).ok_or("E_SOURCE: distinct original source entries")?;
 if entries.iter().map(Value::to_string).collect::<BTreeSet<_>>().len()!=entries.len(){return Err("E_SOURCE: duplicate original source entries".into());}
 if q["snapshot"]["files"].as_array().ok_or("E_SOURCE: original source snapshot")?.iter().any(|f|f.get("syntax").is_some()){return Err("E_SCOPE: observations require original native linkage from source bytes".into());}
 let mut state=if let Some(cursor)=q.get("checkpoint"){
  let s=&cursor["state"];if s["schema"]!="asterion.control.repository.probe-cursor/1"||cursor["digest"]!=digest("control.repository.probe.cursor",s)?||s["inputDigest"]!=identity{return Err("E_REVISION: original source probe changed".into());}s.clone()
 }else{json!({"schema":"asterion.control.repository.probe-cursor/1","inputDigest":identity,"index":0,"at":0,"phase":"link","reports":[],"current":null})};
 if c.load(Ordering::Acquire){return suspended(&state,json!({"kind":"interrupted"}));}
 let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(64<<20);let held=resident_bytes(q)?.saturating_mul(2).saturating_add(resident_bytes(&state)?.saturating_mul(2));
 let Some(available)=memory.checked_sub(held).filter(|n|*n>0)else{return suspended(&state,json!({"kind":"memory","minimumMemoryBytes":held.saturating_add(1)}));};
 let index=state["index"].as_u64().unwrap_or(0)as usize;
 if index>=entries.len(){
  // Cross-entry transfer candidates use actual observed producer outputs
  // and exact consumer field projections, never fabricated dependency edges.
  let reports=&state["reports"];let reports=reports.as_array().ok_or("E_CHECKPOINT: source probe reports")?;
  let mut links=vec![];let mut observed=0usize;
  for producer in reports{for consumer in reports{if c.load(Ordering::Acquire){return suspended(&state,json!({"kind":"interrupted"}));}if producer["identity"]["programDigest"].is_null()||consumer["identity"]["programDigest"].is_null()||producer["identity"]["programDigest"]==consumer["identity"]["programDigest"]{continue;}
    let Some(fields)=consumer["inputProjection"]["shape"]["fields"].as_object()else{continue;};
    let Some(cases)=producer["cases"].as_array()else{continue;};
    for (field,shape)in fields{
     let projection=json!({"schema":"asterion.control.source-input-projection/1","sourceLanguage":consumer["inputProjection"]["sourceLanguage"],"shape":shape});
     if let Some(witness)=cases.iter().find(|row|row["state"]=="observed-completion"&&super::source_projection::matches(&projection,&row["output"]).unwrap_or(false)){
      links.push(json!({"producer":producer["entry"],"consumer":consumer["entry"],"consumerParameter":field,"observedProducerProbeId":witness["id"],"observedProducerOutputDigest":digest("control.source.probe.output",&witness["output"])?,"typeCompatible":true,"actualRuntimeDependencyEstablished":false}));
     }
    }
    if let Err(error)=check_mem(&json!(links),available){return suspended(&state,json!({"kind":"memory","minimumMemoryBytes":memory.saturating_mul(2),"detail":error}));}
   }observed+=producer["cases"].as_array().map_or(0,|v|v.iter().filter(|row|row["state"]=="observed-completion").count());}
  let mut contracts=0usize;let mut covered=0usize;let mut contradictions=0usize;
  for report in reports{for row in report["objectiveAssessments"].as_array().into_iter().flatten(){contracts+=1;covered+=row["coveredCases"].as_u64().unwrap_or(0)as usize;contradictions+=row["observedContradictions"].as_u64().unwrap_or(0)as usize;}}
  let objective_status=if contradictions>0{"observed-contradiction-to-explicit-objective"}else if covered>0{"conformance-on-covered-explicit-conditions"}else{"intended-behavior-not-established"};
  let authored=reports.iter().flat_map(|r|r["cases"].as_array().into_iter().flatten()).filter(|row|row["repositoryAuthoredEvidence"].is_object()).collect::<Vec<_>>();
  let authored_matched=authored.iter().filter(|row|row["repositoryAuthoredAssessment"]["matched"]==true).count();
  let authored_contradictions=authored.iter().filter(|row|row["repositoryAuthoredAssessment"]["matched"]==false).count();
  return Ok(json!({"repositoryAuthoredEvidenceCaseCount":authored.len(),"repositoryAuthoredEvidenceMatched":authored_matched,"repositoryAuthoredEvidenceContradictions":authored_contradictions,"repositoryAuthoredEvidenceUnqualified":authored.len().saturating_sub(authored_matched+authored_contradictions),"repositoryAuthoredEvidenceProfile":"original static Python, Rust, TypeScript or bounded C++ literal fixtures and assertions; author identity and complete host test execution not established","repositoryAuthoredEvidenceRequested":q["includeRepositoryAuthoredEvidence"]==true,"sourceDerivedStructuralProbes":q["sourceDerivedStructuralProbes"]==true,"sourceRelativePairedObservations":reports.iter().map(|r|r["sourceRelativePairedObservations"].as_u64().unwrap_or(0)).sum::<u64>(),"sourceRelativeExcludedOutsideReferenceDomain":reports.iter().map(|r|r["sourceRelativeExcludedOutsideReferenceDomain"].as_u64().unwrap_or(0)).sum::<u64>(),"sourceRelativeUnqualifiedReferenceObservations":reports.iter().map(|r|r["sourceRelativeUnqualifiedReferenceObservations"].as_u64().unwrap_or(0)).sum::<u64>(),"explicitObjectiveContractCount":contracts,"objectiveCoveredCases":covered,"objectiveContradictions":contradictions,"objectiveAssessmentStatus":objective_status,"fullObjectiveInterpretationEstablished":false,"schema":"asterion.control.original-source-behavior-probes/1","state":"source-probes-observed","complete":true,"objectiveComplete":false,"sourceEntries":reports,"targetedObjectiveProbes":q["targetedObjectiveProbes"]==true,"explicitlyDeclaredExceptionalObservations":reports.iter().flat_map(|r|r["cases"].as_array().into_iter().flatten()).filter(|row|super::repository_probe_objective::source_declared_exception(row).is_some()).count(),
   "typeCompatibleCompositionHypotheses":links,"originalComputationObservations":observed,"observedOutputsEstablishIntendedCorrectness":false,"independentlyAuthored":false,"publicationAuthorized":false,"externalEffectsAuthorized":false,"ambientCodeExecuted":false,"generalEngineeringQualified":false}));
 }
 let entry=&entries[index];
 if state["phase"]=="link"{
  let linked=match repository::import(&json!({"snapshot":q["snapshot"],"entry":entry,"grant":{"memoryBytes":available}}),c){
   Ok(v)=>v,Err(error)if error.starts_with("E_RESOURCE")=>return suspended(&state,json!({"kind":"memory","minimumMemoryBytes":memory.saturating_mul(2),"detail":error})),
   Err(error)if error.starts_with("E_CANCELLED")=>return suspended(&state,json!({"kind":"interrupted"})),
   Err(error)=>{state["current"]=json!({"identity":{"entry":entry,"linkageFailure":error},"projection":null,"results":[]});finish_entry(&mut state,"original-linkage-unavailable")?;return suspended(&state,Value::Null);}
  };
  if let Err(error)=analysis::pure_closed(&linked["program"]){state["current"]=json!({"identity":source_identity(&linked,entry),"projection":null,"results":[],"probeFailure":error});finish_entry(&mut state,"original-pure-execution-unavailable")?;return suspended(&state,Value::Null);}
  let projection=match entry["language"].as_str(){
   Some("java")=>super::source_projection::java(&linked["originalEntryBinding"]),
   Some("rust")=>super::rust_repository::validate_inputs(&q["snapshot"],entry,std::iter::empty::<&Value>()).and_then(|p|super::source_projection::rust(&p)),
   Some("python")=>super::source_projection::python_linked_witness_projection(&linked["originalEntryBinding"],entry),
   _=>Ok(linked["originalEntryBinding"]["inputProjection"].clone()),
  };let projection=match projection{Ok(p)=>p,Err(error)=>{state["current"]=json!({"identity":source_identity(&linked,entry),"projection":null,"results":[],"probeFailure":error});finish_entry(&mut state,"original-typed-projection-unavailable")?;return suspended(&state,Value::Null);}};
  let projection=&projection;
  if projection["schema"]!="asterion.control.source-input-projection/1"{state["current"]=json!({"identity":source_identity(&linked,entry),"projection":projection,"results":[]});finish_entry(&mut state,"original-typed-projection-unavailable")?;return suspended(&state,Value::Null);}
  let ident=source_identity(&linked,entry);
  let contracts=super::repository_probe_objective::derive(q["probeObjective"].as_str().unwrap_or(""),entry,projection)?;
  // An explicitly requested comparison of plausible source repairs can start
  // from real authored observations instead of generating massive synthetic
  // domains before any candidate exists. A separately expressed contract
  // takes precedence: its independently inferred obligations are never lost.
  let authored_only=q["sourceAuthoredFitOnly"]==true&&q["includeRepositoryAuthoredEvidence"]==true&&contracts.is_empty();
  let literals=if authored_only{vec![]}else{original_literals(&linked["program"],c)?};
  let mut boundaries=vec![];let mut seen=BTreeSet::new();
  for rule in &contracts{for cond in rule["contract"]["conditions"].as_array().into_iter().flatten(){if let Some(value)=cond.get("value"){distinct(&mut boundaries,&mut seen,value.clone());}}}
  let mut sampling_literals=literals.clone();sampling_literals.extend(boundaries.iter().cloned());
  let targeted=q["targetedObjectiveProbes"]==true;
  let policy=q["typedProbeCoverage"].as_str().unwrap_or("automatic");
  let(trusted_structural,nested,typed_behavior)=typed_source_strategy(&entry["language"],contracts.is_empty(),q["sourceDerivedStructuralProbes"]==true,targeted,&projection["shape"],policy)?;
  let constructed=if authored_only{Ok(Vec::new())}else if typed_behavior{representative_typed(&projection["shape"],&sampling_literals,available,c,0).and_then(|inputs|inputs.into_iter().map(|input|{let id=digest("control.repository.probe.original-input",&json!({"identity":ident,"input":input}))?;Ok(json!({"id":id,"input":input,"partition":"typed-structural-observation","originalProspectivePartition":"declared-source-type-representative","independentlyAuthored":false,"observedOriginalSource":true}))}).collect::<Result<Vec<_>,String>>())}else if targeted{objective_seed(&projection["shape"],&sampling_literals,available,c).and_then(|input|{let id=digest("control.repository.probe.original-input",&json!({"identity":ident,"input":input}))?;Ok(vec![json!({"id":id,"input":input,"partition":"fit","originalProspectivePartition":"objective-seed","independentlyAuthored":false,"observedOriginalSource":true})])})}else{probes(&projection["shape"],&ident,&sampling_literals,available,c)};
  let mut rows=match constructed{Ok(v)=>v,Err(error)if error.starts_with("E_RESOURCE")=>return suspended(&state,json!({"kind":"memory","minimumMemoryBytes":memory.saturating_mul(2),"detail":error})),Err(error)if error.starts_with("E_CANCELLED")=>return suspended(&state,json!({"kind":"interrupted"})),Err(error)=>{state["current"]=json!({"identity":ident,"projection":projection,"results":[],"probeFailure":error});finish_entry(&mut state,"typed-probe-domain-unavailable")?;return suspended(&state,Value::Null);}};
  if let Err(error)=objective_witnesses(&mut rows,projection,&ident,&contracts,&sampling_literals,available,c){
   if error.starts_with("E_RESOURCE"){return suspended(&state,json!({"kind":"memory","minimumMemoryBytes":memory.saturating_mul(2),"detail":error}));}
   if error.starts_with("E_CANCELLED"){return suspended(&state,json!({"kind":"interrupted"}));}
   return Err(error);
  }
  if targeted&&!trusted_structural{rows.retain(|row|contracts.iter().any(|rule|super::repository_probe_objective::covers(rule,&row["input"])));}
  let mut structural_evidence=if authored_only{json!({"strategy":"original-source-authored-fit-before-counterfactuals","boundedExperimentsReservedForActuallyViableSourceRepairs":true,"broadOriginalBehaviorCoverageEstablished":false})}else{Value::Null};
  if !authored_only&&q["sourceDerivedStructuralProbes"]==true{
   let seed=objective_seed(&projection["shape"],&sampling_literals,available,c)?;
   let (witnesses,evidence)=match super::repository_input_structure::construct(&linked["program"],projection,&seed,available,c){
    Ok(v)=>v,Err(error)if error.starts_with("E_RESOURCE")=>return suspended(&state,json!({"kind":"memory","minimumMemoryBytes":memory.saturating_mul(2),"detail":error})),Err(error)if error.starts_with("E_CANCELLED")=>return suspended(&state,json!({"kind":"interrupted"})),Err(error)=>return Err(error)
   };
   structural_evidence=evidence;
   if trusted_structural{structural_evidence["requestedTypedProbeCoverage"]=json!(policy);structural_evidence["nestedUnboundedCollectionsDetected"]=json!(nested);structural_evidence["typedProbeCoverageRoute"]=json!(if typed_behavior{"representative-original-shape-with-source-access-probes"}else{"expanded-generated-pairwise-not-exhaustive"});}
   if typed_behavior{structural_evidence["declaredTypedShapeRepresentativeCases"]=json!(rows.len());structural_evidence["declaredSourceShapeCompletesMissingRequiredMembers"]=json!(true);structural_evidence["representativeTypedCoverageNotFullCartesianDomain"]=json!(true);}
   for input in witnesses{let id=digest("control.repository.probe.original-input",&json!({"identity":ident,"input":input}))?;
    if let Some(row)=rows.iter_mut().find(|r|r["id"]==id){row["sourceDerivedStructureWitness"]=json!(true);}
    else{rows.push(json!({"id":id,"input":input,"partition":"source-structural-observation","sourceDerivedStructureWitness":true,"independentlyAuthored":false,"observedOriginalSource":true}));}
   }
  }
  if let Err(error)=allocate_reference_pairs(&mut rows,projection,&ident,&contracts,available,c){
   if error.starts_with("E_RESOURCE"){return suspended(&state,json!({"kind":"memory","minimumMemoryBytes":memory.saturating_mul(2),"detail":error}));}
   if error.starts_with("E_CANCELLED"){return suspended(&state,json!({"kind":"interrupted"}));}
   return Err(error);
  }
  let mut authored_extraction=Value::Null;
  if q["includeRepositoryAuthoredEvidence"]==true{
   let (authored,report)=match super::repository_authored_evidence::discover(&q["snapshot"],entry,&linked["originalEntryBinding"],available,c){
    Ok(v)=>v,Err(error)if error.starts_with("E_RESOURCE")=>return suspended(&state,json!({"kind":"memory","minimumMemoryBytes":memory.saturating_mul(2),"detail":error})),Err(error)if error.starts_with("E_CANCELLED")=>return suspended(&state,json!({"kind":"interrupted"})),Err(error)=>return Err(error)
   };
   authored_extraction=report;
   for case in authored{let evidence=&case["evidence"];rows.push(json!({"id":case["id"],"input":evidence["input"],"partition":"repository-authored-read-only","originalProspectivePartition":"original-repository-test-source","repositoryAuthoredEvidence":evidence,"independentlyAuthored":false,"independentOfCurrentNativeObjectiveGeneration":true,"observedOriginalSource":true}));}
  }
  state["current"]=json!({"identity":ident,"projection":projection,"nominalProjection":if entry["language"]=="python"{linked["originalEntryBinding"]["inputProjection"].clone()}else{projection.clone()},"sourceAccessWitnessAuthority":linked["originalEntryBinding"]["originalDeclaredValueSignature"]["sourceAccessWitnessAuthority"],"repositoryAuthoredExtraction":authored_extraction,"sourceDerivedStructureEvidence":structural_evidence,"program":linked["program"],"probes":rows,"objectiveContracts":contracts,"sourceScalarLiterals":literals,"objectiveScalarBoundaries":boundaries,"returnProjection":linked["originalEntryBinding"]["returnProjection"],"results":[],"vm":null});state["phase"]=json!("execute");return suspended(&state,Value::Null);
 }
 // Process multiple original cases per native grant, retaining exactly
 // one cursor per interrupted or exhausted quantum instead of rewriting
 // the full repository evidence on every small VM transition.
 let mut left=q["grant"]["steps"].as_u64().unwrap_or(4096);
 let mut primitive=q["grant"]["primitiveWork"].as_u64().unwrap_or(1_000_000);
 let parent=resident_bytes(q)?.saturating_mul(2);
 while left>0{
  if c.load(Ordering::Acquire){return suspended(&state,json!({"kind":"interrupted"}));}
  let held=parent.saturating_add(resident_bytes(&state)?.saturating_mul(2));
  let Some(available)=memory.checked_sub(held).filter(|v|*v>0)else{return suspended(&state,json!({"kind":"memory","minimumMemoryBytes":held.saturating_add(1)}));};
  let at=state["at"].as_u64().unwrap_or(0)as usize;
  let Some(probe)=state["current"]["probes"].get(at).cloned()else{finish_entry(&mut state,"observed")?;return suspended(&state,Value::Null);};
  if state["current"]["vm"].is_null(){
   let authored=probe.get("repositoryAuthoredEvidence");
   let nominal=&state["current"]["nominalProjection"];
   let nominal_matches=nominal.is_null()||super::source_projection::matches(nominal,&probe["input"])?;
   if let Some(evidence)=authored{
    // An original authored negative test may deliberately supply a JSON
    // value outside the annotation's nominal domain. Its isolated native
    // computation is admissible only as an expected-rejection observation.
    if !nominal_matches&&evidence["expected"]["kind"]!="source-declared-exception"{
     let mut row=probe;row["state"]=json!("unqualified-original-authored-input");row["repositoryAuthoredAssessment"]=json!({"matched":null,"status":"nominal-original-source-projection-mismatch","actualOriginalHostTestExecuted":false});state["current"]["results"].as_array_mut().ok_or("E_CHECKPOINT: source probe results")?.push(row);state["current"]["probes"][at]=Value::Null;state["at"]=json!(at+1);left-=1;continue;
    }
   }else{
    if !super::source_projection::matches(&state["current"]["projection"],&probe["input"])?{return Err("E_INTEGRITY: generated probe incompatible with original input projection".into());}
    if !nominal_matches{return Err("E_INTEGRITY: generated witness incompatible with nominal original declaration".into());}
   }
   state["current"]["vm"]=continuation::start(&state["current"]["program"],&probe["input"])?;left-=1;
   if left==0{return suspended(&state,Value::Null);}
  }
  let mut grant=q.get("grant").cloned().unwrap_or_else(||json!({}));grant["memoryBytes"]=json!(available);grant["steps"]=json!(left);grant["primitiveWork"]=json!(primitive);
  let result=continuation::resume(&state["current"]["vm"],&grant,c)?;
  left=left.saturating_sub(result["receipt"]["stepsThisGrant"].as_u64().unwrap_or(0).max(1));
  primitive=primitive.saturating_sub(result["receipt"]["nativeWorkThisGrant"].as_u64().unwrap_or(0));
  if result["state"]=="suspended"{state["current"]["vm"]=result["checkpoint"].clone();let mut blocker=result["blocker"].clone();super::include_parent_memory(&mut blocker,held);
   if blocker["kind"]=="renewable-step-grant"&&left==0{return suspended(&state,Value::Null);}
   return suspended(&state,blocker);}
  let mut row=probe;let scalar_compatible=state["current"]["returnProjection"]!="boolean"||result["result"].is_boolean();
  row["state"]=json!(if result["state"]=="completed"&&scalar_compatible{"observed-completion"}else{"observed-noncompletion"});
  row["output"]=result["result"].clone();row["blocker"]=if !scalar_compatible&&result["state"]=="completed"{json!({"kind":"original-return-projection","detail":"native result differs from original Rust boolean return declaration"})}else{result["blocker"].clone()};
  row["nativeExecutionReceipt"]=json!({"sourceProgramDigest":result["receipt"]["sourceProgramDigest"],"inputDigest":result["receipt"]["inputDigest"],"totalSteps":result["receipt"]["totalSteps"],"totalNativeWork":result["receipt"]["totalNativeWork"],"wp09Revision":result["receipt"]["wp09Revision"]});
  if let Some(evidence)=row.get("repositoryAuthoredEvidence"){
   let assessment=super::repository_authored_evidence::assess(evidence,&row);
   row["repositoryAuthoredAssessment"]=assessment;
  }else{
   let assessment=super::repository_probe_objective::assess(state["current"]["objectiveContracts"].as_array().map(Vec::as_slice).unwrap_or(&[]),&row);
   if !assessment.is_empty(){row["objectiveAssessment"]=json!(assessment);}
  }
  state["current"]["results"].as_array_mut().ok_or("E_CHECKPOINT: source probe results")?.push(row);state["current"]["vm"]=Value::Null;state["current"]["probes"][at]=Value::Null;state["at"]=json!(at+1);
  if primitive==0{return suspended(&state,Value::Null);}
 }
 suspended(&state,Value::Null)
}

#[cfg(test)]mod objective_witness_tests{
 use super::*;
 #[test]fn complete_conjunction_boundaries_allocated_before_source_execution(){
  let c=AtomicBool::new(false);let projection=json!({"schema":"asterion.control.source-input-projection/1","sourceLanguage":"java","shape":{"kind":"record","fields":{"amount":{"kind":"integer","minimum":-100,"maximum":100},"a":{"kind":"boolean"},"b":{"kind":"boolean"},"c":{"kind":"boolean"}},"additional":false}});
  let entry=json!({"symbol":"gate"});
  let contracts=super::super::repository_probe_objective::derive("gate must return true if and only if amount is at least 3 and amount is at most 10 and a is true and b is true and c is true.",&entry,&projection).unwrap();
  assert_eq!(contracts.len(),6);
  let ident=json!({"test":"objective boundary witness"});let literals=vec![json!(3),json!(10)];let memory=32<<20;
  let mut rows=probes(&projection["shape"],&ident,&literals,memory,&c).unwrap();
  assert!(!rows.iter().any(|r|r["input"]["a"]==true&&r["input"]["b"]==true&&r["input"]["c"]==true));
  objective_witnesses(&mut rows,&projection,&ident,&contracts,&literals,memory,&c).unwrap();
  for amount in [3,10]{
   assert!(rows.iter().any(|r|r["input"]==json!({"amount":amount,"a":true,"b":true,"c":true})&&r["partition"]=="fit"&&r["coverageAllocation"].is_object()));
  }
  assert!(rows.iter().any(|r|r["partition"]=="final-evaluation"));
  assert_eq!(rows.iter().map(|r|r["id"].as_str().unwrap()).collect::<BTreeSet<_>>().len(),rows.len());
 }
}

#[cfg(test)]mod relational_witness_tests{
 use super::*;
 #[test]fn simultaneous_field_comparison_witness_derived_from_original_typed_domains(){
  let c=AtomicBool::new(false);let shape=json!({"kind":"string"});let projection=json!({"schema":"asterion.control.source-input-projection/1","sourceLanguage":"java","shape":{"kind":"record","fields":{"a":shape,"b":shape,"c":shape},"additional":false}});
  let entry=json!({"symbol":"merge"});
  let rules=super::super::repository_probe_objective::derive("merge must return a when a is not equal to b and b is not equal to c and a is not equal to c.",&entry,&projection).unwrap();
  assert_eq!(rules.len(),1);let conditions=rules[0]["contract"]["conditions"].as_array().unwrap();
  let witness=relational_witness(&json!({"a":"","b":"","c":""}),&projection,conditions,&[],None,32<<20,&c).unwrap().unwrap();
  assert!(super::super::repository_probe_objective::covers(&rules[0],&witness));
  assert_ne!(witness["a"],witness["b"]);assert_ne!(witness["b"],witness["c"]);assert_ne!(witness["a"],witness["c"]);
 }
}
