//! Causal local repair synthesis over actual linked source. Source observers
//! recover lexical bindings at uniquely reached expression sites. Isolated
//! literal interventions identify values that could correct the original fit
//! contradictions; those diagnostic literals are never copied into repair
//! code. New lexical expressions are synthesized from actual source values
//! and typed algebra, then replayed as complete candidate programs.
use super::*;
#[path="causal_joint_repair.rs"] mod causal_joint_repair;
#[path="dynamic_lexical_repair.rs"] mod dynamic_lexical_repair;
use super::super::{program,transfer_learning::Budget};
use std::collections::{BTreeMap,BTreeSet};
#[derive(Clone)]struct Sample{input:Value,before:Value,want:Value,id:Value,contradiction:bool}
#[derive(Clone)]struct Observation{sample:Sample,local:Value,bindings:Value,allowed:Vec<Value>}
#[derive(Clone)]struct Expression{code:Value,values:Vec<Value>,cost:usize}
fn cv(v:Value)->Value{json!({"op":"const","value":v})}
fn var(n:&str)->Value{json!({"op":"var","name":n})}
fn nohit()->Value{cv(json!({"hit":false,"actual":null,"bindings":{}}))}
fn de(s:&str)->String{s.replace("~1","/").replace("~0","~")}
fn tokens(path:&str)->Vec<String>{path.strip_prefix('/').unwrap_or(path).split('/').filter(|_|!path.is_empty()).map(de).collect()}
fn ptr(tokens:&[String])->String{tokens.iter().map(|t|format!("/{}",escape(t))).collect()}
fn at_parts<'a>(v:&'a Value,p:&[String])->Option<&'a Value>{v.pointer(&ptr(p))}
fn hit(value:&Value,scope:&BTreeMap<String,String>)->Value{json!({"op":"record","fields":{"hit":cv(json!(true)),"actual":value,"bindings":{"op":"record","fields":scope.keys().map(|k|(k.clone(),var(k))).collect::<BTreeMap<_,_>>()}}})}
fn if_(condition:Value,yes:Value,no:Value)->Value{json!({"op":"if","condition":condition,"then":yes,"else":no})}
/// Trace one actual evaluation path through lexical introductions and
/// conditionals. Iteration-body paths and ambiguous dynamic call sites are
/// intentionally unresolved; no unexecuted branch supplies a local value.
fn trace_expression(node:&Value,parts:&[String],leaf:Value)->Option<Value>{
 if parts.is_empty(){return Some(leaf);}let op=node["op"].as_str()?;
 if op=="let"{
  let bindings=node["bindings"].as_array()?;
  if parts[0]=="body"{let body=trace_expression(&node["body"],&parts[1..],leaf)?;return Some(json!({"op":"let","bindings":bindings,"body":body}));}
  if parts.len()>=3&&parts[0]=="bindings"&&parts[2]=="value"{let i=parts[1].parse::<usize>().ok()?;let body=trace_expression(&bindings.get(i)?["value"],&parts[3..],leaf)?;return Some(json!({"op":"let","bindings":&bindings[..i],"body":body}));}
  return None;
 }
 if op=="if"{let child=trace_expression(node.get(&parts[0])?,&parts[1..],leaf)?;return match parts[0].as_str(){"condition"=>Some(child),"then"=>Some(if_(node["condition"].clone(),child,nohit())),"else"=>Some(if_(node["condition"].clone(),nohit(),child)),_=>None};}
 if op=="assert"{let child=trace_expression(node.get(&parts[0])?,&parts[1..],leaf)?;return match parts[0].as_str(){"condition"=>Some(child),"value"=>Some(if_(node["condition"].clone(),child,nohit())),_=>None};}
 if matches!(op,"and"|"or"){
  if parts.len()<2||parts[0]!="items"{return None;}let i=parts[1].parse::<usize>().ok()?;let terms=node["items"].as_array()?;let child=trace_expression(terms.get(i)?,&parts[2..],leaf)?;
  if i==0{return Some(child);}let guard=json!({"op":op,"items":&terms[..i]});return Some(if op=="and"{if_(guard,child,nohit())}else{if_(guard,nohit(),child)});
 }
 if matches!(op,"fold"|"map"|"filter"|"sort"|"unique"|"iterate")&&!matches!(parts[0].as_str(),"value"|"initial"|"maximum"){return None;}
 if op=="get"&&parts[0]=="default"{return None;}
 if !matches!(op,"integer"|"arithmetic"|"compare"|"array"|"record"|"call"|"get"|"at"|"length"|"concat"|"not"|"range"|"fold"|"map"|"filter"|"sort"|"unique"|"iterate"|"keys"|"entries"|"object"|"merge"){return None;}
 // Eager source expression children. Intermediate arrays/maps describe
 // lexical argument lists rather than executable nodes.
 let mut child=node;for i in 0..parts.len(){child=at_parts(child,&parts[i..=i])?;if child["op"].is_string(){return trace_expression(child,&parts[i+1..],leaf);}}None
}
fn site_owner(path:&str)->Option<(Option<String>,Vec<String>)>{let p=tokens(path);if p.first()?.as_str()=="body"{Some((None,p[1..].to_vec()))}else if p.len()>=3&&p[0]=="functions"&&p[2]=="body"{Some((Some(p[1].clone()),p[3..].to_vec()))}else{None}}
fn observer(p:&Value,n:&analysis::Node,nodes:&[analysis::Node])->Option<Value>{
 let (mut owner,mut relative)=site_owner(&n.path)?;let mut leaf=hit(p.pointer(&n.path)?,&n.lexical_scope);let mut functions=p["functions"].as_object()?.iter().map(|(k,v)|(k.clone(),v.clone())).collect::<BTreeMap<_,_>>();let mut visited=BTreeSet::new();
 for depth in 0..8{
  let body=if let Some(name)=&owner{&p["functions"][name]["body"]}else{&p["body"]};
  let traced=trace_expression(body,&relative,leaf)?;
  let Some(target)=owner else{return Some(program(traced,&functions));};if !visited.insert(target.clone()){return None;}
  let sites=nodes.iter().filter(|x|x.operation=="call"&&p.pointer(&x.path).is_some_and(|v|v["name"]==target)).collect::<Vec<_>>();let [site]=sites.as_slice()else{return None;};
  let mut id=format!("repair_observer_{}_{}",depth,&digest("control.source-observer-site",&json!([n.path,target])).ok()?[..12]);while functions.contains_key(&id){id.push('_');}
  functions.insert(id.clone(),json!({"parameters":p["functions"][&target]["parameters"],"body":traced}));
  leaf=p.pointer(&site.path)?.clone();leaf["name"]=json!(id);let next=site_owner(&site.path)?;owner=next.0;relative=next.1;
 }None
}
fn sample_rows(report:&Value)->Result<Vec<Sample>,String>{
 let mut bad=vec![];let mut good=vec![];let mut seen=BTreeMap::new();
 for r in report["cases"].as_array().into_iter().flatten(){
  if !matches!(r["partition"].as_str(),Some("fit"|"finite-domain-probe"))||r["state"]!="observed-completion"||r["observedOriginalSource"]!=true||!r["nativeExecutionReceipt"].is_object(){continue;}
  let authored=super::super::repository_authored_repair::qualified(r);if authored&&r["repositoryAuthoredEvidence"]["expected"]["kind"]=="cpp-original-observation-clauses"{continue;}
  let Some((want,explicit))=(if authored{super::super::repository_authored_repair::expected(r).map(|v|(v,true))}else{expected(r)?})else{continue;};
  let before=r["output"].clone();let contradiction=before!=want;
  if contradiction&&!explicit{continue;}
  let key=r["input"].to_string();if let Some(old)=seen.insert(key,want.clone()){if old!=want{return Err("E_EVIDENCE: inconsistent original causal repair fit expectations".into());}continue;}
  let sample=Sample{input:r["input"].clone(),before,want,id:r["id"].clone(),contradiction};if contradiction{if report["actualReferenceDirectedCausalFit"]==true||bad.len()<4{bad.push(sample);}}else if report["actualReferenceDirectedCausalFit"]==true||good.len()<4{good.push(sample);}
 }
 if bad.len()<2||good.len()<2{return Ok(vec![]);}bad.extend(good);Ok(bad)
}
fn literals(x:&Value,out:&mut BTreeSet<String>,depth:usize){if depth>5||out.len()>=64{return;}out.insert(x.to_string());match x{Value::Object(o)=>for v in o.values(){literals(v,out,depth+1)},Value::Array(a)=>for v in a.iter().take(12){literals(v,out,depth+1)},_=>{}}}
fn same_type(a:&Value,b:&Value)->bool{analysis::scalar_type(a)==analysis::scalar_type(b)}
fn intervention_values(s:&Sample,local:&Value)->Vec<Value>{
 let mut raw=BTreeSet::new();for v in [&s.want,&s.input,&s.before,local]{literals(v,&mut raw,0);}
 let mut out=vec![];for v in [s.want.clone(),local.clone(),json!(0),json!(1),json!(-1),json!(true),json!(false),Value::Null,json!(""),json!([]),json!({})]{if same_type(local,&v)&&!out.contains(&v){out.push(v);}}
 if let Some((a,z,x))=s.before.as_i64().zip(s.want.as_i64()).zip(local.as_i64()).map(|((a,z),x)|(a,z,x)){if let Some(delta)=z.checked_sub(a){for n in [x.checked_add(delta),x.checked_sub(delta)].into_iter().flatten(){let v=json!(n);if !out.contains(&v){out.push(v);}}}}
 for v in raw.into_iter().filter_map(|s|serde_json::from_str::<Value>(&s).ok()).filter(|v|same_type(local,v)){if !out.contains(&v){out.push(v);}}
 out.truncate(12);out
}
fn changed(p:&Value,path:&str,expr:&Value)->Option<Value>{let mut q=p.clone();*q.pointer_mut(path)?=expr.clone();Some(q)}
fn budgeted(b:&mut Budget,p:&Value,input:&Value,c:&AtomicBool)->Result<Option<Value>,String>{match b.run(p,input,c){Ok(x)=>Ok(Some(x)),Err(e)if e.starts_with("E_TYPE")||e.starts_with("E_EXECUTION")||e.starts_with("E_UNSUPPORTED")=>Ok(None),Err(e)=>Err(e)}}
fn observe(p:&Value,n:&analysis::Node,observer:&Value,samples:&[Sample],b:&mut Budget,c:&AtomicBool)->Result<Option<Vec<Observation>>,String>{
 if analysis::pure_closed(observer).is_err(){return Ok(None);}
 let mut out=vec![];for s in samples{
  let Some(r)=budgeted(b,observer,&s.input,c)?else{return Ok(None);};let x=&r["output"];
  if x["hit"]!=true{if s.contradiction{return Ok(None);}continue;}
  let local=x["actual"].clone();let mut allowed=vec![];
  if s.contradiction{for value in intervention_values(s,&local){if value==local{continue;}let Some(q)=changed(p,&n.path,&cv(value.clone()))else{continue;};
   if let Some(r)=budgeted(b,&q,&s.input,c)?{if r["output"]==s.want{allowed.push(value);if allowed.len()>=4{break;}}}
  }if allowed.is_empty(){return Ok(None);}}else{allowed.push(local.clone());}
  out.push(Observation{sample:s.clone(),local,bindings:x["bindings"].clone(),allowed});
 }
 if out.iter().filter(|o|o.sample.contradiction).count()<2||!out.iter().any(|o|!o.sample.contradiction){return Ok(None);}Ok(Some(out))
}
type Bank=BTreeMap<String,Expression>;
fn key(values:&[Value])->String{json!(values).to_string()}
fn keep(bank:&mut Bank,t:Expression){
 let k=key(&t.values);if bank.len()>=256&&!bank.contains_key(&k){return;}
 if bank.get(&k).is_none_or(|old|t.cost<old.cost){bank.insert(k,t);return;}
 // Observationally equal source expressions need not be equivalent on
 // future inputs. Retain one ranked equal-cost alternative, not a flood.
 if bank.len()<256&&bank.get(&k).is_some_and(|old|t.cost==old.cost&&t.code!=old.code){
  let alternative=format!("{k}|alternative");if bank.get(&alternative).is_none_or(|old|t.code.to_string()<old.code.to_string()){bank.insert(alternative,t);}
 }
}
fn projection_paths(v:&Value,p:&str,out:&mut Vec<String>,depth:usize){if depth>4||out.len()>24{return;}out.push(p.into());if let Some(o)=v.as_object(){for(k,x)in o{projection_paths(x,&format!("{p}/{}",escape(k)),out,depth+1);}}}
fn terminals(p:&Value,n:&analysis::Node,rows:&[Observation])->Bank{
 let mut bank=Bank::new();let local=rows.iter().map(|r|r.local.clone()).collect::<Vec<_>>();if let Some(original)=p.pointer(&n.path){keep(&mut bank,Expression{code:original.clone(),values:local.clone(),cost:2});
  let mut paths=vec![];projection_paths(&local[0],"",&mut paths,0);for path in paths.into_iter().filter(|p|!p.is_empty()){if let Some(values)=local.iter().map(|x|x.pointer(&path).cloned()).collect::<Option<Vec<_>>>(){keep(&mut bank,Expression{code:json!({"op":"get","value":original,"path":path}),values,cost:3});}}
 }
 for name in n.lexical_scope.keys(){let Some(values)=rows.iter().map(|r|r.bindings.get(name).cloned()).collect::<Option<Vec<_>>>()else{continue;};let mut paths=vec![];projection_paths(&values[0],"",&mut paths,0);
  for path in paths{if let Some(v)=values.iter().map(|x|x.pointer(&path).cloned()).collect::<Option<Vec<_>>>(){keep(&mut bank,Expression{code:if path.is_empty(){var(name)}else{json!({"op":"get","value":var(name),"path":path})},values:v,cost:1+usize::from(!path.is_empty())});}}
 }
 // Global input references in a helper are admitted only when that scope
 // already contains the same actual source input projection.
 let allowed=if let Some((Some(owner),_))=site_owner(&n.path){p["functions"][owner]["body"].to_string()}else{String::new()};
 let mut paths=vec![];projection_paths(&rows[0].sample.input,"",&mut paths,0);
 for path in paths{if !allowed.is_empty()&&!allowed.contains(&json!({"op":"input","path":path}).to_string()){continue;}if let Some(v)=rows.iter().map(|r|r.sample.input.pointer(&path).cloned()).collect::<Option<Vec<_>>>(){keep(&mut bank,Expression{code:json!({"op":"input","path":path}),values:v,cost:1});}}
 let mut constants=vec![json!(0),json!(1),json!(-1),json!(true),json!(false),Value::Null,json!(""),json!([]),json!({})];
 if let Ok((nodes,_))=analysis::inspect_nodes(p,None){for node in nodes.iter().filter(|x|x.operation=="const").take(32){if let Some(v)=p.pointer(&node.path).and_then(|v|v.get("value")){if !constants.contains(v){constants.push(v.clone());}}}}
 for v in constants{keep(&mut bank,Expression{code:cv(v.clone()),values:vec![v;rows.len()],cost:1});}bank
}
fn unary(op:&str,x:&Value)->Option<Value>{match op{"not"=>Some(json!(!x.as_bool()?)),"length"=>Some(json!(match x{Value::String(s)=>s.chars().count(),Value::Array(a)=>a.len(),Value::Object(o)=>o.len(),_=>return None})),"singleton"=>Some(json!([x])),_=>None}}
fn binary(op:&str,a:&Value,b:&Value)->Option<Value>{Some(match op{
 "add"|"sub"|"mul"|"div"|"rem"=>{let(a,b)=(a.as_i64()?,b.as_i64()?);json!(match op{"add"=>a.checked_add(b)?,"sub"=>a.checked_sub(b)?,"mul"=>a.checked_mul(b)?,"div"=>a.checked_div(b)?,_=>a.checked_rem_euclid(b)?})},
 "eq"=>json!(a==b),"ne"=>json!(a!=b),"lt"=>json!(a.as_i64()?<b.as_i64()?),"le"=>json!(a.as_i64()?<=b.as_i64()?),
 "and"=>json!(a.as_bool()?&&b.as_bool()?),"or"=>json!(a.as_bool()?||b.as_bool()?),
 "concat"=>if let(Some(a),Some(b))=(a.as_str(),b.as_str()){json!(format!("{a}{b}"))}else{json!(a.as_array()?.iter().chain(b.as_array()?).collect::<Vec<_>>())},
 "at"=>if let Some(i)=b.as_u64(){a.as_array()?.get(usize::try_from(i).ok()?)?.clone()}else{a.get(b.as_str()?)?.clone()},
 _=>return None
})}
fn binary_code(op:&str,a:&Value,b:&Value)->Value{match op{"add"|"sub"|"mul"|"div"|"rem"=>json!({"op":"integer","operator":op,"args":[a,b]}),"eq"|"ne"|"lt"|"le"=>json!({"op":"compare","operator":op,"args":[a,b]}),"and"|"or"=>json!({"op":op,"items":[a,b]}),"concat"=>json!({"op":"concat","args":[a,b]}),"at"=>json!({"op":"at","value":a,"key":b}),_=>Value::Null}}
fn matches_allowed(t:&Expression,rows:&[Observation],mask:Option<(&Expression,bool)>)->bool{t.values.iter().zip(rows).enumerate().all(|(i,(v,r))|mask.is_some_and(|(m,w)|m.values[i].as_bool()!=Some(w))||r.allowed.contains(v))}
fn fitting(p:&Value,n:&analysis::Node,rows:&[Observation],work:&mut usize,cancel:&AtomicBool)->Result<Vec<Expression>,String>{
 let mut bank=terminals(p,n,rows);let mut exact=vec![];
 for round in 0..3{
  if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: causal lexical repair synthesis".into());}
  let mut terms=bank.values().cloned().collect::<Vec<_>>();terms.sort_by_key(|t|(t.cost,t.code.to_string()));terms.truncate(80);
  exact.extend(terms.iter().filter(|t|matches_allowed(t,rows,None)).cloned());if !exact.is_empty(){break;}
  if *work==0{break;}
  for a in &terms{for op in ["not","length","singleton"]{if *work==0{break;}*work-=1;let Some(values)=a.values.iter().map(|x|unary(op,x)).collect::<Option<Vec<_>>>()else{continue;};let code=if op=="singleton"{json!({"op":"array","items":[a.code]})}else{json!({"op":op,"value":a.code})};keep(&mut bank,Expression{code,values,cost:a.cost+1});}}
  'pairs:for a in &terms{for z in &terms{if round>0&&a.cost+z.cost<3{continue;}for op in ["add","sub","mul","div","rem","eq","ne","lt","le","and","or","concat","at"]{
   if *work==0{break 'pairs;}*work-=1;if matches!(op,"add"|"mul"|"eq"|"ne"|"and"|"or")&&a.code.to_string()>z.code.to_string(){continue;}
   let Some(values)=a.values.iter().zip(&z.values).map(|(x,y)|binary(op,x,y)).collect::<Option<Vec<_>>>()else{continue;};keep(&mut bank,Expression{code:binary_code(op,&a.code,&z.code),values,cost:a.cost+z.cost+1});
  }}}
 }
 let mut terms=bank.values().cloned().collect::<Vec<_>>();terms.sort_by_key(|t|(t.cost,t.code.to_string()));terms.truncate(128);
 exact.extend(terms.iter().filter(|t|matches_allowed(t,rows,None)).cloned());
 // Preserve original behavior by finding actual semantic partitions whose
 // branch expressions meet every allowed intervention value on their side.
 for predicate in terms.iter().filter(|t|t.values.iter().all(Value::is_boolean)&&t.values.windows(2).any(|p|p[0]!=p[1])).take(48){
  if *work==0{break;}*work-=1;let yes=terms.iter().filter(|t|matches_allowed(t,rows,Some((predicate,true)))).take(3).collect::<Vec<_>>();let no=terms.iter().filter(|t|matches_allowed(t,rows,Some((predicate,false)))).take(3).collect::<Vec<_>>();
  for a in &yes{for z in &no{if a.code==z.code{continue;}let values=predicate.values.iter().zip(a.values.iter().zip(&z.values)).map(|(p,(a,z))|if p==true{a.clone()}else{z.clone()}).collect();exact.push(Expression{code:if_(predicate.code.clone(),a.code.clone(),z.code.clone()),values,cost:predicate.cost+a.cost+z.cost+1});}}
 }
 // Structured local results may be a composition of independent lexical
 // projections. Only a complete record/array that satisfies one actual
 // allowed intervention value per row is admitted; child labels alone
 // cannot prove a correlated object.
 if let Some(first)=rows.first().and_then(|r|r.allowed.first()).and_then(Value::as_object){
  let fields=first.keys().cloned().collect::<Vec<_>>();
  if fields.len()<=12&&rows.iter().all(|r|r.allowed.iter().all(|v|v.as_object().is_some_and(|o|o.keys().eq(first.keys())))){
   let mut chosen=BTreeMap::new();for field in &fields{
    let best=terms.iter().filter(|t|t.values.iter().zip(rows).all(|(v,r)|r.allowed.iter().any(|a|a.get(field)==Some(v)))).min_by_key(|t|(t.cost,t.code.to_string()));
    if let Some(best)=best{chosen.insert(field.clone(),best.clone());}
   }
   if chosen.len()==fields.len(){let values=(0..rows.len()).map(|i|json!(chosen.iter().map(|(k,t)|(k.clone(),t.values[i].clone())).collect::<BTreeMap<_,_>>())).collect::<Vec<_>>();
    let candidate=Expression{code:json!({"op":"record","fields":chosen.iter().map(|(k,t)|(k.clone(),t.code.clone())).collect::<BTreeMap<_,_>>() }),values,cost:1+chosen.values().map(|t|t.cost).sum::<usize>()};
    if matches_allowed(&candidate,rows,None){exact.push(candidate);}
   }
  }
 }
 if let Some(first)=rows.first().and_then(|r|r.allowed.first()).and_then(Value::as_array){
  if first.len()<=12&&rows.iter().all(|r|r.allowed.iter().all(|v|v.as_array().is_some_and(|a|a.len()==first.len()))){
   let mut chosen=vec![];for i in 0..first.len(){if let Some(best)=terms.iter().filter(|t|t.values.iter().zip(rows).all(|(v,r)|r.allowed.iter().any(|a|a.get(i)==Some(v)))).min_by_key(|t|(t.cost,t.code.to_string())){chosen.push(best.clone());}}
   if chosen.len()==first.len(){let values=(0..rows.len()).map(|i|json!(chosen.iter().map(|t|t.values[i].clone()).collect::<Vec<_>>())).collect::<Vec<_>>();
    let candidate=Expression{code:json!({"op":"array","items":chosen.iter().map(|t|t.code.clone()).collect::<Vec<_>>()}),values,cost:1+chosen.iter().map(|t|t.cost).sum::<usize>()};if matches_allowed(&candidate,rows,None){exact.push(candidate);}
   }
  }
 }
 exact.sort_by_key(|t|(t.cost,t.code.to_string()));exact.dedup_by(|a,b|a.code==b.code);exact.truncate(6);Ok(exact)
}
/// Native shared synthesis sees exact observed lexical values and a
/// disjunctive intervention constraint. It may invent a new loop, structure
/// or control expression; no diagnostic expected value enters its operands.
fn higher_order_lexical(p:&Value,n:&analysis::Node,rows:&[Observation],grant:&Value,b:&mut Budget,c:&AtomicBool)->Result<Vec<Expression>,String>{
 let original=p.pointer(&n.path).ok_or("E_INTEGRITY: original lexical expression missing")?;let root=site_owner(&n.path).is_some_and(|(owner,_)|owner.is_none());let mut inputs=vec![];for r in rows{let mut v=json!({"lexical":r.bindings,"originalValue":r.local});if root{v["originalInput"]=r.sample.input.clone();}inputs.push(v);}let allowed=rows.iter().map(|r|r.allowed.clone()).collect::<Vec<_>>();let source=digest("control.repository.original-causal-lexical-source",&json!({"source":p,"path":n.path,"originalActualFitProbeIdentities":rows.iter().map(|r|&r.sample.id).collect::<Vec<_>>()}))?;let q=json!({"sourceRoot":format!("actual-original-causal-source:{source}"),"grant":grant});
 let proposed=super::super::repository_system_invention::invent_causal_lexical_mechanisms(&inputs,&allowed,&q,"Invent the lexical computation satisfying original source causal interventions and preserving unchanged original outcomes",b,c)?;
 // Rebind the independently synthesized closed input representation to the
 // exact original lexical definitions. No generated adapter or accepted label
 // exists in the actual repaired source program.
 fn rebind(node:&Value,n:&analysis::Node,original:&Value,root:bool)->Option<Value>{if node["op"]=="const"{return Some(node.clone());}if node["op"]=="input"{let path=node["path"].as_str()?;let lexical=json!({"op":"record","fields":n.lexical_scope.keys().map(|k|(k.clone(),var(k))).collect::<BTreeMap<_,_>>()});let mut fields=BTreeMap::from([("lexical".to_owned(),lexical.clone()),("originalValue".into(),original.clone())]);if root{fields.insert("originalInput".into(),json!({"op":"input","path":""}));}if path.is_empty(){return Some(json!({"op":"record","fields":fields}));}
  let (first,rest)=path.strip_prefix('/')?.split_once('/').map_or((path.strip_prefix('/')?,None),|(a,b)|(a,Some(b)));let base=match first{"originalValue"=>original.clone(),"originalInput" if root =>return Some(json!({"op":"input","path":rest.map_or(String::new(),|r|format!("/{r}"))})),"lexical"=>{if let Some(r)=rest{let(k,tail)=r.split_once('/').map_or((r,None),|(a,b)|(a,Some(b)));let name=de(k);if !n.lexical_scope.contains_key(&name){return None;}return Some(if let Some(t)=tail{json!({"op":"get","value":var(&name),"path":format!("/{t}")})}else{var(&name)});}lexical},_=>return None};return Some(if let Some(r)=rest{json!({"op":"get","value":base,"path":format!("/{r}")})}else{base});}
  // Do not let a new inner binder capture an existing reached source name.
  for key in ["itemName","indexName","accumulatorName","stateName"]{if node[key].as_str().is_some_and(|v|n.lexical_scope.contains_key(v)){return None;}}if node["op"]=="let"&&node["bindings"].as_array().into_iter().flatten().any(|b|b["name"].as_str().is_some_and(|v|n.lexical_scope.contains_key(v))){return None;}Some(match node{Value::Object(o)=>Value::Object(o.iter().map(|(k,v)|Some((k.clone(),rebind(v,n,original,root)?))).collect::<Option<serde_json::Map<String,Value>>>()?),Value::Array(a)=>Value::Array(a.iter().map(|v|rebind(v,n,original,root)).collect::<Option<Vec<_>>>()?),_=>node.clone()})}
 let mut result=vec![];for candidate in proposed{let Some(code)=rebind(&candidate["expression"],n,original,root)else{continue;};let Some(values)=candidate["actualLocalOutputValues"].as_array().cloned()else{continue;};let cost=code.to_string().len();let t=Expression{code,values,cost};if matches_allowed(&t,rows,None){result.push(t);}}Ok(result)
}
fn external_check_candidates(original:&Value,candidate:&Value,samples:&[Sample],b:&mut Budget,cancel:&AtomicBool)->Vec<Value>{
 let mut inputs=vec![];let mut seen=samples.iter().map(|s|s.input.to_string()).collect::<BTreeSet<_>>();
 for a in samples{let Some(fields)=a.input.as_object()else{continue;};for (k,v)in fields{
  let mut alternatives=samples.iter().filter_map(|s|s.input.get(k)).filter(|x|*x!=v&&same_type(x,v)).cloned().collect::<Vec<_>>();
  if let Some(n)=v.as_i64(){alternatives.extend([n.checked_sub(1),n.checked_add(1)].into_iter().flatten().map(|x|json!(x)));}
  for value in alternatives.into_iter().take(6){let mut next=a.input.clone();next[k]=value;if seen.insert(next.to_string()){inputs.push(next);if inputs.len()>=12{break;}}}if inputs.len()>=12{break;}
 }if inputs.len()>=12{break;}}
 let mut out=vec![];for input in inputs{
  if cancel.load(Ordering::Acquire){break;}
  let x=match budgeted(b,original,&input,cancel){Ok(Some(v))=>v,Ok(None)=>continue,Err(_)=>break};
  let y=match budgeted(b,candidate,&input,cancel){Ok(Some(v))=>v,Ok(None)=>continue,Err(_)=>break};
  if x["output"]!=y["output"]{out.push(json!({"proposedIndependentCheckInput":input,"actualOriginalSourcePrediction":x["output"],"actualCandidatePrediction":y["output"],"actualExpectedOutputUnknown":true,"independentOriginalAssessmentRequired":true}));if out.len()>=3{break;}}
 }out
}
pub(super) fn derive(p:&Value,report:&Value,grant:&Value,memory:u64,cancel:&AtomicBool)->Result<Vec<Value>,String>{
 let steps=grant["steps"].as_u64().unwrap_or(4096)/3;let primitive=grant["primitiveWork"].as_u64().unwrap_or(1_000_000)/3;
 if steps<1024||primitive<4096||memory<16<<20{return Ok(vec![]);}
 let mut b=Budget::new(&json!({"grant":{"steps":steps,"primitiveWork":primitive,"memoryBytes":memory/2}}))?;
 derive_in_budget(p,report,grant,memory,&mut b,cancel)
}
pub(super) fn derive_in_budget(p:&Value,report:&Value,grant:&Value,memory:u64,b:&mut Budget,cancel:&AtomicBool)->Result<Vec<Value>,String>{
 let samples=sample_rows(report)?;if samples.is_empty(){return Ok(vec![]);}let (nodes,_)=analysis::inspect_nodes(p,None)?;
 let steps=grant["steps"].as_u64().unwrap_or(4096)/3;let primitive=grant["primitiveWork"].as_u64().unwrap_or(1_000_000)/3;if steps<1024||primitive<4096||memory<16<<20{return Ok(vec![]);}
 let mut sites=nodes.iter().filter(|n|n.operation!="let"&&site_owner(&n.path).is_some()).collect::<Vec<_>>();
 // Prefer internal typed computational expressions and conditions. Root
 // whole-body rewriting remains an available lower-priority alternative.
 sites.sort_by_key(|n|(n.path=="/body",n.result_type=="any",usize::from(!matches!(n.operation.as_str(),"compare"|"integer"|"if"|"get"|"record"|"call")),std::cmp::Reverse(n.path.matches('/').count()),n.path.clone()));
 let mut result=vec![];let mut work=grant["maxCausalLexicalPrimitiveWork"].as_u64().unwrap_or(40_000).min(usize::MAX as u64)as usize;let mut investigated=0;
 // A single shared native lexical replay can observe every original
 // repeated/called/loop-scoped expression admitted by the current grant.
 // The old isolated observer remains a cheap competing route for simple
 // unique-call sites. Do not lose genuine dynamic sites before diagnosis.
 let dynamic_limit=grant["maxDynamicCausalSourceSites"].as_u64().unwrap_or_else(||b.remaining_steps()/64).max(1).min(nodes.len()as u64)as usize;
 let dynamic_paths=sites.iter().filter(|n|observer(p,n,&nodes).is_none()).take(dynamic_limit).map(|n|(n.path.clone(),n.lexical_scope.keys().cloned().collect::<BTreeSet<_>>())).collect::<BTreeMap<_,_>>();
 let mut dynamic_cohort=None;let mut legacy_sites=0usize;let legacy_limit=grant["maxCausalSourceSites"].as_u64().unwrap_or(if report["actualReferenceDirectedCausalFit"]==true{nodes.len()as u64}else{12})as usize;
 for n in sites.into_iter(){
  if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: causal source investigation".into());}
  let (rows,dynamic_evidence)=if let Some(obs)=observer(p,n,&nodes){
   if legacy_sites>=legacy_limit{continue;}legacy_sites+=1;investigated+=1;
   match observe(p,n,&obs,&samples,b,cancel){Ok(Some(v))=>(v,Value::Null),Ok(None)=>continue,Err(e)if e.starts_with("E_RESOURCE")=>break,Err(e)=>return Err(e)}
  }else if dynamic_paths.contains_key(&n.path){
   investigated+=1;
   if dynamic_cohort.is_none(){let actual=samples.iter().map(|s|(s.id.clone(),s.input.clone(),s.before.clone())).collect::<Vec<_>>();match super::super::repository_system_invention::observe_repair_lexical_sites(p,&actual,&dynamic_paths,b,cancel){Ok(v)=>dynamic_cohort=Some(v),Err(e)if e.starts_with("E_CANCELLED")||e.starts_with("E_INTEGRITY")=>return Err(e),Err(e)=>dynamic_cohort=Some(json!({"actualSourceLexicalObservationCohortIncomplete":true,"actualObservationBlocker":e}))}}
   let Some(cohort)=dynamic_cohort.as_ref()else{continue;};let dynamic=dynamic_lexical_repair::observe_dynamic(p,n,cohort,&samples,grant,b,cancel);
   match dynamic{Ok(Some(v))=>v,Ok(None)=>continue,Err(e)if e.starts_with("E_RESOURCE")=>break,Err(e)=>return Err(e)}
  }else{continue;};
  let mut expressions=fitting(p,n,&rows,&mut work,cancel)?;let mut higher_order_route=false;if expressions.is_empty(){let local_grant=json!({"steps":steps,"primitiveWork":primitive,"memoryBytes":memory/2,"maxRetainedLocalRepairHypotheses":grant["maxRetainedLocalRepairHypotheses"]});match higher_order_lexical(p,n,&rows,&local_grant,b,cancel){Ok(v)=>{higher_order_route=!v.is_empty();expressions.extend(v);},Err(e)if e.starts_with("E_RESOURCE")=>return Ok(result),Err(e)if e.starts_with("E_CANCELLED")||e.starts_with("E_INTEGRITY")=>return Err(e),Err(_)=>{}}}
  for t in expressions{
   let Some(candidate)=changed(p,&n.path,&t.code)else{continue;};if candidate==*p||analysis::pure_closed(&candidate).is_err(){continue;}
   let mut pass=true;let mut receipts=vec![];
   for s in &samples{match budgeted(b,&candidate,&s.input,cancel){Ok(Some(r))if r["output"]==s.want=>receipts.push(json!({"originalFitProbeId":s.id,"actualOutput":r["output"],"actualExecutionReceipt":r["receipt"],"independentOriginalEvidence":false})),Ok(_)=>{pass=false;break;},Err(e)if e.starts_with("E_RESOURCE")=>return Ok(result),Err(e)=>return Err(e)}}
   if !pass{continue;}
   let external_checks=if result.is_empty(){external_check_candidates(p,&candidate,&samples,b,cancel)}else{vec![]};if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: causal external check formulation".into());}
   result.push(json!({"path":n.path,"field":"$expression","before":p.pointer(&n.path),"after":t.code,"sourceNodeOperation":"causal-observed-lexical-repair-synthesis","actualGeneralDisjunctiveNativeControlSynthesis":higher_order_route,"actualDiagnosticExpectedValuesExcludedFromGeneratedRuntimeOperands":true,"resultType":n.result_type,"actualSourceLexicalDefinitions":n.lexical_definitions,"actualDynamicSourceInterventionEvidence":dynamic_evidence,"actualObservedLocalValuesAndBindings":rows.iter().map(|r|json!({"originalFitProbeId":r.sample.id,"actualOriginalLocalValue":r.local,"actualLexicalBindings":r.bindings,"diagnosticAllowedInterventionValues":r.allowed,"actualOriginalContradiction":r.sample.contradiction})).collect::<Vec<_>>(),"actualCompleteCandidateFitReplay":receipts,"diagnosticInterventionValuesAreNotCandidateOutputLiterals":true,"actualOriginalFitEvidenceOnly":true,"independentSourceEvaluationUsedForConstruction":false,"actualSourceReificationAndIndependentEvaluationStillRequired":true, "actualLocalExpressionCost":t.cost,"actualSourceSitesInvestigated":investigated,"proposedDiscriminatingIndependentExternalChecks":external_checks,"sourceInvestigationReceipt":b.receipt()}));
   if result.len()>=grant["maxRetainedLocalRepairHypotheses"].as_u64().unwrap_or(4).max(1)as usize{return Ok(result);}
  }
 }
 Ok(result)
}

/// New joint hypothesis construction retains multiple coordinated source IR edits.
pub(super) fn derive_joint(p:&Value,report:&Value,grant:&Value,memory:u64,cancel:&AtomicBool)->Result<Vec<Vec<Value>>,String>{causal_joint_repair::derive(p,report,grant,memory,cancel)}
pub(super) fn derive_joint_in_budget(p:&Value,report:&Value,grant:&Value,memory:u64,b:&mut Budget,c:&AtomicBool)->Result<Vec<Vec<Value>>,String>{causal_joint_repair::derive_in_budget(p,report,grant,memory,b,c)}
