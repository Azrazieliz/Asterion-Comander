//! Learn an executable relational cardinality primitive from source
//! examples: count distinct jointly grounded witness roles, not repeated
//! reports or lexical matches. Signed source contrast chooses a threshold
//! from fitting evidence; independent outcomes must demonstrate an unseen
//! extent and necessity beyond existential matching.
use super::*;
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq,PartialOrd,Ord)]
pub(super) struct CountLaw{slots:BTreeSet<usize>,threshold:usize}
impl CountLaw{
 pub(super) fn transported(&self,names:&BTreeMap<usize,usize>)->Option<Self>{Some(Self{slots:self.slots.iter().map(|s|names.get(s).copied()).collect::<Option<BTreeSet<_>>>()?,threshold:self.threshold})}
}
fn local_slots(body:&RuleBody)->Vec<usize>{
 let head=body.head.slots.iter().copied().collect::<BTreeSet<_>>();body.body.iter().flat_map(|p|p.slots.iter().copied()).filter(|s|!head.contains(s)).collect::<BTreeSet<_>>().into_iter().collect()
}
pub(super) fn structural(body:&RuleBody)->bool{body.aggregate.as_ref().is_none_or(|law|body.recurrence.is_none()&&body.alternatives.is_empty()&&!law.slots.is_empty()&&law.threshold>=2&&law.slots.iter().all(|slot|local_slots(body).contains(slot)))}
#[derive(Clone,Debug,Serialize,Deserialize)]
struct JoinFrame{at:usize,next:usize,bindings:BTreeMap<usize,String>}
#[derive(Clone,Debug,Serialize,Deserialize)]
struct JoinCursor{order:Vec<usize>,agenda:Vec<JoinFrame>,tuples:BTreeSet<Vec<String>>}
fn start(body:&RuleBody,row:&Outcome<'_>)->JoinCursor{
 let signed=Ground{negative:body.head.negative,..ground(row.fact)};let mut order=(0..body.body.len()).collect::<Vec<_>>();order.sort_by_key(|i|row.index.get(&(body.body[*i].signature.clone(),body.body[*i].negative)).map_or(0,Vec::len));
 let agenda=bind(&body.head,&signed,&BTreeMap::new()).map(|bindings|vec![JoinFrame{at:0,next:0,bindings}]).unwrap_or_default();JoinCursor{order,agenda,tuples:BTreeSet::new()}
}
/// Every local variable tuple is derived by the actual signed input join.
/// Distinct original term identity, rather than fact multiplicity, defines
/// the count. The cursor can resume without repeating an earlier join.
fn advance(body:&RuleBody,row:&Outcome<'_>,slots:&[usize],state:&mut JoinCursor,limit:Option<usize>,memory:u64,budget:&mut Budget<'_>)->Result<bool,String>{
 let mut checks=0usize;
 while let Some(mut f)=state.agenda.pop(){
  if !budget.charge(1)?{state.agenda.push(f);return Ok(false);}
  if checks>=64{checks=0;if extent(state)?.saturating_mul(3)>memory{state.agenda.push(f);return Ok(false);}}checks+=1;
  if f.at==state.order.len(){if let Some(values)=slots.iter().map(|slot|f.bindings.get(slot).cloned()).collect::<Option<Vec<_>>>(){state.tuples.insert(values);if limit.is_some_and(|n|state.tuples.len()>=n){return Ok(true);}}continue;}
  let Some(p)=state.order.get(f.at).and_then(|i|body.body.get(*i))else{return Err("E_INTEGRITY: counted source join premise cursor".into());};
  let Some(g)=row.index.get(&(p.signature.clone(),p.negative)).and_then(|v|v.get(f.next))else{continue;};
  f.next+=1;let binding=bind(p,g,&f.bindings);let at=f.at+1;state.agenda.push(f);if let Some(bindings)=binding{state.agenda.push(JoinFrame{at,next:0,bindings});}
 }
 Ok(true)
}
pub(super) fn matches(body:&RuleBody,index:&BTreeMap<(Signature,bool),Vec<Ground>>,initial:&BTreeMap<usize,String>,budget:&mut Budget<'_>)->Result<Option<bool>,String>{
 let law=body.aggregate.as_ref().ok_or("E_INTEGRITY: native counted source rule")?;let mut order=body.body.iter().collect::<Vec<_>>();order.sort_by_key(|p|index.get(&(p.signature.clone(),p.negative)).map_or(0,Vec::len));
 let mut agenda=vec![JoinFrame{at:0,next:0,bindings:initial.clone()}];let mut tuples=BTreeSet::new();
 while let Some(mut f)=agenda.pop(){if !budget.charge(1)?{return Ok(None);}if f.at==order.len(){if let Some(tuple)=law.slots.iter().map(|v|f.bindings.get(v).cloned()).collect::<Option<Vec<_>>>(){tuples.insert(tuple);if tuples.len()>=law.threshold{return Ok(Some(true));}}continue;}
  let p=order[f.at];let Some(g)=index.get(&(p.signature.clone(),p.negative)).and_then(|rows|rows.get(f.next))else{continue;};f.next+=1;let next=bind(p,g,&f.bindings);let at=f.at+1;agenda.push(f);if let Some(bindings)=next{agenda.push(JoinFrame{at,next:0,bindings});}
 }Ok(Some(false))
}
#[derive(Clone,Debug,Serialize,Deserialize)]
struct Projection{selected:Vec<usize>,case_at:usize,last:Option<Vec<String>>,distinct:BTreeSet<Vec<String>>,counts:Vec<usize>}
#[derive(Clone,Debug,Serialize,Deserialize)]
pub(super) struct FitTrial{body:RuleBody,local:Vec<usize>,case_at:usize,joining:Option<JoinCursor>,rows:Vec<BTreeSet<Vec<String>>>,bits:Vec<bool>,projecting:Option<Projection>,complete:bool}
#[derive(Clone,Debug,Serialize,Deserialize)]
pub(super) struct Candidate{pub body:RuleBody,pub proof:Value}
impl Candidate{pub(super) fn cost(&self)->(usize,usize){(self.body.body.len().saturating_add(1),self.body.aggregate.as_ref().map_or(0,|law|law.slots.len()))}}
pub(super) fn fit_start(body:RuleBody)->Option<FitTrial>{let local=local_slots(&body);if local.is_empty(){return None;}Some(FitTrial{body,local:local.clone(),case_at:0,joining:None,rows:vec![],bits:vec![false;local.len()],projecting:None,complete:false})}
fn next_projection(bits:&mut[bool])->Option<Vec<usize>>{
 for i in 0..bits.len(){bits[i]=!bits[i];if bits[i]{return Some(bits.iter().enumerate().filter(|(_,b)|**b).map(|(i,_)|i).collect());}}
 None
}
fn from_counts(body:&RuleBody,fit:&[&Outcome<'_>],local:&[usize],selected:&[usize],counts:&[usize])->Result<(Option<Candidate>,Option<Value>),String>{
 if counts.len()!=fit.len()||selected.is_empty(){return Ok((None,None));}
 let positives=fit.iter().zip(counts).filter(|(r,_)|r.fact.negative==body.head.negative).map(|(r,n)|(*r,*n)).collect::<Vec<_>>();
 let negatives=fit.iter().zip(counts).filter(|(r,_)|r.fact.negative!=body.head.negative).map(|(_,n)|*n).collect::<Vec<_>>();
 let Some(min_positive)=positives.iter().map(|(_,n)|*n).min()else{return Ok((None,None));};let Some(max_negative)=negatives.iter().copied().max()else{return Ok((None,None));};
 let Some(lower)=max_negative.checked_add(1)else{return Ok((None,None));};
 if max_negative==0||min_positive<2||lower>min_positive||!positives.iter().any(|(a,n)|positives.iter().any(|(b,m)|n!=m&&independent(&a.fact.lineage,&b.fact.lineage))){return Ok((None,None));}
 let slots=selected.iter().map(|i|local[*i]).collect::<BTreeSet<_>>();
 let mut witnesses=Vec::new();for(row,count)in fit.iter().zip(counts){witnesses.push(json!({"actualOriginalFitCaseDigest":outcome_seal(row)?.digest,"actualDistinctJoinedSourceRoleCount":count,"actualOriginalObservedApplicableOutcome":row.fact.negative==body.head.negative}));}
 // Preserve the full interval of distinguishable executable hypotheses.
 // An independent outcome cannot select a threshold from this interval.
 if lower!=min_positive{return Ok((None,Some(json!({"actualCountedBodyWithoutThreshold":body,"actualDistinctRoleProjection":slots,"actualCompetingFitThresholdIntervalInclusive":[lower,min_positive],"actualPrimitiveCost":body.body.len().saturating_add(1),"actualOriginalFitCaseWitnesses":witnesses,"actualDifferentThresholdsIndistinguishableOnOriginalFit":true,"actualIndependentOutcomesNotOpenedForSelection":true,"externalEffectsAuthorized":false}))));}
 let law=CountLaw{slots,threshold:min_positive};let mut body=body.clone();body.aggregate=Some(law.clone());
 let proof=json!({"actualNativeCountedRelationalPrimitive":true,"actualExactDistinctRoleProjection":law.slots,"actualFitDerivedMinimumDistinctWitnessThreshold":min_positive,"actualPositiveMinimumCount":min_positive,"actualExplicitContraryMaximumCount":max_negative,"actualIndependentFitPositiveCountExtents":positives.iter().map(|(_,n)|*n).collect::<BTreeSet<_>>(),"actualOriginalCountedFitCaseWitnesses":witnesses,"actualExistentialOnlyInsufficientOnFit":true,"actualMissingObservationNotNegativeWorldFact":true,"externalEffectsAuthorized":false});
 Ok((Some(Candidate{body,proof}),None))
}
/// Produce one contrastive counted mechanism at a time; all projected role
/// subsets, not chosen named features, are searched against fitting cases.
pub(super) fn fit_next(state:&mut FitTrial,fit:&[&Outcome<'_>],memory:u64,budget:&mut Budget<'_>)->Result<(Option<Candidate>,Option<Value>,bool),String>{
 if state.complete{return Ok((None,None,true));}
 if state.case_at!=state.rows.len()||state.case_at>fit.len()||state.bits.len()!=state.local.len(){return Err("E_INTEGRITY: original counted fitting continuation".into());}
 while state.case_at<fit.len(){
  let row=fit[state.case_at];let mut cursor=state.joining.take().unwrap_or_else(||start(&state.body,row));
  if !advance(&state.body,row,&state.local,&mut cursor,None,memory,budget)?{state.joining=Some(cursor);return Ok((None,None,false));}
  if row.fact.negative==state.body.head.negative&&cursor.tuples.len()<2{state.complete=true;return Ok((None,None,true));}
  state.rows.push(cursor.tuples);state.case_at+=1;if extent(state)?.saturating_mul(3)>memory{return Ok((None,None,false));}
 }
 let mut checks=0usize;
 loop{
  if !budget.charge(1)?{return Ok((None,None,false));}
  let mut p=if let Some(p)=state.projecting.take(){p}else{let Some(selected)=next_projection(&mut state.bits)else{state.complete=true;return Ok((None,None,true));};Projection{selected,case_at:0,last:None,distinct:BTreeSet::new(),counts:vec![]}};
  if p.case_at==state.rows.len(){let(candidate,ambiguous)=from_counts(&state.body,fit,&state.local,&p.selected,&p.counts)?;if candidate.is_some()||ambiguous.is_some(){return Ok((candidate,ambiguous,false));}continue;}
  let tuples=&state.rows[p.case_at];
  let next=if let Some(last)=&p.last{tuples.range((std::ops::Bound::Excluded(last.clone()),std::ops::Bound::Unbounded)).next()}else{tuples.first()};
  if let Some(tuple)=next{let projected=p.selected.iter().map(|i|tuple.get(*i).cloned()).collect::<Option<Vec<_>>>().ok_or("E_INTEGRITY: native counted original role tuple extent")?;p.distinct.insert(projected);p.last=Some(tuple.clone());state.projecting=Some(p);}
  else{p.counts.push(p.distinct.len());p.case_at+=1;p.last=None;p.distinct.clear();state.projecting=Some(p);}
  checks+=1;if checks>=64{checks=0;if extent(state)?.saturating_mul(3)>memory{return Ok((None,None,false));}}
 }
}
/// Reopen a counted donor's exact executable threshold and transported
/// variable roles on destination fitting observations. Neither a different
/// threshold nor a held outcome may be substituted into the donor law.
#[derive(Clone,Debug,Serialize,Deserialize)]
pub(super) struct TransportFitCursor{at:usize,joining:Option<JoinCursor>,counts:Vec<usize>}
pub(super) fn fit_transported(body:&RuleBody,fit:&[&Outcome<'_>],prior:Option<TransportFitCursor>,memory:u64,budget:&mut Budget<'_>)->Result<(Option<Value>,Option<TransportFitCursor>,bool),String>{
 let law=body.aggregate.as_ref().ok_or("E_INTEGRITY: transported counted source law")?;let slots=law.slots.iter().copied().collect::<Vec<_>>();let mut state=prior.unwrap_or(TransportFitCursor{at:0,joining:None,counts:vec![]});
 if state.at!=state.counts.len()||state.at>fit.len(){return Err("E_INTEGRITY: native counted transport fitting frontier".into());}
 while state.at<fit.len(){let row=fit[state.at];let mut joining=state.joining.take().unwrap_or_else(||start(body,row));if !advance(body,row,&slots,&mut joining,None,memory,budget)?{state.joining=Some(joining);return Ok((None,Some(state),false));}
  let count=joining.tuples.len();if (count>=law.threshold)!=(row.fact.negative==body.head.negative){return Ok((None,None,true));}state.counts.push(count);state.at+=1;
 }
 let mut template=body.clone();template.aggregate=None;let selected=(0..slots.len()).collect::<Vec<_>>();let(candidate,_)=from_counts(&template,fit,&slots,&selected,&state.counts)?;
 Ok((candidate.filter(|c|c.body==*body).map(|c|c.proof),None,true))
}
pub(super) fn same(a:&RuleBody,b:&RuleBody,budget:&mut Budget<'_>)->Result<Option<bool>,String>{
 let(Some(x),Some(y))=(&a.aggregate,&b.aggregate)else{return Ok(Some(false));};if x.threshold!=y.threshold||x.slots.len()!=y.slots.len()||a.head!=b.head||a.body.len()!=b.body.len(){return Ok(Some(false));}
 let head=a.head.slots.iter().copied().collect::<BTreeSet<_>>();let base=head.iter().map(|s|(*s,*s)).collect::<BTreeMap<_,_>>();let mut order=(0..a.body.len()).collect::<Vec<_>>();order.sort_by_key(|i|b.body.iter().filter(|p|p.signature==a.body[*i].signature&&p.negative==a.body[*i].negative).count());let mut agenda=vec![(0usize,base.clone(),base,BTreeSet::<usize>::new())];
 while let Some((at,map,back,used))=agenda.pop(){if !budget.charge(1)?{return Ok(None);}if at==order.len(){return Ok(Some(true));}let p=&a.body[order[at]];
  for(i,q)in b.body.iter().enumerate(){if !budget.charge(1)?{return Ok(None);}if used.contains(&i)||p.signature!=q.signature||p.negative!=q.negative||p.slots.len()!=q.slots.len(){continue;}
   let(mut m,mut r)=(map.clone(),back.clone());if !p.slots.iter().zip(&q.slots).all(|(a,b)|x.slots.contains(a)==y.slots.contains(b)&&m.get(a).is_none_or(|v|v==b)&&r.get(b).is_none_or(|v|v==a)&&{m.insert(*a,*b);r.insert(*b,*a);true}){continue;}
   let mut seen=used.clone();seen.insert(i);agenda.push((at+1,m,r,seen));
  }
 }Ok(Some(false))
}
#[derive(Clone,Debug,Serialize,Deserialize)]
struct HeldState{basis:String,at:usize,joining:Option<JoinCursor>,counts:Vec<usize>}
pub(super) struct HeldResult{pub complete:bool,pub cursor:Value,pub qualification:Option<Value>,pub disposition:Value}
fn held_pending(s:&HeldState,memory:u64,reason:&str)->Result<HeldResult,String>{let body=serde_json::to_value(s).map_err(|e|e.to_string())?;let cursor=json!({"digest":key("control.meaning.source-counted-held-cursor",&body)?,"body":body});let bytes=extent(&cursor)?.saturating_mul(3);Ok(HeldResult{complete:false,cursor:if bytes<=memory{cursor}else{Value::Null},qualification:None,disposition:json!({"actualCountedHeldOriginalCasesCompared":s.at,"actualOriginalHeldFrontierRetained":bytes<=memory,"actualMinimumFrontierMemoryBytes":bytes,"actualDiscoveryDisposition":reason})})}
pub(super) fn qualify_held(body:&RuleBody,held:&[&Outcome<'_>],fit:&Value,prior:&Value,memory:u64,budget:&mut Budget<'_>)->Result<HeldResult,String>{
 let law=body.aggregate.as_ref().ok_or("E_INTEGRITY: frozen counted source mechanism")?;let slots=law.slots.iter().copied().collect::<Vec<_>>();let basis=key("control.meaning.source-counted-held-basis",&json!([body,seals(held)?,fit]))?;
 let mut s=if prior["body"]["basis"]==basis{if prior["digest"]!=key("control.meaning.source-counted-held-cursor",&prior["body"])?{return Err("E_INTEGRITY: frozen original counted outcome cursor".into());}serde_json::from_value::<HeldState>(prior["body"].clone()).map_err(|e|e.to_string())?}else{HeldState{basis,at:0,joining:None,counts:vec![]}};
 if s.at!=s.counts.len()||s.at>held.len(){return Err("E_INTEGRITY: original counted qualification frontier".into());}
 while s.at<held.len(){let row=held[s.at];let mut cursor=s.joining.take().unwrap_or_else(||start(body,row));if !advance(body,row,&slots,&mut cursor,None,memory,budget)?{s.joining=Some(cursor);return held_pending(&s,memory,if budget.exhausted{"work-frontier"}else{"memory-frontier"});}s.counts.push(cursor.tuples.len());s.at+=1;}
 let fit_extents=fit["actualIndependentFitPositiveCountExtents"].as_array().into_iter().flatten().filter_map(Value::as_u64).map(|v|v as usize).collect::<BTreeSet<_>>();let mut witnesses=Vec::new();let mut branches=BTreeSet::new();let mut novel=false;let mut necessity=false;let mut pass=true;
 for(row,count)in held.iter().zip(s.counts){let expected=row.fact.negative==body.head.negative;let application=count>=law.threshold;let original=outcome_seal(row)?.digest;
  if application!=expected{pass=false;}if expected&&application{branches.insert(original.clone());novel|=!fit_extents.contains(&count);}if !expected&&count>0&&!application{necessity=true;}
  witnesses.push(json!({"actualOriginalHeldCaseDigest":original,"actualDistinctJoinedSourceRoleCount":count,"actualOriginalObservedApplicableOutcome":expected,"actualFrozenCountedApplication":application,"actualExistentialAblationWrongApplication":!expected&&count>0&&!application}));
 }
 let complete=pass&&novel&&necessity&&!branches.is_empty();let report=json!({"actualEveryFrozenBranchIndependentlyObservedInDiscriminatingHeldContext":complete,"actualOriginalHeldBranchWitnesses":[branches],"actualFrozenDistinctCardinalityMatchesEveryOriginalHeldOutcome":pass,"actualIndependentUnseenPositiveCountExtent":novel,"actualIndependentExistentialAblationNecessity":necessity,"actualOriginalCountedHeldCaseWitnesses":witnesses,"actualCandidateChoiceFrozenBeforeIndependentOutcomes":true,"sourceTruthEstablished":false,"externalEffectsAuthorized":false});
 Ok(HeldResult{complete:true,cursor:Value::Null,qualification:complete.then(||report.clone()),disposition:report})
}
pub(super) fn valid_evidence(rule:&Rule)->bool{
 let Some(law)=&rule.body.aggregate else{return true;};let Some(e)=rule.induction_evidence.as_ref()else{return false;};let fit=&e["body"]["actualFitOnlyConstruction"];let held=&e["body"]["actualIndependentHeldBranchQualification"];
 if fit["actualNativeCountedRelationalPrimitive"]!=true||fit["actualExactDistinctRoleProjection"]!=json!(law.slots)||fit["actualFitDerivedMinimumDistinctWitnessThreshold"].as_u64()!=Some(law.threshold as u64)||fit["actualExistentialOnlyInsufficientOnFit"]!=true||held["actualFrozenDistinctCardinalityMatchesEveryOriginalHeldOutcome"]!=true||held["actualIndependentUnseenPositiveCountExtent"]!=true||held["actualIndependentExistentialAblationNecessity"]!=true{return false;}
 let check=|rows:&Value,cases:&[OutcomeSeal],is_held:bool|->Option<Vec<(usize,bool)>>{
  let rows=rows.as_array()?;if rows.len()!=cases.len(){return None;}let mut seen=BTreeSet::new();let mut counts=Vec::new();for row in rows{let id=row[if is_held{"actualOriginalHeldCaseDigest"}else{"actualOriginalFitCaseDigest"}].as_str()?;let original=cases.iter().find(|r|r.digest==id)?;if !seen.insert(id){return None;}let n=usize::try_from(row["actualDistinctJoinedSourceRoleCount"].as_u64()?).ok()?;let expected=original.negative==rule.body.head.negative;
   if row["actualOriginalObservedApplicableOutcome"]!=expected||(n>=law.threshold)!=expected||is_held&&(row["actualFrozenCountedApplication"]!=expected||row["actualExistentialAblationWrongApplication"]!=(!expected&&n>0)){return None;}counts.push((n,expected));}Some(counts)
 };
 let(Some(a),Some(b))=(check(&fit["actualOriginalCountedFitCaseWitnesses"],&rule.fit,false),check(&held["actualOriginalCountedHeldCaseWitnesses"],&rule.qualification,true))else{return false;};
 let positive=a.iter().filter(|(_,v)|*v).map(|(n,_)|*n).collect::<BTreeSet<_>>();let negative=a.iter().filter(|(_,v)|!*v).map(|(n,_)|*n).max();
 let fit_witnesses=fit["actualOriginalCountedFitCaseWitnesses"].as_array().into_iter().flatten().filter_map(|row|{let c=rule.fit.iter().find(|r|row["actualOriginalFitCaseDigest"]==r.digest)?;(c.negative==rule.body.head.negative).then_some((c,row["actualDistinctJoinedSourceRoleCount"].as_u64()?))}).collect::<Vec<_>>();
 positive.len()>=2&&fit_witnesses.iter().any(|(a,n)|fit_witnesses.iter().any(|(b,m)|n!=m&&independent(&a.lineage,&b.lineage)))&&positive.first().copied()==Some(law.threshold)&&negative.and_then(|n|n.checked_add(1))==Some(law.threshold)&&fit["actualIndependentFitPositiveCountExtents"]==json!(positive)&&b.iter().any(|(n,v)|*v&&!positive.contains(n))&&b.iter().any(|(n,v)|!*v&&*n>0)
}
fn merge(w:&mut Derivation,g:&Ground,p:&Derivation){w.expressions.extend(p.expressions.iter().cloned());w.pins.extend(p.pins.iter().cloned());w.rules.extend(p.rules.iter().cloned());w.depth=w.depth.max(p.depth);w.premises.insert(g.clone());w.premises.extend(p.premises.iter().cloned());w.counted.extend(p.counted.iter().map(|(k,v)|(k.clone(),v.clone())));}
/// Actual ordinary source inference. Group every matched head occurrence
/// and count distinct bound original witness tuples; preserve the exact
/// contributing signed premises and inherited computational proof.
pub(super) fn apply(rule:&Rule,index:&BTreeMap<(Signature,bool),Vec<(Ground,Derivation)>>,budget:&mut Budget<'_>)->Result<Vec<(Ground,Derivation)>,String>{
 let law=rule.body.aggregate.as_ref().ok_or("E_INTEGRITY: source counted apply")?;let mut order=rule.body.body.iter().collect::<Vec<_>>();order.sort_by_key(|p|index.get(&(p.signature.clone(),p.negative)).map_or(0,Vec::len));
 let empty=Derivation{expressions:BTreeSet::new(),pins:BTreeSet::new(),rules:BTreeSet::new(),depth:0,premises:BTreeSet::new(),counted:BTreeMap::new()};
 // One renewable-depth join frontier, never a materialized Cartesian
 // product. The inference only needs a witnessed monotonic lower bound:
 // keep the lexically canonical threshold distinct tuples per head.
 let mut agenda=vec![(0usize,0usize,BTreeMap::new(),empty.clone())];let mut groups=BTreeMap::<Vec<String>,BTreeMap<Vec<String>,Derivation>>::new();
 while let Some((at,next,bindings,witness))=agenda.pop(){if !budget.charge(1)?{return Ok(vec![]);}if at==order.len(){
  let Some(head)=rule.body.head.slots.iter().map(|s|bindings.get(s).cloned()).collect::<Option<Vec<_>>>()else{continue;};let Some(tuple)=law.slots.iter().map(|s|bindings.get(s).cloned()).collect::<Option<Vec<_>>>()else{continue;};let group=groups.entry(head).or_default();
  if let Some(old)=group.get(&tuple){if choose_witness(old,&witness){group.insert(tuple,witness);}}
  else if group.len()<law.threshold{group.insert(tuple,witness);}
  else if group.last_key_value().is_some_and(|(largest,_)|&tuple<largest){group.pop_last();group.insert(tuple,witness);}
  continue;
 }
 let p=order[at];let Some((g,proof))=index.get(&(p.signature.clone(),p.negative)).and_then(|v|v.get(next))else{continue;};let binding=bind(p,g,&bindings);let following=if binding.is_some(){let mut w=witness.clone();merge(&mut w,g,proof);Some(w)}else{None};
 agenda.push((at,next+1,bindings,witness));if let (Some(next),Some(w))=(binding,following){agenda.push((at+1,0,next,w));}
 }
 let mut out=Vec::new();for(terms,tuples)in groups{if tuples.len()<law.threshold{continue;}let mut evidence=empty.clone();let mut witnesses=Vec::new();for(tuple,w)in tuples.iter().take(law.threshold){
  if !budget.charge(1)?{return Ok(vec![]);}evidence.expressions.extend(w.expressions.iter().cloned());evidence.pins.extend(w.pins.iter().cloned());evidence.rules.extend(w.rules.iter().cloned());evidence.premises.extend(w.premises.iter().cloned());evidence.counted.extend(w.counted.iter().map(|(k,v)|(k.clone(),v.clone())));evidence.depth=evidence.depth.max(w.depth);
  witnesses.push(json!({"actualDistinctBoundOriginalRoleTermIds":tuple,"actualOriginalPremiseExpressionIds":w.expressions,"actualOriginalCurrentSourcePinIds":w.pins,"actualSignedGroundPremises":w.premises}));
 }
 evidence.depth+=1;evidence.rules.insert(rule.identity.clone());let proof=json!({"actualIndependentlyQualifiedCountedRule":rule.identity,"actualOriginalCountedHeadRoleTerms":terms,"actualDistinctWitnessRoleSlots":law.slots,"actualMinimumWitnessThreshold":law.threshold,"actualDistinctJoinedSourceWitnessCountAtLeast":tuples.len(),"actualDistinctThresholdWitnesses":witnesses,"actualSourceScopedLowerBoundNotWorldCompleteness":true,"externalEffectsAuthorized":false});let id=key("control.meaning.original-counted-source-inference",&proof)?;evidence.counted.insert(id,proof);
 out.push((Ground{signature:rule.body.head.signature.clone(),terms,negative:rule.body.head.negative},evidence));
 }Ok(out)
}
