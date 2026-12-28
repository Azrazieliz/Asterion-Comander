//! Ordinary source answers use an independently qualified signed witness
//! inventory, not the stricter training corpus.  A direct question about
//! one original source requires one exact source proof, not several
//! independent examples.  Conditional projections remain conditional.
use super::*;
use semantic::meaning_graph::{Admission,Modality,SpeechForce};
fn kind(graph:&MeaningGraph,id:&str)->Option<String>{
 Some(match &graph.terms.get(id)?.term{
  TermKind::Entity{..}=>"entity".into(),TermKind::Concept{namespace,..}=>format!("concept:{namespace}"),TermKind::Event{..}=>"event".into(),
  TermKind::Literal{value}=>format!("literal:{}",if value.is_number(){"number"}else if value.is_string(){"string"}else if value.is_boolean(){"boolean"}else if value.is_null(){"null"}else if value.is_array(){"array"}else{"object"}),
  TermKind::Structure{value,..}=>if value.is_array(){"structure:sequence".into()}else{"structure:record".into()},
  _=>return None,
 })
}
fn stated_atoms(graph:&MeaningGraph,root:&str,work:&mut u64)->Vec<(String,bool)>{
 let mut todo=vec![(root.to_owned(),false)];let mut visited=BTreeSet::new();let mut out=vec![];
 while let Some((id,invert))=todo.pop(){if *work==0{return vec![];}*work-=1;if !visited.insert((id.clone(),invert)){continue;}let Some(node)=graph.expressions.get(&id)else{continue;};
  match &node.expression{
   Expression::Atom{..}=>out.push((id,invert)),
   Expression::Attributed{content,..}|Expression::SourceObservation{content:Some(content),..}|Expression::Speech{force:SpeechForce::Assert|SpeechForce::Report|SpeechForce::Correct,content,..} if !invert=>todo.push((content.clone(),false)),
   Expression::All{children} if !invert=>todo.extend(children.iter().map(|id|(id.clone(),false))),
   Expression::Not{child} if graph.expressions.get(child).is_some_and(|node|matches!(node.expression,Expression::Atom{..}|Expression::Not{..}))=>todo.push((child.clone(),!invert)),
   _=>{},
  }
 }out
}
fn exact_witness(proof:&Value)->bool{
 proof["actualSourceCompositionClosureComplete"]==true&&proof["actualSupersedingCorrectionExpressionIds"].as_array().is_some_and(Vec::is_empty)
}
pub(super) fn inventory(graph:&MeaningGraph,available:&BTreeSet<String>,s:&Interaction,work:&mut u64,c:&AtomicBool)->Result<Vec<Value>,String>{
 let mut roots=BTreeMap::<String,Vec<(String,bool)>>::new();
 // Independent source root admission is authoritative for a statement.
 // Do not iterate bare nested atoms which can be consequences of an
 // unfulfilled condition, questions or alternatives of a disjunction.
 for a in &graph.alternatives{
  stop(c)?;if *work==0{return Ok(vec![]);}*work-=1;
  if !available.contains(&a.original_source_pin)||!matches!(a.admission,Admission::IndependentlyAdmitted|Admission::CompetingCompleteReading){continue;}
  let Some(pin)=graph.sources.get(&a.original_source_pin)else{continue;};if matches!(pin.modality,Modality::OwnerUtterance|Modality::Unknown|Modality::LearnedSource){continue;}
  let Some(node)=graph.expressions.get(&a.expression)else{continue;};
  if node.scope.project_identity!=super::super::meaning_context::project_identity(s)||matches!(node.scope.mode,ScopeMode::Hypothetical|ScopeMode::Desired|ScopeMode::Unresolved){continue;}
  let atoms=stated_atoms(graph,&a.expression,work);if !atoms.is_empty(){roots.insert(a.expression.clone(),atoms);}
 }
 let requested=roots.keys().cloned().collect::<BTreeSet<_>>();
 let proofs=graph.source_qualified_proofs_with_live_knowledge(&requested,available,&s.knowledge,s.time);
 let mut rows=Vec::new();let mut seen=BTreeSet::new();
 for(root,atoms)in roots{stop(c)?;if *work==0{return Ok(vec![]);}*work-=1;let Some(proof)=proofs.get(&root).filter(|p|exact_witness(p))else{continue;};
  let source_node=&graph.expressions[&root];let Some(original_root)=source_node.scope.original_source.as_deref()else{continue;};
  let support=&proof["actualQualifiedSourceExpressionSupport"];
  // A contrary witness of the entire conjunction cannot refute any
  // one component. A negative explicit atom, however, remains signed.
  for(atom_id,inverted)in &atoms{let Some(node)=graph.expressions.get(atom_id)else{continue;};let Expression::Atom{atom,predicate_term,argument_terms}=&node.expression else{continue;};if atom.validate(true).is_err(){continue;}
   let Some(predicate)=graph.terms.get(predicate_term)else{continue;};let Some(kinds)=argument_terms.iter().map(|id|kind(graph,id)).collect::<Option<Vec<_>>>()else{continue;};
   for (channel,opposite) in [("positive",false),("negative",true)]{
    if opposite&&atoms.len()!=1{continue;}let witness=&support[channel];let Some(grade)=witness["actualGrade"].as_str()else{continue;};
    let Ok(pins)=decode::<BTreeSet<String>>(&witness["actualCurrentSourcePinIds"],"current ordinary proof pins")else{continue;};
    if pins.is_empty()||!pins.is_subset(available)||!pins.iter().any(|id|graph.sources.get(id).is_some_and(|p|p.root==original_root&&p.sha256.is_some())){continue;}
    let signed=atom.negative^*inverted^opposite;
    if !seen.insert((root.clone(),atom_id.clone(),signed)){continue;}
    rows.push(json!({"actualOriginalSourceRoot":original_root,"actualSourceExpression":root,"actualOriginalAtomExpression":atom_id,"actualExactNativeAtom":atom,"actualPredicateTerm":predicate.term,"actualExactArgumentTermIds":argument_terms,"actualExactRoleTypes":kinds,"actualCurrentSourcePinIds":pins,"actualSourceScope":node.scope,"actualSourcePolarity":signed,"actualOrdinarySourceProofGrade":grade,"actualOrdinarySourceProofWitness":witness,"actualOrdinarySourceProof":proof}));
   }
  }
 }
 Ok(rows)
}
/// Aliases are exact source-local role candidates, not global synonyms or
/// assertions of physical identity.  Their original admission and all
/// current pins accompany each binding and superseded candidates are not
/// revived when an ordinary question mentions the same textual label.
pub(super) fn aliases(graph:&MeaningGraph,available:&BTreeSet<String>,s:&Interaction,work:&mut u64,c:&AtomicBool)->Result<BTreeMap<String,Vec<(Value,Value)>>,String>{
 let mut roots=BTreeSet::new();let mut latest=BTreeMap::<String,u64>::new();
 for a in &graph.alternatives{stop(c)?;if *work==0{return Ok(BTreeMap::new());}*work-=1;if !available.contains(&a.original_source_pin){continue;}let Some(n)=graph.expressions.get(&a.expression)else{continue;};
  if matches!(&n.expression,Expression::SourceRole{predicate,..}if predicate=="source-original-exact-occurrence-label"||predicate=="source-native-all-worlds-occurrence-label"||predicate=="source-qualified-occurrence-label"||predicate=="source-owner-negated-occurrence-label")&&n.scope.project_identity==super::super::meaning_context::project_identity(s){roots.insert(a.expression.clone());let at=latest.entry(a.expression.clone()).or_default();*at=(*at).max(a.turn_position);}
 }
 let proofs=graph.source_qualified_proofs_with_live_knowledge(&roots,available,&s.knowledge,s.time);let mut out=BTreeMap::<String,Vec<(Value,Value)>>::new();let mut corrections=BTreeMap::<(String,String),(u64,bool,Value,Value)>::new();
 for root in roots{let Some(proof)=proofs.get(&root).filter(|r|exact_witness(r)&&r["actualExactSourceReadingWitness"].is_object()&&r["actualQualifiedSourceExpressionSupport"]["status"]!="contrary"&&r["actualQualifiedSourceExpressionSupport"]["status"]!="both")else{continue;};
  let Expression::SourceRole{predicate,roles,..}=&graph.expressions[&root].expression else{continue;};
  let Some(id)=roles.iter().find(|r|r.role=="source-occurrence").map(|r|r.term.clone())else{continue;};
  let Some(label_id)=roles.iter().find(|r|matches!(r.role.as_str(),"candidate-source-class"|"exact-original-source-label")).map(|r|&r.term)else{continue;};
  let Some(label)=source_value(graph,label_id).filter(Value::is_string)else{continue;};let row=json!({"actualSourceRoleLabel":label,"actualExactSourceOccurrenceTermId":id,"actualOriginalSourceRoleExpression":root,"actualSourceRoleBindingWitness":proof,"sourceRoleQualification":"exact-current-source-role-reading","worldIdentityEstablished":false});
  if matches!(predicate.as_str(),"source-qualified-occurrence-label"|"source-owner-negated-occurrence-label"){
   let key=(id,label.as_str().unwrap_or("").split_whitespace().map(str::to_lowercase).collect::<Vec<_>>().join(" "));let position=latest[&root];let negative=predicate=="source-owner-negated-occurrence-label";
   if corrections.get(&key).is_none_or(|(old,old_negative,_,_)|position>*old||position==*old&&negative&&!*old_negative){corrections.insert(key,(position,negative,label,row));}
  }else{out.entry(id).or_default().push((label,row));}
 }
 // Owner explicitly negating this role supersedes the older exact name
 // candidate, not the underlying region or unrelated semantic labels.
 for((id,normalized),(_,negative,label,row))in corrections{let entry=out.entry(id).or_default();entry.retain(|(old,_)|old.as_str().unwrap_or("").split_whitespace().map(str::to_lowercase).collect::<Vec<_>>().join(" ")!=normalized);if !negative{entry.push((label,row));}}
 Ok(out)
}
