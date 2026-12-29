//! Execute explicit original-source guarded declarations in the same typed
//! local closure as independently acquired general rules. The declarations
//! are evidence of what that original source specifies, not verified
//! world rules, causal models or permission to act.
use super::*;
#[derive(Clone,Debug,Serialize)]
enum Position{Exact{term:String,kind:String},Bound{variable:String}}
#[derive(Clone,Debug,Serialize)]
struct Template{predicate:String,positions:Vec<Position>,negative:bool,atom_expression:String}
#[derive(Clone,Debug,Serialize)]
pub(super) struct Declared{
 identity:String,expression:String,root:String,project:Option<String>,pins:BTreeSet<String>,
 guard:Vec<Vec<Template>>,consequences:Vec<Template>,necessary_only:bool,operator:String,
}
fn template(graph:&MeaningGraph,id:&str,invert:bool)->Option<Template>{
 let row=graph.expressions.get(id)?;let Expression::Atom{atom,predicate_term,argument_terms}=&row.expression else{return None;};
 let TermKind::Concept{namespace,identity}=&graph.terms.get(predicate_term)?.term else{return None;};if identity!=&atom.predicate||atom.validate(false).is_err(){return None;}
 let positions=argument_terms.iter().map(|id|match &graph.terms.get(id)?.term{TermKind::Variable{..}=>Some(Position::Bound{variable:id.clone()}),TermKind::Proposition{..}=>None,_=>Some(Position::Exact{term:id.clone(),kind:term_kind(graph,id)?})}).collect::<Option<Vec<_>>>()?;
 Some(Template{predicate:format!("{namespace}:{identity}"),positions,negative:atom.negative^invert,atom_expression:id.into()})
}
/// Compile the exact original guard to alternatives of conjunctions. Not
/// over a compound is structurally composed (De Morgan), not negation by
/// absence. Unknown expressions and modality are not executable guards.
fn guard(graph:&MeaningGraph,id:&str,invert:bool,active:&mut BTreeSet<String>,budget:&mut Budget<'_>)->Result<Option<Vec<Vec<Template>>>,String>{
 if !budget.charge(1)?||!active.insert(id.into()){return Ok(None);}
 let result=(||->Result<Option<Vec<Vec<Template>>>,String>{
  let Some(row)=graph.expressions.get(id)else{return Ok(None);};
  match &row.expression{
   Expression::Atom{..}=>Ok(template(graph,id,invert).map(|p|vec![vec![p]])),
   Expression::Not{child}=>guard(graph,child,!invert,active,budget),
   Expression::All{children}|Expression::Any{children}=>{
    let all=matches!(row.expression,Expression::All{..})^invert;if children.is_empty(){return Ok(None);}
    let mut out=if all{vec![vec![]]}else{Vec::new()};
    for child in children{let Some(branches)=guard(graph,child,invert,active,budget)?else{return Ok(None);};
     if all{let mut next=Vec::new();for prefix in &out{for branch in &branches{if !budget.charge(1)?{return Ok(None);}let mut combined=prefix.clone();combined.extend(branch.iter().cloned());next.push(combined);}}out=next;}
     else{out.extend(branches);}
    }Ok(Some(out))
   },_=>Ok(None),
  }
 })();active.remove(id);result
}
fn consequences(graph:&MeaningGraph,id:&str,budget:&mut Budget<'_>)->Result<Option<Vec<Template>>,String>{
 let mut out=Vec::new();let mut pending=vec![(id.to_owned(),false)];let mut visited=BTreeSet::new();
 while let Some((id,invert))=pending.pop(){if !budget.charge(1)?||!visited.insert((id.clone(),invert)){return Ok(None);}let Some(row)=graph.expressions.get(&id)else{return Ok(None);};
  match &row.expression{
   Expression::Atom{..}=>{let Some(t)=template(graph,&id,invert)else{return Ok(None);};out.push(t);},
   Expression::Not{child}=>pending.push((child.clone(),!invert)),
   Expression::All{children}if !invert=>pending.extend(children.iter().map(|id|(id.clone(),false))),
   Expression::Any{children}if invert=>pending.extend(children.iter().map(|id|(id.clone(),true))),
   _=>return Ok(None),
  }
 }Ok((!out.is_empty()).then_some(out))
}
fn declarations(graph:&MeaningGraph,root:&str,budget:&mut Budget<'_>)->Result<Vec<String>,String>{
 let mut todo=vec![root.to_owned()];let mut seen=BTreeSet::new();let mut out=vec![];
 while let Some(id)=todo.pop(){if !budget.charge(1)?||!seen.insert(id.clone()){continue;}let Some(n)=graph.expressions.get(&id)else{continue;};
  match &n.expression{
   Expression::Conditional{..}=>out.push(id),
   Expression::Attributed{content,..}|Expression::Speech{force:SpeechForce::Assert|SpeechForce::Report|SpeechForce::Correct,content,..}=>todo.push(content.clone()),
   Expression::All{children}=>todo.extend(children.iter().cloned()),
   _=>{},
  }
 }Ok(out)
}
pub(super) fn acquire(graph:&MeaningGraph,current:&BTreeSet<String>,knowledge:Option<&ReasonState>,time:Option<i64>,budget:&mut Budget<'_>)->Result<Vec<Declared>,String>{
 let mut roots=BTreeMap::new();for a in &graph.alternatives{
  if !budget.charge(1)?{return Ok(vec![]);}if a.admission!=Admission::IndependentlyAdmitted||!current.contains(&a.original_source_pin){continue;}
  let Some(pin)=graph.sources.get(&a.original_source_pin)else{continue;};if matches!(pin.modality,Modality::OwnerUtterance|Modality::Unknown|Modality::LearnedSource){continue;}
  let Some(n)=graph.expressions.get(&a.expression)else{continue;};if n.scope.mode!=ScopeMode::SourceAttributed||n.scope.original_source.as_deref()!=Some(pin.root.as_str()){continue;}
  let rows=declarations(graph,&a.expression,budget)?;if !rows.is_empty(){roots.insert(a.expression.clone(),rows);}
 }
 let requested=roots.keys().cloned().collect::<BTreeSet<_>>();let proofs=source_composition_proof::evaluate_many(graph,&requested,current,knowledge,time);
 let mut out=Vec::new();let mut seen=BTreeSet::new();
 for(root,rows)in roots{let Some(proof)=proofs.get(&root)else{continue;};if proof["actualSourceCompositionClosureComplete"]!=true||proof["actualQualifiedSourceExpressionSupport"]["status"]!="supported"{continue;}
  let witness=&proof["actualQualifiedSourceExpressionSupport"]["positive"];if !matches!(witness["actualGrade"].as_str(),Some("source-attributed"|"exact-source-measurement"|"current-native-proof-reference")){continue;}
  let pins=witness["actualCurrentSourcePinIds"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect::<BTreeSet<_>>();if pins.is_empty()||!pins.is_subset(current){continue;}
  let Some(origin)=graph.expressions[&root].scope.original_source.as_ref()else{continue;};if !pins.iter().all(|id|graph.sources.get(id).is_some_and(|p|p.root==*origin)){continue;}
  for id in rows{if !budget.charge(1)?{return Ok(vec![]);}let row=&graph.expressions[&id];let Expression::Conditional{guard:premises,consequence,source_operator:Some(operator),necessary_only}=&row.expression else{continue;};
   if row.scope.original_source.as_ref()!=Some(origin)||row.scope.project_identity!=graph.expressions[&root].scope.project_identity||operator.contains("unresolved"){continue;}
   let Some(guard)=guard(graph,premises,false,&mut BTreeSet::new(),budget)?else{continue;};
   let Some(head)=consequences(graph,consequence,budget)?else{continue;};
   // A variable in the result must be bound in every admissible guard
   // branch. No invented witness may turn a universal into an existential.
   let all_bound=head.iter().all(|h|h.positions.iter().all(|p|match p{Position::Exact{..}=>true,Position::Bound{variable}=>guard.iter().all(|branch|branch.iter().any(|t|t.positions.iter().any(|slot|matches!(slot,Position::Bound{variable:v}if v==variable))))}));
   if !all_bound{continue;}
   let identity=key("control.meaning.explicit-source-declaration",&json!([root,id,origin,guard,head,necessary_only,operator]))?;
   if seen.insert(identity.clone()){out.push(Declared{identity,expression:root.clone(),root:origin.clone(),project:row.scope.project_identity.clone(),pins:pins.clone(),guard,consequences:head,necessary_only:*necessary_only,operator:operator.clone()});}
  }
 }Ok(out)
}
impl Declared{
 pub(super) fn current_for(&self,roots:&BTreeSet<String>,target:&BTreeSet<String>,project:&Option<String>)->bool{roots.contains(&self.root)&&self.pins.is_subset(target)&&&self.project==project}
 pub(super) fn identity(&self)->&str{&self.identity}
 pub(super) fn head_predicates(&self)->impl Iterator<Item=&str>{self.consequences.iter().map(|t|t.predicate.as_str())}
 pub(super) fn body_predicates(&self)->impl Iterator<Item=&str>{self.guard.iter().flatten().map(|t|t.predicate.as_str())}
 pub(super) fn is_necessary_only(&self)->bool{self.necessary_only}
 pub(super) fn receipt(&self)->Value{json!({"actualOriginalSourceDeclarationIdentity":self.identity,"actualOriginalSourceDeclarationExpression":self.expression,"actualOriginalSourceRoot":self.root,"actualOriginalSourcePinIds":self.pins,"actualSourceOperator":self.operator,"actualExactGuardAlternatives":self.guard,"actualExactConsequenceAtoms":self.consequences,"actualNecessaryOnlyNotExecutableConverse":self.necessary_only,"worldTruthEstablished":false})}
}
type Environment=BTreeMap<String,(String,String)>;
fn compatible(t:&Template,g:&Ground,old:&Environment)->Option<Environment>{
 if t.predicate!=g.signature.predicate||t.negative!=g.negative||t.positions.len()!=g.terms.len()||g.signature.roles.len()!=g.terms.len(){return None;}
 let mut next=old.clone();for (pos,(term,kind)) in t.positions.iter().zip(g.terms.iter().zip(&g.signature.roles)){
  match pos{Position::Exact{term:id,kind:k}if id==term&&k==kind=>{},Position::Exact{..}=>return None,
   Position::Bound{variable}=>{if let Some(old)=next.get(variable){if old!=&(term.clone(),kind.clone()){return None;}}else{next.insert(variable.clone(),(term.clone(),kind.clone()));}}
  }
 }Some(next)
}
fn instantiate(t:&Template,env:&Environment)->Option<Ground>{
 let args=t.positions.iter().map(|p|match p{Position::Exact{term,kind}=>Some((term.clone(),kind.clone())),Position::Bound{variable}=>env.get(variable).cloned()}).collect::<Option<Vec<_>>>()?;
 let (terms,roles)=args.into_iter().unzip();
 Some(Ground{signature:Signature{predicate:t.predicate.clone(),roles},terms,negative:t.negative})
}
pub(super) fn apply(rule:&Declared,closure:&BTreeMap<Ground,Derivation>,budget:&mut Budget<'_>)->Result<Vec<(Ground,Derivation)>,String>{
 if rule.necessary_only{return Ok(vec![]);}
 let mut index=BTreeMap::<(&str,bool,usize),Vec<(&Ground,&Derivation)>>::new();
 for (g,w)in closure{if !budget.charge(1)?{return Ok(vec![]);}index.entry((&g.signature.predicate,g.negative,g.terms.len())).or_default().push((g,w));}
 let mut output=BTreeMap::<Ground,Derivation>::new();
 for branch in &rule.guard{
  let mut order=branch.iter().collect::<Vec<_>>();order.sort_by_key(|t|index.get(&(t.predicate.as_str(),t.negative,t.positions.len())).map_or(0,Vec::len));
  let mut todo=vec![(0,Environment::new(),Derivation{expressions:BTreeSet::from([rule.expression.clone()]),pins:rule.pins.clone(),rules:BTreeSet::from([rule.identity.clone()]),depth:0,premises:BTreeSet::new(),counted:BTreeMap::new()})];
  while let Some((at,env,witness))=todo.pop(){if !budget.charge(1)?{return Ok(vec![]);}
   if at==order.len(){for head in &rule.consequences{if let Some(g)=instantiate(head,&env){let mut w=witness.clone();w.depth+=1;if output.get(&g).is_none_or(|old|choose_witness(old,&w)){output.insert(g,w);}}}continue;}
   let t=order[at];for (g,w)in index.get(&(t.predicate.as_str(),t.negative,t.positions.len())).into_iter().flatten(){if !budget.charge(1)?{return Ok(vec![]);}let Some(next)=compatible(t,g,&env)else{continue;};
    // Keep positive and opposing paths separately. A conflicting guard
    // remains conditional and its opposing evidence is retained in the
    // same closure, rather than becoming an unqualified world statement.
    let mut proof=witness.clone();proof.expressions.extend(w.expressions.iter().cloned());proof.pins.extend(w.pins.iter().cloned());proof.rules.extend(w.rules.iter().cloned());proof.premises.insert((**g).clone());proof.premises.extend(w.premises.iter().cloned());proof.counted.extend(w.counted.iter().map(|(k,v)|(k.clone(),v.clone())));proof.depth=proof.depth.max(w.depth);
    todo.push((at+1,next,proof));
   }
  }
 }Ok(output.into_iter().collect())
}
/// Schema/role inventory only: these are source-declared atoms usable as
/// query signatures and term identities, never asserted fact rows.
pub(super) fn inventory(graph:&MeaningGraph,current:&BTreeSet<String>,knowledge:&ReasonState,time:Option<i64>,work:&mut u64,cancel:&AtomicBool)->Result<Vec<Value>,String>{
 let mut budget=Budget{work,cancel,exhausted:false};let rules=acquire(graph,current,Some(knowledge),time,&mut budget)?;let mut output=Vec::new();let mut seen=BTreeSet::new();
 for rule in rules{if budget.exhausted{break;}
  for atom in rule.guard.iter().flatten().chain(&rule.consequences){if !budget.charge(1)?{return Ok(vec![]);}if !seen.insert((rule.identity.clone(),atom.atom_expression.clone())){continue;}
   let node=&graph.expressions[&atom.atom_expression];let Expression::Atom{atom:native,predicate_term,argument_terms}=&node.expression else{continue;};let Some(pred)=graph.terms.get(predicate_term)else{continue;};
   let kinds=atom.positions.iter().map(|p|match p{Position::Exact{kind,..}=>kind.clone(),Position::Bound{..}=>"*".into()}).collect::<Vec<_>>();
   output.push(json!({"actualOriginalSourceRoot":rule.root,"actualSourceExpression":rule.expression,"actualOriginalAtomExpression":atom.atom_expression,"actualExactNativeAtom":native,"actualPredicateTerm":pred.term,"actualExactArgumentTermIds":argument_terms,"actualExactRoleTypes":kinds,"actualCurrentSourcePinIds":rule.pins,"actualSourceScope":node.scope,"actualSourcePolarity":atom.negative,"actualSourceRoleOnly":true,"actualOriginalSourceDeclaredOperator":rule.receipt()}));
  }
 }Ok(output)
}
