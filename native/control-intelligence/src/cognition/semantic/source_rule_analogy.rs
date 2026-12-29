//! Transport an independently source-qualified relational computation to
//! previously unseen predicate and role vocabularies. This is native
//! program adaptation, not lexical similarity or transferred world fact.
//! Only destination fitting observations choose a transport. Complete
//! independent destination signed outcomes still qualify the frozen rule.
use super::*;
use source_rule_synthesis::{alpha_branch,init_match,next_match,MatchCursor};
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
struct PortTransport{from:Signature,to:Signature,destination_ports:Vec<usize>}
#[derive(Clone,Debug,Serialize,Deserialize)]
pub(super) struct Origin{donor:Box<Rule>,ports:Vec<PortTransport>}
impl Origin{
 pub(super) fn donor(&self)->&Rule{&self.donor}
 fn body(&self)->Option<RuleBody>{transport(&self.donor.body,&self.ports)}
}
fn signatures(body:&RuleBody)->Vec<Signature>{
 let mut out=vec![body.head.signature.clone()];let rest=body.all_premises().map(|p|p.signature.clone()).filter(|s|s!=&body.head.signature).collect::<BTreeSet<_>>();out.extend(rest);out
}
fn compatible(a:&Signature,b:&Signature)->bool{
 if a.roles.len()!=b.roles.len(){return false;}let(mut a,mut b)=(a.roles.clone(),b.roles.clone());a.sort();b.sort();a==b
}
fn transport(body:&RuleBody,ports:&[PortTransport])->Option<RuleBody>{
 if body.recurrence.is_some()||body.aggregate.is_some()&&!body.alternatives.is_empty()||body.all_premises().any(|p|p.signature==body.head.signature){return None;}
 let expected=signatures(body);if ports.len()!=expected.len()||ports.iter().zip(&expected).any(|(p,s)|&p.from!=s)||ports.iter().map(|p|&p.to).collect::<BTreeSet<_>>().len()!=ports.len(){return None;}
 let map=ports.iter().map(|p|(&p.from,p)).collect::<BTreeMap<_,_>>();
 for p in ports{
  if !compatible(&p.from,&p.to)||p.destination_ports.len()!=p.to.roles.len()||p.destination_ports.iter().copied().collect::<BTreeSet<_>>().len()!=p.destination_ports.len()||p.destination_ports.iter().zip(&p.to.roles).any(|(i,k)|p.from.roles.get(*i)!=Some(k)){return None;}
 }
 let pattern=|p:&Pattern|{let binding=map.get(&p.signature)?;Some(Pattern{signature:binding.to.clone(),negative:p.negative,slots:binding.destination_ports.iter().map(|i|p.slots.get(*i).copied()).collect::<Option<Vec<_>>>()?})};
 let head=pattern(&body.head)?;let mut branches=body.branches().map(|branch|branch.iter().map(&pattern).collect::<Option<Vec<_>>>()).collect::<Option<Vec<_>>>()?;
 // Canonical output variable identity follows destination argument order,
 // not old lexical or positional names. Keep shared body variable identity.
 let mut aggregate=None;for branch in &mut branches{
  let mut names=BTreeMap::new();for &slot in &head.slots{let n=names.len();names.entry(slot).or_insert(n);}
  for p in branch.iter_mut(){for slot in &mut p.slots{let n=names.len();*slot=*names.entry(*slot).or_insert(n);}}if let Some(law)=&body.aggregate{aggregate=Some(law.transported(&names)?);}branch.sort();branch.dedup();
 }
 let mut names=BTreeMap::new();let mut head=head;for slot in &mut head.slots{let n=names.len();*slot=*names.entry(*slot).or_insert(n);}
 branches.sort();branches.dedup();let body=branches.first()?.clone();let alternatives=branches.into_iter().skip(1).collect();
 Some(RuleBody{head,body,alternatives,recurrence:None,aggregate})
}
pub(super) fn reopen_frozen(construction:&Value,body:&RuleBody,donors:&[&Rule],facts:&[Fact],current:&BTreeSet<String>,budget:&mut Budget<'_>)->Result<bool,String>{
 let Some(raw)=construction.get("actualAnalogicalSourceProcedureOrigin")else{return Ok(true);};
 let Ok(origin)=serde_json::from_value::<Origin>(raw.clone())else{return Ok(false);};
 if origin.body().as_ref()!=Some(body)||!structural_rule(origin.donor())||!donors.iter().any(|r|r.identity==origin.donor().identity){return Ok(false);}
 replay(origin.donor(),facts,current,budget)
}
pub(super) fn origin(rule:&Rule)->Option<Origin>{serde_json::from_value(rule.induction_evidence.as_ref()?["body"]["actualFitOnlyConstruction"]["actualAnalogicalSourceProcedureOrigin"].clone()).ok()}
pub(super) fn validate_origin(rule:&Rule)->bool{
 let raw=rule.induction_evidence.as_ref().and_then(|e|e["body"]["actualFitOnlyConstruction"].get("actualAnalogicalSourceProcedureOrigin"));let Some(raw)=raw else{return true;};
 let Ok(origin)=serde_json::from_value::<Origin>(raw.clone())else{return false;};let donor=origin.donor();
 if donor.body.head.signature==rule.body.head.signature||donor.project!=rule.project||!structural_rule(donor)||origin.body().as_ref()!=Some(&rule.body){return false;}
 let earlier=case_lineages(donor);let destination=rule.fit.iter().chain(&rule.qualification).map(|r|&r.lineage);
 if destination.into_iter().any(|d|earlier.iter().any(|old|!independent(old,d)))||!donor.supporting_roots.is_subset(&rule.supporting_roots)||!donor.supporting_pins.is_subset(&rule.supporting_pins)||!donor.source_receipts.is_subset(&rule.source_receipts){return false;}
 true
}
#[derive(Clone,Debug,Serialize,Deserialize)]
enum Task{
 Choose{ports:Vec<PortTransport>,next:usize},
 Permute{ports:Vec<PortTransport>,to:Signature,order:Vec<usize>,next:usize},
 Evaluate{ports:Vec<PortTransport>,body:RuleBody,case_at:usize,branch_at:usize,matching:Option<MatchCursor>,#[serde(default)] counted:Option<source_rule_cardinality::TransportFitCursor>,#[serde(default)] counted_proof:Option<Value>},
}
#[derive(Clone,Debug,Serialize,Deserialize)]
struct Success{donor:String,ports:Vec<PortTransport>,body:RuleBody,#[serde(default)] counted_fit:Option<Value>}
#[derive(Clone,Debug,Serialize,Deserialize)]
struct State{basis:String,donor_at:usize,started:bool,agenda:Vec<Task>,tested:usize,best_cost:Option<(usize,usize)>,best:Vec<Success>,ambiguous:bool}
pub(super) struct Discovery{pub body:Option<RuleBody>,pub checkpoint:Value,pub disposition:Value}
fn seal(s:&State)->Result<Value,String>{let body=serde_json::to_value(s).map_err(|e|e.to_string())?;Ok(json!({"schema":"asterion.control.renewable-source-rule-analogy/1","digest":key("control.meaning.source-rule-analogy",&body)?,"body":body}))}
fn open(prior:&Value,basis:&str)->Result<Option<State>,String>{
 if prior["schema"]!="asterion.control.renewable-source-rule-analogy/1"||prior["body"]["basis"]!=basis{return Ok(None);}
 if prior["digest"]!=key("control.meaning.source-rule-analogy",&prior["body"])?{return Err("E_INTEGRITY: original native source transport frontier".into());}
 serde_json::from_value(prior["body"].clone()).map(Some).map_err(|e|e.to_string())
}
fn disposition(s:&State,complete:bool,reason:&str)->Value{json!({"actualFitOnlyAnalogicalSourceRuleTransfer":true,"actualOriginalTransportFitBasis":s.basis,"actualSourceProcedureTransportsCompared":s.tested,"actualSearchComplete":complete,"actualDiscoveryDisposition":reason,"actualFitOptimalCoverCost":s.best_cost,"actualFitIndistinguishableCandidateWitnesses":s.best.iter().map(|x|&x.body).collect::<Vec<_>>(),"actualCandidateSelectedOnlyByUniqueFitStructure":complete&&!s.ambiguous&&s.best.len()==1,"actualIndependentOutcomeLabelsUsedToSelectCandidate":false,"actualIndependentBranchOutcomeQualificationStillRequired":true,"externalEffectsAuthorized":false})}
fn pending(s:&State,memory:u64,reason:&str)->Result<Discovery,String>{let cp=seal(s)?;let bytes=extent(&cp)?.saturating_mul(2);let mut report=disposition(s,false,reason);report["actualMinimumFrontierMemoryBytes"]=json!(bytes);report["actualRenewableFrontierRetained"]=json!(bytes<=memory);Ok(Discovery{body:None,checkpoint:if bytes<=memory{cp}else{Value::Null},disposition:report})}
fn same(a:&RuleBody,b:&RuleBody,budget:&mut Budget<'_>)->Result<Option<bool>,String>{
 if a.aggregate.is_some()||b.aggregate.is_some(){return source_rule_cardinality::same(a,b,budget);}
 if a.head!=b.head||a.branches().count()!=b.branches().count(){return Ok(Some(false));}
 let make=|body:&RuleBody,branch:&Vec<Pattern>|RuleBody{head:body.head.clone(),body:branch.clone(),alternatives:vec![],recurrence:None,aggregate:None};
 let mut used=BTreeSet::new();for x in a.branches(){
  let mut found=false;for(i,y)in b.branches().enumerate(){if used.contains(&i){continue;}match alpha_branch(&make(a,x),&make(b,y),budget)?{Some(true)=>{used.insert(i);found=true;break;},Some(false)=>{},None=>return Ok(None)}}
  if !found{return Ok(Some(false));}
 }Ok(Some(true))
}
fn consider(s:&mut State,donor:&Rule,ports:&[PortTransport],body:&RuleBody,counted_fit:Option<&Value>,budget:&mut Budget<'_>)->Result<bool,String>{
 let score=(body.all_premises().count().saturating_add(body.aggregate.is_some() as usize),body.branches().count());if s.best_cost.is_some_and(|cost|score>cost){return Ok(true);}
 if s.best_cost!=Some(score){s.best_cost=Some(score);s.best.clear();s.ambiguous=false;}
 for old in &s.best{match same(body,&old.body,budget)?{None=>return Ok(false),Some(true)=>return Ok(true),Some(false)=>{}}}
 if !s.best.is_empty(){s.ambiguous=true;}if s.best.len()<2{s.best.push(Success{donor:donor.identity.clone(),ports:ports.to_vec(),body:body.clone(),counted_fit:counted_fit.cloned()});}Ok(true)
}
fn branch(body:&RuleBody,i:usize)->Option<RuleBody>{Some(RuleBody{head:body.head.clone(),body:body.branches().nth(i)?.clone(),alternatives:vec![],recurrence:None,aggregate:None})}
fn replay(donor:&Rule,facts:&[Fact],current:&BTreeSet<String>,budget:&mut Budget<'_>)->Result<bool,String>{
 let rows=outcomes(facts,&donor.body.head.signature,&donor.project,budget)?;
 Ok(replay_rows(donor,&rows,facts,current,budget)?.is_some())
}
/// All donor source lineages must be disjoint before candidate fitting
/// starts, including upstream qualified source mechanisms.
pub(super) fn independent_donors<'a>(bank:&'a Bank,project:&Option<String>,signature:&Signature,polarity:bool,excluded:&BTreeSet<Lineage>)->Vec<&'a Rule>{
 let mut out=bank.slots.iter().filter_map(|s|s.incumbent.as_ref()).filter(|r|r.project==*project&&r.body.head.signature!=*signature&&r.body.head.negative==polarity&&r.body.recurrence.is_none()&&!r.body.all_premises().any(|p|p.signature==r.body.head.signature)&&compatible(&r.body.head.signature,signature)&&case_lineages(r).iter().all(|l|excluded.iter().all(|other|independent(l,other)))).collect::<Vec<_>>();out.sort_by(|a,b|a.identity.cmp(&b.identity));out
}
pub(super) fn derive(donors:&[&Rule],fit:&[&Outcome<'_>],facts:&[Fact],current:&BTreeSet<String>,prior:&Value,memory:u64,budget:&mut Budget<'_>)->Result<Discovery,String>{
 let Some(first)=fit.first()else{return Ok(Discovery{body:None,checkpoint:Value::Null,disposition:Value::Null});};
 let target=&first.fact.signature;let inventory=fit.iter().flat_map(|r|r.index.keys().map(|(s,_)|s.clone())).filter(|s|s!=target).collect::<BTreeSet<_>>().into_iter().collect::<Vec<_>>();
 // Bind the resumable search and every admitted donor to exact current
 // original source material, including corrections to extracted facts.
 let source_roots=donors.iter().flat_map(|r|r.supporting_roots.iter().cloned()).collect::<BTreeSet<_>>();
 let mut source_material=Vec::new();for f in facts.iter().filter(|f|source_roots.contains(&f.lineage.root)){
  if !budget.charge(1)?{return Ok(Discovery{body:None,checkpoint:prior.clone(),disposition:json!({"actualFitOnlyAnalogicalSourceRuleTransfer":true,"actualSearchComplete":false,"actualDiscoveryDisposition":"work-frontier","actualOriginalDonorIdentityInventoryPending":true,"externalEffectsAuthorized":false})});}
  source_material.push(key("control.meaning.source-analogy-original-donor-fact",&json!([ground(f),f.expression,f.atom_expression,f.pins,f.lineage,f.project]))?);
 }
 source_material.sort();
 let basis=key("control.meaning.source-rule-analogical-fit-basis",&json!([target,seals(fit)?,donors.iter().map(|r|&r.identity).collect::<Vec<_>>(),source_material]))?;
 let mut s=open(prior,&basis)?.unwrap_or(State{basis,donor_at:0,started:false,agenda:vec![],tested:0,best_cost:None,best:vec![],ambiguous:false});
 let mut resident_checks=0usize;
 loop{
  stopped(budget.cancel)?;if resident_checks>=64{resident_checks=0;if extent(&s)?.saturating_mul(3)>memory{return pending(&s,memory,"memory-frontier");}}resident_checks+=1;
  if !budget.charge(1)?{return pending(&s,memory,"work-frontier");}
  let Some(donor)=donors.get(s.donor_at).copied()else{
   if s.ambiguous||s.best.len()!=1{return Ok(Discovery{body:None,checkpoint:Value::Null,disposition:disposition(&s,true,if s.ambiguous{"indistinguishable-fit-procedure-alternatives"}else{"no-contrastive-complete-analogical-transport"})});}
   let chosen=&s.best[0];let Some(donor)=donors.iter().copied().find(|r|r.identity==chosen.donor)else{return Err("E_REVISION: original analogical source donor".into());};
   if !replay(donor,facts,current,budget)?{if budget.exhausted{return pending(&s,memory,"work-frontier");}return Ok(Discovery{body:None,checkpoint:Value::Null,disposition:disposition(&s,true,"original-donor-no-longer-reopened")});}
   let origin=Origin{donor:Box::new((*donor).clone()),ports:chosen.ports.clone()};if origin.body().as_ref()!=Some(&chosen.body){return Err("E_INTEGRITY: exact native source-rule transport changed".into());}
   let mut report=disposition(&s,true,"unique-minimum-fit-analogical-procedure");report["actualAnalogicalSourceProcedureOrigin"]=serde_json::to_value(origin).map_err(|e|e.to_string())?;report["actualOriginalDonorBehaviorIndependentlyReopened"]=json!(true);
   if let Some(fields)=chosen.counted_fit.as_ref().and_then(Value::as_object){for(k,v)in fields{report[k]=v.clone();}report["actualLearnedCountedPrimitiveTransportPreservedExactThreshold"]=json!(true);}
   let needed=extent(&report)?.saturating_mul(3);if needed>memory{let mut result=pending(&s,memory,"memory-frontier")?;result.disposition["actualMinimumFrontierMemoryBytes"]=json!(needed);return Ok(result);}
   return Ok(Discovery{body:Some(chosen.body.clone()),checkpoint:Value::Null,disposition:report});
  };
  if !s.started{
   if !replay(donor,facts,current,budget)?{if budget.exhausted{return pending(&s,memory,"work-frontier");}s.donor_at+=1;continue;}
   s.started=true;s.agenda.push(Task::Choose{ports:vec![],next:0});
  }
  let source=signatures(&donor.body);
  let Some(task)=s.agenda.pop()else{s.started=false;s.donor_at+=1;continue;};
  match task{
   Task::Choose{ports,next}=>{
    let Some(from)=source.get(ports.len())else{
     if let Some(body)=transport(&donor.body,&ports){s.agenda.push(Task::Evaluate{ports,body,case_at:0,branch_at:0,matching:None,counted:None,counted_proof:None});}continue;
    };
    let allowed=if ports.is_empty(){std::slice::from_ref(target)}else{inventory.as_slice()};let Some(to)=allowed.get(next)else{continue;};
    s.agenda.push(Task::Choose{ports:ports.clone(),next:next+1});
    if !compatible(from,to)||ports.iter().any(|p|p.to==*to){continue;}
    s.agenda.push(Task::Permute{ports,to:to.clone(),order:vec![],next:0});
   }
   Task::Permute{mut ports,to,order,next}=>{
    let Some(from)=source.get(ports.len())else{return Err("E_INTEGRITY: original source analogical role cursor".into());};
    if order.len()==to.roles.len(){ports.push(PortTransport{from:from.clone(),to,destination_ports:order});s.agenda.push(Task::Choose{ports,next:0});continue;}
    let Some(kind)=from.roles.get(next)else{continue;};s.agenda.push(Task::Permute{ports:ports.clone(),to:to.clone(),order:order.clone(),next:next+1});
    if kind!=&to.roles[order.len()]||order.contains(&next){continue;}let mut order=order;order.push(next);s.agenda.push(Task::Permute{ports,to,order,next:0});
   }
   Task::Evaluate{ports,body,case_at,branch_at,mut matching,counted,counted_proof}=>{
    if body.aggregate.is_some(){
     let proof=if let Some(proof)=counted_proof{Some(proof)}else{let(proof,next,complete)=source_rule_cardinality::fit_transported(&body,fit,counted,memory,budget)?;
      if !complete{s.agenda.push(Task::Evaluate{ports,body,case_at,branch_at,matching:None,counted:next,counted_proof:None});return pending(&s,memory,if budget.exhausted{"work-frontier"}else{"memory-frontier"});}proof};
     if let Some(proof)=proof{if !consider(&mut s,donor,&ports,&body,Some(&proof),budget)?{s.agenda.push(Task::Evaluate{ports,body,case_at,branch_at,matching:None,counted:None,counted_proof:Some(proof)});return pending(&s,memory,"work-frontier");}}
     s.tested+=1;continue;
    }
    if case_at==fit.len(){if !consider(&mut s,donor,&ports,&body,None,budget)?{s.agenda.push(Task::Evaluate{ports,body,case_at,branch_at,matching,counted:None,counted_proof:None});return pending(&s,memory,"work-frontier");}s.tested+=1;continue;}
    let row=fit[case_at];let expected=row.fact.negative==body.head.negative;
    let Some(branch)=branch(&body,branch_at)else{if !expected{s.agenda.push(Task::Evaluate{ports,body,case_at:case_at+1,branch_at:0,matching:None,counted:None,counted_proof:None});}else{s.tested+=1;}continue;};
    if bind(&body.head,&Ground{negative:body.head.negative,..ground(row.fact)},&BTreeMap::new()).is_none(){s.tested+=1;continue;}
    let Some(mut cursor)=matching.take().or_else(||init_match(&branch,row))else{s.tested+=1;continue;};
    match next_match(&branch,row,&mut cursor,budget)?{
     None=>{s.agenda.push(Task::Evaluate{ports,body,case_at,branch_at,matching:Some(cursor),counted:None,counted_proof:None});return pending(&s,memory,"work-frontier");},
     Some(true)=>{if expected{s.agenda.push(Task::Evaluate{ports,body,case_at:case_at+1,branch_at:0,matching:None,counted:None,counted_proof:None});}else{s.tested+=1;}},
     Some(false)=>s.agenda.push(Task::Evaluate{ports,body,case_at,branch_at:branch_at+1,matching:None,counted:None,counted_proof:None}),
    }
   }
  }
 }
}
