//! Bottom-up native behavioral synthesis over acquired typed source
//! productions. Retain one cheapest representative of each observed value
//! vector for expansion, rather than a frontier of partially duplicated ASTs.
//! Observational equivalence is only a fit-time search strategy, never a proof
//! that alternative programs behave identically on unseen inputs.
use super::{analysis,digest,grammar::{self,Grammar},program,resident_bytes,Observation};
use serde_json::{json,Value};use std::{collections::{BTreeMap,BTreeSet},sync::atomic::{AtomicBool,Ordering}};
const SCHEMA:&str="asterion.control.behavioral-agenda/1";
fn substitute(v:&Value,args:&BTreeMap<String,Value>)->Result<Value,String>{
 if let Some((id,_))=grammar::hole(v){return args.get(id).cloned().ok_or("E_AGENDA: missing typed operand".into());}
 if v["op"]=="const"{return Ok(v.clone());}
 Ok(match v{
  Value::Array(a)=>Value::Array(a.iter().map(|x|substitute(x,args)).collect::<Result<_,_>>()?),
  Value::Object(o)=>Value::Object(o.iter().map(|(k,x)|Ok((k.clone(),if v["op"]=="match"&&k=="pattern"{x.clone()}else{substitute(x,args)?}))).collect::<Result<_,String>>()?),
  _=>v.clone()
 })
}
fn compatible(actual:&str,wanted:&str)->bool{wanted=="any"||actual==wanted}
// Exact-cost partitioning avoids enumerating the Cartesian product of all
// smaller values merely to discard almost every tuple at the current cost.
fn partitions(costs:&[BTreeSet<u64>],remaining:u64,at:usize,chosen:&mut Vec<u64>,out:&mut Vec<Vec<u64>>,limit:usize)->Result<(),String>{
 if at==costs.len(){if remaining==0{if out.len()>=limit{return Err("E_RESOURCE: native agenda cost partition workspace".into());}out.push(chosen.clone());}return Ok(());}
 let min_tail=costs[at+1..].iter().map(|s|s.iter().next().copied().unwrap_or(u64::MAX)).fold(0u64,u64::saturating_add);
 for &cost in &costs[at]{if cost>remaining||remaining-cost<min_tail{break;}chosen.push(cost);partitions(costs,remaining-cost,at+1,chosen,out,limit)?;chosen.pop();}Ok(())
}
fn bump(indices:&mut [usize],lengths:&[usize])->bool{
 for i in (0..indices.len()).rev(){indices[i]+=1;if indices[i]<lengths[i]{return true;}indices[i]=0;}
 false
}
fn suspended(s:&Value,b:Value)->Result<Value,String>{Ok(json!({"schema":SCHEMA,"state":"suspended","complete":false,"checkpoint":{"digest":digest("control.behavioral-agenda.cursor",s)?,"state":s},"blocker":b,
 "costLevel":s["cost"],"actualExecutedCandidates":s["executed"],"retainedBehaviorVectors":s["bank"].as_array().map_or(0,Vec::len),"observationalAlternativesDeferred":s["equivalent"],"independentQualification":false,"publicationAuthorized":false}))}
