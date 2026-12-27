//! Actual original query scope decomposition for complete native closure.
//! Individual proof bindings, complete conjunction tuples, conflicting
//! tuples, unresolved scopes and alternative/count projection semantics
//! are deliberately not interchangeable.
use super::*;

pub(super) struct ScopePlan{pub groups:Vec<AnswerGroup>,pub outcome:Value}
struct ProofIndex<'a>{s:&'a Interaction,slots:std::cell::RefCell<BTreeMap<(String,String),usize>>,explanation:bool,time:Option<i64>}
impl<'a> ProofIndex<'a>{
 fn new(s:&'a Interaction,explanation:bool,time:Option<i64>)->Self{Self{s,slots:std::cell::RefCell::new(BTreeMap::new()),explanation,time}}
 fn slot(&self,atom:&Atom,id:&str)->Option<usize>{
  let key=(atom.key(),id.to_owned());if let Some(i)=self.slots.borrow().get(&key).copied(){return Some(i);}
  let mut at=0usize;while let Some(i)=self.s.knowledge.next_query_candidate(atom,at){let Some(next)=i.checked_add(1)else{break;};at=next;if self.s.knowledge.beliefs.get(i).and_then(Option::as_ref).is_some_and(|b|b.id==id&&b.atom==*atom){self.slots.borrow_mut().insert(key,i);return Some(i);}}None
 }
 fn exact(&self,w:&Value,atom:&Atom)->Option<usize>{let id=w["belief"].as_str()?;let slot=self.slot(atom,id)?;let b=self.s.knowledge.beliefs[slot].as_ref()?;if b.atom!=*atom||b.epistemic.conditional()||!b.valid.contains(self.time)||w["atom"]!=json!(atom)||w["sources"]!=json!(b.sources){return None;}Some(slot)}
 fn claim(&self,root:&str,atom:&Atom,witnesses:&[Value])->Option<RootClaim>{
  let mut slots=witnesses.iter().filter_map(|w|self.exact(w,atom)).collect::<BTreeSet<_>>().into_iter().collect::<Vec<_>>();if slots.is_empty(){return None;}
  slots.sort_by_key(|i|{let b=self.s.knowledge.beliefs[*i].as_ref().unwrap();(if self.explanation{b.rule.is_none()}else{b.rule.is_some()},b.rules_used.len(),b.bases.len(),b.sources.len(),*i)});
  Some(RootClaim{atom:atom.clone(),expression:root.into(),selected:slots[0],alternative_proof_ids:slots.into_iter().map(|i|self.s.knowledge.beliefs[i].as_ref().unwrap().id.clone()).collect()})
 }
 fn live_opposite(&self,atom:&Atom)->bool{self.s.knowledge.live_relation_beliefs(&atom.predicate,atom.arguments.len(),self.time).any(|b|b.atom==atom.opposite()&&!b.epistemic.conditional())}
}
fn group(root:&str,bindings:Bindings,claims:Vec<RootClaim>,scope:Value,unresolved:Vec<Atom>)->Result<AnswerGroup,String>{
 let identity=digest("control.original-query-communicative-scope",&json!([root,bindings,scope,unresolved,claims.iter().map(|c|&c.atom).collect::<Vec<_>>()]))?;
 Ok(AnswerGroup{identity,bindings,claims,scope,unresolved})
}
fn full_bindings(index:&ProofIndex<'_>,root:&str,queries:&[Atom],solutions:&[Value],keep:bool,c:&AtomicBool)->Result<Option<(Vec<AnswerGroup>,usize)>,String>{
 let wanted=queries.iter().flat_map(|q|q.arguments.iter().flat_map(semantic::variables)).collect::<BTreeSet<_>>();
 let mut by_binding=BTreeMap::<String,(Bindings,Vec<Value>)>::new();
 for row in solutions{if c.load(Ordering::Acquire){return Err("E_CANCELLED: native query scope binding admission".into());}let bindings=decode::<Bindings>(&row["bindings"],"native original complete binding")?;if bindings.len()!=wanted.len()||wanted.iter().any(|key|bindings.get(key).is_none_or(|v|!semantic::variables(v).is_empty())){return Ok(None);}
  let Some(w)=row["evidence"].as_array()else{return Ok(None);};let grounded=queries.iter().map(|a|semantic::substitute_atom(a,&bindings)).collect::<Result<Vec<_>,_>>()?;
  if grounded.iter().any(|atom|atom.validate(true).is_err()||index.live_opposite(atom)||!w.iter().any(|x|index.exact(x,atom).is_some())){return Ok(None);}
  if w.iter().any(|x|!grounded.iter().any(|atom|index.exact(x,atom).is_some())){return Ok(None);}
  let key=json!(bindings).to_string();let (b,proofs)=by_binding.entry(key).or_insert((bindings,vec![]));let _=b;if keep{for witness in w{if !proofs.contains(witness){proofs.push(witness.clone());}}}
 }
 let count=by_binding.len();let mut groups=vec![];
 if keep{for (_, (binding,witnesses)) in by_binding{let mut claims=vec![];for q in queries{let atom=semantic::substitute_atom(q,&binding)?;let Some(claim)=index.claim(root,&atom,&witnesses)else{return Ok(None);};claims.push(claim);}
  groups.push(group(root,binding,claims,json!({"kind":"complete-joint-binding","actualAllOriginalQueryScopesJoined":true,"originalQueryIndices":(0..queries.len()).collect::<Vec<_>>(),"actualOriginalMeaningGraphQuery":root}),vec![])?);
 }}
 Ok(Some((groups,count)))
}
#[derive(Default)]struct BindingScope{bindings:Bindings,positive:Vec<Value>,negative:Vec<Value>,conditional:Vec<Value>}
fn independent_groups(index:&ProofIndex<'_>,root:&str,queries:&[Atom],summary:&[Value],alternatives:bool,c:&AtomicBool)->Result<Option<Vec<AnswerGroup>>,String>{
 if summary.len()!=queries.len(){return Ok(None);}let mut groups=vec![];
 for (ordinal,(q,row)) in queries.iter().zip(summary).enumerate(){
  if c.load(Ordering::Acquire){return Err("E_CANCELLED: native independently scoped query admission".into());}
  if row["query"]!=json!(q)||alternatives&&q.validate(true).is_err(){return Ok(None);}
  let mut by_binding=BTreeMap::<String,BindingScope>::new();
  for (side,pattern) in [("positive",q.clone()),("negative",q.opposite())]{
   let Some(witnesses)=row[side].as_array()else{return Ok(None);};
   for witness in witnesses{
    let atom=decode::<Atom>(&witness["atom"],"actual original query-side proposition")?;if atom.validate(true).is_err()||index.exact(witness,&atom).is_none(){return Ok(None);}
    let mut bindings=Bindings::new();if !semantic::unify_atom(&pattern,&atom,&mut bindings)?{return Ok(None);}
    if semantic::substitute_atom(&pattern,&bindings)?!=atom{return Ok(None);}
    let key=json!(bindings).to_string();let scope=by_binding.entry(key).or_insert_with(||BindingScope{bindings,..Default::default()});let side_rows=if side=="positive"{&mut scope.positive}else{&mut scope.negative};if !side_rows.contains(witness){side_rows.push(witness.clone());}
   }
  }
  for witness in row["conditional"].as_array().into_iter().flatten(){let atom=decode::<Atom>(&witness["atom"],"actual conditional original query proposition")?;let Some(slot)=witness["belief"].as_str().and_then(|id|index.slot(&atom,id))else{return Ok(None);};let Some(belief)=index.s.knowledge.beliefs[slot].as_ref()else{return Ok(None);};if belief.atom!=atom||!belief.epistemic.conditional()||!belief.valid.contains(index.time)||witness["sources"]!=json!(belief.sources){return Ok(None);}
   let pattern=if witness["supportsRequestedPolarity"]==true{q.clone()}else{q.opposite()};let mut bindings=Bindings::new();if !semantic::unify_atom(&pattern,&atom,&mut bindings)?||semantic::substitute_atom(&pattern,&bindings)?!=atom{return Ok(None);}let key=json!(bindings).to_string();let scope=by_binding.entry(key).or_insert_with(||BindingScope{bindings,..Default::default()});if !scope.conditional.contains(witness){scope.conditional.push(witness.clone());}
  }
  if by_binding.is_empty(){let state="unknown";groups.push(group(root,Bindings::new(),vec![],json!({"kind":if alternatives{"original-alternative"}else{"independent-query-scope"},"status":state,"originalQueryIndex":ordinal,"actualOriginalQueryAtom":q,"actualOriginalMeaningGraphQuery":root,"jointBindingNotEstablished":true,"conditionalEvidenceNotPromoted":true,"absenceIsFalse":false}),vec![q.clone()])?);continue;}
  for (_,scope)in by_binding{
   let actual=semantic::substitute_atom(q,&scope.bindings)?;if actual.validate(true).is_err(){return Ok(None);}
   let mut claims=vec![];let positive=!scope.positive.is_empty();let negative=!scope.negative.is_empty();
   if positive{let Some(claim)=index.claim(root,&actual,&scope.positive)else{return Ok(None);};claims.push(claim);}
   if negative{let Some(claim)=index.claim(root,&actual.opposite(),&scope.negative)else{return Ok(None);};claims.push(claim);}
   // A conflict belongs to this precise grounded binding, not to
   // another match of the same linguistic variable or predicate.
   if positive&&index.live_opposite(&actual)!=negative||negative&&index.live_opposite(&actual.opposite())!=positive{return Ok(None);}
   let status=match(positive,negative){(true,true)=>"inconsistent",(true,false)=>"supported",(false,true)=>"refuted",_=>if scope.conditional.is_empty(){"unknown"}else{"source-conditional-unqualified"}};
   let kind=if alternatives{"original-alternative"}else{"independent-query-scope"};groups.push(group(root,scope.bindings,claims,json!({"kind":kind,"status":status,"originalQueryIndex":ordinal,"actualOriginalQueryAtom":q,"actualGroundedQueryForThisBinding":actual,"actualOriginalMeaningGraphQuery":root,"jointBindingNotEstablished":true,"actualBindingScopedPolarity":true,"refutedBindingNotUniversalNegation":true,"actualConditionalSourceWitnessesNotPromoted":scope.conditional,"absenceIsFalse":false}),if positive||negative{vec![]}else{vec![actual.clone()]})?);
  }
 }
 Ok(Some(groups))
}
fn conflict_groups(index:&ProofIndex<'_>,root:&str,queries:&[Atom],rows:&[Value],c:&AtomicBool)->Result<Option<Vec<AnswerGroup>>,String>{
 let mut grouped=BTreeMap::<String,(usize,Bindings,Vec<Value>,Vec<Value>)>::new();for row in rows{
  if c.load(Ordering::Acquire){return Err("E_CANCELLED: actual conflicting query binding admission".into());}
  let query=decode::<Atom>(&row["query"],"exact conflict source query")?;let Some(ordinal)=queries.iter().position(|q|q==&query)else{return Ok(None);};let b=decode::<Bindings>(&row["bindings"],"exact conflict joint binding")?;let a=semantic::substitute_atom(&query,&b)?;if a.validate(true).is_err()||index.exact(&row["positive"],&a).is_none(){return Ok(None);}
  let Some(negative)=row["negative"].as_array()else{return Ok(None);};if negative.is_empty()||negative.iter().any(|r|index.exact(r,&a.opposite()).is_none()){return Ok(None);}
  let key=json!([ordinal,b]).to_string();let (_,_,positives,negatives)=grouped.entry(key).or_insert((ordinal,b,vec![],vec![]));if !positives.contains(&row["positive"]){positives.push(row["positive"].clone());}for r in negative{if !negatives.contains(r){negatives.push(r.clone());}}
 }
 let mut groups=vec![];for(_, (ordinal,binding,positive,negative)) in grouped{let q=&queries[ordinal];let actual=semantic::substitute_atom(q,&binding)?;let(Some(p),Some(n))=(index.claim(root,&actual,&positive),index.claim(root,&actual.opposite(),&negative))else{return Ok(None);};
  groups.push(group(root,binding,vec![p,n],json!({"kind":"conflicting-joint-binding","status":"inconsistent","originalQueryIndex":ordinal,"actualOriginalQueryAtom":q,"actualGroundedQueryForThisBinding":actual,"actualOriginalMeaningGraphQuery":root,"actualConflictInJoinedBinding":true,"actualJointConjunctionNotEstablished":true,"actualBindingScopedPolarity":true}),vec![])?);
 }
 Ok(Some(groups))
}
pub(super) fn plan(s:&Interaction,root:&str,queries:&[Atom],force:&SpeechForce,explanation:bool,c:&AtomicBool)->Result<Option<ScopePlan>,String>{
 plan_for(s,root,queries,force,explanation,&s.answers,s.meaning["act"].as_str().unwrap_or(""),false,c)
}
pub(super) fn plan_for(s:&Interaction,root:&str,queries:&[Atom],force:&SpeechForce,explanation:bool,answer:&Value,act:&str,allow_unknown:bool,c:&AtomicBool)->Result<Option<ScopePlan>,String>{
 plan_for_at(s,root,queries,force,explanation,answer,act,allow_unknown,s.time,c)
}
pub(super) fn plan_for_at(s:&Interaction,root:&str,queries:&[Atom],force:&SpeechForce,explanation:bool,answer:&Value,act:&str,allow_unknown:bool,time:Option<i64>,c:&AtomicBool)->Result<Option<ScopePlan>,String>{
 if !s.knowledge.query_complete(queries)||answer["closureComplete"]!=true||answer["absenceIsFalse"]!=false{return Ok(None);}
 let state=answer["status"].as_str().unwrap_or("");if !matches!(state,"supported"|"refuted"|"inconsistent"|"unknown"){return Ok(None);}
 let is_count=act=="count-query";let is_alternatives=act=="alternative-query";if is_count!=(*force==SpeechForce::Count)||is_alternatives!=(*force==SpeechForce::Alternative){return Ok(None);}
 let index=ProofIndex::new(s,explanation,time);let mut groups=vec![];let solutions=answer["solutions"].as_array().map(Vec::as_slice).unwrap_or(&[]);let conditional=answer["conditionalSolutions"].as_array().is_some_and(|v|!v.is_empty());
 if conditional&&!allow_unknown{return Ok(None);}let aggregate=answer["aggregate"]["count"].as_u64();
 let count_plan=is_count&&state=="supported"&&aggregate.is_some();let Some((joint,joint_count))=full_bindings(&index,root,queries,solutions,!count_plan||explanation,c)?else{return Ok(None);};
 if count_plan{if aggregate!=Some(joint_count as u64)||answer["aggregate"]["verifiedMatchesOnly"]!=true||joint_count==0{return Ok(None);}}
 groups.extend(joint);
 if is_alternatives{
  if answer["queryOperator"]!="or"||!solutions.is_empty(){return Ok(None);}let Some(rows)=answer["alternatives"].as_array()else{return Ok(None);};let Some(scope)=independent_groups(&index,root,queries,rows,true,c)?else{return Ok(None);};groups.extend(scope);
 }else if state=="inconsistent"{
  if allow_unknown&&queries.iter().all(|q|q.validate(true).is_ok()){
   // A selected original ground proposition cohort preserves every
   // independent known, contrary, conflicting and unresolved constituent.
   let Some(rows)=answer["conjuncts"].as_array()else{return Ok(None);};let Some(scopes)=independent_groups(&index,root,queries,rows,false,c)?else{return Ok(None);};groups.extend(scopes);
  }else{let Some(rows)=answer["conflicts"].as_array()else{return Ok(None);};let Some(conflicts)=conflict_groups(&index,root,queries,rows,c)?else{return Ok(None);};if conflicts.is_empty(){return Ok(None);}groups.extend(conflicts);}
 }else if state=="unknown"||state=="refuted"{
  if joint_count!=0{return Ok(None);}let Some(rows)=answer["conjuncts"].as_array()else{return Ok(None);};let Some(scope)=independent_groups(&index,root,queries,rows,false,c)?else{return Ok(None);};groups.extend(scope);
 }
 let actual_known=groups.iter().any(|g|!g.claims.is_empty())||count_plan;
 // An all-unknown ordinary request remains available to the existing
 // investigation and reviewed-source mechanisms. Partial source content
 // cannot preempt independently selected evidence that is not processed.
 if !allow_unknown&&(!actual_known||state=="unknown"&&!s.evidence.is_empty()){return Ok(None);}
 let ground=queries.iter().all(|q|q.validate(true).is_ok());
 let outcome=json!({"actualOriginalMeaningGraphQuery":root,"actualOriginalSpeechForce":force,"actualOriginalQueryAtoms":queries,"actualOriginalAnswerStatus":state,"actualOriginalQueryOperator":if is_alternatives{"or"}else{"all"},"actualDistinctCompleteJointBindingCount":joint_count,"actualVerifiedCount":if count_plan{json!(aggregate)}else{Value::Null},"actualCountRequested":is_count,"actualAlternativeRequested":is_alternatives,"actualGroundedOriginalQuestion":ground,"actualCompleteConjunctionEstablished":!is_alternatives&&state=="supported","actualOriginalScopesPreserved":true,"actualIndependentScopeGroupCount":groups.len(),"actualSharedVariableBindingNotInferredFromIndependentArms":true,"sourceTruthIndependentlyEstablished":false,"absenceIsFalse":false});
 Ok(Some(ScopePlan{groups,outcome}))
}
