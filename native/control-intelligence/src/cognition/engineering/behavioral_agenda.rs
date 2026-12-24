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
fn context_free_holes(v:&Value)->bool{
 if grammar::hole(v).is_some(){return v["bind"].as_object().is_none_or(|m|m.is_empty());}
 if v["op"]=="const"{return true;}
 match v{Value::Array(a)=>a.iter().all(context_free_holes),Value::Object(o)=>o.iter().all(|(k,x)|v["op"]=="match"&&k=="pattern"||context_free_holes(x)),_=>true}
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
 "costLevel":s["cost"],"actualExecutedCandidates":s["executed"],"retainedBehaviorVectors":s["bank"].as_array().map_or(0,Vec::len),"observationalAlternativesDeferred":s["equivalent"],"memoizedFitEvaluations":s["memoizedFitEvaluations"],"fullFitCandidateReplays":s["fullFitCandidateReplays"],"independentQualification":false,"publicationAuthorized":false}))}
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
 }else{json!({"pin":pin,"cost":1,"production":0,"indices":null,"costPartition":0,"bank":[],"seen":[],"signatures":[],"trial":null,"executed":0,"equivalent":0,"unsupportedScopeProductions":grammar.productions.iter().filter(|p|!p.requires.is_empty()).count(),"memoizedFitEvaluations":0,"fullFitCandidateReplays":0,"invalid":0})};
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
    if s["trial"]["memoOperands"].is_object()&&s["trial"]["fullReplay"]!=true{
     // A fit-vector equivalence class is only a search aid. Replay the
     // exact newly assembled ordinary source on every fit input before
     // exposing a candidate to independent evaluation.
     s["trial"]["fullReplay"]=json!(true);s["trial"]["row"]=json!(0);s["trial"]["outputs"]=json!([]);s["trial"]["vm"]=Value::Null;
     s["fullFitCandidateReplays"]=json!(s["fullFitCandidateReplays"].as_u64().unwrap_or(0)+1);continue;
    }
    let p=program(body,&grammar.functions);analysis::pure_closed(&p)?;
    return Ok(json!({"schema":SCHEMA,"state":"native-fit-composition-found","complete":true,"program":p,"sourceRoots":source,
      "structuralCost":cost,"fitBehaviorVector":outputs,"actualFitRows":fit.len(),"actualExecutedCandidates":s["executed"],"retainedBehaviorVectors":s["bank"].as_array().unwrap().len(),
      "observationalAlternativesDeferred":s["equivalent"],"memoizedFitEvaluations":s["memoizedFitEvaluations"],"fullFitCandidateReplays":s["fullFitCandidateReplays"],"heldOpened":false,"independentQualification":false,"candidateActivated":false,"publicationAuthorized":false,"externalEffectsAuthorized":false}));
   }
   if signatures.insert(signature.clone()){
    s["signatures"].as_array_mut().unwrap().push(json!(signature));s["bank"].as_array_mut().unwrap().push(json!({"body":body,"type":kind,"cost":cost,"roots":source,"signature":signature,"fitVector":outputs}));
   }else{s["equivalent"]=json!(s["equivalent"].as_u64().unwrap_or(0)+1);}
   s["trial"]=Value::Null;continue;
  }
  if s["trial"]["vm"].is_null(){
   let memo=s["trial"]["memoOperands"].as_object().filter(|_|s["trial"]["fullReplay"]!=true);
   let body=if let Some(memo)=memo{
    let args=memo.iter().map(|(id,vector)|Ok((id.clone(),json!({"op":"const","value":vector.as_array().and_then(|v|v.get(at)).ok_or("E_AGENDA: original child fit vector")?})))).collect::<Result<BTreeMap<_,_>,String>>()?;
    let body=substitute(&s["trial"]["memoTemplate"],&args)?;
    s["memoizedFitEvaluations"]=json!(s["memoizedFitEvaluations"].as_u64().unwrap_or(0)+1);body
   }else{s["trial"]["body"].clone()};
   let p=program(body,&grammar.functions);s["trial"]["vm"]=crate::cognition::continuation::start(&p,&fit[at].input)?;
  }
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
  let memo=if !holes.is_empty()&&context_free_holes(&p.template)&&chosen.iter().all(|r|r["fitVector"].as_array().is_some_and(|v|v.len()==fit.len())){
   Some(holes.keys().zip(&chosen).map(|(id,r)|(id.clone(),r["fitVector"].clone())).collect::<BTreeMap<_,_>>())
  }else{None};Some((body,roots,memo))
 }else{None};
 if !bump(&mut indices,&lengths){s["costPartition"]=json!(partition+1);s["indices"]=Value::Null;}else{s["indices"]=json!(indices);}
 if let Some((body,roots,memo))=candidate{
  let digest_value=digest("control.behavioral-agenda.closed-source",&body)?;
  if seen.insert(digest_value.clone()){
   s["seen"].as_array_mut().unwrap().push(json!(digest_value));
   let pbody=program(body.clone(),&grammar.functions);
   if analysis::pure_closed(&pbody).is_ok(){s["trial"]=json!({"body":body,"type":p.result_type,"roots":roots,"row":0,"outputs":[],"vm":null,"memoTemplate":p.template,"memoOperands":memo,"fullReplay":false});}
   else{s["invalid"]=json!(s["invalid"].as_u64().unwrap_or(0)+1);}
  }
 }
 }
 suspended(&s,Value::Null)
}

