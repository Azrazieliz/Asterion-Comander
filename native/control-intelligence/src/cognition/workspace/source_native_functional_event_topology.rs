//! Learn an event concept from the functional arrangement of actual source
//! participants over adjacent original event observations, not the name of
//! an observer primitive. Source-scoped held contrasts discriminate
//! reusable participant topology from unrelated event labels.
use super::*;
use std::collections::VecDeque;
const VERSION:&str="asterion.control.native-functional-event-topology/1";
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq,PartialOrd,Ord)]
struct Motif{direction:String,shared_roles:BTreeSet<(String,String)>}
#[derive(Clone,Serialize,Deserialize)]
struct Peer{id:String,motif:Motif,refs:Vec<SourceRef>,witness:Value}
#[derive(Clone,Serialize,Deserialize)]
pub(super) struct Topology{schema:String,source_event:String,scope:Scope,slots:BTreeSet<String>,peers:Vec<Peer>,complete:bool,pins:BTreeSet<String>,refs:Vec<SourceRef>}
#[derive(Clone,Serialize,Deserialize,PartialEq,Eq,PartialOrd,Ord)]
struct Outcome{predicate:String,negative:bool,role_map:BTreeMap<String,String>,classes:Vec<Vec<String>>}
#[derive(Clone,Serialize,Deserialize)]
pub(super) struct RuleModel{
 id:String,outcome:Outcome,motifs:Vec<Motif>,fit:BTreeSet<String>,held:BTreeSet<String>,positive_held:BTreeSet<String>,contrast_held:BTreeSet<String>,excluded_roots:BTreeSet<String>,excluded_pins:BTreeSet<String>,fit_primitives:BTreeSet<String>,held_primitives:BTreeSet<String>,held_proofs:Vec<Value>,competitive_replacement:Value
}
#[derive(Clone,Serialize,Deserialize)]
pub(super) struct Retained{active:RuleModel,predecessor:Option<RuleModel>}
const STATE:&str="actualNativeFunctionalEventTopologyModels";
fn charge(work:&mut u64)->bool{if *work==0{false}else{*work-=1;true}}
fn model_id(m:&RuleModel)->String{fingerprint(&(&m.outcome,&m.motifs,&m.fit,&m.held,&m.positive_held,&m.contrast_held,&m.excluded_roots,&m.excluded_pins,&m.fit_primitives,&m.held_primitives,&m.held_proofs,&m.competitive_replacement))}
fn outcome(e:&Example)->Outcome{Outcome{predicate:e.native_predicate.clone(),negative:e.negative,role_map:e.role_map.clone(),classes:role_classes(e)}}
pub(super) fn topology_refs(t:&Topology)->&[SourceRef]{&t.refs}
pub(super) fn usable(t:&Topology)->bool{t.complete&&!t.peers.is_empty()}
pub(super) fn topology_pins(t:&Topology)->&BTreeSet<String>{&t.pins}
pub(super) fn valid_topology(t:&Topology,e:&Example,live:&Live)->bool{
 t.schema==VERSION&&t.scope==e.clock_scope&&t.slots==e.projected_slots&&!t.source_event.is_empty()&&!t.refs.is_empty()&&t.refs.iter().all(|r|e.refs.contains(r)&&live.valid(r))&&t.pins.is_subset(&e.pins)&&t.peers.iter().all(|p|p.id!=t.source_event&&!p.id.is_empty()&&!p.motif.shared_roles.is_empty()&&p.motif.shared_roles.iter().all(|(a,_)|t.slots.contains(a))&&p.refs.iter().all(|r|t.refs.contains(r)))
}
pub(super) fn acquire(scene:&Scene,p:&Projected,projected:&BTreeMap<&str,&Projected>,selected:&BTreeMap<String,Vec<&Relation>>,live:&Live,work:&mut u64,c:&AtomicBool)->Result<Topology,String>{
 let mut peers=vec![];let mut refs=p.refs.clone();let mut pins=p.pins.clone();let mut complete=true;
 let Some(o)=scene.occurrences.get(&p.id)else{return Ok(Topology{schema:VERSION.into(),source_event:p.id.clone(),scope:p.scope.clone(),slots:p.roles.keys().cloned().collect(),peers,complete:false,pins,refs});};
 let mut seen=BTreeSet::new();
 for r in scene.relations.values().filter(|r|r.source_relation=="conditional original source antecedent observation precedes independently held projected response observation"&&r.status==Status::Conditional&&(r.from==p.id||r.to==p.id)){
  stop(c)?;if !charge(work){complete=false;break;}
  let (other,direction)=if r.from==p.id{(&r.to,"following")}else{(&r.from,"preceding")};
  let Some(q)=projected.get(other.as_str()).copied().filter(|q|q.episode==p.episode&&q.scope==p.scope&&q.id!=p.id)else{continue;};
  let Some(t)=scene.occurrences.get(other)else{continue;};let(Some(a),Some(b))=(o.source_interval.as_ref(),t.source_interval.as_ref())else{continue;};
  let(Ok(ag),Ok(bg))=(i64::try_from(a.guard),i64::try_from(b.guard))else{continue;};
  let exact=if direction=="following"{a.end.saturating_add(ag)<=b.start.saturating_sub(bg)}else{b.end.saturating_add(bg)<=a.start.saturating_sub(ag)};
  if !exact||!live.all(&r.source_facts)||!live.all(&q.refs){continue;}
  let mut pairs=BTreeSet::new();let mut witnesses=vec![];let mut source=r.source_facts.clone();
  for (slot,x) in &p.roles{for (peer_slot,y) in &q.roles{
   if !charge(work){complete=false;break;}
   if let Some(rr)=role_reference(scene,x,y,selected,live,work){
    if rr.is_empty(){continue;}
    pairs.insert((slot.clone(),peer_slot.clone()));source.extend(rr.clone());
    witnesses.push(json!({"actualOriginalEventRoleSlot":slot,"actualOriginalNeighborRoleSlot":peer_slot,"actualOriginalSourceOccurrencePair":[x,y],"actualSelectedOriginalRoleReferenceProof":rr,"actualConditionalSameSourceParticipantNotPhysicalIdentity":true}));
   }else{
    // A selected source-reference path that cannot be qualified due to
    // competing same-depiction identities is uncertainty, not absence.
    let mut agenda=VecDeque::from([x.clone()]);let mut visited=BTreeSet::from([x.clone()]);let mut ambiguous=false;
    'reference:while let Some(at)=agenda.pop_front(){for l in selected.get(&at).into_iter().flatten(){if !charge(work){complete=false;break 'reference;}let n=if l.from==at{&l.to}else{&l.from};if n==y{ambiguous=true;break 'reference;}if visited.insert(n.clone()){agenda.push_back(n.clone());}}}
    if ambiguous{complete=false;break;}
   }
   if *work==0{complete=false;break;}
  }if *work==0{break;}}
  if !complete{break;}
  if pairs.is_empty(){continue;}
  source.extend(q.refs.clone());source=canonical(source);let motif=Motif{direction:direction.into(),shared_roles:pairs};
  if !seen.insert((other.clone(),motif.clone())){continue;}
  refs.extend(source.clone());pins.extend(q.pins.clone());
  peers.push(Peer{id:other.clone(),motif,refs:source,witness:json!({"actualOriginalRootEventOccurrence":p.id,"actualOriginalOrderedNeighborEventOccurrence":q.id,"actualOriginalTemporalRelationId":r.id,"actualOriginalRootClockInterval":[a.start,a.end],"actualOriginalNeighborClockInterval":[b.start,b.end],"actualOriginalRootAndNeighborTimingGuards":[ag,bg],"actualConditionalParticipantCorrespondenceWitnesses":witnesses,"actualTemporalSourceRelationNotPhysicalCause":true})});
 }
 peers.sort_by(|a,b|a.id.cmp(&b.id).then(a.motif.cmp(&b.motif)));
 Ok(Topology{schema:VERSION.into(),source_event:p.id.clone(),scope:p.scope.clone(),slots:p.roles.keys().cloned().collect(),peers,complete,pins,refs:canonical(refs)})
}
fn accommodates(m:&Motif,p:&Peer)->bool{m.direction==p.motif.direction&&m.shared_roles.is_subset(&p.motif.shared_roles)}
#[derive(Clone)]enum Match{Witness(Vec<usize>),Absent,Unknown}
fn matched(t:&Topology,motifs:&[Motif],work:&mut u64,c:&AtomicBool)->Result<Match,String>{
 if motifs.is_empty()||!t.complete{return Ok(Match::Unknown);}
 let mut choices=vec![];
 for m in motifs{
  let mut d=vec![];for(i,p)in t.peers.iter().enumerate(){if !charge(work){return Ok(Match::Unknown);}if accommodates(m,p){d.push(i);}}
  if d.is_empty(){return Ok(Match::Absent);}choices.push(d);
 }
 // Injective motif-to-peer binding is bipartite graph matching, not an
 // exponential enumeration. Augmenting paths reopen earlier assignments.
 let mut order=(0..motifs.len()).collect::<Vec<_>>();order.sort_by_key(|i|choices[*i].len());
 let mut chosen=vec![None::<usize>;motifs.len()];let mut owner=vec![None::<usize>;t.peers.len()];
 for root in order{
  let mut queue=VecDeque::from([root]);let mut seen_role=BTreeSet::from([root]);let mut predecessor=BTreeMap::<usize,usize>::new();let mut end=None;
  'search:while let Some(role)=queue.pop_front(){stop(c)?;for &peer in &choices[role]{if !charge(work){return Ok(Match::Unknown);}if predecessor.contains_key(&peer){continue;}predecessor.insert(peer,role);
    if let Some(other)=owner[peer]{if seen_role.insert(other){queue.push_back(other);}}else{end=Some(peer);break 'search;}
  }}
  let Some(mut peer)=end else{return Ok(Match::Absent);};
  loop{let role=predecessor[&peer];let old=chosen[role].replace(peer);owner[peer]=Some(role);if let Some(old)=old{peer=old;}else{break;}}
 }
 Ok(Match::Witness(chosen.into_iter().flatten().collect()))
}
fn proof_match(t:&Topology,motifs:&[Motif],indexes:&[usize])->Value{
 json!(motifs.iter().zip(indexes).filter_map(|(m,&i)|t.peers.get(i).map(|p|json!({"actualLearnedFunctionalParticipantMotif":m,"actualOriginalDistinctOrderedPeerEvent":p.id,"actualOriginalFunctionalPeerRoleWitness":p.witness,"actualOriginalSourceFactReferences":p.refs}))).collect::<Vec<_>>())
}
fn feature_candidates(a:&Topology,b:&Topology,work:&mut u64,c:&AtomicBool)->Result<Vec<Vec<Motif>>,String>{
 let mut sets=BTreeSet::<Vec<Motif>>::new();
 // Generate shared relational motifs, including conjunctions with
 // distinct actual peer events. Candidate subsets are dynamically explored
 // under the work grant, not restricted to a predetermined motif count.
 let mut rows=vec![];
 for(i,x)in a.peers.iter().enumerate(){for(j,y)in b.peers.iter().enumerate(){
    stop(c)?;if !charge(work){return Ok(sets.into_iter().collect());}
    if x.motif.direction!=y.motif.direction{continue;}
    let shared=x.motif.shared_roles.intersection(&y.motif.shared_roles).cloned().collect::<BTreeSet<_>>();
    if shared.is_empty(){continue;}
    rows.push((i,j,Motif{direction:x.motif.direction.clone(),shared_roles:shared}));
 }}
 let mut agenda=VecDeque::from([(0usize,BTreeSet::<usize>::new(),BTreeSet::<usize>::new(),Vec::<Motif>::new())]);
 while let Some((start,left,right,current))=agenda.pop_front(){
    stop(c)?;if !charge(work){break;}
    if !current.is_empty(){let mut key=current.clone();key.sort();sets.insert(key);}
    for(i,(a,b,m))in rows.iter().enumerate().skip(start){
      if !charge(work){return Ok(sets.into_iter().collect());}
      if left.contains(a)||right.contains(b){continue;}
      let(mut l,mut r,mut v)=(left.clone(),right.clone(),current.clone());l.insert(*a);r.insert(*b);v.push(m.clone());
      if agenda.len()as u64>=*work{continue;}agenda.push_back((i+1,l,r,v));
    }
 }
 Ok(sets.into_iter().collect())
}
fn suitable(e:&Example)->bool{e.topology.as_ref().is_some_and(|t|t.complete&&!t.peers.is_empty())}
fn validate_model(m:&RuleModel,rows:&[Example])->bool{
 let fit=rows.iter().filter(|e|m.fit.contains(&e.identity)).collect::<Vec<_>>();let held=rows.iter().filter(|e|m.held.contains(&e.identity)).collect::<Vec<_>>();
 if m.id!=model_id(m)||m.motifs.is_empty()||m.fit.len()!=fit.len()||m.held.len()!=held.len()||m.positive_held.is_empty()||m.contrast_held.is_empty()||m.fit_primitives.len()<2||!fit.iter().chain(&held).all(|e|suitable(e))||!fit.iter().all(|a|held.iter().all(|b|independent(a,b))&&!m.excluded_roots.intersection(&a.roots).next().is_some()&&m.excluded_pins.is_disjoint(&a.pins))||!held.iter().all(|e|e.roots.is_subset(&m.excluded_roots)&&e.pins.is_subset(&m.excluded_pins)){return false;}
 let actual_fit_primitives=fit.iter().filter(|e|outcome(e)==m.outcome).map(|e|e.projected_predicate.clone()).collect::<BTreeSet<_>>();
 let actual_held_primitives=held.iter().map(|e|e.projected_predicate.clone()).collect::<BTreeSet<_>>();
 if actual_fit_primitives!=m.fit_primitives||actual_held_primitives!=m.held_primitives||held.iter().filter(|e|outcome(e)==m.outcome).any(|e|m.fit_primitives.contains(&e.projected_predicate)){return false;}
 let mut pos=BTreeSet::new();let mut contrast=BTreeSet::new();
 for r in &m.held_proofs{
    let Some(id)=r["actualOriginalHeldSourceEventExampleId"].as_str()else{return false;};let Some(e)=held.iter().find(|e|e.identity==id)else{return false;};
    let t=e.topology.as_ref().unwrap();
    if r["actualOriginalHeldFunctionalTopologyDigest"]!=fingerprint(t){return false;}
    if outcome(e)==m.outcome{
      let Some(v)=r["actualHeldMatchedDistinctPeerIndexes"].as_array()else{return false;};let Some(ids)=v.iter().map(|x|x.as_u64().and_then(|n|usize::try_from(n).ok())).collect::<Option<Vec<_>>>()else{return false;};
      if ids.len()!=m.motifs.len()||ids.iter().collect::<BTreeSet<_>>().len()!=ids.len()||!m.motifs.iter().zip(&ids).all(|(p,&i)|t.peers.get(i).is_some_and(|q|accommodates(p,q)))||!pos.insert(e.identity.clone()){return false;}
    }else if r["actualHeldCompleteTopologyNotMatched"]!=true||!contrast.insert(e.identity.clone()){return false;}
 }
 pos==m.positive_held&&contrast==m.contrast_held&&pos.len()+contrast.len()==held.len()
}
/// Fit and held partitions are selected at the original-source group
/// level before candidate motifs are generated. A held positive must use
/// an actual projected primitive not used in fitting the concept.
pub(super) fn surviving_models(prior:&Value,rows:&[Example])->Vec<Retained>{
 prior.as_array().into_iter().flatten().filter_map(|v|serde_json::from_value::<Retained>(v.clone()).ok()).filter_map(|mut r|{if !validate_model(&r.active,rows){r.active=r.predecessor.take().filter(|x|validate_model(x,rows))?;}if r.predecessor.as_ref().is_some_and(|x|!validate_model(x,rows)){r.predecessor=None;}Some(r)}).collect()
}
pub(super) fn fit_models(rows:&[Example],prior:&Value,work:&mut u64,memory:u64,c:&AtomicBool)->Result<Vec<Retained>,String>{
 let mut models=surviving_models(prior,rows);
 let outcomes=rows.iter().filter(|e|suitable(e)).map(outcome).collect::<BTreeSet<_>>();
 let mut resident=crate::cognition::engineering::resident_bytes(&json!(models))?.saturating_mul(2);
 for o in outcomes{
  stop(c)?;if !charge(work){break;}let incumbent=models.iter().position(|m|m.active.outcome==o);
  let old=incumbent.map(|i|models[i].active.clone());
  let old_rows=rows.iter().filter(|e|old.as_ref().is_some_and(|m|m.fit.contains(&e.identity)||m.held.contains(&e.identity))).collect::<Vec<_>>();
  let mut unique=Vec::<&Example>::new();
  // Preserve the actual incumbent's independent original cohorts before
  // adding new examples; a repeated view cannot displace a held source.
  for e in old_rows.iter().copied().chain(rows.iter().filter(|e|suitable(e))){
   if unique.iter().all(|x|independent(x,e)){unique.push(e);}
  }
  let positive=unique.iter().copied().filter(|e|outcome(e)==o).collect::<Vec<_>>();
  let negative=unique.iter().copied().filter(|e|outcome(e)!=o).collect::<Vec<_>>();
  if positive.len()<3||negative.len()<2{continue;}
  let primitive_count=positive.iter().map(|e|e.projected_predicate.as_str()).collect::<BTreeSet<_>>();if primitive_count.len()<3{continue;}
  let fresh=|e:&Example|old_rows.iter().all(|p|independent(p,e));
  let held_positive=positive.iter().copied().find(|e|fresh(e)&&old.as_ref().is_none_or(|m|!m.fit_primitives.contains(&e.projected_predicate)&&!m.held_primitives.contains(&e.projected_predicate))&&positive.iter().filter(|q|q.projected_predicate!=e.projected_predicate).map(|q|&q.projected_predicate).collect::<BTreeSet<_>>().len()>=2);
  let Some(h)=held_positive else{continue;};
  let Some(n)=negative.iter().copied().find(|e|fresh(e))else{continue;};
  let mut held_pos=positive.iter().copied().filter(|e|e.projected_predicate==h.projected_predicate||old.as_ref().is_some_and(|m|m.positive_held.contains(&e.identity))).collect::<Vec<_>>();
  let mut held_neg=negative.iter().copied().filter(|e|e.identity==n.identity||old.as_ref().is_some_and(|m|m.contrast_held.contains(&e.identity))).collect::<Vec<_>>();
  held_pos.sort_by(|a,b|a.identity.cmp(&b.identity));held_neg.sort_by(|a,b|a.identity.cmp(&b.identity));
  let excluded=held_pos.iter().chain(&held_neg).map(|e|e.identity.as_str()).collect::<BTreeSet<_>>();
  let held_primitives=held_pos.iter().map(|e|e.projected_predicate.as_str()).collect::<BTreeSet<_>>();
  let fit_pos=positive.iter().copied().filter(|e|!excluded.contains(e.identity.as_str())&&!held_primitives.contains(e.projected_predicate.as_str())).collect::<Vec<_>>();
  let fit_neg=negative.iter().copied().filter(|e|!excluded.contains(e.identity.as_str())).collect::<Vec<_>>();
  if fit_pos.iter().map(|e|&e.projected_predicate).collect::<BTreeSet<_>>().len()<2||fit_neg.is_empty(){continue;}
  // Existing held cases stay excluded and are re-evaluated. A challenger
  // must strictly improve on fresh independent source evidence, not just
  // invent a different pattern that performs equally on old examples.
  let mut previous_receipt=Value::Null;
  if let Some(old)=&old{
    let mut previous_errors=0usize;let mut previous_unknown=0usize;let mut comparisons=vec![];
    for e in held_pos.iter().chain(&held_neg).filter(|e|!old.held.contains(&e.identity)){
      let positive=outcome(e)==o;let r=matched(e.topology.as_ref().unwrap(),&old.motifs,work,c)?;
      let state=match r{Match::Witness(_) if positive=>true,Match::Absent if !positive=>true,Match::Unknown=>{previous_unknown+=1;false},_=>{previous_errors+=1;false}};
      comparisons.push(json!({"actualFreshOriginalHeldEventExampleId":e.identity,"actualIncumbentFunctionalPatternCorrect":state}));
    }
    if previous_unknown>0||previous_errors==0{continue;}
    previous_receipt=json!({"actualPriorFunctionalEventModelId":old.id,"actualFreshIndependentlyHeldIncumbentErrors":previous_errors,"actualFreshOriginalIncumbentComparisons":comparisons,"actualPriorHeldCohortsRetainedForChallenger":old.held});
  }
  let mut candidates=BTreeSet::new();for(i,a)in fit_pos.iter().enumerate(){for b in fit_pos.iter().skip(i+1){if a.projected_predicate==b.projected_predicate{continue;}for m in feature_candidates(a.topology.as_ref().unwrap(),b.topology.as_ref().unwrap(),work,c)?{candidates.insert(m);}if *work==0{break;}}}
  let mut best=None::<Vec<Motif>>;
  for m in candidates{
    if *work==0{break;}let mut ok=true;
    for e in &fit_pos{if !matches!(matched(e.topology.as_ref().unwrap(),&m,work,c)?,Match::Witness(_)){ok=false;break;}}
    if !ok{continue;}for e in &fit_neg{if !matches!(matched(e.topology.as_ref().unwrap(),&m,work,c)?,Match::Absent){ok=false;break;}}
    if !ok{continue;}
    let complexity=(m.len(),m.iter().map(|p|p.shared_roles.len()).sum::<usize>());
    if best.as_ref().is_none_or(|old|complexity<(old.len(),old.iter().map(|p|p.shared_roles.len()).sum())){best=Some(m);}
  }
  let Some(motifs)=best else{continue;};let mut held_proofs=vec![];let mut valid=true;
  for e in held_pos.iter().chain(&held_neg){
    let t=e.topology.as_ref().unwrap();let m=matched(t,&motifs,work,c)?;let pos=outcome(e)==o;
    let (indexes,absent)=match(m,pos){(Match::Witness(v),true)=>(v,false),(Match::Absent,false)=>(vec![],true),_=>{valid=false;break;}};
    held_proofs.push(json!({"actualOriginalHeldSourceEventExampleId":e.identity,"actualOriginalHeldFunctionalTopologyDigest":fingerprint(t),"actualHeldMatchedDistinctPeerIndexes":indexes,"actualHeldCompleteTopologyNotMatched":absent,"actualHeldIndependentOriginalPeerWitnesses":proof_match(t,&motifs,&indexes)}));
  }
  if !valid||held_proofs.len()!=held_pos.len()+held_neg.len(){continue;}
  let held=held_pos.iter().chain(&held_neg).copied().collect::<Vec<_>>();let mut m=RuleModel{id:String::new(),outcome:o,motifs,fit:fit_pos.iter().chain(&fit_neg).map(|e|e.identity.clone()).collect(),held:held.iter().map(|e|e.identity.clone()).collect(),
   positive_held:held_pos.iter().map(|e|e.identity.clone()).collect(),contrast_held:held_neg.iter().map(|e|e.identity.clone()).collect(),excluded_roots:held.iter().flat_map(|e|e.roots.iter().cloned()).collect(),excluded_pins:held.iter().flat_map(|e|e.pins.iter().cloned()).collect(),fit_primitives:fit_pos.iter().map(|e|e.projected_predicate.clone()).collect(),held_primitives:held.iter().map(|e|e.projected_predicate.clone()).collect(),held_proofs,competitive_replacement:previous_receipt};
  m.id=model_id(&m);if !validate_model(&m,rows){continue;}
  let candidate=Retained{active:m,predecessor:old};
  let cost=crate::cognition::engineering::resident_bytes(&json!(candidate))?.saturating_mul(2);
  if let Some(i)=incumbent{let prior=crate::cognition::engineering::resident_bytes(&json!(models[i]))?.saturating_mul(2);if resident.saturating_sub(prior).saturating_add(cost)>memory{continue;}resident=resident.saturating_sub(prior).saturating_add(cost);models[i]=candidate;}
  else{if resident.saturating_add(cost)>memory{continue;}resident+=cost;models.push(candidate);}
 }Ok(models)
}
pub(super) fn predictions(p:&Projected,t:&Topology,models:&[Retained],rows:&[Example],work:&mut u64,c:&AtomicBool)->Result<Vec<(String,bool,BTreeMap<String,String>,Vec<SourceRef>,Value)>,String>{
 let mut out=vec![];let roots_current=roots(&t.refs).into_iter().collect::<BTreeSet<_>>();
 for r in models{stop(c)?;if !charge(work){break;}let m=&r.active;
    if !validate_model(m,rows){continue;}
    let mut held_valid=true;
    for e in rows.iter().filter(|e|m.contrast_held.contains(&e.identity)){
      if !matches!(matched(e.topology.as_ref().unwrap(),&m.motifs,work,c)?,Match::Absent){held_valid=false;break;}
    }
    if !held_valid{continue;}
    if m.fit_primitives.contains(&p.predicate)||m.held_primitives.contains(&p.predicate)||m.outcome.role_map.values().any(|slot|!p.roles.contains_key(slot)){continue;}
    let donors=rows.iter().filter(|e|m.fit.contains(&e.identity)||m.held.contains(&e.identity)).collect::<Vec<_>>();
    if donors.iter().any(|e|!e.roots.is_disjoint(&roots_current)||!e.pins.is_disjoint(&t.pins)||e.clock_scope==p.scope||e.episode==p.episode){continue;}
    let mut classes=BTreeSet::new();if m.outcome.classes.iter().any(|group|{let Some(slot)=group.first().and_then(|r|m.outcome.role_map.get(r)).and_then(|r|p.roles.get(r))else{return true;};!classes.insert(slot)||group.iter().any(|r|m.outcome.role_map.get(r).and_then(|r|p.roles.get(r))!=Some(slot))}){continue;}
    let Match::Witness(ids)=matched(t,&m.motifs,work,c)?else{continue;};
    let refs=canonical(t.refs.iter().cloned().chain(donors.iter().flat_map(|e|e.refs.clone())).collect());
    let row=json!({"schema":VERSION,"actualIndependentlyHeldFunctionalEventModelId":m.id,"actualOriginalCurrentProjectedEventOccurrence":p.id,"actualCurrentUnseenProjectedObserverPrimitive":p.predicate,"actualOriginalFunctionalEventModelFitPrimitives":m.fit_primitives,"actualOriginalFunctionalEventModelHeldPrimitives":m.held_primitives,"actualCurrentOriginalFunctionalPeerWitnesses":proof_match(t,&m.motifs,&ids),"actualOriginalIndependentHeldFunctionalModelWitnesses":m.held_proofs,"actualConditionalNativeEventPredicate":m.outcome.predicate,"actualConditionalNativeEventNegativePolarity":m.outcome.negative,"actualConditionalOriginalNativeRoleMap":m.outcome.role_map,"actualDistinctOriginalParticipantCoReferenceClasses":m.outcome.classes,"actualOriginalSourceFactReferences":refs,"actualSourceConditionalFunctionNotPhysicalEventOrCause":true});
    out.push((m.outcome.predicate.clone(),m.outcome.negative,m.outcome.role_map.clone(),refs,row));
 }
 Ok(out)
}
pub(super) fn saved<'a>(s:&'a Interaction)->&'a Value{&s.discourse[KEY][STATE]}
pub(super) fn state_key()->&'static str{STATE}

pub(super) fn protected_examples(models:&[Retained])->BTreeSet<String>{models.iter().flat_map(|r|std::iter::once(&r.active).chain(r.predecessor.iter())).flat_map(|m|m.fit.iter().chain(&m.held).cloned()).collect()}