pub(super) fn run(q:&Value,cancel:&AtomicBool)->Result<Value,String>{
 let grammar=Grammar::read(&q["grammar"])?;
 let observations:Vec<Observation>=serde_json::from_value(q["observations"].clone()).map_err(|e|format!("E_INPUT: source observations {e}"))?;
 let fit=observations.iter().filter(|row|row.partition=="fit").collect::<Vec<_>>();
 if fit.len()<2||fit.iter().any(|r|r.id.is_empty()||r.source_root.is_empty()||r.execution_input.is_some()||r.execution_scope.is_some()){return Err("E_AGENDA: at least two direct original fit cases required".into());}
 if fit.iter().map(|r|&r.input).collect::<Vec<_>>().windows(2).all(|p|p[0]==p[1]){return Err("E_AGENDA: distinct fitting inputs required".into());}
 if grammar.productions.is_empty(){return Err("E_AGENDA: acquired source productions required".into());}
 let pin=digest("control.behavioral-agenda.input",&json!({"grammar":grammar,"fit":fit}))?;
 let mut s=if let Some(cp)=q.get("checkpoint"){
  let body=&cp["state"];if cp["digest"]!=digest("control.behavioral-agenda.cursor",body)?||body["pin"]!=pin||!body.get("costPartition").is_some(){return Err("E_REVISION: behavioral agenda original evidence changed".into());}body.clone()
 }else{json!({"pin":pin,"cost":1,"production":0,"indices":null,"costPartition":0,"bank":[],"seen":[],"signatures":[],"trial":null,"executed":0,"equivalent":0,"unsupportedScopeProductions":grammar.productions.iter().filter(|p|!p.requires.is_empty()).count(),"invalid":0})};
 let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(128<<20);
 let quantum=q["grant"]["agendaWork"].as_u64().unwrap_or(64).max(1);
 let mut seen=s["seen"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect::<BTreeSet<_>>();
 let mut signatures=s["signatures"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect::<BTreeSet<_>>();
 for _ in 0..quantum{
 let used=resident_bytes(&s)?.saturating_mul(2).saturating_add(resident_bytes(&q["grammar"])?.saturating_mul(2));
 let available=memory.saturating_sub(used);
 if available<4<<20{return suspended(&s,json!({"kind":"memory","minimumMemoryBytes":used.saturating_add(4<<20)}));}
 if cancel.load(Ordering::Acquire){return suspended(&s,json!({"kind":"interrupted"}));}
 let cost=s["cost"].as_u64().ok_or("E_AGENDA: cost cursor")?;
 if q["grant"]["maximumCost"].as_u64().is_some_and(|max|cost>max){return suspended(&s,json!({"kind":"owner-cost-grant","nextStructuralCost":cost}));}
 if !s["trial"].is_null(){
  let at=s["trial"]["row"].as_u64().unwrap_or(0)as usize;
  if at==fit.len(){
   let outputs=s["trial"]["outputs"].clone();let body=s["trial"]["body"].clone();let kind=s["trial"]["type"].as_str().unwrap_or("").to_owned();
   let source=s["trial"]["roots"].clone();let signature=digest("control.behavioral-agenda.fit-vector",&json!({"type":kind,"outputs":outputs}))?;
   let matches=compatible(&kind,&grammar.start)&&outputs.as_array().is_some_and(|values|values.len()==fit.len()&&values.iter().zip(&fit).all(|(value,row)|value==&row.output));
   s["executed"]=json!(s["executed"].as_u64().unwrap_or(0)+1);
   if matches{
    let p=program(body,&grammar.functions);analysis::pure_closed(&p)?;
    return Ok(json!({"schema":SCHEMA,"state":"native-fit-composition-found","complete":true,"program":p,"sourceRoots":source,
      "structuralCost":cost,"fitBehaviorVector":outputs,"actualFitRows":fit.len(),"actualExecutedCandidates":s["executed"],"retainedBehaviorVectors":s["bank"].as_array().unwrap().len(),
      "observationalAlternativesDeferred":s["equivalent"],"heldOpened":false,"independentQualification":false,"candidateActivated":false,"publicationAuthorized":false,"externalEffectsAuthorized":false}));
   }
   if signatures.insert(signature.clone()){
    s["signatures"].as_array_mut().unwrap().push(json!(signature));s["bank"].as_array_mut().unwrap().push(json!({"body":body,"type":kind,"cost":cost,"roots":source,"signature":signature,"fitVector":outputs}));
   }else{s["equivalent"]=json!(s["equivalent"].as_u64().unwrap_or(0)+1);}
   s["trial"]=Value::Null;continue;
  }
  let p=program(s["trial"]["body"].clone(),&grammar.functions);
  if s["trial"]["vm"].is_null(){s["trial"]["vm"]=crate::cognition::continuation::start(&p,&fit[at].input)?;}
  let mut grant=q.get("grant").cloned().unwrap_or_else(||json!({}));grant["memoryBytes"]=json!(available);
  let result=crate::cognition::continuation::resume(&s["trial"]["vm"],&grant,cancel)?;
  if result["state"]=="suspended"{s["trial"]["vm"]=result["checkpoint"].clone();let mut b=result["blocker"].clone();super::include_parent_memory(&mut b,used);return suspended(&s,b);}
  if result["state"]!="completed"{s["invalid"]=json!(s["invalid"].as_u64().unwrap_or(0)+1);s["trial"]=Value::Null;continue;}
  s["trial"]["outputs"].as_array_mut().unwrap().push(result["result"].clone());s["trial"]["row"]=json!(at+1);s["trial"]["vm"]=Value::Null;continue;
 }
 let at=s["production"].as_u64().unwrap_or(0)as usize;
 if at>=grammar.productions.len(){s["production"]=json!(0);s["indices"]=Value::Null;s["costPartition"]=json!(0);s["cost"]=json!(cost+1);continue;}
 let p=&grammar.productions[at];let mut holes=BTreeMap::new();grammar::holes(&p.template,&mut holes)?;
 if !p.requires.is_empty(){s["production"]=json!(at+1);s["indices"]=Value::Null;s["costPartition"]=json!(0);continue;}
 let bank=s["bank"].as_array().unwrap();
 let domains=holes.values().map(|kind|bank.iter().enumerate().filter(|(_,r)|r["cost"].as_u64().unwrap_or(cost)<cost&&compatible(r["type"].as_str().unwrap_or(""),kind)).map(|(i,r)|(i,r["cost"].as_u64().unwrap())).collect::<Vec<_>>()).collect::<Vec<_>>();
 let costs=domains.iter().map(|d|d.iter().map(|(_,cost)|*cost).collect::<BTreeSet<_>>()).collect::<Vec<_>>();
 let mut permitted=vec![];let extent=(available/128).min(usize::MAX as u64)as usize;
 if let Err(e)=partitions(&costs,cost.saturating_sub(1),0,&mut vec![],&mut permitted,extent){return suspended(&s,json!({"kind":"memory","detail":e,"minimumMemoryBytes":memory.saturating_mul(2)}));}
 let partition=s["costPartition"].as_u64().unwrap_or(0)as usize;
 let Some(selected)=permitted.get(partition)else{s["production"]=json!(at+1);s["indices"]=Value::Null;s["costPartition"]=json!(0);continue;};
 let buckets=domains.iter().zip(selected).map(|(d,exact)|d.iter().filter(|(_,v)|v==exact).map(|(i,_)|*i).collect::<Vec<_>>()).collect::<Vec<_>>();
 if buckets.iter().any(Vec::is_empty){return Err("E_AGENDA: empty exact typed cost partition".into());}
 let mut indices:Vec<usize>=if s["indices"].is_null(){vec![0;holes.len()]}else{serde_json::from_value(s["indices"].clone()).map_err(|_|"E_AGENDA: combination cursor")?};
 let lengths=buckets.iter().map(Vec::len).collect::<Vec<_>>();
 if indices.len()!=lengths.len()||indices.iter().zip(&lengths).any(|(i,l)|i>=l){return Err("E_AGENDA: original combination cursor changed".into());}
 let chosen=indices.iter().zip(&buckets).map(|(&j,b)|&bank[b[j]]).collect::<Vec<_>>();
 let actual_cost=chosen.iter().map(|r|r["cost"].as_u64().unwrap_or(0)).sum::<u64>()+1;
 let candidate=if actual_cost==cost{
  let args=holes.keys().zip(&chosen).map(|(id,r)|(id.clone(),r["body"].clone())).collect::<BTreeMap<_,_>>();
  let body=substitute(&p.template,&args)?;let mut roots=p.source_roots.iter().cloned().collect::<BTreeSet<_>>();
  for row in &chosen{roots.extend(row["roots"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));}
  Some((body,roots))
 }else{None};
 if !bump(&mut indices,&lengths){s["costPartition"]=json!(partition+1);s["indices"]=Value::Null;}else{s["indices"]=json!(indices);}
 if let Some((body,roots))=candidate{
  let digest_value=digest("control.behavioral-agenda.closed-source",&body)?;
  if seen.insert(digest_value.clone()){
   s["seen"].as_array_mut().unwrap().push(json!(digest_value));
   let pbody=program(body.clone(),&grammar.functions);
   if analysis::pure_closed(&pbody).is_ok(){s["trial"]=json!({"body":body,"type":p.result_type,"roots":roots,"row":0,"outputs":[],"vm":null});}
   else{s["invalid"]=json!(s["invalid"].as_u64().unwrap_or(0)+1);}
  }
 }
 }
 suspended(&s,Value::Null)
}
