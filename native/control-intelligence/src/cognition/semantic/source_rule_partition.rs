//! Durable exact original source acquisition partitions. A held component
//! can establish future nonregression, but cannot become construction data
//! merely because a different candidate, polarity or session is started.
use super::*;
#[derive(Clone,Debug,Serialize,Deserialize)]
pub(super) struct Lease{
 attempt:String,fit:BTreeSet<String>,held:BTreeSet<String>,
 fit_cohort:BTreeSet<Lineage>,held_cohort:BTreeSet<Lineage>,
 digest:String,
 #[serde(default,skip_serializing_if="Option::is_none")] qualified_candidate:Option<Rule>,
 #[serde(default,skip_serializing_if="Option::is_none")] qualified_source_basis:Option<String>,
}
fn case_ids(rows:&[&Outcome<'_>])->Result<BTreeSet<String>,String>{Ok(seals(rows)?.into_iter().map(|r|r.digest).collect())}
fn cohort(all:&[BTreeSet<Lineage>],values:&BTreeSet<Lineage>)->BTreeSet<Lineage>{all.iter().filter(|g|!g.is_disjoint(values)).flatten().cloned().collect()}
fn lineages(rows:&[&Outcome<'_>])->BTreeSet<Lineage>{rows.iter().map(|r|r.fact.lineage.clone()).collect()}
fn disjoint(a:&BTreeSet<Lineage>,b:&BTreeSet<Lineage>)->bool{a.iter().all(|l|b.iter().all(|other|independent(l,other)))}
fn valid_lineage(l:&Lineage)->bool{!l.root.is_empty()&&hex64(&l.sha)}
fn candidate_cases(rule:&Rule,lease:&Lease)->bool{
 structural_rule(rule)&&rule.fit.iter().map(|c|c.digest.clone()).collect::<BTreeSet<_>>()==lease.fit&&rule.qualification.iter().map(|c|c.digest.clone()).collect::<BTreeSet<_>>()==lease.held&&rule.fit.iter().all(|c|lease.fit_cohort.contains(&c.lineage))&&rule.qualification.iter().all(|c|lease.held_cohort.contains(&c.lineage))
}
impl Lease{
 fn seal(&self)->Result<String,String>{key("control.meaning.source-rule-exact-partition-lease/1",&json!([self.attempt,self.fit,self.held,self.fit_cohort,self.held_cohort]))}
 pub(super) fn valid(&self,signature:&Signature,polarity:bool,project:&Option<String>)->bool{
  hex64(&self.attempt)&&!self.fit.is_empty()&&!self.held.is_empty()&&self.fit.is_disjoint(&self.held)&&self.fit.iter().chain(&self.held).all(|s|hex64(s))&&!self.fit_cohort.is_empty()&&!self.held_cohort.is_empty()&&self.fit_cohort.iter().chain(&self.held_cohort).all(valid_lineage)&&disjoint(&self.fit_cohort,&self.held_cohort)&&self.seal().ok().as_deref()==Some(self.digest.as_str())&&
  match(&self.qualified_candidate,&self.qualified_source_basis){
   (None,None)=>true,(Some(c),Some(pin))=>hex64(pin)&&c.body.head.signature==*signature&&c.body.head.negative==polarity&&c.project==*project&&candidate_cases(c,self),_=>false}
 }
 pub(super) fn attempt(&self)->&str{&self.attempt}
 pub(super) fn held(&self)->&BTreeSet<Lineage>{&self.held_cohort}
 pub(super) fn new(attempt:&str,fit:&[&Outcome<'_>],held:&[&Outcome<'_>],cohorts:&[BTreeSet<Lineage>])->Result<Self,String>{
  let mut out=Self{attempt:attempt.into(),fit:case_ids(fit)?,held:case_ids(held)?,fit_cohort:cohort(cohorts,&lineages(fit)),held_cohort:cohort(cohorts,&lineages(held)),digest:String::new(),qualified_candidate:None,qualified_source_basis:None};out.digest=out.seal()?;Ok(out)
 }
 /// No regrouping, resampling, or previous held labels enter construction
 /// during continuation. Only the exact previously reserved original cases
 /// can resume the same partition.
 pub(super) fn reopen<'a>(&self,eligible:&[&'a Outcome<'a>],cohorts:&[BTreeSet<Lineage>],protected:&BTreeSet<Lineage>,target:&BTreeSet<Lineage>)->Result<Option<(Vec<&'a Outcome<'a>>,Vec<&'a Outcome<'a>>)>,String>{
  let mut fit=Vec::new();let mut held=Vec::new();let mut reopened_fit=BTreeSet::new();let mut reopened_held=BTreeSet::new();
  for row in eligible{let id=outcome_seal(row)?.digest;if self.fit.contains(&id){fit.push(*row);reopened_fit.insert(id);}else if self.held.contains(&id){held.push(*row);reopened_held.insert(id);}}
  if reopened_fit!=self.fit||reopened_held!=self.held{return Ok(None);}
  let f=cohort(cohorts,&lineages(&fit));let h=cohort(cohorts,&lineages(&held));
  if f!=self.fit_cohort||h!=self.held_cohort||!disjoint(&f,&h)||!disjoint(&f,protected)||!disjoint(&h,protected)||!disjoint(&f,target)||!disjoint(&h,target){return Ok(None);}
  Ok(Some((fit,held)))
 }
 pub(super) fn remember_candidate(&mut self,candidate:&Rule,facts:&[Fact],current:&BTreeSet<String>)->Result<(),String>{
  if !candidate_cases(candidate,self){return Err("E_INTEGRITY: native source candidate differs from immutable partition".into());}
  let source_basis=source_basis(candidate,facts,current)?.ok_or("E_REVISION: native qualified candidate original source changed")?;
  self.qualified_candidate=Some(candidate.clone());self.qualified_source_basis=Some(source_basis);Ok(())
 }
 /// A native-qualified candidate may resume final cumulative comparison
 /// without rerunning unchanged frozen fit/held execution. Its original
 /// exact signed source material must reopen, including donor dependencies.
 pub(super) fn resume_candidate(&self,facts:&[Fact],current:&BTreeSet<String>)->Result<Option<Rule>,String>{
  let Some(candidate)=&self.qualified_candidate else{return Ok(None);};
  if !candidate_cases(candidate,self)||source_basis(candidate,facts,current)?!=self.qualified_source_basis{return Ok(None);}
  Ok(Some(candidate.clone()))
 }
 pub(super) fn has_candidate(&self)->bool{self.qualified_candidate.is_some()}
}
fn source_basis(rule:&Rule,facts:&[Fact],current:&BTreeSet<String>)->Result<Option<String>,String>{
 if !rule.supporting_pins.is_subset(current){return Ok(None);}
 let mut expressions=BTreeSet::new();let mut pins=Vec::new();
 for fact in facts.iter().filter(|f|f.project==rule.project&&rule.supporting_roots.contains(&f.lineage.root)&&rule.source_receipts.contains(&f.expression)){
  expressions.insert(fact.expression.clone());
  pins.push(key("control.meaning.source-rule-qualified-material",&json!([ground(fact),fact.expression,fact.atom_expression,fact.lineage,fact.pins]))?);
 }
 if expressions!=rule.source_receipts{return Ok(None);}pins.sort();pins.dedup();Ok(Some(key("control.meaning.source-rule-qualified-source-basis",&json!([rule.identity,pins]))?))
}
fn original_held(rule:&Rule)->BTreeSet<Lineage>{
 let fit=rule.fit.iter().map(|r|r.lineage.clone()).collect::<BTreeSet<_>>();
 let mut out=rule.qualification.iter().map(|r|r.lineage.clone()).collect::<BTreeSet<_>>();
 // Independently observed ordinary outcomes are protected, except an
 // additional observation belonging to a known construction component.
 out.extend(rule.cumulative_protected.iter().filter(|r|fit.iter().all(|f|independent(f,&r.lineage))).map(|r|r.lineage.clone()));out
}
pub(super) fn historical(slot:&Slot,include_pending:bool)->BTreeSet<Lineage>{
 let mut out=slot.held_history.clone();for r in slot.incumbent.iter().chain(slot.predecessor.iter()){out.extend(original_held(r));}
 if include_pending{if let Some(lease)=&slot.partition{out.extend(lease.held().iter().cloned());}}
 out
}
pub(super) fn finish(slot:&mut Slot){if let Some(lease)=slot.partition.take(){slot.held_history.extend(lease.held().iter().cloned());}}
pub(super) fn retire(slot:&mut Slot,removed:&BTreeSet<String>){
 finish(slot);let history=historical(slot,false);slot.held_history.extend(history);slot.held_history.retain(|l|!removed.contains(&l.root));
}
pub(super) fn history_valid(slot:&Slot)->bool{
 slot.held_history.iter().all(valid_lineage)&&slot.partition.as_ref().is_none_or(|lease|lease.valid(&slot.signature,slot.polarity,&slot.project))
}
/// Source-connected aliases across *all* currently admitted facts, not
/// just the one predicate's labelled rows, form indivisible cohorts.
pub(super) fn all_cohorts(facts:&[Fact],target:&BTreeSet<Lineage>,prior:&BTreeSet<Lineage>,protected:&BTreeSet<Lineage>)->Vec<BTreeSet<Lineage>>{
 lineage_cohorts(facts.iter().map(|f|f.lineage.clone()).chain(target.iter().cloned()).chain(prior.iter().cloned()).chain(protected.iter().cloned()))
}
pub(super) fn independent_fit_cohorts(all:&[BTreeSet<Lineage>],target:&BTreeSet<Lineage>,protected:&BTreeSet<Lineage>)->Vec<BTreeSet<Lineage>>{
 all.iter().filter(|g|g.is_disjoint(target)&&g.is_disjoint(protected)).cloned().collect()
}
