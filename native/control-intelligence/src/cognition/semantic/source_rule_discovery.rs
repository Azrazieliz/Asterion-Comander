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
struct RuleBody {head:Pattern,body:Vec<Pattern>,#[serde(default,skip_serializing_if="Vec::is_empty")]alternatives:Vec<Vec<Pattern>>}
impl RuleBody{
 fn branches(&self)->impl Iterator<Item=&Vec<Pattern>>{std::iter::once(&self.body).chain(self.alternatives.iter())}
 fn all_premises(&self)->impl Iterator<Item=&Pattern>{self.branches().flatten()}
}
#[path="source_rule_residual.rs"]
mod source_rule_residual;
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
}
#[derive(Clone,Debug,Serialize,Deserialize)]
struct Counterexample{mechanism:String,case:OutcomeSeal,source_pins:BTreeSet<String>,actual_rule_application:bool,expected_application:bool}
#[derive(Clone,Debug,Serialize,Deserialize)]
struct Slot{project:Option<String>,signature:Signature,polarity:bool,incumbent:Option<Rule>,predecessor:Option<Rule>,last_attempt:String,
 #[serde(default,skip_serializing_if="Vec::is_empty")] counterexamples:Vec<Counterexample>}
#[derive(Clone,Debug,Serialize,Deserialize,Default)]
struct Bank{slots:Vec<Slot>}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq,PartialOrd,Ord)]
struct Ground {signature:Signature,terms:Vec<String>,negative:bool}
#[derive(Clone,Debug)]
struct Derivation {expressions:BTreeSet<String>,pins:BTreeSet<String>,rules:BTreeSet<String>,depth:usize,premises:BTreeSet<Ground>}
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
 Some(RuleBody{head:output,body:premises,alternatives:vec![]})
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
 if !rule.cumulative_protected.is_empty(){basis.as_array_mut().unwrap().push(json!({"actualCumulativeHistoricalNonregressionCases":rule.cumulative_protected,"actualCumulativeOriginalDependencyPins":rule.cumulative_protected_pins}));}
 key("control.meaning.source-qualified-relational-rule/2",&basis)
}
fn construction_qualification_lineages(rule:&Rule)->BTreeSet<Lineage>{rule.fit.iter().chain(&rule.qualification).map(|r|r.lineage.clone()).collect()}
fn case_lineages(rule:&Rule)->BTreeSet<Lineage>{rule.fit.iter().chain(&rule.qualification).chain(&rule.cumulative_protected).map(|r|r.lineage.clone()).collect()}
fn structural_rule(rule:&Rule)->bool{
 if rule.fit_count!=rule.fit.len()||rule.qualification_count!=rule.qualification.len()||rule.body.branches().any(|branch|branch.is_empty()||rule.body.head.slots.iter().any(|slot|!branch.iter().any(|p|p.slots.contains(slot))))||rule.modality_set.len()<2||rule_identity(rule).ok().as_deref()!=Some(rule.identity.as_str()){return false;}
 let fit=rule.fit.iter().map(|r|&r.lineage).collect::<BTreeSet<_>>();let qualified=rule.qualification.iter().map(|r|&r.lineage).collect::<BTreeSet<_>>();
 if fit.iter().any(|a|qualified.iter().any(|b|!independent(a,b))){return false;}
 let originals=rule.fit.iter().chain(&rule.qualification).collect::<BTreeSet<_>>();
 let protected=rule.cumulative_protected.iter().collect::<BTreeSet<_>>();
 if protected.len()!=rule.cumulative_protected.len()||!originals.is_disjoint(&protected)||protected.iter().any(|r|!hex64(&r.digest)||!rule.supporting_roots.contains(&r.lineage.root)||!rule.source_receipts.contains(&r.expression)||!r.premise_expressions.is_subset(&rule.source_receipts)||rule.cumulative_protected_pins.get(&r.lineage.root).is_none_or(|p|p.is_empty()||!p.is_subset(&rule.supporting_pins))){return false;}
 for polarity in [false,true]{
  if rule.fit.iter().filter(|r|r.negative==polarity).map(|r|&r.lineage).collect::<BTreeSet<_>>().len()<2||
   !rule.qualification.iter().any(|r|r.negative==polarity){return false;}
 }
 true
}
fn decode_bank(v:&Value)->Result<Bank,String>{
 if v.is_null(){return Ok(Bank::default());}
 if v["schema"]!="asterion.control.native-source-rule-bank/1"||key("control.meaning.source-rule-bank",&v["body"])?!=v["digest"].as_str().unwrap_or(""){return Err("E_INTEGRITY: source rule bank".into());}
 let bank:Bank=serde_json::from_value(v["body"].clone()).map_err(|e|format!("E_INTEGRITY: source rule bank: {e}"))?;
 let mut slots=BTreeSet::new();
 for slot in &bank.slots{if !slots.insert((slot.project.clone(),slot.signature.clone(),slot.polarity))||!hex64(&slot.last_attempt)||slot.incumbent.iter().chain(slot.predecessor.iter()).any(|r|!structural_rule(r)||r.project!=slot.project||r.body.head.signature!=slot.signature||r.body.head.negative!=slot.polarity)||slot.incumbent.is_none()&&slot.predecessor.is_some()||slot.counterexamples.iter().any(|c|!hex64(&c.mechanism)||!hex64(&c.case.digest)||c.source_pins.is_empty()||c.actual_rule_application==c.expected_application){return Err("E_INTEGRITY: invalid source-rule slot".into());}}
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
  slot.counterexamples.retain(|c|!removed.contains(&c.case.lineage.root));
  if let Some(rule)=slot.predecessor.take(){slot.predecessor=retire_protected_sources(rule,removed)?;}
  if let Some(rule)=slot.incumbent.take(){slot.incumbent=retire_protected_sources(rule,removed)?;}
  if slot.incumbent.is_none(){slot.incumbent=slot.predecessor.take();}
  slot.last_attempt="0".repeat(64);
 }
 bank.slots.retain(|slot|slot.incumbent.is_some());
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
fn choose_partition<'a>(rows:&'a[Outcome<'a>],polarity:bool,target:&BTreeSet<Lineage>,prior:&BTreeSet<Lineage>)->Option<(Vec<&'a Outcome<'a>>,Vec<&'a Outcome<'a>>)>{
 let mut origins=rows.iter().map(|r|r.fact.lineage.clone()).filter(|source|target.iter().all(|other|independent(source,other))).collect::<BTreeSet<_>>().into_iter().collect::<Vec<_>>();
 // Remove duplicate roots or byte identities even across different
 // modalities and source names.
 let mut unique=Vec::<Lineage>::new();for source in origins.drain(..){if unique.iter().all(|old|independent(old,&source)){unique.push(source);}}
 let mut fit_origin=BTreeSet::new();let mut held_origin=BTreeSet::new();
 if !prior.is_empty(){for sign in [polarity,!polarity]{if !held_origin.iter().any(|source|rows.iter().any(|r|r.fact.lineage==*source&&r.fact.negative==sign)){
   let source=unique.iter().find(|source|prior.iter().all(|other|independent(source,other))&&rows.iter().any(|r|r.fact.lineage==**source&&r.fact.negative==sign))?;held_origin.insert(source.clone());
  }}}
 if !prior.is_empty(){
  // Fresh, non-reserved original observations are the actual correction
  // experience. The independent reserved source outcomes must never
  // become the residual operator's construction labels.
  fit_origin.extend(unique.iter().filter(|source|!held_origin.contains(*source)).cloned());
  for sign in [polarity,!polarity]{
   if fit_origin.iter().filter(|source|rows.iter().any(|r|&r.fact.lineage==*source&&r.fact.negative==sign)).count()<2||!held_origin.iter().any(|source|rows.iter().any(|r|&r.fact.lineage==source&&r.fact.negative==sign)){return None;}
  }
 }else{
 for sign in [polarity,!polarity]{let mut fit_n=0;let mut held_n=0;for source in &unique{
   if !rows.iter().any(|r|r.fact.lineage==*source&&r.fact.negative==sign){continue;}
   if fit_origin.contains(source){fit_n+=1;continue;}if held_origin.contains(source){held_n+=1;continue;}
   if fit_n<2{fit_origin.insert(source.clone());fit_n+=1;}
   else if held_n<1{held_origin.insert(source.clone());held_n+=1;}
  }
  if fit_n<2||held_n<1{return None;}
 }
 }
 let fit=rows.iter().filter(|r|fit_origin.contains(&r.fact.lineage)).collect::<Vec<_>>();
 let held=rows.iter().filter(|r|held_origin.contains(&r.fact.lineage)).collect::<Vec<_>>();
 let fit_modes=fit.iter().filter(|r|r.fact.negative==polarity).map(|r|r.fact.lineage.modality).collect::<BTreeSet<_>>();
 let held_modes=held.iter().filter(|r|r.fact.negative==polarity).map(|r|r.fact.lineage.modality).collect::<BTreeSet<_>>();
 if fit_modes.union(&held_modes).count()<2{return None;}
 Some((fit,held))
}
fn discover(facts:&[Fact],fit:&[&Outcome<'_>],held:&[&Outcome<'_>],polarity:bool,project:&Option<String>,prior:Option<&Rule>,budget:&mut Budget<'_>)->Result<Option<Rule>,String>{
 let residual=if let Some(old)=prior{source_rule_residual::derive(&old.body,facts,fit,&old.identity,budget)?}else{None};
 let (body,residual_evolution)=if let Some((body,proof))=residual{(body,Some(proof))}else{
   let seed=fit.iter().find(|r|r.fact.negative==polarity).unwrap().fact;
   let premises=facts.iter().filter(|f|f.lineage==seed.lineage&&f.project==seed.project&&f.signature!=seed.signature).collect::<Vec<_>>();
   let mut pending=VecDeque::from([Vec::<usize>::new()]);let mut seen=BTreeSet::from([Vec::<usize>::new()]);let mut patterns=BTreeSet::new();let mut frozen=None;
   // Connected premise discovery does not prescribe a rule arity or
   // mechanism family. Stop at the first fitting minimal connected body;
   // the independent outcome set cannot select a different alternative.
   while let Some(path)=pending.pop_front(){if !budget.charge(1)?{break;}
    if !path.is_empty(){let selected=path.iter().map(|&i|premises[i]).collect::<Vec<_>>();if let Some(c)=candidate(seed,&selected){if patterns.insert(c.clone())&&qualifies(&c,&fit,budget)?==Some(true){frozen=Some(c);break;}}}
    let mut connected=seed.terms.iter().cloned().collect::<BTreeSet<_>>();for i in &path{connected.extend(premises[*i].terms.iter().cloned());}
    for(i,p)in premises.iter().enumerate(){if !budget.charge(1)?{break;}if path.contains(&i)||!contains_term(p,&connected){continue;}if !budget.charge(path.len() as u64+1)?{break;}let mut next=path.clone();next.push(i);next.sort_unstable();if seen.insert(next.clone()){pending.push_back(next);}}
   }
   let Some(body)=frozen else{return Ok(None);};(body,None)};
 if qualifies(&body,held,budget)?!=Some(true){return Ok(None);}
 let all=fit.iter().chain(held).copied().collect::<Vec<_>>();
 let supporting_roots=all.iter().map(|r|r.fact.lineage.root.clone()).collect::<BTreeSet<_>>();
 let relevant=facts.iter().filter(|f|supporting_roots.contains(&f.lineage.root)&&f.project==*project).collect::<Vec<_>>();
 let supporting_pins=relevant.iter().flat_map(|f|f.pins.iter().cloned()).collect::<BTreeSet<_>>();
 let source_receipts=relevant.iter().map(|f|f.expression.clone()).collect::<BTreeSet<_>>();
 let fit=seals(fit)?;let qualification=seals(held)?;
 let mut rule=Rule{body,identity:String::new(),supporting_roots,supporting_pins,source_receipts,fit_count:fit.len(),qualification_count:qualification.len(),modality_set:all.iter().map(|r|r.fact.lineage.modality).collect(),project:project.clone(),fit,qualification,cumulative_protected:vec![],cumulative_protected_pins:BTreeMap::new(),residual_evolution};
 rule.identity=rule_identity(&rule)?;if !structural_rule(&rule){return Ok(None);}
 Ok(Some(rule))
}
fn demanded_signatures(graph:&MeaningGraph,queries:&BTreeSet<String>,facts:&[Fact],bank:&Bank,project:&Option<String>,budget:&mut Budget<'_>)->Result<BTreeSet<Signature>,String>{
 let mut demand=queries.iter().filter_map(|id|atom_row(graph,id).map(|(signature,_,_)|signature)).collect::<BTreeSet<_>>();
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
 let mut signatures=facts.iter().filter(|f|&f.project==project&&demand.contains(&f.signature)&&target.iter().all(|other|independent(&f.lineage,other))).map(|f|f.signature.clone()).collect::<BTreeSet<_>>();
 signatures.extend(bank.slots.iter().filter(|s|&s.project==project&&demand.contains(&s.signature)&&s.incumbent.is_some()).map(|s|s.signature.clone()));
 let mut active=Vec::new();
 for signature in signatures {if !budget.charge(1)?{break;}
  let rows=outcomes(facts,&signature,project,budget)?;
  let eligible=rows.iter().filter(|row|target.iter().all(|source|independent(&row.fact.lineage,source))).collect::<Vec<_>>();
  if eligible.is_empty(){continue;}
  let source_extent=seals(&eligible)?;
  for polarity in [false,true]{
   if !budget.charge(1)?{break;}
   let position=bank.slots.iter().position(|slot|slot.project==*project&&slot.signature==signature&&slot.polarity==polarity);
   let mut slot=position.map(|i|bank.slots[i].clone()).unwrap_or_else(||Slot{project:project.clone(),signature:signature.clone(),polarity,incumbent:None,predecessor:None,last_attempt:String::new(),counterexamples:vec![]});
   let prior=slot.incumbent.as_ref().map(case_lineages).unwrap_or_default();
   let mechanism=slot.incumbent.as_ref().map(mechanism_key).transpose()?;
   let previous_failures=slot.counterexamples.iter().filter(|f|mechanism.as_deref()==Some(f.mechanism.as_str())).cloned().collect::<Vec<_>>();
   let attempt=key("control.meaning.source-rule-attempt",&json!([project,signature,polarity,source_extent,previous_failures]))?;
   let incumbent=if let Some(old)=slot.incumbent.as_ref(){
    if construction_qualification_lineages(old).iter().all(|source|target.iter().all(|other|independent(source,other))){replay_rows(old,&rows,facts,current,budget)?}else{None}
   }else{None};
   let incumbent_current=if let Some(old)=slot.incumbent.as_ref(){incumbent.is_some()&&previous_failures.is_empty()&&qualifies(&old.body,&eligible,budget)?==Some(true)}else{false};
   if incumbent_current{
    let mut old=slot.incumbent.take().unwrap();
    // Fresh original non-target outcomes have independently observed strong
    // support, since the current body was already frozen and all passed.
    let independent_cases=eligible.iter().copied().filter(|row|prior.iter().all(|p|independent(p,&row.fact.lineage))).collect::<Vec<_>>();
    protect(&mut old,&independent_cases,facts)?;
    let frozen=old.clone();encounter(&mut old,&mut slot,&rows,target,facts,current,budget)?;
    // The target label above must not become the proof producer or alter
    // this turn's already selected body. Its evidence is future learning.
    active.push(frozen);slot.incumbent=Some(old);
   }else if slot.last_attempt!=attempt{
    let mut prior_for_partition=prior.clone();prior_for_partition.extend(previous_failures.iter().map(|f|f.case.lineage.clone()));
    if let Some((fit,held))=choose_partition(&rows,polarity,target,&prior_for_partition){
     if let Some(mut candidate)=discover(facts,&fit,&held,polarity,project,slot.incumbent.as_ref(),budget)?{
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
       slot.predecessor=slot.incumbent.take();slot.incumbent=Some(candidate);active.push(frozen);
      }
     }
    }
   }
   if !budget.exhausted{
    slot.last_attempt=attempt;let mut candidate_bank=bank.clone();
    if let Some(i)=position{candidate_bank.slots[i]=slot;}else{candidate_bank.slots.push(slot);}
    if extent(&candidate_bank)?.saturating_mul(2)<=max_bytes{*bank=candidate_bank;}
   }
  }
 }
 Ok(active)
}
fn choose_witness(old:&Derivation,new:&Derivation)->bool{(new.depth,new.expressions.len(),new.pins.len(),&new.expressions)<(old.depth,old.expressions.len(),old.pins.len(),&old.expressions)}
fn apply_branch(rule:&Rule,branch:&[Pattern],index:&BTreeMap<(Signature,bool),Vec<(Ground,Derivation)>>,budget:&mut Budget<'_>)->Result<Vec<(Ground,Derivation)>,String>{
 let mut order=branch.iter().collect::<Vec<_>>();order.sort_by_key(|p|index.get(&(p.signature.clone(),p.negative)).map(Vec::len).unwrap_or(0));
 let mut queue=vec![(0,BTreeMap::new(),Derivation{expressions:BTreeSet::new(),pins:BTreeSet::new(),rules:BTreeSet::new(),depth:0,premises:BTreeSet::new()})];let mut out=Vec::new();
 while let Some((i,bindings,witness))=queue.pop(){if !budget.charge(1)?{break;}
  if i==order.len(){let Some(terms)=rule.body.head.slots.iter().map(|slot|bindings.get(slot).cloned()).collect::<Option<Vec<_>>>()else{continue;};let mut witness=witness;witness.rules.insert(rule.identity.clone());witness.depth+=1;out.push((Ground{signature:rule.body.head.signature.clone(),terms,negative:rule.body.head.negative},witness));continue;}
  let p=order[i];for(fact,proof)in index.get(&(p.signature.clone(),p.negative)).into_iter().flatten(){if !budget.charge(1)?{break;}let Some(next)=bind(p,fact,&bindings)else{continue;};let mut w=witness.clone();w.expressions.extend(proof.expressions.iter().cloned());w.pins.extend(proof.pins.iter().cloned());w.rules.extend(proof.rules.iter().cloned());w.premises.insert(fact.clone());w.premises.extend(proof.premises.iter().cloned());w.depth=w.depth.max(proof.depth);queue.push((i+1,next,w));}
 }
 Ok(out)
}
fn apply(rule:&Rule,index:&BTreeMap<(Signature,bool),Vec<(Ground,Derivation)>>,budget:&mut Budget<'_>)->Result<Vec<(Ground,Derivation)>,String>{
 let mut merged=BTreeMap::<Ground,Derivation>::new();for branch in rule.body.branches(){for(fact,witness)in apply_branch(rule,branch,index,budget)?{if merged.get(&fact).is_none_or(|old|choose_witness(old,&witness)){merged.insert(fact,witness);}}if budget.exhausted{break;}}
 Ok(merged.into_iter().collect())
}
pub(super) fn infer_many(graph:&MeaningGraph,queries:&BTreeSet<String>,current:&BTreeSet<String>,target_pins:&BTreeSet<String>,knowledge:Option<&ReasonState>,time:Option<i64>,work:&mut u64,cancel:&AtomicBool,prior:&Value,max_bank_bytes:u64)->Result<(BTreeMap<String,Value>,Value),String>{
 infer_branch(graph,queries,current,target_pins,knowledge,time,work,cancel,prior,max_bank_bytes,None)
}
pub(super) fn infer_branch(graph:&MeaningGraph,queries:&BTreeSet<String>,current:&BTreeSet<String>,target_pins:&BTreeSet<String>,knowledge:Option<&ReasonState>,time:Option<i64>,work:&mut u64,cancel:&AtomicBool,prior:&Value,max_bank_bytes:u64,branch:Option<(&BTreeSet<String>,&BTreeSet<String>,bool)>)->Result<(BTreeMap<String,Value>,Value),String>{
 let mut bank=decode_bank(prior)?;
 let Some(query_node)=queries.iter().next().and_then(|query|graph.expressions.get(query))else{return Ok((BTreeMap::new(),prior.clone()));};
 if target_pins.is_empty()||!target_pins.is_subset(current){return Ok((BTreeMap::new(),prior.clone()));}
 let mut target= BTreeSet::new();for pin in target_pins{let Some(source)=graph.sources.get(pin)else{return Ok((BTreeMap::new(),prior.clone()));};if let Some(sha)=source.sha256.as_ref(){target.insert(Lineage{root:source.root.clone(),sha:sha.clone(),modality:source.modality});}else if source.modality!=Modality::NativeKnowledge||source.receipt_digest.as_ref().is_none_or(|sha|!hex64(sha)){return Ok((BTreeMap::new(),prior.clone()));}}
 if target.is_empty(){return Ok((BTreeMap::new(),prior.clone()));}
 let mut budget=Budget{work,cancel,exhausted:false};let facts=extract(graph,current,knowledge,time,&mut budget)?;
 if budget.exhausted{return Ok((BTreeMap::new(),prior.clone()));}
 let mut demand=demanded_signatures(graph,queries,&facts,&bank,&query_node.scope.project_identity,&mut budget)?;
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
 let rules=if facts.is_empty(){vec![]}else{learn(&facts,&target,&query_node.scope.project_identity,&demand,current,&mut bank,max_bank_bytes,&mut budget)?};
 let retained=encode_bank(&bank)?;
 if budget.exhausted{return Ok((BTreeMap::new(),retained));}
 let mut closure=BTreeMap::<Ground,Derivation>::new();
 for f in facts.iter().filter(|f|f.project==query_node.scope.project_identity&&target.contains(&f.lineage)&&f.pins.is_subset(target_pins)){
  closure.insert(ground(f),Derivation{expressions:BTreeSet::from([f.expression.clone()]),pins:f.pins.clone(),rules:BTreeSet::new(),depth:0,premises:BTreeSet::new()});
 }
 // Isolated symbolic intervention changes only the ephemeral attributed
 // source model. It neither edits original source observations nor grants
 // action/causal authority. Removed atoms are not implicitly false.
 let mut hypothetical_keys=BTreeSet::new();let mut retracted=BTreeSet::new();
 if let Some((assumptions,retract,replace_opposites))=branch{
  for id in retract{let Some((signature,terms,negative))=atom_row(graph,id)else{return Ok((BTreeMap::new(),retained));};let g=Ground{signature,terms,negative};closure.remove(&g);retracted.insert(g);}
  for id in assumptions{let Some((signature,terms,negative))=atom_row(graph,id)else{return Ok((BTreeMap::new(),retained));};let Some(node)=graph.expressions.get(id)else{return Ok((BTreeMap::new(),retained));};if node.scope.project_identity!=query_node.scope.project_identity{return Ok((BTreeMap::new(),retained));}
   let g=Ground{signature,terms,negative};if replace_opposites{let opposite=Ground{negative:!negative,..g.clone()};closure.remove(&opposite);retracted.insert(opposite);}
   hypothetical_keys.insert(g.clone());closure.insert(g,Derivation{expressions:BTreeSet::from([id.clone()]),pins:node.source_pins.clone(),rules:BTreeSet::new(),depth:0,premises:BTreeSet::new()});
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
 let mut results=BTreeMap::new();
 for query in queries{
  if !graph.expressions.get(query).is_some_and(|node|node.scope.project_identity==query_node.scope.project_identity){continue;}
  let Some((signature,terms,negative))=atom_row(graph,query)else{continue;};
 let requested=Ground{signature:signature.clone(),terms:terms.clone(),negative};let opposite=Ground{negative:!negative,..requested.clone()};
 let positive=closure.get(&requested);let contrary=closure.get(&opposite);
 let constraints=declared.iter().filter(|r|r.is_necessary_only()&&r.head_predicates().any(|p|p==requested.signature.predicate)).map(|r|r.receipt()).collect::<Vec<_>>();
 if branch.is_none()&&!positive.is_some_and(|p|p.depth>0)&&!contrary.is_some_and(|p|p.depth>0)&&constraints.is_empty(){continue;}
 let used=positive.into_iter().chain(contrary).flat_map(|w|w.rules.iter().cloned()).collect::<BTreeSet<_>>();
 let render=|w:&Derivation|{let opposing=w.premises.iter().filter_map(|p|{let opposite=Ground{negative:!p.negative,..p.clone()};closure.get(&opposite).map(|other|json!({"actualOpposedPremise":p,"actualContraryPremiseExpressions":other.expressions,"actualContraryPremisePins":other.pins}))}).collect::<Vec<_>>();json!({"actualOriginalCurrentPremiseExpressionIds":w.expressions,"actualOriginalCurrentSourcePinIds":w.pins,"actualAppliedRuleIds":w.rules,"actualDerivationDepth":w.depth,"actualExactConflictingPremiseAlternatives":opposing,"actualModelAssumptionDependencies":w.premises.intersection(&hypothetical_keys).collect::<Vec<_>>()})};
 let applied=rules.iter().filter(|r|used.contains(&r.identity)).map(|r|{
  let independent_roots=construction_qualification_lineages(r).iter().map(|l|l.root.clone()).collect::<BTreeSet<_>>();
  let independent_pins=r.supporting_pins.iter().filter(|p|graph.sources.get(*p).is_some_and(|x|independent_roots.contains(&x.root))).collect::<Vec<_>>();
  let independent_expr=r.fit.iter().chain(&r.qualification).flat_map(|case|std::iter::once(case.expression.clone()).chain(case.premise_expressions.iter().cloned())).collect::<BTreeSet<_>>();
  json!({"identity":r.identity,"actualTypedRule":r.body,"actualIndependentOriginalRoots":independent_roots,"actualIndependentSourcePinIds":independent_pins,"actualOriginalQualificationExpressionIds":independent_expr,
  "actualCumulativeHistoricalProtectedOutcomeCount":r.cumulative_protected.len(),"actualCumulativeHistoricalQualificationSourceRoots":r.supporting_roots,
  "actualCumulativeHistoricalQualificationSourcePinIds":r.supporting_pins,"actualHistoricalReplayNotNewIndependentGain":true,
  "actualCurrentTargetPreviouslyObservedNotFreshQualification":r.cumulative_protected.iter().any(|case|target.iter().any(|l|!independent(&case.lineage,l))),
  "actualFitOutcomeCount":r.fit_count,"actualIndependentQualificationOutcomeCount":r.qualification_count,"actualCrossModalities":r.modality_set,"actualResidualOperatorEvolution":r.residual_evolution})
 }).collect::<Vec<_>>();
 results.insert(query.clone(),json!({"actualRequestedTypedAtom":query,"actualSourceInferenceState":match(positive.is_some(),contrary.is_some()){(true,true)=>"contested",(true,false)=>"conditionally-supported",(false,true)=>"conditionally-contrary",_=>"unknown"},"actualPositiveDerivation":positive.map(render),"actualContraryDerivation":contrary.map(render),"actualAppliedIndependentlyQualifiedRules":applied,"actualAppliedOriginalSourceDeclaredOperators":declared.iter().filter(|r|used.contains(r.identity())).map(|r|r.receipt()).collect::<Vec<_>>(),"actualOriginalNecessarySourceConditions":constraints,"actualHypotheticalSourceBranch":branch.is_some(),"actualExplicitSourceBasePremiseRetractions":retracted,"actualIndependentDerivationMayReestablishRetractedPremise":true,"actualSourceHypothesisNotObservation":branch.is_some(),"exactSourceTermIdentityPreserved":true,"originalSourceToWorldTruthPromotion":false,"externalEffectsAuthorized":false}));
 }
 Ok((results,retained))
}
