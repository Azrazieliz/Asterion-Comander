//! Native signed relational acquisition and forward chaining over exact
//! source-local identities. This deliberately does not convert an original
//! source's statements into global facts. Every induced conclusion remains
//! source-scoped and conditional, with actual original premise witnesses.
use super::*;
use std::collections::{BTreeMap,BTreeSet,VecDeque};

#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq,PartialOrd,Ord)]
struct Signature { predicate:String, roles:Vec<String> }
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq,PartialOrd,Ord)]
struct Lineage { root:String, sha:String, modality:Modality }
#[derive(Clone,Debug)]
struct Fact {
 signature:Signature, terms:Vec<String>, negative:bool,
 expression:String,atom_expression:String,pins:BTreeSet<String>,lineage:Lineage,
 project:Option<String>,
}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq,PartialOrd,Ord)]
struct Pattern { signature:Signature, slots:Vec<usize>, negative:bool }
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq,PartialOrd,Ord)]
struct RuleBody {head:Pattern,body:Vec<Pattern>,#[serde(default,skip_serializing_if="Vec::is_empty")]alternatives:Vec<Vec<Pattern>>,#[serde(default,skip_serializing_if="Option::is_none")]recurrence:Option<source_rule_recurrence::Recurrence>,#[serde(default,skip_serializing_if="Option::is_none")]aggregate:Option<source_rule_cardinality::CountLaw>}
impl RuleBody{
 fn branches(&self)->impl Iterator<Item=&Vec<Pattern>>{std::iter::once(&self.body).chain(self.alternatives.iter())}
 fn all_premises(&self)->impl Iterator<Item=&Pattern>{self.branches().flatten()}
}
#[path="source_rule_recurrence.rs"]
mod source_rule_recurrence;
#[path="source_rule_residual.rs"]
mod source_rule_residual;
#[path="source_rule_synthesis.rs"]
mod source_rule_synthesis;
#[path="source_rule_analogy.rs"]
mod source_rule_analogy;
#[path="source_rule_partition.rs"]
mod source_rule_partition;
#[path="source_rule_cardinality.rs"]
mod source_rule_cardinality;
#[path="source_declared_operator.rs"]
mod source_declared_operator;
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq,PartialOrd,Ord)]
struct OutcomeSeal {lineage:Lineage,expression:String,terms:Vec<String>,negative:bool,premise_expressions:BTreeSet<String>,digest:String}
#[derive(Clone,Debug,Serialize,Deserialize)]
struct Rule {
 body:RuleBody, identity:String, supporting_roots:BTreeSet<String>,
 supporting_pins:BTreeSet<String>, source_receipts:BTreeSet<String>,
 fit_count:usize,qualification_count:usize,modality_set:BTreeSet<Modality>,
 project:Option<String>,fit:Vec<OutcomeSeal>,qualification:Vec<OutcomeSeal>,
 #[serde(default,skip_serializing_if="Vec::is_empty")] cumulative_protected:Vec<OutcomeSeal>,
 #[serde(default,skip_serializing_if="BTreeMap::is_empty")] cumulative_protected_pins:BTreeMap<String,BTreeSet<String>>,
 #[serde(default,skip_serializing_if="Option::is_none")] residual_evolution:Option<Value>,
 #[serde(default,skip_serializing_if="Option::is_none")] induction_evidence:Option<Value>,
}
#[derive(Clone,Debug,Serialize,Deserialize)]
struct Counterexample{mechanism:String,case:OutcomeSeal,source_pins:BTreeSet<String>,actual_rule_application:bool,expected_application:bool}
#[derive(Clone,Debug,Serialize,Deserialize)]
struct Slot{project:Option<String>,signature:Signature,polarity:bool,incumbent:Option<Rule>,predecessor:Option<Rule>,last_attempt:String,
 #[serde(default,skip_serializing_if="Vec::is_empty")] counterexamples:Vec<Counterexample>,
 #[serde(default,skip_serializing_if="Value::is_null")] induction_checkpoint:Value,
 #[serde(default,skip_serializing_if="Value::is_null")] induction_disposition:Value,
 #[serde(default,skip_serializing_if="BTreeSet::is_empty")] held_history:BTreeSet<Lineage>,
 #[serde(default,skip_serializing_if="Option::is_none")] partition:Option<source_rule_partition::Lease>}
#[derive(Clone,Debug,Serialize,Deserialize,Default)]
struct Bank{slots:Vec<Slot>}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq,PartialOrd,Ord)]
struct Ground {signature:Signature,terms:Vec<String>,negative:bool}
#[derive(Clone,Debug)]
struct Derivation {expressions:BTreeSet<String>,pins:BTreeSet<String>,rules:BTreeSet<String>,depth:usize,premises:BTreeSet<Ground>,counted:BTreeMap<String,Value>}
struct Budget<'a>{work:&'a mut u64,cancel:&'a AtomicBool,exhausted:bool}
impl Budget<'_>{
 fn charge(&mut self,n:u64)->Result<bool,String>{stopped(self.cancel)?;if *self.work<n{self.exhausted=true;return Ok(false);}*self.work-=n;Ok(true)}
}
fn term_kind(graph:&MeaningGraph,id:&str)->Option<String>{
 Some(match &graph.terms.get(id)?.term {
  TermKind::Entity{..}=>"entity".into(),
  TermKind::Concept{namespace,..}=>format!("concept:{namespace}"),
  TermKind::Event{..}=>"event".into(),
  TermKind::Literal{value}=>format!("literal:{}",if value.is_number(){"number"}else if value.is_string(){"string"}else if value.is_boolean(){"boolean"}else if value.is_null(){"null"}else if value.is_array(){"array"}else{"object"}),
  TermKind::Structure{value,..}=>if value.is_array(){"structure:sequence".into()}else{"structure:record".into()},
  TermKind::Proposition{..}=>"proposition".into(),
  TermKind::Variable{..}=>return None,
 })
}
fn atom_row(graph:&MeaningGraph,id:&str)->Option<(Signature,Vec<String>,bool)>{
 let node=graph.expressions.get(id)?;
 let Expression::Atom{atom,predicate_term,argument_terms}=&node.expression else{return None;};
 if atom.validate(true).is_err(){return None;}
 let TermKind::Concept{namespace,identity}=&graph.terms.get(predicate_term)?.term else{return None;};
 if identity!=&atom.predicate{return None;}
 let roles=argument_terms.iter().map(|t|term_kind(graph,t)).collect::<Option<Vec<_>>>()?;
 Some((Signature{predicate:format!("{namespace}:{identity}"),roles},argument_terms.clone(),atom.negative))
}
// Decompose an independently admitted explicit conjunction only. A
// disjunction, hypothetical, question, modality or conditional remains
// indivisible; its constituent relations are not observed independently.
fn asserted_atoms(graph:&MeaningGraph,root:&str)->Vec<(String,bool)>{
 let mut pending=vec![(root.to_owned(),false)];let mut visited=BTreeSet::new();let mut result=Vec::new();
 while let Some((id,invert))=pending.pop(){if !visited.insert((id.clone(),invert)){continue;}let Some(node)=graph.expressions.get(&id)else{continue;};
  match &node.expression{
   Expression::Atom{..}=>result.push((id,invert)),
   Expression::Attributed{content,..}|Expression::SourceObservation{content:Some(content),..}|Expression::Speech{force:SpeechForce::Assert|SpeechForce::Report|SpeechForce::Correct,content,..} if !invert=>pending.push((content.clone(),false)),
   Expression::All{children} if !invert=>pending.extend(children.iter().map(|id|(id.clone(),false))),
   Expression::Not{child} if graph.expressions.get(child).is_some_and(|node|matches!(node.expression,Expression::Atom{..}|Expression::Not{..}))=>pending.push((child.clone(),!invert)),
   _=>{},
  }
 }
 result
}
fn extract(graph:&MeaningGraph,current:&BTreeSet<String>,knowledge:Option<&ReasonState>,time:Option<i64>,budget:&mut Budget<'_>)->Result<Vec<Fact>,String>{
 let mut roots=BTreeMap::<String,Vec<(String,bool)>>::new();
 let mut excluded=BTreeSet::new();
 for edge in &graph.context_links{if !budget.charge(1)?{return Ok(vec![]);}if matches!(edge.kind,ContextLinkKind::SourceDependency|ContextLinkKind::DerivedFrom|ContextLinkKind::SupportingEvidence){excluded.insert(edge.from.clone());}}
 for (id,node) in &graph.expressions {
  if !budget.charge(1)?{return Ok(vec![]);}if excluded.contains(id){continue;}
  if matches!(node.qualification,Qualification::ObservedSourceMeasurement|Qualification::SourceAttributed|Qualification::ExplicitOwnerStatement|Qualification::ProofBacked){
   let atoms=asserted_atoms(graph,id);if !atoms.is_empty(){roots.insert(id.clone(),atoms);}
  }
 }
 let demanded=roots.keys().cloned().collect::<BTreeSet<_>>();
 let proofs=source_composition_proof::evaluate_many(graph,&demanded,current,knowledge,time);
 let mut facts=Vec::new();let mut unique=BTreeSet::new();
 for(root,atoms)in roots {
  if !budget.charge(1)?{return Ok(vec![]);}
  let Some(proof)=proofs.get(&root)else{continue;};
  let witness=&proof["actualQualifiedSourceExpressionSupport"]["positive"];
  if proof["actualSourceCompositionClosureComplete"]!=true||proof["actualQualifiedSourceExpressionSupport"]["status"]!="supported"||!matches!(witness["actualGrade"].as_str(),Some("source-attributed"|"exact-source-measurement"|"current-native-proof-reference")){continue;}
  let pins=witness["actualCurrentSourcePinIds"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect::<BTreeSet<_>>();
  let mut origins=BTreeSet::new();let mut measured_roots=BTreeSet::new();let mut seen_unknown=false;
  for id in &pins{let Some(pin)=graph.sources.get(id)else{seen_unknown=true;break;};if let Some(sha)=pin.sha256.as_ref(){origins.insert(Lineage{root:pin.root.clone(),sha:sha.clone(),modality:pin.modality});}
   else if pin.modality==Modality::NativeKnowledge&&pin.receipt_digest.as_ref().is_some_and(|sha|hex64(sha)){measured_roots.insert(pin.root.clone());}
   else{seen_unknown=true;break;}}
  // Measurement receipts are exact evidence within the same original
  // byte source, not additional independent observations.
  if seen_unknown||origins.len()!=1{continue;}
  let Some(lineage)=origins.into_iter().next()else{continue;};
  if measured_roots.iter().any(|r|r!=&lineage.root){continue;}
  for(atom,invert)in atoms{
   let Some((signature,terms,negative))=atom_row(graph,&atom)else{continue;};let negative=negative^invert;
   let Some(node)=graph.expressions.get(&atom)else{continue;};
   if !unique.insert((lineage.clone(),signature.clone(),terms.clone(),negative)){continue;}
   facts.push(Fact{signature,terms,negative,expression:root.clone(),atom_expression:atom,pins:pins.clone(),lineage:lineage.clone(),project:node.scope.project_identity.clone()});
  }
 }
 Ok(facts)
}
/// Independent exact source role inventory used to bind a new ordinary
/// query before learned rules are executed. This is not a lexical lookup:
/// caller must bind the actual original source occurrence.
pub(super) fn role_inventory(graph:&MeaningGraph,current:&BTreeSet<String>,knowledge:&ReasonState,time:Option<i64>,work:&mut u64,cancel:&AtomicBool)->Result<Vec<Value>,String>{
 let mut budget=Budget{work,cancel,exhausted:false};let facts=extract(graph,current,Some(knowledge),time,&mut budget)?;
 if budget.exhausted{return Ok(vec![]);}
 let mut out=Vec::new();for fact in facts{if !budget.charge(1)?{return Ok(vec![]);}let Some(node)=graph.expressions.get(&fact.atom_expression)else{continue;};let Expression::Atom{atom,predicate_term,argument_terms}=&node.expression else{continue;};
  let Some(predicate)=graph.terms.get(predicate_term)else{continue;};
  out.push(json!({"actualOriginalSourceRoot":fact.lineage.root,"actualOriginalSourceSha256":fact.lineage.sha,"actualOriginalSourceModality":fact.lineage.modality,"actualSourceExpression":fact.expression,"actualOriginalAtomExpression":fact.atom_expression,"actualExactNativeAtom":atom,"actualPredicateTerm":predicate.term,"actualExactArgumentTermIds":argument_terms,"actualExactRoleTypes":fact.signature.roles,"actualCurrentSourcePinIds":fact.pins,"actualSourceScope":node.scope,"actualSourcePolarity":fact.negative}));
 }Ok(out)
}
pub(super) fn declared_inventory(graph:&MeaningGraph,current:&BTreeSet<String>,knowledge:&ReasonState,time:Option<i64>,work:&mut u64,cancel:&AtomicBool)->Result<Vec<Value>,String>{source_declared_operator::inventory(graph,current,knowledge,time,work,cancel)}
fn independent(a:&Lineage,b:&Lineage)->bool{a.root!=b.root&&a.sha!=b.sha}
/// Exact root/content alias components are indivisible qualification
/// cohorts, including transitive aliases through a different capture.
fn lineage_cohorts(lineages:impl IntoIterator<Item=Lineage>)->Vec<BTreeSet<Lineage>>{
 let mut groups=Vec::<BTreeSet<Lineage>>::new();for lineage in lineages.into_iter().collect::<BTreeSet<_>>(){let mut group=BTreeSet::from([lineage.clone()]);let mut i=0;while i<groups.len(){if groups[i].iter().any(|old|!independent(old,&lineage)){group.extend(groups.remove(i));}else{i+=1;}}groups.push(group);}groups.sort();groups
}
fn separate_lineages(facts:&[Fact],target:&BTreeSet<Lineage>)->BTreeSet<Lineage>{
 lineage_cohorts(facts.iter().map(|f|f.lineage.clone()).chain(target.iter().cloned())).into_iter().filter(|g|g.is_disjoint(target)).flatten().collect()
}

fn contains_term(f:&Fact,terms:&BTreeSet<String>)->bool{f.terms.iter().any(|t|terms.contains(t))}
fn pattern(f:&Fact,slots:&mut BTreeMap<String,usize>)->Pattern{
 let mut role_slots=Vec::with_capacity(f.terms.len());
 for id in &f.terms{let next=slots.len();role_slots.push(*slots.entry(id.clone()).or_insert(next));}
 Pattern{signature:f.signature.clone(),slots:role_slots,negative:f.negative}
}
fn candidate(head:&Fact,body:&[&Fact])->Option<RuleBody>{
 let mut slots=BTreeMap::new();let output=pattern(head,&mut slots);
 let mut ordered=body.to_vec();ordered.sort_by(|a,b|(&a.signature,a.negative,&a.terms).cmp(&(&b.signature,b.negative,&b.terms)));
 let mut premises=ordered.into_iter().map(|f|pattern(f,&mut slots)).collect::<Vec<_>>();premises.sort();premises.dedup();
 if premises.is_empty()||output.slots.iter().any(|v|!premises.iter().any(|p|p.slots.contains(v))){return None;}
 Some(RuleBody{head:output,body:premises,alternatives:vec![],recurrence:None,aggregate:None})
}
fn ground(f:&Fact)->Ground{Ground{signature:f.signature.clone(),terms:f.terms.clone(),negative:f.negative}}
fn bind(p:&Pattern,f:&Ground,old:&BTreeMap<usize,String>)->Option<BTreeMap<usize,String>>{
 if p.signature!=f.signature||p.negative!=f.negative||p.slots.len()!=f.terms.len(){return None;}
 let mut next=old.clone();
 for(&slot,term)in p.slots.iter().zip(&f.terms){if let Some(value)=next.get(&slot){if value!=term{return None;}}else{next.insert(slot,term.clone());}}
 Some(next)
}
fn match_conjunction(branch:&[Pattern],index:&BTreeMap<(Signature,bool),Vec<Ground>>,initial:BTreeMap<usize,String>,budget:&mut Budget<'_>)->Result<Option<bool>,String>{
 let mut queue=vec![(0,initial)];
 let mut order=branch.iter().collect::<Vec<_>>();order.sort_by_key(|p|index.get(&(p.signature.clone(),p.negative)).map(Vec::len).unwrap_or(0));
 while let Some((i,bindings))=queue.pop(){if !budget.charge(1)?{return Ok(None);}if i==order.len(){return Ok(Some(true));}
  let p=order[i];for fact in index.get(&(p.signature.clone(),p.negative)).into_iter().flatten(){if !budget.charge(1)?{return Ok(None);}if let Some(next)=bind(p,fact,&bindings){queue.push((i+1,next));}}
 }
 Ok(Some(false))
}
fn match_rule(rule:&RuleBody,index:&BTreeMap<(Signature,bool),Vec<Ground>>,initial:BTreeMap<usize,String>,budget:&mut Budget<'_>)->Result<Option<bool>,String>{
 if rule.aggregate.is_some(){return source_rule_cardinality::matches(rule,index,&initial,budget);}
 if rule.recurrence.is_some(){return source_rule_recurrence::matches(rule,index,&initial,budget);}
 for branch in rule.branches(){match match_conjunction(branch,index,initial.clone(),budget)?{Some(true)=>return Ok(Some(true)),Some(false)=>{},None=>return Ok(None)}}
 Ok(Some(false))
}
struct Outcome<'a>{fact:&'a Fact,index:BTreeMap<(Signature,bool),Vec<Ground>>,premise_expressions:BTreeSet<String>}
fn outcomes<'a>(facts:&'a[Fact],signature:&Signature,project:&Option<String>,budget:&mut Budget<'_>)->Result<Vec<Outcome<'a>>,String>{
 let mut result=Vec::new();
 for label in facts.iter().filter(|f|&f.signature==signature&&&f.project==project){
  let mut index=BTreeMap::new();let mut premise_expressions=BTreeSet::new();
  for premise in facts.iter().filter(|f|f.lineage==label.lineage&&f.project==label.project&&f.signature!=label.signature){
   if !budget.charge(1)?{return Ok(vec![]);}
   premise_expressions.insert(premise.expression.clone());index.entry((premise.signature.clone(),premise.negative)).or_insert_with(Vec::new).push(ground(premise));
  }
  if !index.is_empty(){result.push(Outcome{fact:label,index,premise_expressions});}
 }
 Ok(result)
}
fn outcome_seal(case:&Outcome<'_>)->Result<OutcomeSeal,String>{
 let ordered=case.index.iter().map(|((signature,polarity),facts)|{let mut facts=facts.clone();facts.sort();(signature,*polarity,facts)}).collect::<Vec<_>>();
 let digest=key("control.meaning.source-rule-original-case",&json!([case.fact.expression,case.fact.pins,ground(case.fact),case.fact.lineage,case.premise_expressions,ordered]))?;
 Ok(OutcomeSeal{lineage:case.fact.lineage.clone(),expression:case.fact.expression.clone(),terms:case.fact.terms.clone(),negative:case.fact.negative,premise_expressions:case.premise_expressions.clone(),digest})
}
fn seals(cases:&[&Outcome<'_>])->Result<Vec<OutcomeSeal>,String>{let mut out=cases.iter().map(|case|outcome_seal(case)).collect::<Result<Vec<_>,_>>()?;out.sort();out.dedup();Ok(out)}
fn rule_identity(rule:&Rule)->Result<String,String>{
 let mut basis=json!([rule.body,rule.project,rule.supporting_roots,rule.supporting_pins,rule.source_receipts,rule.fit,rule.qualification]);
 if let Some(residual)=&rule.residual_evolution{basis.as_array_mut().unwrap().push(residual.clone());}
 if let Some(evidence)=&rule.induction_evidence{basis.as_array_mut().unwrap().push(evidence.clone());}
 if !rule.cumulative_protected.is_empty(){basis.as_array_mut().unwrap().push(json!({"actualCumulativeHistoricalNonregressionCases":rule.cumulative_protected,"actualCumulativeOriginalDependencyPins":rule.cumulative_protected_pins}));}
 key("control.meaning.source-qualified-relational-rule/2",&basis)
}
fn construction_qualification_lineages(rule:&Rule)->BTreeSet<Lineage>{
 let mut out=rule.fit.iter().chain(&rule.qualification).map(|r|r.lineage.clone()).collect::<BTreeSet<_>>();
 if let Some(origin)=source_rule_analogy::origin(rule){out.extend(case_lineages(origin.donor()));}out
}
fn case_lineages(rule:&Rule)->BTreeSet<Lineage>{let mut out=construction_qualification_lineages(rule);out.extend(rule.cumulative_protected.iter().map(|r|r.lineage.clone()));out}
fn structural_rule(rule:&Rule)->bool{
 if !source_rule_recurrence::structural(&rule.body)||!source_rule_recurrence::valid_evidence(rule)||!source_rule_analogy::validate_origin(rule)||!source_rule_cardinality::structural(&rule.body)||!source_rule_cardinality::valid_evidence(rule){return false;}
 if rule.fit_count!=rule.fit.len()||rule.qualification_count!=rule.qualification.len()||rule.body.branches().any(|branch|branch.is_empty()||rule.body.head.slots.iter().any(|slot|!branch.iter().any(|p|p.slots.contains(slot))))||rule.modality_set.is_empty()||rule_identity(rule).ok().as_deref()!=Some(rule.identity.as_str()){return false;}
 let fit=rule.fit.iter().map(|r|&r.lineage).collect::<BTreeSet<_>>();let qualified=rule.qualification.iter().map(|r|&r.lineage).collect::<BTreeSet<_>>();
 if fit.iter().any(|a|qualified.iter().any(|b|!independent(a,b))){return false;}
 if let Some(e)=&rule.induction_evidence{
  let b=&e["body"];if e["digest"]!=key("control.meaning.source-qualified-disjunctive-construction",b).ok().map(Value::String).unwrap_or(Value::Null)||b["actualFitOnlyConstruction"]["actualCandidateSelectedOnlyByUniqueFitStructure"]!=true||b["actualIndependentHeldBranchQualification"]["actualEveryFrozenBranchIndependentlyObservedInDiscriminatingHeldContext"]!=true{return false;}
  let Some(branches)=b["actualIndependentHeldBranchQualification"]["actualOriginalHeldBranchWitnesses"].as_array()else{return false;};let held=rule.qualification.iter().filter(|r|r.negative==rule.body.head.negative).map(|r|&r.digest).collect::<BTreeSet<_>>();if branches.len()!=rule.body.branches().count()||branches.iter().any(|r|r.as_array().is_none_or(|a|a.is_empty()||a.iter().any(|d|d.as_str().is_none_or(|id|!held.iter().any(|h|h.as_str()==id))))){return false;}
 }
 let originals=rule.fit.iter().chain(&rule.qualification).collect::<BTreeSet<_>>();
 let protected=rule.cumulative_protected.iter().collect::<BTreeSet<_>>();
 if protected.len()!=rule.cumulative_protected.len()||!originals.is_disjoint(&protected)||protected.iter().any(|r|!hex64(&r.digest)||!rule.supporting_roots.contains(&r.lineage.root)||!rule.source_receipts.contains(&r.expression)||!r.premise_expressions.is_subset(&rule.source_receipts)||rule.cumulative_protected_pins.get(&r.lineage.root).is_none_or(|p|p.is_empty()||!p.is_subset(&rule.supporting_pins))){return false;}
 let fit_cohorts=lineage_cohorts(rule.fit.iter().map(|r|r.lineage.clone()));
 for polarity in [false,true]{
  if fit_cohorts.iter().filter(|g|rule.fit.iter().any(|r|r.negative==polarity&&g.contains(&r.lineage))).count()<2||
   !rule.qualification.iter().any(|r|r.negative==polarity){return false;}
 }
 true
}
fn decode_bank(v:&Value)->Result<Bank,String>{
 if v.is_null(){return Ok(Bank::default());}
 if v["schema"]!="asterion.control.native-source-rule-bank/1"||key("control.meaning.source-rule-bank",&v["body"])?!=v["digest"].as_str().unwrap_or(""){return Err("E_INTEGRITY: source rule bank".into());}
 let bank:Bank=serde_json::from_value(v["body"].clone()).map_err(|e|format!("E_INTEGRITY: source rule bank: {e}"))?;
 let mut slots=BTreeSet::new();
 for slot in &bank.slots{if !slots.insert((slot.project.clone(),slot.signature.clone(),slot.polarity))||!hex64(&slot.last_attempt)||!source_rule_partition::history_valid(slot)||slot.incumbent.iter().chain(slot.predecessor.iter()).any(|r|!structural_rule(r)||r.project!=slot.project||r.body.head.signature!=slot.signature||r.body.head.negative!=slot.polarity)||slot.incumbent.is_none()&&slot.predecessor.is_some()||slot.counterexamples.iter().any(|c|!hex64(&c.mechanism)||!hex64(&c.case.digest)||c.source_pins.is_empty()||c.actual_rule_application==c.expected_application){return Err("E_INTEGRITY: invalid source-rule slot".into());}}
 Ok(bank)
}
fn encode_bank(bank:&Bank)->Result<Value,String>{let body=serde_json::to_value(bank).map_err(|e|e.to_string())?;Ok(json!({"schema":"asterion.control.native-source-rule-bank/1","digest":key("control.meaning.source-rule-bank",&body)?,"body":body,"externalEffectsAuthorized":false}))}
pub(super) fn validate_bank(v:&Value)->Result<(),String>{decode_bank(v).map(|_|())}
fn retire_protected_sources(mut rule:Rule,removed:&BTreeSet<String>)->Result<Option<Rule>,String>{
 let original=construction_qualification_lineages(&rule).iter().map(|l|l.root.clone()).collect::<BTreeSet<_>>();
 if !original.is_disjoint(removed){return Ok(None);}
 let mut withdrawn_expressions=BTreeSet::new();
 for case in rule.cumulative_protected.iter().filter(|c|removed.contains(&c.lineage.root)){
  withdrawn_expressions.insert(case.expression.clone());withdrawn_expressions.extend(case.premise_expressions.iter().cloned());
 }
 rule.cumulative_protected.retain(|c|!removed.contains(&c.lineage.root));
 for root in removed{if let Some(pins)=rule.cumulative_protected_pins.remove(root){rule.supporting_pins=rule.supporting_pins.difference(&pins).cloned().collect();}}
 rule.supporting_roots=rule.supporting_roots.difference(removed).cloned().collect();
 rule.source_receipts=rule.source_receipts.difference(&withdrawn_expressions).cloned().collect();
 rule.identity=rule_identity(&rule)?;if structural_rule(&rule){Ok(Some(rule))}else{Ok(None)}
}
pub(super) fn surviving_bank(v:&Value,removed:&BTreeSet<String>)->Result<Value,String>{
 let mut bank=decode_bank(v)?;
 for slot in &mut bank.slots{
  source_rule_partition::retire(slot,removed);
  slot.counterexamples.retain(|c|!removed.contains(&c.case.lineage.root));
  if let Some(rule)=slot.predecessor.take(){slot.predecessor=retire_protected_sources(rule,removed)?;}
  if let Some(rule)=slot.incumbent.take(){slot.incumbent=retire_protected_sources(rule,removed)?;}
  if slot.incumbent.is_none(){slot.incumbent=slot.predecessor.take();}
  slot.last_attempt="0".repeat(64);slot.induction_checkpoint=Value::Null;slot.induction_disposition=Value::Null;
 }
 bank.slots.retain(|slot|slot.incumbent.is_some()||!slot.held_history.is_empty());
 encode_bank(&bank)
}
fn replay_rows<'a>(rule:&Rule,rows:&[Outcome<'a>],facts:&'a[Fact],current:&BTreeSet<String>,budget:&mut Budget<'_>)->Result<Option<Vec<Outcome<'a>>>,String>{
 if !structural_rule(rule)||!rule.supporting_pins.is_subset(current){return Ok(None);}
 let actual=facts.iter().filter(|f|rule.supporting_roots.contains(&f.lineage.root)&&f.project==rule.project).map(|f|f.expression.clone()).collect::<BTreeSet<_>>();
 if !rule.source_receipts.is_subset(&actual){return Ok(None);}
 let originals=rule.fit.iter().chain(&rule.qualification).chain(&rule.cumulative_protected).collect::<BTreeSet<_>>();let mut cases=Vec::new();
 for original in originals{
  if !budget.charge(1)?{return Ok(None);}
  let Some(row)=rows.iter().find(|r|r.fact.expression==original.expression&&r.fact.terms==original.terms&&r.fact.negative==original.negative&&r.fact.lineage==original.lineage)else{return Ok(None);};
  let mut index=BTreeMap::new();let mut premise_expressions=BTreeSet::new();
  for premise in facts.iter().filter(|f|f.lineage==row.fact.lineage&&f.project==row.fact.project&&f.signature!=row.fact.signature&&original.premise_expressions.contains(&f.expression)){
   if !budget.charge(1)?{return Ok(None);}premise_expressions.insert(premise.expression.clone());index.entry((premise.signature.clone(),premise.negative)).or_insert_with(Vec::new).push(ground(premise));
  }
  let exact=Outcome{fact:row.fact,index,premise_expressions};
  if outcome_seal(&exact)?!=*original{return Ok(None);}cases.push(exact);
 }
 let refs=cases.iter().collect::<Vec<_>>();if qualifies(&rule.body,&refs,budget)?!=Some(true){return Ok(None);}
 Ok(Some(cases))
}
fn predicted_application(body:&RuleBody,case:&Outcome<'_>,budget:&mut Budget<'_>)->Result<Option<bool>,String>{
 let signed=Ground{negative:body.head.negative,..ground(case.fact)};
 let Some(initial)=bind(&body.head,&signed,&BTreeMap::new())else{return Ok(Some(false));};
 match_rule(body,&case.index,initial,budget)
}
fn qualifies(body:&RuleBody,cases:&[&Outcome<'_>],budget:&mut Budget<'_>)->Result<Option<bool>,String>{
 for case in cases{
  let signed=Ground{negative:body.head.negative,..ground(case.fact)};if bind(&body.head,&signed,&BTreeMap::new()).is_none(){return Ok(Some(false));}
  let Some(found)=predicted_application(body,case,budget)?else{return Ok(None);};
  if found!=(case.fact.negative==body.head.negative){return Ok(Some(false));}
 }
 Ok(Some(true))
}
fn mechanism_key(rule:&Rule)->Result<String,String>{key("control.meaning.source-rule-behavioral-body",&json!([rule.body,rule.project]))}
fn case_source_pins(case:&Outcome<'_>,facts:&[Fact])->BTreeSet<String>{
 let mut pins=case.fact.pins.clone();for fact in facts.iter().filter(|f|case.premise_expressions.contains(&f.expression)){pins.extend(fact.pins.iter().cloned());}pins
}
/// Accumulate exact successful prior behavior under the same underlying
/// executable rule. Historical replays preserve competence, not new gain.
fn protect(rule:&mut Rule,cases:&[&Outcome<'_>],facts:&[Fact])->Result<(),String>{
 let mut known=rule.fit.iter().chain(&rule.qualification).chain(&rule.cumulative_protected).cloned().collect::<BTreeSet<_>>();
 for case in cases{let receipt=outcome_seal(case)?;if !known.insert(receipt.clone()){continue;}
  let pins=case_source_pins(case,facts);rule.supporting_roots.insert(receipt.lineage.root.clone());rule.supporting_pins.extend(pins.iter().cloned());rule.cumulative_protected_pins.entry(receipt.lineage.root.clone()).or_default().extend(pins);
  rule.source_receipts.insert(receipt.expression.clone());rule.source_receipts.extend(receipt.premise_expressions.iter().cloned());rule.cumulative_protected.push(receipt);
 }
 rule.cumulative_protected.sort();rule.identity=rule_identity(rule)?;
 Ok(())
}
/// Ordinary source observation is a new independent comparison only after
/// the incumbent/candidate has been frozen without that source. The label
/// cannot choose or repair the current answer. Preserve both outcomes.
fn encounter(rule:&mut Rule,slot:&mut Slot,rows:&[Outcome<'_>],target:&BTreeSet<Lineage>,facts:&[Fact],current:&BTreeSet<String>,budget:&mut Budget<'_>)->Result<(),String>{
 let origin=case_lineages(rule);let behavioral=mechanism_key(rule)?;let mut passed=Vec::new();
 for row in rows.iter().filter(|r|target.contains(&r.fact.lineage)&&origin.iter().all(|other|independent(other,&r.fact.lineage))){
  let pins=case_source_pins(row,facts);if pins.is_empty()||!pins.is_subset(current){continue;}
  let signed=Ground{negative:rule.body.head.negative,..ground(row.fact)};if bind(&rule.body.head,&signed,&BTreeMap::new()).is_none(){continue;}
  let receipt=outcome_seal(row)?;if slot.counterexamples.iter().any(|e|e.mechanism==behavioral&&e.case==receipt){continue;}
  let Some(predicted)=predicted_application(&rule.body,row,budget)?else{return Ok(());};let expected=row.fact.negative==rule.body.head.negative;
  if predicted==expected{passed.push(row);}else{slot.counterexamples.push(Counterexample{mechanism:behavioral.clone(),case:receipt,source_pins:pins,actual_rule_application:predicted,expected_application:expected});}
 }
 protect(rule,&passed,facts)
}
// Partition original cohorts, not individual near-duplicate records. Each
// partition needs explicit support and explicit counterevidence.
fn choose_partition<'a>(rows:&'a[Outcome<'a>],polarity:bool,groups:&[BTreeSet<Lineage>],prior:&BTreeSet<Lineage>,budget:&mut Budget<'_>)->Result<Option<(Vec<&'a Outcome<'a>>,Vec<&'a Outcome<'a>>)>,String>{
 let groups=groups.iter().filter(|g|rows.iter().any(|row|g.contains(&row.fact.lineage))).collect::<Vec<_>>();
 let ends=|g:&BTreeSet<Lineage>,sign:bool|rows.iter().any(|row|g.contains(&row.fact.lineage)&&row.fact.negative==sign);
 let context=|row:&Outcome<'_>|{
  let head=&row.fact.terms;let mut role_neighborhoods=BTreeMap::<String,Vec<String>>::new();
  for facts in row.index.values(){for f in facts{for(i,term)in f.terms.iter().enumerate(){role_neighborhoods.entry(term.clone()).or_default().push(json!([f.signature,f.negative,i]).to_string());}}}
  for descriptions in role_neighborhoods.values_mut(){descriptions.sort();}
  let mut topology=row.index.values().flatten().map(|f|json!([f.signature,f.negative,f.terms.iter().map(|term|json!({"actualHeadRolePositions":head.iter().enumerate().filter(|(_,t)|*t==term).map(|(i,_)|i).collect::<Vec<_>>(),"actualConnectedRoleSignatures":role_neighborhoods.get(term)})).collect::<Vec<_>>()]).to_string()).collect::<Vec<_>>();topology.sort();topology
 };
 let contexts=groups.iter().map(|g|rows.iter().filter(|r|g.contains(&r.fact.lineage)).map(|r|context(r)).collect::<BTreeSet<_>>()).collect::<Vec<_>>();
 let valid_fit=|held:&BTreeSet<usize>|[polarity,!polarity].into_iter().all(|sign|groups.iter().enumerate().filter(|(i,g)|!held.contains(i)&&ends(g,sign)).count()>=2);
 let valid_held=|held:&BTreeSet<usize>|[polarity,!polarity].into_iter().all(|sign|held.iter().any(|i|ends(&groups[*i],sign)));
 let possible=groups.iter().enumerate().filter(|(_,g)|g.is_disjoint(prior)).map(|(i,_)|i).collect::<Vec<_>>();
 // Partition by actual source input-role context diversity, not the
 // held answer values or any candidate's correctness. Polarity is used
 // only to require independently observed contrasting labels.
 let score=|held:&BTreeSet<usize>|{let seen_held=held.iter().flat_map(|i|contexts[*i].iter()).collect::<BTreeSet<_>>();let seen_fit=contexts.iter().enumerate().filter(|(i,_)|!held.contains(i)).flat_map(|(_,v)|v.iter()).collect::<BTreeSet<_>>();
  (seen_held.intersection(&seen_fit).count(),seen_fit.len(),std::cmp::Reverse(held.len()))
 };
 let mut best:Option<((usize,usize,std::cmp::Reverse<usize>),BTreeSet<usize>)>=None;
 let mut consider=|set:BTreeSet<usize>|{if !valid_fit(&set)||!valid_held(&set){return;}let rank=score(&set);if best.as_ref().is_none_or(|(old,previous)|rank>*old||rank==*old&&&set<previous){best=Some((rank,set));}};
 for &i in &possible{if !budget.charge(1)?{return Ok(None);}consider(BTreeSet::from([i]));for &j in &possible{if i>=j{continue;}if !budget.charge(1)?{return Ok(None);}consider(BTreeSet::from([i,j]));}}
 let Some((_,mut held))=best else{return Ok(None);};
 // Preserve additional distinct current role contexts on both sides
 // while there is source evidence to support both fit and holdout.
 loop{let old=score(&held).0;let mut best=None;for &i in &possible{if held.contains(&i){continue;}if !budget.charge(1)?{return Ok(None);}let mut next=held.clone();next.insert(i);if valid_fit(&next)&&score(&next).0>old&&best.as_ref().is_none_or(|b:&BTreeSet<usize>|score(&next)>score(b)){best=Some(next);}}
  let Some(next)=best else{break;};held=next;
 }
 let h=held.iter().flat_map(|i|groups[*i].iter().cloned()).collect::<BTreeSet<_>>();let f=groups.iter().enumerate().filter(|(i,_)|!held.contains(i)).flat_map(|(_,g)|g.iter().cloned()).collect::<BTreeSet<_>>();
 Ok(Some((rows.iter().filter(|r|f.contains(&r.fact.lineage)).collect(),rows.iter().filter(|r|h.contains(&r.fact.lineage)).collect())))
}
fn discover(facts:&[Fact],fit:&[&Outcome<'_>],held:&[&Outcome<'_>],polarity:bool,project:&Option<String>,prior:Option<&Rule>,donors:&[&Rule],current:&BTreeSet<String>,checkpoint:&mut Value,disposition:&mut Value,memory:u64,budget:&mut Budget<'_>)->Result<Option<Rule>,String>{
 let residual=if checkpoint.is_null(){if let Some(old)=prior.filter(|r|r.body.recurrence.is_none()&&r.body.aggregate.is_none()){source_rule_residual::derive(&old.body,facts,fit,&old.identity,budget)?}else{None}}else{None};
 let mut induction_evidence=None;
 let (body,residual_evolution)=if let Some((body,proof))=residual{(body,Some(proof))}else{
   if budget.exhausted{return Ok(None);}
   let fit_basis=key("control.meaning.source-disjunctive-fit-basis",&json!([polarity,seals(fit)?]))?;
   let body=if checkpoint["schema"]=="asterion.control.frozen-disjunctive-source-candidate/1"&&checkpoint["body"]["fitBasis"]==fit_basis{
    if checkpoint["digest"]!=key("control.meaning.frozen-disjunctive-source-candidate",&checkpoint["body"])?{return Err("E_INTEGRITY: frozen original disjunctive candidate changed".into());}
    *disposition=checkpoint["body"]["construction"].clone();serde_json::from_value::<RuleBody>(checkpoint["body"]["rule"].clone()).map_err(|e|e.to_string())?
   }else{
    let mut transferred=None;
    if prior.is_none()&&!donors.is_empty()&&(checkpoint.is_null()||checkpoint["schema"]=="asterion.control.renewable-source-rule-analogy/1"){
     let allowance=(*budget.work/3).max(1).min(*budget.work);let mut work=allowance;
     let mut analog_budget=Budget{work:&mut work,cancel:budget.cancel,exhausted:false};let result=source_rule_analogy::derive(donors,fit,facts,current,checkpoint,memory,&mut analog_budget)?;
     *budget.work=budget.work.saturating_sub(allowance.saturating_sub(work));
     *checkpoint=result.checkpoint;*disposition=result.disposition;transferred=result.body;
     if transferred.is_none()&&disposition["actualSearchComplete"]==false{return Ok(None);}
    }
    let body=if let Some(body)=transferred{body}else{
     let result=source_rule_synthesis::derive(facts,fit,polarity,checkpoint,memory,budget)?;
     *checkpoint=result.checkpoint;*disposition=result.disposition;
     let Some(body)=result.body else{return Ok(None);};body
    };
    let frozen=json!({"fitBasis":fit_basis,"rule":body,"construction":disposition});
    *checkpoint=json!({"schema":"asterion.control.frozen-disjunctive-source-candidate/1","digest":key("control.meaning.frozen-disjunctive-source-candidate",&frozen)?,"body":frozen});body
   };
   // The original donor and exact role map must still reopen before any
   // held destination outcome is read. A withdrawn or changed source
   // mechanism may not seed a new active competence.
   if !source_rule_analogy::reopen_frozen(disposition,&body,donors,facts,current,budget)?{
    if !budget.exhausted{disposition["actualOriginalDonorBehaviorIndependentlyReopened"]=json!(false);disposition["actualDiscoveryDisposition"]=json!("original-donor-no-longer-reopened");*checkpoint=Value::Null;}return Ok(None);
   }
   // Candidate remains identical during renewed qualification. An
   // independent outcome may reject, never select another fit candidate.
   let qualification=if body.aggregate.is_some(){
    let result=source_rule_cardinality::qualify_held(&body,held,disposition,&checkpoint["body"]["actualCountedHeldCursor"],memory,budget)?;
    if !result.complete{let mut frozen=checkpoint["body"].clone();frozen["actualCountedHeldCursor"]=result.cursor;*checkpoint=json!({"schema":"asterion.control.frozen-disjunctive-source-candidate/1","digest":key("control.meaning.frozen-disjunctive-source-candidate",&frozen)?,"body":frozen});if result.disposition["actualOriginalHeldFrontierRetained"]==false{disposition["actualDiscoveryDisposition"]=json!("memory-frontier");disposition["actualMinimumFrontierMemoryBytes"]=result.disposition["actualMinimumFrontierMemoryBytes"].clone();}disposition["actualIndependentHeldCountedProgress"]=result.disposition;return Ok(None);}
    let Some(q)=result.qualification else{disposition["actualIndependentCountedQualificationNotEstablished"]=result.disposition;*checkpoint=Value::Null;return Ok(None);};q
   }else if body.recurrence.is_some(){
    let result=source_rule_recurrence::qualify_held(&body,held,disposition,&checkpoint["body"]["actualRecurrentHeldCursor"],memory,budget)?;
    if !result.complete{let mut frozen=checkpoint["body"].clone();frozen["actualRecurrentHeldCursor"]=result.cursor;*checkpoint=json!({"schema":"asterion.control.frozen-disjunctive-source-candidate/1","digest":key("control.meaning.frozen-disjunctive-source-candidate",&frozen)?,"body":frozen});if result.disposition["actualOriginalHeldFrontierRetained"]==false{disposition["actualDiscoveryDisposition"]=json!("memory-frontier");disposition["actualMinimumFrontierMemoryBytes"]=result.disposition["actualMinimumFrontierMemoryBytes"].clone();}disposition["actualIndependentHeldRecurrentProgress"]=result.disposition;return Ok(None);}
    let Some(q)=result.qualification else{disposition["actualIndependentRecurrentQualificationNotEstablished"]=result.disposition;*checkpoint=Value::Null;return Ok(None);};q
   }else{
    if qualifies(&body,held,budget)?!=Some(true){if !budget.exhausted{disposition["actualIndependentHeldBehaviorRejectedFrozenCandidate"]=json!(true);*checkpoint=Value::Null;}return Ok(None);}
    let Some(q)=source_rule_synthesis::qualify_branches(&body,held,budget)?else{if !budget.exhausted{disposition["actualIndependentDiscriminatingBranchOutcomeStillRequired"]=json!(true);*checkpoint=Value::Null;}return Ok(None);};q
   };
   let evidence=json!({"actualFitOnlyConstruction":disposition,"actualIndependentHeldBranchQualification":qualification});
   induction_evidence=Some(json!({"digest":key("control.meaning.source-qualified-disjunctive-construction",&evidence)?,"body":evidence}));*checkpoint=Value::Null;(body,None)
 };
 if residual_evolution.is_some()&&qualifies(&body,held,budget)?!=Some(true){return Ok(None);}
 let all=fit.iter().chain(held).copied().collect::<Vec<_>>();
 let supporting_roots=all.iter().map(|r|r.fact.lineage.root.clone()).collect::<BTreeSet<_>>();
 let relevant=facts.iter().filter(|f|supporting_roots.contains(&f.lineage.root)&&f.project==*project).collect::<Vec<_>>();
 let supporting_pins=relevant.iter().flat_map(|f|f.pins.iter().cloned()).collect::<BTreeSet<_>>();
 let source_receipts=relevant.iter().map(|f|f.expression.clone()).collect::<BTreeSet<_>>();
 let fit=seals(fit)?;let qualification=seals(held)?;
 let mut rule=Rule{body,identity:String::new(),supporting_roots,supporting_pins,source_receipts,fit_count:fit.len(),qualification_count:qualification.len(),modality_set:all.iter().map(|r|r.fact.lineage.modality).collect(),project:project.clone(),fit,qualification,cumulative_protected:vec![],cumulative_protected_pins:BTreeMap::new(),residual_evolution,induction_evidence};
 if let Some(origin)=source_rule_analogy::origin(&rule){
  let donor=origin.donor();rule.supporting_roots.extend(donor.supporting_roots.iter().cloned());rule.supporting_pins.extend(donor.supporting_pins.iter().cloned());rule.source_receipts.extend(donor.source_receipts.iter().cloned());
 }
 rule.identity=rule_identity(&rule)?;if !structural_rule(&rule){return Ok(None);}
 Ok(Some(rule))
}
/// A query pattern is a typed source-grounded expression with free native
/// variable terms. Only independently admitted constant source identity
/// and exact repeated-variable equality constrain its projected tuples.
struct SourceProjection{signature:Signature,terms:Vec<String>,variables:BTreeSet<String>,negative:bool}
impl SourceProjection{
 fn parse(graph:&MeaningGraph,id:&str,kinds:&[String])->Option<Self>{
  let node=graph.expressions.get(id)?;let Expression::Atom{atom,predicate_term,argument_terms}=&node.expression else{return None;};
  atom.validate(false).ok()?;if kinds.len()!=argument_terms.len()||kinds.iter().any(|k|k.is_empty()||k=="*"){return None;}
  let TermKind::Concept{namespace,identity}=&graph.terms.get(predicate_term)?.term else{return None;};if identity!=&atom.predicate{return None;}
  let mut variables=BTreeSet::new();let mut variable_kinds=BTreeMap::new();
  for((term,arg),kind)in argument_terms.iter().zip(&atom.arguments).zip(kinds){
   if let TermKind::Variable{name,binder}=&graph.terms.get(term)?.term{
    if super::super::terms::variable(arg)!=Some(name.as_str())||node.scope.binding_scope.as_ref()!=Some(binder)||variable_kinds.insert(term,kind).is_some_and(|prior|prior!=kind){return None;}variables.insert(term.clone());
   }else if term_kind(graph,term).as_ref()!=Some(kind)||super::super::terms::variable(arg).is_some(){return None;}
  }
  if variables.is_empty(){return None;}Some(Self{signature:Signature{predicate:format!("{namespace}:{identity}"),roles:kinds.to_vec()},terms:argument_terms.clone(),variables,negative:atom.negative})
 }
 fn matches(&self,g:&Ground)->bool{
  if self.signature!=g.signature||self.terms.len()!=g.terms.len(){return false;}
  let mut bound=BTreeMap::new();for(template,actual)in self.terms.iter().zip(&g.terms){
   if self.variables.contains(template){if bound.insert(template,actual).is_some_and(|prior|prior!=actual){return false;}}else if template!=actual{return false;}
  }true
 }
}
fn demanded_signatures(graph:&MeaningGraph,queries:&BTreeSet<String>,projections:&BTreeMap<String,SourceProjection>,facts:&[Fact],bank:&Bank,project:&Option<String>,budget:&mut Budget<'_>)->Result<BTreeSet<Signature>,String>{
 let mut demand=queries.iter().filter_map(|id|atom_row(graph,id).map(|(signature,_,_)|signature)).chain(projections.values().map(|p|p.signature.clone())).collect::<BTreeSet<_>>();
 let mut by_term=BTreeMap::<(Lineage,String),BTreeSet<Signature>>::new();let mut by_signature=BTreeMap::<Signature,BTreeSet<(Lineage,String)>>::new();
 for fact in facts.iter().filter(|f|&f.project==project){for term in &fact.terms{if !budget.charge(1)?{return Ok(BTreeSet::new());}let key=(fact.lineage.clone(),term.clone());by_term.entry(key.clone()).or_default().insert(fact.signature.clone());by_signature.entry(fact.signature.clone()).or_default().insert(key);}}
 let mut agenda=demand.iter().cloned().collect::<Vec<_>>();
 while let Some(signature)=agenda.pop(){if !budget.charge(1)?{return Ok(BTreeSet::new());}
  for term in by_signature.get(&signature).into_iter().flatten(){for linked in by_term.get(term).into_iter().flatten(){if !budget.charge(1)?{return Ok(BTreeSet::new());}if demand.insert(linked.clone()){agenda.push(linked.clone());}}}
  for rule in bank.slots.iter().filter(|slot|&slot.project==project&&slot.signature==signature).filter_map(|slot|slot.incumbent.as_ref()){for premise in rule.body.all_premises(){if !budget.charge(1)?{return Ok(BTreeSet::new());}if demand.insert(premise.signature.clone()){agenda.push(premise.signature.clone());}}}
 }
 Ok(demand)
}
fn learn(facts:&[Fact],target:&BTreeSet<Lineage>,project:&Option<String>,demand:&BTreeSet<Signature>,current:&BTreeSet<String>,bank:&mut Bank,max_bytes:u64,budget:&mut Budget<'_>)->Result<Vec<Rule>,String>{
 let separated=separate_lineages(facts,target);let mut signatures=facts.iter().filter(|f|&f.project==project&&demand.contains(&f.signature)&&separated.contains(&f.lineage)).map(|f|f.signature.clone()).collect::<BTreeSet<_>>();
 signatures.extend(bank.slots.iter().filter(|s|&s.project==project&&demand.contains(&s.signature)&&s.incumbent.is_some()).map(|s|s.signature.clone()));
 let mut active=Vec::new();
 for signature in signatures {if !budget.charge(1)?{break;}
  let rows=outcomes(facts,&signature,project,budget)?;
  let eligible=rows.iter().filter(|row|separated.contains(&row.fact.lineage)).collect::<Vec<_>>();
  if eligible.is_empty(){continue;}
  let source_extent=seals(&eligible)?;
  for polarity in [false,true]{
   if !budget.charge(1)?{break;}
   let position=bank.slots.iter().position(|slot|slot.project==*project&&slot.signature==signature&&slot.polarity==polarity);
   let mut slot=position.map(|i|bank.slots[i].clone()).unwrap_or_else(||Slot{project:project.clone(),signature:signature.clone(),polarity,incumbent:None,predecessor:None,last_attempt:"0".repeat(64),counterexamples:vec![],induction_checkpoint:Value::Null,induction_disposition:Value::Null,held_history:BTreeSet::new(),partition:None});
   let prior=slot.incumbent.as_ref().map(case_lineages).unwrap_or_default();
   let mechanism=slot.incumbent.as_ref().map(mechanism_key).transpose()?;
   let previous_failures=slot.counterexamples.iter().filter(|f|mechanism.as_deref()==Some(f.mechanism.as_str())).cloned().collect::<Vec<_>>();
   // Source cohorts are computed from actual exact source identity, never
   // destination held outcomes. Donors that saw any destination component
   // cannot acquire independent analogy credit from this objective.
   let mut transport_exclusion=target.clone();transport_exclusion.extend(eligible.iter().map(|r|r.fact.lineage.clone()));
   let transport_exclusion=lineage_cohorts(facts.iter().map(|f|f.lineage.clone()).chain(transport_exclusion.iter().cloned())).into_iter().filter(|g|!g.is_disjoint(&transport_exclusion)).flatten().collect::<BTreeSet<_>>();
   let donors=if slot.incumbent.is_none(){source_rule_analogy::independent_donors(bank,project,&signature,polarity,&transport_exclusion)}else{vec![]};
   let mut attempt_basis=json!([project,signature,polarity,source_extent,previous_failures]);if !donors.is_empty(){attempt_basis.as_array_mut().unwrap().push(json!(donors.iter().map(|r|&r.identity).collect::<Vec<_>>()));}
   let attempt=key("control.meaning.source-rule-attempt",&attempt_basis)?;
   if slot.partition.as_ref().is_some_and(|p|p.attempt()!=attempt){source_rule_partition::finish(&mut slot);slot.induction_checkpoint=Value::Null;slot.induction_disposition=Value::Null;}
   let incumbent=if let Some(old)=slot.incumbent.as_ref(){
    if construction_qualification_lineages(old).is_subset(&separated){replay_rows(old,&rows,facts,current,budget)?}else{None}
   }else{None};
   let incumbent_current=if let Some(old)=slot.incumbent.as_ref(){incumbent.is_some()&&previous_failures.is_empty()&&qualifies(&old.body,&eligible,budget)?==Some(true)}else{false};
   if incumbent_current{
    source_rule_partition::finish(&mut slot);slot.induction_checkpoint=Value::Null;
    let mut old=slot.incumbent.take().unwrap();
    // Fresh original non-target outcomes have independently observed strong
    // support, since the current body was already frozen and all passed.
    let independent_cases=eligible.iter().copied().filter(|row|prior.iter().all(|p|independent(p,&row.fact.lineage))).collect::<Vec<_>>();
    protect(&mut old,&independent_cases,facts)?;
    let frozen=old.clone();encounter(&mut old,&mut slot,&rows,target,facts,current,budget)?;
    // The target label above must not become the proof producer or alter
    // this turn's already selected body. Its evidence is future learning.
    active.push(frozen);slot.incumbent=Some(old);
   }else if slot.last_attempt!=attempt&&!(slot.induction_disposition["actualDiscoveryDisposition"]=="memory-frontier"&&slot.induction_disposition["actualMinimumFrontierMemoryBytes"].as_u64().unwrap_or(0)>(if slot.induction_disposition["actualOriginalPartitionReservationMemoryBlocked"]==true{max_bytes}else{max_bytes/3})){
    let mut prior_for_partition=prior.clone();prior_for_partition.extend(previous_failures.iter().map(|f|f.case.lineage.clone()));
    // Previously held originals, including failed candidates and the
    // sibling signed mechanism, can only be replayed for protection.
    let mut protected=source_rule_partition::historical(&slot,false);
    for other in bank.slots.iter().filter(|s|s.project==*project&&s.signature==signature&&s.polarity!=polarity){protected.extend(source_rule_partition::historical(other,true));}
    let mut cohorts=source_rule_partition::all_cohorts(facts,target,&prior_for_partition,&protected);
    let mut partition=if let Some(lease)=&slot.partition{lease.reopen(&eligible,&cohorts,&protected,target)?}else{None};
    if slot.partition.is_some()&&partition.is_none(){source_rule_partition::finish(&mut slot);slot.induction_checkpoint=Value::Null;slot.induction_disposition=Value::Null;protected.extend(slot.held_history.iter().cloned());cohorts=source_rule_partition::all_cohorts(facts,target,&prior_for_partition,&protected);}
    if partition.is_none(){
     let available=source_rule_partition::independent_fit_cohorts(&cohorts,target,&protected);
     partition=choose_partition(&rows,polarity,&available,&prior_for_partition,budget)?;
     if let Some((fit,held))=partition.as_ref(){
      let lease=source_rule_partition::Lease::new(&attempt,fit,held,&cohorts)?;
      if !lease.valid(&signature,polarity,project){return Err("E_INTEGRITY: independently separated original source partition".into());}
      let old=position.map(|i|extent(&bank.slots[i])).transpose()?.unwrap_or(0);
      let need=extent(bank)?.saturating_sub(old).saturating_add(extent(&slot)?).saturating_add(extent(&lease)?).saturating_add(128).saturating_mul(2);
      if need>max_bytes{partition=None;slot.induction_disposition=json!({"actualSearchComplete":false,"actualDiscoveryDisposition":"memory-frontier","actualMinimumFrontierMemoryBytes":need,"actualOriginalPartitionReservationMemoryBlocked":true,"actualOriginalHeldOutcomesNotOpened":true,"externalEffectsAuthorized":false});}
      else{slot.partition=Some(lease);}
     }
    }
    if let Some((fit,held))=partition{
     let reopened_candidate=slot.partition.as_ref().map(|p|p.resume_candidate(facts,current)).transpose()?.flatten();
     let prior_candidate_invalid=slot.partition.as_ref().is_some_and(|p|p.has_candidate())&&reopened_candidate.is_none();
     let candidate=if prior_candidate_invalid{source_rule_partition::finish(&mut slot);slot.induction_checkpoint=Value::Null;slot.induction_disposition=json!({"actualSearchComplete":true,"actualOriginalQualifiedSourceRevisionChanged":true,"externalEffectsAuthorized":false});None}
      else if reopened_candidate.is_some(){reopened_candidate}
      else{discover(facts,&fit,&held,polarity,project,slot.incumbent.as_ref(),&donors,current,&mut slot.induction_checkpoint,&mut slot.induction_disposition,max_bytes/3,budget)?};
     if let Some(mut candidate)=candidate{
      // Freeze independently qualified behavior before cumulative comparison.
      // It may be re-opened on a renewed grant only against the exact
      // original signed source material, not candidate self-report.
      if let Some(lease)=slot.partition.as_mut(){lease.remember_candidate(&candidate,facts,current)?;}
      let fresh=held.iter().copied().filter(|row|prior_for_partition.iter().all(|source|independent(source,&row.fact.lineage))).collect::<Vec<_>>();
      // Reconstruct previous negative observations from exact originals.
      // A failure not currently recoverable forbids claiming replacement.
      let mut reopened=Vec::new();for failure in &previous_failures{
       if !failure.source_pins.is_subset(current){continue;}
       if let Some(row)=eligible.iter().find(|r|outcome_seal(r).ok().as_ref()==Some(&failure.case)){reopened.push(*row);}
      }
      let replace=if let Some(old)=slot.incumbent.as_ref(){
       incumbent.as_ref().is_some_and(|protected|!protected.is_empty())&&reopened.len()==previous_failures.len()&&
        if let Some(protected)=incumbent.as_ref(){qualifies(&candidate.body,&protected.iter().collect::<Vec<_>>(),budget)?==Some(true)&&
         qualifies(&candidate.body,&reopened,budget)?==Some(true)&&!fresh.is_empty()&&qualifies(&candidate.body,&fresh,budget)?==Some(true)&&qualifies(&old.body,&fresh,budget)?==Some(false)}else{false}
      }else{true};
      if replace&&qualifies(&candidate.body,&eligible,budget)?==Some(true){
       if let Some(previous)=incumbent.as_ref(){protect(&mut candidate,&previous.iter().collect::<Vec<_>>(),facts)?;}
       protect(&mut candidate,&eligible,facts)?;
       let frozen=candidate.clone();encounter(&mut candidate,&mut slot,&rows,target,facts,current,budget)?;
       slot.predecessor=slot.incumbent.take();slot.incumbent=Some(candidate);source_rule_partition::finish(&mut slot);active.push(frozen);
      }
     }
    }
   }
   if !budget.exhausted&&slot.induction_checkpoint.is_null()&&slot.induction_disposition["actualSearchComplete"]!=false{
    // Every selected held component remains reserved even when no
    // candidate qualifies. No later retry may train on these labels.
    source_rule_partition::finish(&mut slot);slot.last_attempt=attempt.clone();
   }
   if !budget.exhausted||slot.induction_checkpoint.is_object()||slot.induction_disposition.is_object()||slot.partition.is_some()||!slot.held_history.is_empty(){
    let mut candidate_bank=bank.clone();
    if let Some(i)=position{candidate_bank.slots[i]=slot;}else{candidate_bank.slots.push(slot);}
    if extent(&candidate_bank)?.saturating_mul(2)<=max_bytes{*bank=candidate_bank;}
    else{
     // The reservation itself was admitted before qualification. If a
     // physically larger candidate/frontier cannot be retained, keep the
     // immutable holdout fence and exact previous incumbent instead.
     let index=position.unwrap_or(candidate_bank.slots.len()-1);let attempted=&candidate_bank.slots[index];
     let mut recovered=position.map(|i|bank.slots[i].clone()).unwrap_or_else(||Slot{project:project.clone(),signature:signature.clone(),polarity,incumbent:None,predecessor:None,last_attempt:"0".repeat(64),counterexamples:vec![],induction_checkpoint:Value::Null,induction_disposition:Value::Null,held_history:BTreeSet::new(),partition:None});
     source_rule_partition::finish(&mut recovered);recovered.held_history.extend(attempted.held_history.iter().cloned());if let Some(lease)=&attempted.partition{recovered.held_history.extend(lease.held().iter().cloned());}
     recovered.induction_checkpoint=Value::Null;
     recovered.induction_disposition=json!({"actualSearchComplete":false,"actualDiscoveryDisposition":"memory-frontier","actualMinimumFrontierMemoryBytes":extent(&candidate_bank)?.saturating_mul(2),"actualOriginalPartitionReservationMemoryBlocked":true,"actualIndependentlyHeldOriginalSourceFencePreserved":true,"externalEffectsAuthorized":false});
     if let Some(i)=position{bank.slots[i]=recovered;}else{bank.slots.push(recovered);}
     // Do not publish a candidate that could not be retained; the current
     // ordinary turn must continue with previously retained authority.
     active.retain(|r|r.project!=*project||r.body.head.signature!=signature||r.body.head.negative!=polarity||bank.slots.iter().filter_map(|s|s.incumbent.as_ref()).any(|previous|previous.body==r.body&&previous.project==r.project));
    }
   }
  }
 }
 Ok(active)
}
fn choose_witness(old:&Derivation,new:&Derivation)->bool{(new.depth,new.expressions.len(),new.pins.len(),&new.expressions)<(old.depth,old.expressions.len(),old.pins.len(),&old.expressions)}
fn apply_branch(rule:&Rule,branch:&[Pattern],index:&BTreeMap<(Signature,bool),Vec<(Ground,Derivation)>>,budget:&mut Budget<'_>)->Result<Vec<(Ground,Derivation)>,String>{
 let mut order=branch.iter().collect::<Vec<_>>();order.sort_by_key(|p|index.get(&(p.signature.clone(),p.negative)).map(Vec::len).unwrap_or(0));
 let mut queue=vec![(0,BTreeMap::new(),Derivation{expressions:BTreeSet::new(),pins:BTreeSet::new(),rules:BTreeSet::new(),depth:0,premises:BTreeSet::new(),counted:BTreeMap::new()})];let mut out=Vec::new();
 while let Some((i,bindings,witness))=queue.pop(){if !budget.charge(1)?{break;}
  if i==order.len(){let Some(terms)=rule.body.head.slots.iter().map(|slot|bindings.get(slot).cloned()).collect::<Option<Vec<_>>>()else{continue;};let mut witness=witness;witness.rules.insert(rule.identity.clone());witness.depth+=1;out.push((Ground{signature:rule.body.head.signature.clone(),terms,negative:rule.body.head.negative},witness));continue;}
  let p=order[i];for(fact,proof)in index.get(&(p.signature.clone(),p.negative)).into_iter().flatten(){if !budget.charge(1)?{break;}let Some(next)=bind(p,fact,&bindings)else{continue;};let mut w=witness.clone();w.expressions.extend(proof.expressions.iter().cloned());w.pins.extend(proof.pins.iter().cloned());w.rules.extend(proof.rules.iter().cloned());w.premises.insert(fact.clone());w.premises.extend(proof.premises.iter().cloned());w.counted.extend(proof.counted.iter().map(|(k,v)|(k.clone(),v.clone())));w.depth=w.depth.max(proof.depth);queue.push((i+1,next,w));}
 }
 Ok(out)
}
fn apply(rule:&Rule,index:&BTreeMap<(Signature,bool),Vec<(Ground,Derivation)>>,budget:&mut Budget<'_>)->Result<Vec<(Ground,Derivation)>,String>{
 if rule.body.aggregate.is_some(){return source_rule_cardinality::apply(rule,index,budget);}
 if rule.body.recurrence.is_some(){return source_rule_recurrence::apply(rule,index,budget);}
 let mut merged=BTreeMap::<Ground,Derivation>::new();for branch in rule.body.branches(){for(fact,witness)in apply_branch(rule,branch,index,budget)?{if merged.get(&fact).is_none_or(|old|choose_witness(old,&witness)){merged.insert(fact,witness);}}if budget.exhausted{break;}}
 Ok(merged.into_iter().collect())
}
pub(super) fn infer_many(graph:&MeaningGraph,queries:&BTreeSet<String>,current:&BTreeSet<String>,target_pins:&BTreeSet<String>,knowledge:Option<&ReasonState>,time:Option<i64>,work:&mut u64,cancel:&AtomicBool,prior:&Value,max_bank_bytes:u64)->Result<(BTreeMap<String,Value>,Value),String>{
 infer_branch(graph,queries,current,target_pins,knowledge,time,work,cancel,prior,max_bank_bytes,None)
}
pub(super) fn infer_branch(graph:&MeaningGraph,queries:&BTreeSet<String>,current:&BTreeSet<String>,target_pins:&BTreeSet<String>,knowledge:Option<&ReasonState>,time:Option<i64>,work:&mut u64,cancel:&AtomicBool,prior:&Value,max_bank_bytes:u64,branch:Option<(&BTreeSet<String>,&BTreeSet<String>,bool)>)->Result<(BTreeMap<String,Value>,Value),String>{
 infer_scoped(graph,queries,&BTreeMap::new(),current,target_pins,knowledge,time,work,cancel,prior,max_bank_bytes,branch)
}
pub(super) fn infer_projected(graph:&MeaningGraph,queries:&BTreeSet<String>,projection_kinds:&BTreeMap<String,Vec<String>>,current:&BTreeSet<String>,target_pins:&BTreeSet<String>,knowledge:Option<&ReasonState>,time:Option<i64>,work:&mut u64,cancel:&AtomicBool,prior:&Value,max_bank_bytes:u64)->Result<(BTreeMap<String,Value>,Value),String>{
 infer_scoped(graph,queries,projection_kinds,current,target_pins,knowledge,time,work,cancel,prior,max_bank_bytes,None)
}
fn infer_scoped(graph:&MeaningGraph,queries:&BTreeSet<String>,projection_kinds:&BTreeMap<String,Vec<String>>,current:&BTreeSet<String>,target_pins:&BTreeSet<String>,knowledge:Option<&ReasonState>,time:Option<i64>,work:&mut u64,cancel:&AtomicBool,prior:&Value,max_bank_bytes:u64,branch:Option<(&BTreeSet<String>,&BTreeSet<String>,bool)>)->Result<(BTreeMap<String,Value>,Value),String>{
 let mut bank=decode_bank(prior)?;
 let Some(query_node)=queries.iter().next().or_else(||projection_kinds.keys().next()).and_then(|query|graph.expressions.get(query))else{return Ok((BTreeMap::new(),prior.clone()));};
 let projections=projection_kinds.iter().filter_map(|(id,kinds)|{let node=graph.expressions.get(id)?;if node.scope.project_identity!=query_node.scope.project_identity||!node.source_pins.is_subset(target_pins){return None;}Some((id.clone(),SourceProjection::parse(graph,id,kinds)?))}).collect::<BTreeMap<_,_>>();
 if target_pins.is_empty()||!target_pins.is_subset(current){return Ok((BTreeMap::new(),prior.clone()));}
 let mut target= BTreeSet::new();for pin in target_pins{let Some(source)=graph.sources.get(pin)else{return Ok((BTreeMap::new(),prior.clone()));};if let Some(sha)=source.sha256.as_ref(){target.insert(Lineage{root:source.root.clone(),sha:sha.clone(),modality:source.modality});}else if source.modality!=Modality::NativeKnowledge||source.receipt_digest.as_ref().is_none_or(|sha|!hex64(sha)){return Ok((BTreeMap::new(),prior.clone()));}}
 if target.is_empty(){return Ok((BTreeMap::new(),prior.clone()));}
 let mut budget=Budget{work,cancel,exhausted:false};let facts=extract(graph,current,knowledge,time,&mut budget)?;
 if budget.exhausted{return Ok((BTreeMap::new(),prior.clone()));}
 let mut demand=demanded_signatures(graph,queries,&projections,&facts,&bank,&query_node.scope.project_identity,&mut budget)?;
 if demand.is_empty()||budget.exhausted{return Ok((BTreeMap::new(),prior.clone()));}
 let target_roots=target.iter().map(|l|l.root.clone()).collect::<BTreeSet<_>>();
 let declarations=source_declared_operator::acquire(graph,current,knowledge,time,&mut budget)?.into_iter().filter(|r|r.current_for(&target_roots,target_pins,&query_node.scope.project_identity)).collect::<Vec<_>>();
 // Backward predicate expansion joins explicitly declared source
 // procedures with independently acquired rule mechanisms. The latter
 // alone participate in learning and independent qualification.
 let mut demanded_predicates=demand.iter().map(|d|d.predicate.clone()).collect::<BTreeSet<_>>();
 let mut relevant=BTreeSet::new();let mut changed=true;
 while changed&&!budget.exhausted{changed=false;for r in &declarations{if !budget.charge(1)?{break;}if r.head_predicates().any(|p|demanded_predicates.contains(p))&&relevant.insert(r.identity().to_owned()){for p in r.body_predicates(){changed|=demanded_predicates.insert(p.into());}}}
  for slot in &bank.slots{if slot.project!=query_node.scope.project_identity||!demanded_predicates.contains(&slot.signature.predicate){continue;}if let Some(rule)=slot.incumbent.as_ref(){for premise in rule.body.all_premises(){changed|=demanded_predicates.insert(premise.signature.predicate.clone());}}}
 }
 for fact in &facts{if demanded_predicates.contains(&fact.signature.predicate){demand.insert(fact.signature.clone());}}
 for slot in &bank.slots{if demanded_predicates.contains(&slot.signature.predicate){demand.insert(slot.signature.clone());}}
 let declared=declarations.iter().filter(|r|relevant.contains(r.identity())).collect::<Vec<_>>();
 let inference_reserve=*budget.work/3;*budget.work-=inference_reserve;let rules=if facts.is_empty(){vec![]}else{learn(&facts,&target,&query_node.scope.project_identity,&demand,current,&mut bank,max_bank_bytes,&mut budget)?};*budget.work=budget.work.saturating_add(inference_reserve);budget.exhausted=false;
 let retained=encode_bank(&bank)?;
 if budget.exhausted{return Ok((BTreeMap::new(),retained));}
 let mut closure=BTreeMap::<Ground,Derivation>::new();
 for f in facts.iter().filter(|f|f.project==query_node.scope.project_identity&&target.contains(&f.lineage)&&f.pins.is_subset(target_pins)){
  closure.insert(ground(f),Derivation{expressions:BTreeSet::from([f.expression.clone()]),pins:f.pins.clone(),rules:BTreeSet::new(),depth:0,premises:BTreeSet::new(),counted:BTreeMap::new()});
 }
 // Isolated symbolic intervention changes only the ephemeral attributed
 // source model. It neither edits original source observations nor grants
 // action/causal authority. Removed atoms are not implicitly false.
 let mut hypothetical_keys=BTreeSet::new();let mut retracted=BTreeSet::new();
 if let Some((assumptions,retract,replace_opposites))=branch{
  for id in retract{let Some((signature,terms,negative))=atom_row(graph,id)else{return Ok((BTreeMap::new(),retained));};let g=Ground{signature,terms,negative};closure.remove(&g);retracted.insert(g);}
  for id in assumptions{let Some((signature,terms,negative))=atom_row(graph,id)else{return Ok((BTreeMap::new(),retained));};let Some(node)=graph.expressions.get(id)else{return Ok((BTreeMap::new(),retained));};if node.scope.project_identity!=query_node.scope.project_identity{return Ok((BTreeMap::new(),retained));}
   let g=Ground{signature,terms,negative};if replace_opposites{let opposite=Ground{negative:!negative,..g.clone()};closure.remove(&opposite);retracted.insert(opposite);}
   hypothetical_keys.insert(g.clone());closure.insert(g,Derivation{expressions:BTreeSet::from([id.clone()]),pins:node.source_pins.clone(),rules:BTreeSet::new(),depth:0,premises:BTreeSet::new(),counted:BTreeMap::new()});
  }
 }
 let mut changed=true;while changed&&!budget.exhausted{
  changed=false;let mut index=BTreeMap::<(Signature,bool),Vec<(Ground,Derivation)>>::new();
  for (fact,witness) in &closure{if !budget.charge(1)?{break;}index.entry((fact.signature.clone(),fact.negative)).or_default().push((fact.clone(),witness.clone()));}
  for rule in &rules{for(fact,witness)in apply(rule,&index,&mut budget)?{
   if closure.get(&fact).is_none_or(|old|choose_witness(old,&witness)){closure.insert(fact,witness);changed=true;}
  }if budget.exhausted{break;}}
  for rule in &declared{if budget.exhausted{break;}for(fact,witness)in source_declared_operator::apply(rule,&closure,&mut budget)?{
   if closure.get(&fact).is_none_or(|old|choose_witness(old,&witness)){closure.insert(fact,witness);changed=true;}
  }}
 }
 if budget.exhausted{return Ok((BTreeMap::new(),retained));}
 let render_requested=|query:&str,signature:Signature,terms:Vec<String>,negative:bool|->Option<Value>{
 let requested=Ground{signature:signature.clone(),terms,negative};let opposite=Ground{negative:!negative,..requested.clone()};
 let positive=closure.get(&requested);let contrary=closure.get(&opposite);
 let constraints=declared.iter().filter(|r|r.is_necessary_only()&&r.head_predicates().any(|p|p==requested.signature.predicate)).map(|r|r.receipt()).collect::<Vec<_>>();
 let induction=bank.slots.iter().filter(|s|s.project==query_node.scope.project_identity&&s.signature==signature&&s.induction_disposition.is_object()).map(|s|&s.induction_disposition).collect::<Vec<_>>();
 if branch.is_none()&&!positive.is_some_and(|p|p.depth>0)&&!contrary.is_some_and(|p|p.depth>0)&&constraints.is_empty()&&induction.is_empty(){return None;}
 let used=positive.into_iter().chain(contrary).flat_map(|w|w.rules.iter().cloned()).collect::<BTreeSet<_>>();
 let render=|w:&Derivation|{let opposing=w.premises.iter().filter_map(|p|{let opposite=Ground{negative:!p.negative,..p.clone()};closure.get(&opposite).map(|other|json!({"actualOpposedPremise":p,"actualContraryPremiseExpressions":other.expressions,"actualContraryPremisePins":other.pins}))}).collect::<Vec<_>>();let mut proof=json!({"actualOriginalCurrentPremiseExpressionIds":w.expressions,"actualOriginalCurrentSourcePinIds":w.pins,"actualAppliedRuleIds":w.rules,"actualDerivationDepth":w.depth,"actualExactConflictingPremiseAlternatives":opposing,"actualModelAssumptionDependencies":w.premises.intersection(&hypothetical_keys).collect::<Vec<_>>()});if !w.counted.is_empty(){proof["actualCountedSourceRoleProofs"]=json!(w.counted.values().collect::<Vec<_>>());}proof};
 let applied=rules.iter().filter(|r|used.contains(&r.identity)).map(|r|{
  let independent_roots=construction_qualification_lineages(r).iter().map(|l|l.root.clone()).collect::<BTreeSet<_>>();
  let independent_pins=r.supporting_pins.iter().filter(|p|graph.sources.get(*p).is_some_and(|x|independent_roots.contains(&x.root))).collect::<Vec<_>>();
  let independent_expr=r.fit.iter().chain(&r.qualification).flat_map(|case|std::iter::once(case.expression.clone()).chain(case.premise_expressions.iter().cloned())).collect::<BTreeSet<_>>();
  json!({"identity":r.identity,"actualTypedRule":r.body,"actualIndependentOriginalRoots":independent_roots,"actualIndependentSourcePinIds":independent_pins,"actualOriginalQualificationExpressionIds":independent_expr,
  "actualCumulativeHistoricalProtectedOutcomeCount":r.cumulative_protected.len(),"actualCumulativeHistoricalQualificationSourceRoots":r.supporting_roots,
  "actualCumulativeHistoricalQualificationSourcePinIds":r.supporting_pins,"actualHistoricalReplayNotNewIndependentGain":true,
  "actualCurrentTargetPreviouslyObservedNotFreshQualification":r.cumulative_protected.iter().any(|case|target.iter().any(|l|!independent(&case.lineage,l))),
  "actualFitOutcomeCount":r.fit_count,"actualIndependentQualificationOutcomeCount":r.qualification_count,"actualCrossModalities":r.modality_set,"actualCrossModalQualificationEstablished":r.modality_set.len()>1,"actualResidualOperatorEvolution":r.residual_evolution,"actualIndependentlyConstructedDisjunctiveRule":r.induction_evidence,"actualLearnedRecurrentRelationalAutomaton":r.body.recurrence.is_some()})
 }).collect::<Vec<_>>();
 Some(json!({"actualRequestedTypedAtom":query,"actualSourceInferenceState":match(positive.is_some(),contrary.is_some()){(true,true)=>"contested",(true,false)=>"conditionally-supported",(false,true)=>"conditionally-contrary",_=>"unknown"},"actualPositiveDerivation":positive.map(render),"actualContraryDerivation":contrary.map(render),"actualAppliedIndependentlyQualifiedRules":applied,"actualSourceInductionDispositions":induction,"actualAppliedOriginalSourceDeclaredOperators":declared.iter().filter(|r|used.contains(r.identity())).map(|r|r.receipt()).collect::<Vec<_>>(),"actualOriginalNecessarySourceConditions":constraints,"actualHypotheticalSourceBranch":branch.is_some(),"actualExplicitSourceBasePremiseRetractions":retracted,"actualIndependentDerivationMayReestablishRetractedPremise":true,"actualSourceHypothesisNotObservation":branch.is_some(),"exactSourceTermIdentityPreserved":true,"originalSourceToWorldTruthPromotion":false,"externalEffectsAuthorized":false}))
 };
 let mut results=BTreeMap::new();
 for query in queries{
  if !graph.expressions.get(query).is_some_and(|node|node.scope.project_identity==query_node.scope.project_identity){continue;}
  let Some((signature,terms,negative))=atom_row(graph,query)else{continue;};
  if let Some(result)=render_requested(query,signature,terms,negative){results.insert(query.clone(),result);}
 }
 // Project only tuples that actually exist in the completed current
 // derivation closure. No typed Cartesian product, false-by-absence, or
 // preselected answer value may enter the native proof agenda.
 let mut projection_bytes=0u64;let projection_limit=max_bank_bytes.saturating_mul(8);
 for(id,p)in &projections{
  let mut terms=BTreeSet::new();let mut tuple_bytes=0u64;let mut complete=true;
  let lower=Ground{signature:p.signature.clone(),terms:vec![],negative:false};
  for(g,_)in closure.range(lower..).take_while(|(g,_)|g.signature==p.signature){
   if !budget.charge(1)?{complete=false;break;}if !p.matches(g)||terms.contains(&g.terms){continue;}
   tuple_bytes=tuple_bytes.saturating_add((g.terms.iter().map(|t|t.len()as u64+64).sum::<u64>()+128).saturating_mul(2));
   if tuple_bytes.saturating_add(projection_bytes)>projection_limit{complete=false;break;}terms.insert(g.terms.clone());
  }
  let mut rows=Vec::new();
  for tuple in terms{if !complete{break;}if !budget.charge(1)?{complete=false;break;}
   if let Some(mut value)=render_requested(id,p.signature.clone(),tuple.clone(),p.negative){
    value["actualProjectedSourceTermIds"]=json!(tuple);let bytes=extent(&value)?.saturating_mul(3);if projection_bytes.saturating_add(bytes)>projection_limit{complete=false;break;}projection_bytes=projection_bytes.saturating_add(bytes);rows.push(value);
   }
  }
  // An incomplete projection is never exposed as a complete candidate
  // inventory; ordinary direct observations remain available separately.
  results.insert(id.clone(),json!({"actualProjectedSourceConditionalTuples":if complete{rows}else{vec![]},"actualProjectionComplete":complete,"actualProjectedOnlyFromCurrentClosure":true,"externalEffectsAuthorized":false}));
 }
 Ok((results,retained))
}