/// Goal-directed join on the already observed semantic vector bank. Instead
/// of enumerating all pairs and discarding them at the next structural depth,
/// invert a closed source-admitted root relation to retrieve exact compatible
/// child vectors. Structural record projection needs no numeric special case.
/// The original complete search cursor is never modified or discarded.
pub(super) fn target_seed(q:&Value,cancel:&AtomicBool)->Result<Value,String>{
 let grammar=Grammar::read(&q["grammar"])?;
 let observations:Vec<Observation>=serde_json::from_value(q["observations"].clone()).map_err(|e|format!("E_INPUT: original target fit rows {e}"))?;
 let fit=observations.iter().filter(|r|r.partition=="fit").collect::<Vec<_>>();if fit.len()<2{return Err("E_AGENDA: distinct original fitting rows required".into());}
 let cp=&q["agendaCheckpoint"];let state=&cp["state"];let pin=digest("control.behavioral-agenda.input",&json!({"grammar":grammar,"fit":fit}))?;
 if cp["digest"]!=digest("control.behavioral-agenda.cursor",state)?||state["pin"]!=pin{return Err("E_REVISION: original semantic vector bank changed".into());}
 let budget=q["grant"]["memoryBytes"].as_u64().unwrap_or(192<<20);let held=resident_bytes(q)?.saturating_mul(2);let memory=budget.checked_sub(held).filter(|v|*v>0).ok_or("E_RESOURCE: original vector bank target join")?;
 let target=fit.iter().map(|r|r.output.clone()).collect::<Vec<_>>();let bank=state["bank"].as_array().ok_or("E_AGENDA: retained semantic vector bank")?;
 let observed_type=|row:&Value,wanted:&str|compatible(row["type"].as_str().unwrap_or(""),wanted)||row["type"]=="any"&&row["fitVector"].as_array().is_some_and(|v|v.iter().all(|x|match wanted{"integer"=>x.as_i64().is_some(),"boolean"=>x.is_boolean(),"array"=>x.is_array(),"record"=>x.is_object(),_=>false}));
 let mut by_vector=BTreeMap::<String,Vec<usize>>::new();for(i,row)in bank.iter().enumerate(){if row["fitVector"].as_array().is_some_and(|v|v.len()==fit.len()){by_vector.entry(row["fitVector"].to_string()).or_default().push(i);}}
 let mut best:Option<(u64,usize,String,Value,BTreeSet<String>,Vec<String>,String)>=None;let mut proposed_count=0u64;let mut joins=0u64;
 let mut admit=|p:&grammar::Production,selected:BTreeMap<String,usize>|->Result<(),String>{
  let mut args=BTreeMap::new();let mut roots=p.source_roots.iter().cloned().collect::<BTreeSet<_>>();let mut cost=1u64;let mut refined=vec![];
  for(id,i)in selected{let row=&bank[i];args.insert(id.clone(),row["body"].clone());cost=cost.saturating_add(row["cost"].as_u64().unwrap_or(u64::MAX));roots.extend(row["roots"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));if row["type"]=="any"{refined.push(id);}}
  if q["grant"]["maximumCost"].as_u64().is_some_and(|limit|cost>limit){return Ok(());}
  let body=substitute(&p.template,&args)?;let program=program(body,&grammar.functions);if analysis::pure_closed(&program).is_ok(){let size=program.to_string().len();let key=digest("control.target-joined-candidate",&program)?;proposed_count+=1;if best.as_ref().is_none_or(|b|(cost,size,&key)<(b.0,b.1,&b.2)){best=Some((cost,size,key,program,roots,refined,p.id.clone()));}}Ok(())
 };
 for p in &grammar.productions{if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: native target vector join".into());}if !p.requires.is_empty()||!context_free_holes(&p.template)||!compatible(&p.result_type,&grammar.start){continue;}
  if p.template["op"]=="integer"{
   let Some(a)=p.template["args"].as_array().filter(|v|v.len()==2)else{continue;};let(Some((id1,t1)),Some((id2,t2)))=(grammar::hole(&a[0]),grammar::hole(&a[1]))else{continue;};if id1==id2{continue;}
   let Some(operator)=p.template["operator"].as_str().filter(|x|matches!(*x,"add"|"sub"|"mul"))else{continue;};
   for(i,row)in bank.iter().enumerate().filter(|(_,r)|observed_type(r,t1)){if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: native target relation join".into());}
    let Some(values)=row["fitVector"].as_array().filter(|v|v.len()==target.len())else{continue;};let mut required=vec![];let mut valid=true;
    for (a,y) in values.iter().zip(&target){let(Some(a),Some(y))=(a.as_i64(),y.as_i64())else{valid=false;break;};let b=match operator{"add"=>y.checked_sub(a),"sub"=>a.checked_sub(y),"mul" if a!=0&&y.checked_rem(a)==Some(0)=>y.checked_div(a),_=>None};let Some(b)=b else{valid=false;break;};required.push(json!(b));}
    if !valid{continue;}joins+=1;if let Some(indices)=by_vector.get(&json!(required).to_string()){for &j in indices{if observed_type(&bank[j],t2){admit(p,BTreeMap::from([(id1.into(),i),(id2.into(),j)]))?;}}}
   }
  }else if p.template["op"]=="record"{
   let Some(fields)=p.template["fields"].as_object()else{continue;};let mut selected=BTreeMap::new();let mut valid=true;
   if !target.iter().all(|x|x.as_object().is_some_and(|m|m.len()==fields.len()&&m.keys().eq(fields.keys()))){continue;}
   for (field,template)in fields{let Some((id,wanted))=grammar::hole(template)else{valid=false;break;};let desired=target.iter().map(|row|row[field].clone()).collect::<Vec<_>>();joins+=1;
    let found=by_vector.get(&json!(desired).to_string()).into_iter().flatten().filter(|&&i|observed_type(&bank[i],wanted)).min_by_key(|&&i|bank[i]["cost"].as_u64().unwrap_or(u64::MAX)).copied();
    let Some(found)=found else{valid=false;break;};if selected.insert(id.to_owned(),found).is_some_and(|old|old!=found){valid=false;break;}
   }if valid{admit(p,selected)?;}
  }
 }
 let Some((cost,_,_,program,roots,refined,production))=best else{return Ok(json!({"state":"target-vector-join-unresolved","originalSearchPreserved":true,"actualVectorLookups":joins,"candidateActivated":false}));};
 let mut receipts=vec![];let mut grant=q.get("grant").cloned().unwrap_or_else(||json!({}));grant["memoryBytes"]=json!(memory);
 for row in &fit{if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: original target join replay".into());}let result=crate::cognition::continuation::run(&program,&row.input,&grant,cancel)?;if result["state"]!="completed"||result["result"]!=row.output{return Ok(json!({"state":"target-vector-join-not-verified","candidate":program,"execution":result,"originalSearchPreserved":true,"candidateActivated":false}));}receipts.push(json!({"sourceRow":row.id,"actual":result["result"],"expected":row.output,"matched":true}));}
 Ok(json!({"state":"native-target-joined-fit-candidate","program":program,"sourceRoots":roots,"structuralCost":cost,"rootProductionId":production,"fitObservedTypeRefinements":refined,"actualVectorLookups":joins,"structuralCandidatesMatchedFitVector":proposed_count,"actualFullSourceFitReplay":receipts,"originalSearchPreserved":true,"heldOpened":false,"independentQualification":false,"candidateActivated":false,"publicationAuthorized":false,"externalEffectsAuthorized":false}))
}
