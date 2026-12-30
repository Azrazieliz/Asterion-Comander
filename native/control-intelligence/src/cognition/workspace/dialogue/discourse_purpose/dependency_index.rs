//! Exact source-purpose dependency projection. Independent retained
//! questions remain separate scopes. Index actual atoms, original source
//! roots, meaning transformations and rule reachability; never infer a
//! changed answer merely from an overlapping predicate or owner phrase.
use super::*;
type Signature=(String,usize);
fn signature(a:&Atom)->Signature{(a.predicate.clone(),a.arguments.len())}
#[derive(Default)]struct Footprint{atoms:BTreeMap<Signature,Vec<Atom>>,roots:BTreeSet<String>,semantic_names:BTreeSet<String>,extent:u64,complete:bool}
fn footprint(record:&Value,memory:u64)->Footprint{
 let mut out=Footprint{complete:true,..Default::default()};let mut agenda=vec![&record["query"]];let mut keys=BTreeSet::<String>::new();
 // Actual canonical native atoms may occur inside independent typed,
 // quantified, conditional or source-mapping scope descriptors. Traverse
 // the original representation without flattening their logical roles.
 while let Some(value)=agenda.pop(){
  if value.as_object().is_some_and(|o|o.contains_key("predicate")&&o.contains_key("arguments")){if let Ok(atom)=decode::<Atom>(value,"retained exact semantic dependency"){if atom.validate(false).is_ok()&&keys.insert(atom.key()){
   out.extent=out.extent.saturating_add(crate::cognition::workspace::serialized_extent(&atom).unwrap_or(u64::MAX).saturating_mul(8));if out.extent>memory{out.complete=false;break;}out.semantic_names.insert(atom.predicate.clone());out.atoms.entry(signature(&atom)).or_default().push(atom);
  }}}
  match value{Value::Object(o)=>agenda.extend(o.values()),Value::Array(a)=>agenda.extend(a),_=>{}}
 }
 for key in ["meaningRoots","proofRoots"]{out.roots.extend(record[key].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));}
 out.roots.extend(evidence_roots(&record["query"]));for root in &out.roots{out.extent=out.extent.saturating_add(root.len()as u64*4+64);}if out.extent>memory{out.complete=false;}out
}
#[derive(Default)]pub(super) struct Changes{pub direct:Vec<Atom>,pub broad:BTreeSet<Signature>,pub semantic_names:BTreeSet<String>,pub source_roots:BTreeSet<String>}
impl Changes{
 pub fn current(s:&Interaction,prior_roots:&BTreeSet<String>)->Self{
  let mut result=Self{source_roots:prior_roots.clone(),..Default::default()};let mut keys=BTreeSet::new();
  for atom in s.knowledge.bases.iter().filter(|f|f.sources.contains(&s.source)).map(|f|f.atom.clone()).chain(std::iter::once(&s.revision_receipt["priorAtom"]).chain(s.revision_receipt["priorAtoms"].as_array().into_iter().flatten()).chain(s.revision_receipt["atomicCorrectionTargets"].as_array().into_iter().flatten().map(|r|&r["priorAtom"])).filter_map(|v|decode::<Atom>(v,"actual source revision dependency").ok())){if keys.insert(atom.key()){result.direct.push(atom);}}
  let revision=&s.answers["sourceRevisionConversationRecord"];
  for atom in revision["changes"].as_array().into_iter().flatten().flat_map(|r|std::iter::once(&r["priorAtom"]).chain(r["replacementAtoms"].as_array().into_iter().flatten())).chain(std::iter::once(&s.meaning["crossContextCorrection"]["target"]["priorAtom"])).filter_map(|v|decode::<Atom>(v,"actual retained conversation correction dependency").ok()){if keys.insert(atom.key()){result.direct.push(atom);}}
  for rule in &s.knowledge.rules{if rule.sources.contains(&s.source){result.broad.insert(signature(&rule.conclusion));}}
  if s.meaning["act"]=="source-composed-conditional-declaration"{if let Ok(Some(atoms))=composed_scope::retained_scope_dependencies(&s.meaning["actualOriginalScopes"]){result.broad.extend(atoms.iter().map(signature));}}
  if s.meaning["act"]=="role-equivalence-teaching"{let mapping=&s.meaning["mapping"];if let Some(arity)=mapping["arity"].as_u64().and_then(|v|usize::try_from(v).ok()){for field in ["sourcePredicate","targetPredicate"]{if let Some(predicate)=mapping[field].as_str(){result.broad.insert((predicate.into(),arity));result.semantic_names.insert(predicate.into());}}}}
  if s.meaning["act"]=="source-owner-lexical-definition"{let owner=&s.meaning["ownerLexicalMeaning"];if let Some(predicate)=owner["semanticPredicate"].as_str(){result.semantic_names.insert(predicate.into());}let mut stack=vec![owner];while let Some(v)=stack.pop(){if v.as_object().is_some_and(|o|o.contains_key("predicate")&&o.contains_key("arguments")){if let Ok(a)=decode::<Atom>(v,"actual owner semantic definition dependency"){if a.validate(false).is_ok(){result.broad.insert(signature(&a));}}}match v{Value::Object(m)=>stack.extend(m.values()),Value::Array(a)=>stack.extend(a),_=>{}}}}
  result.close(s);result
 }
 /// Reviewed observations already admitted into ordinary native knowledge.
 /// Exact source roots are accepted by the current packet before this call;
 /// conditional hypotheses are not promoted into independent observations.
 pub fn extend_reviewed(&mut self,s:&Interaction,roots:&BTreeSet<String>){
  if roots.is_empty(){return;}
  self.source_roots.extend(roots.iter().cloned());let mut keys=self.direct.iter().map(Atom::key).collect::<BTreeSet<_>>();
  for f in &s.knowledge.bases{if !f.epistemic.conditional()&&f.sources.iter().any(|r|roots.contains(r))&&keys.insert(f.atom.key()){self.direct.push(f.atom.clone());}}
  for rule in &s.knowledge.rules{if !rule.epistemic.conditional()&&rule.sources.iter().any(|r|roots.contains(r)){self.broad.insert(signature(&rule.conclusion));}}
  self.close(s);
 }
 pub fn hypothetical(s:&Interaction,assumptions:&[Atom],retract:&[Atom])->Self{let mut result=Self{direct:assumptions.iter().chain(retract).cloned().collect(),..Default::default()};result.close(s);result}
 fn close(&mut self,s:&Interaction){
  let mut dependency=BTreeMap::<Signature,BTreeSet<Signature>>::new();for r in &s.knowledge.rules{let conclusion=signature(&r.conclusion);for a in &r.premises{dependency.entry(signature(a)).or_default().insert(conclusion.clone());}}
  for (p,q)in composed_scope::declared_rule_dependency_edges(s){dependency.entry(signature(&p)).or_default().insert(signature(&q));}
  let seeds=self.direct.iter().map(signature).chain(self.broad.iter().cloned()).collect::<BTreeSet<_>>();let mut visited=BTreeSet::new();let mut todo=std::collections::VecDeque::from_iter(seeds);
  while let Some(key)=todo.pop_front(){if !visited.insert(key.clone()){continue;}
   for next in dependency.get(&key).into_iter().flatten().cloned().chain(role_equivalence_learning::condition_dependency_targets(s,&key.0,key.1)){if self.broad.insert(next.clone()){todo.push_back(next);}}
   // A change to an actual event occurrence invalidates its relational
   // meaning evidence; strict precedence and overlap share one endpoint
   // constraint graph. This schedules reproof, not a new inference.
   let related:&[&str]=match key.0.as_str(){"event_relation"|"event_argument"|"event_grammatical_tense"|"event_source_statement"=>&["event_before","event_overlap","event_temporal_association","event_reported_cause","event_reported_contrast"],"event_before"|"event_overlap"=>&["event_before","event_overlap"],_=>&[]};
   for predicate in related{let next=(predicate.to_string(),2);if self.broad.insert(next.clone()){todo.push_back(next);}}
  }
 }
 pub fn signatures(&self)->BTreeSet<(String,usize)>{self.direct.iter().map(signature).chain(self.broad.iter().cloned()).collect()}
 pub fn empty(&self)->bool{self.direct.is_empty()&&self.broad.is_empty()&&self.semantic_names.is_empty()&&self.source_roots.is_empty()}
}
fn unifies_either(a:&Atom,b:&Atom)->bool{let mut b=b.clone();b.negative=a.negative;semantic::unify_atom(a,&b,&mut Bindings::new()).unwrap_or(true)}
fn matches(change:&Changes,f:&Footprint)->bool{
 if !f.complete{return true;}
 !f.roots.is_disjoint(&change.source_roots)||!f.semantic_names.is_disjoint(&change.semantic_names)||f.atoms.keys().any(|key|change.broad.contains(key))||change.direct.iter().any(|a|f.atoms.get(&signature(a)).is_some_and(|rows|rows.iter().any(|b|unifies_either(b,a))))
}
pub(super) fn select(records:&[Value],changes:&Changes,memory:u64)->(BTreeSet<usize>,Value){
 let mut by_signature=BTreeMap::<Signature,BTreeSet<usize>>::new();let mut by_root=BTreeMap::<String,BTreeSet<usize>>::new();let mut by_name=BTreeMap::<String,BTreeSet<usize>>::new();let mut footprints=Vec::new();let mut extent=0u64;let mut complete=true;
 for(i,r)in records.iter().enumerate(){let f=footprint(r,memory.saturating_sub(extent));extent=extent.saturating_add(f.extent);if !f.complete||extent>memory{complete=false;break;}for key in f.atoms.keys(){by_signature.entry(key.clone()).or_default().insert(i);}for root in &f.roots{by_root.entry(root.clone()).or_default().insert(i);}for name in &f.semantic_names{by_name.entry(name.clone()).or_default().insert(i);}footprints.push(f);}
 if !complete{
  // Bounded transient indexing must not define a permanent historical
  // ceiling. Stream remaining exact scopes, conservatively retaining a
  // candidate whose structural footprint cannot fit its working share.
  drop(by_signature);drop(by_root);drop(by_name);drop(footprints);let mut result=BTreeSet::new();for(i,row)in records.iter().enumerate(){let f=footprint(row,memory);if matches(changes,&f){result.insert(i);}}
  return(result,json!({"actualCompleteSemanticDependencySelection":true,"actualTransientIndexMemoryFallback":true,"actualStreamedOriginalInquiryCount":records.len(),"actualUnknownDependencyConservativelyRetained":true,"actualNoPermanentHistoryCeiling":true}));
 }
 let mut possible=BTreeSet::<usize>::new();for key in changes.direct.iter().map(signature).chain(changes.broad.iter().cloned()){possible.extend(by_signature.get(&key).into_iter().flatten().copied());}for root in &changes.source_roots{possible.extend(by_root.get(root).into_iter().flatten().copied());}for name in &changes.semantic_names{possible.extend(by_name.get(name).into_iter().flatten().copied());}
 let candidates=possible.len();let selected=possible.into_iter().filter(|i|matches(changes,&footprints[*i])).collect::<BTreeSet<_>>();
 let receipt=json!({"actualCompleteSemanticDependencySelection":true,"actualIndexedOriginalInquiryCount":records.len(),"actualSourceDependencyCandidateCount":candidates,"actualDirectUnrelatedGroundingEliminated":candidates.saturating_sub(selected.len()),"actualSelectedOriginalInquiryCount":selected.len(),"actualSignedQueryPolarityPreserved":true,"actualBothPolarityChangesConsidered":true,"actualNoBlanketReplay":true,"actualNoPermanentHistoryCeiling":true});(selected,receipt)
}
