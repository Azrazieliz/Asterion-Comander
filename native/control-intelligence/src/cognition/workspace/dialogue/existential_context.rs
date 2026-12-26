//! Attributed existential source memory and consequence evaluation. An
//! anonymous bound witness is a local symbolic term, not a named object or
//! a factual observation inserted into the native knowledge base.
use super::*;
const FIELD:&str="sourceExistentialScopes";
const SCHEMA:&str="asterion.control.source-existential-scope/1";
fn pin(v:&Value)->Result<String,String>{let mut r=v.clone();r.as_object_mut().map(|m|m.remove("digest"));digest("control.source-existential-scope",&r)}
fn seal(mut v:Value)->Result<Value,String>{v["digest"]=json!(pin(&v)?);Ok(v)}
fn valid(v:&Value)->bool{v["schema"]==SCHEMA&&v["originalSource"].as_str().is_some_and(registered_utterance)&&v["digest"].as_str()==pin(v).ok().as_deref()&&v["namedWitnessEstablished"]==false}
fn rows(s:&Interaction)->Vec<Value>{s.discourse[FIELD].as_array().into_iter().flatten().filter(|v|valid(v)).take(32).cloned().collect()}
fn atom(v:&Value)->Option<Atom>{decode::<Atom>(v,"source existential scoped proposition").ok().filter(|a|a.validate(false).is_ok())}
pub(super) fn observe(s:&mut Interaction)->Result<(),String>{
 if s.phase!="done"||s.meaning["act"]!="quantified-existence-attributed"||!registered_utterance(&s.source){return Ok(());}
 let mut a=s.meaning["boundConditions"].as_array().into_iter().flatten().filter_map(atom).collect::<Vec<_>>();if let Some(c)=atom(&s.meaning["existentialConclusion"]){a.push(c);}if a.is_empty()||a.len()>12{return Ok(());}
 let vars=a.iter().flat_map(|a|a.arguments.iter().flat_map(semantic::variables)).collect::<BTreeSet<_>>();if vars.is_empty(){return Ok(());}
 let record=seal(json!({"schema":SCHEMA,"originalSource":s.source,"originalUtterance":s.text,"originalSourceScope":s.meaning["sourceQuantifiedEvidence"],"boundVariables":vars,"conjunction":a,"originalObservationTime":s.time,"namedWitnessEstablished":false,"worldFactsAsserted":false,"externalEffectsAuthorized":false}))?;
 let mut prior=rows(s);prior.retain(|v|v["originalSource"]!=s.source||v["conjunction"]!=record["conjunction"]);prior.insert(0,record);prior.truncate(32);if !s.discourse.is_object(){s.discourse=json!({});}s.discourse[FIELD]=json!(prior);Ok(())
}
fn anonymous_scope(r:&Value)->Result<(Vec<Atom>,BTreeSet<String>),String>{
 let mut names=BTreeSet::new();let mut b=Bindings::new();let id=r["digest"].as_str().ok_or("E_SOURCE: existential source digest")?;
 for (i,var) in r["boundVariables"].as_array().into_iter().flatten().filter_map(Value::as_str).enumerate(){let name=format!("existential-scope:{id}:{i}");names.insert(name.clone());b.insert(var.to_owned(),json!({"anonymousExistentialScopeMember":name}));}
 let atoms=r["conjunction"].as_array().into_iter().flatten().filter_map(atom).map(|a|semantic::substitute_atom(&a,&b)).collect::<Result<Vec<_>,_>>()?;
 Ok((atoms,names))
}
fn contains_anonymous(v:&Value,names:&BTreeSet<String>)->bool{match v{Value::Object(o)=>o.get("anonymousExistentialScopeMember").and_then(Value::as_str).is_some_and(|v|names.contains(v))||o.values().any(|v|contains_anonymous(v,names)),Value::Array(a)=>a.iter().any(|v|contains_anonymous(v,names)),_=>false}}
fn join(query:&[Atom],source:&[Atom],names:&BTreeSet<String>,budget:&mut u64,cancel:&AtomicBool)->Option<Value>{
 let mut states=vec![(Bindings::new(),Vec::<usize>::new())];
 for q in query{let mut next=vec![];for (bindings,path) in &states{for (i,a) in source.iter().enumerate(){if *budget==0||cancel.load(Ordering::Acquire){return None;}*budget-=1;let mut b=bindings.clone();if semantic::unify_atom(q,a,&mut b).unwrap_or(false){let mut p=path.clone();p.push(i);next.push((b,p));if next.len()>64{return None;}}}}states=next;if states.is_empty(){return None;}}
 let supported=states.into_iter().find(|(b,_)|b.values().any(|v|contains_anonymous(v,names)))?;
 Some(json!({"anonymousScopedBindings":supported.0,"sourceConjunctionWitnesses":supported.1.iter().map(|i|&source[*i]).collect::<Vec<_>>(),"singleOriginalExistentialScope":true,"distinctSourceAnonymousWitnessesNeverEquated":true,"namedWitnessEstablished":false}))
}
fn predicate(a:&Atom)->(String,usize){(a.predicate.clone(),a.arguments.len())}
fn branch(s:&Interaction,query:&[Atom],assumptions:&[Atom],names:&BTreeSet<String>,source:&Value,budget:&mut u64,grant:&Value,cancel:&AtomicBool)->Result<Option<Value>,String>{
 if *budget<64{return Ok(None);}let mut relevant=query.iter().map(predicate).collect::<BTreeSet<_>>();
 for _ in 0..32{let old=relevant.clone();relevant.extend(s.knowledge.rules.iter().filter(|r|!r.epistemic.conditional()&&old.contains(&predicate(&r.conclusion))).flat_map(|r|r.premises.iter().map(predicate)));if relevant==old{break;}if relevant.len()>128{return Ok(None);}}
 let rules=s.knowledge.rules.iter().filter(|r|!r.epistemic.conditional()&&relevant.contains(&predicate(&r.conclusion))).cloned().collect::<Vec<_>>();if rules.is_empty(){return Ok(None);}
 let facts=s.knowledge.bases.iter().filter(|f|!f.epistemic.conditional()&&f.valid.contains(s.time)&&relevant.contains(&predicate(&f.atom))).cloned().collect::<Vec<_>>();
 let mut local=grant.clone();local["work"]=json!((*budget).min(8192));let id=source["digest"].as_str().unwrap_or("");
 let result=semantic::execute_cancelable(&json!({"operation":"cognition.semantic.hypothetical","facts":facts,"rules":rules,"assumptions":assumptions,"query":query,"time":s.time,"sourceRoot":format!("source-existential-local-proof:{id}"),"grant":local}),cancel)?;
 *budget=budget.saturating_sub(result["progress"]["workThisGrant"].as_u64().unwrap_or(0));if result["complete"]!=true||result["baseModified"]!=false{return Ok(None);}
 let proof=&result["alternative"];let rows=proof["conditionalSolutions"].as_array().into_iter().flatten().filter(|r|r["contraryEvidence"].as_array().is_none_or(Vec::is_empty)&&r["bindings"].as_object().is_some_and(|b|b.values().any(|v|contains_anonymous(v,names)))).cloned().collect::<Vec<_>>();
 if rows.is_empty(){return Ok(None);}Ok(Some(json!({"actualIsolatedSourceRuleProof":proof,"sourceQualifiedAnonymousSolutions":rows,"singleOriginalExistentialScope":true,"actualBaseUnmodified":true,"namedWitnessEstablished":false})))
}
pub(super) fn prove(s:&Interaction,query:&[Atom],grant:&Value,budget:&mut u64,cancel:&AtomicBool)->Result<Vec<Value>,String>{
 if query.is_empty()||query.len()>12||!query.iter().any(|a|a.arguments.iter().any(|v|!semantic::variables(v).is_empty())){return Ok(vec![]);}
 let mut proofs=vec![];
 for r in rows(s){if cancel.load(Ordering::Acquire)||*budget<8{break;}if s.time.is_some()&&r["originalObservationTime"]!=json!(s.time){continue;}
  let (local,names)=anonymous_scope(&r)?;
  if local.iter().any(|a|local.contains(&a.opposite())){continue;}
  let direct=join(query,&local,&names,budget,cancel);let proof=if direct.is_some(){direct}else{branch(s,query,&local,&names,&r,budget,grant,cancel)?};
  if let Some(proof)=proof{proofs.push(json!({"originalSource":r["originalSource"],"originalSourceText":r["originalUtterance"],"originalExistentialConjunction":r["conjunction"],"attributedConsequenceProof":proof,"actualAnonymousExistenceOnly":true,"notIndependentlyObserved":true,"externalEffectsAuthorized":false}));}
 }
 Ok(proofs)
}
pub(super) fn quantified(s:&Interaction,answer:&Value,grant:&Value,budget:&mut u64,cancel:&AtomicBool)->Result<Option<Value>,String>{
 let mut reports=vec![];for r in answer["readings"].as_array().into_iter().flatten(){
  if r["temporalScopeUnresolved"]==true{reports.push(json!({"qualifiedStatus":"unknown","sourceScopeTimeUnresolved":true}));continue;}
  let mut q=r["restriction"].as_array().into_iter().flatten().filter_map(atom).collect::<Vec<_>>();let Some(c)=atom(&r["conclusion"])else{continue;};
  let universal=r["operator"]=="universal";q.push(if universal{c.opposite()}else{c});let proofs=prove(s,&q,grant,budget,cancel)?;
  let qualification=if proofs.is_empty(){"unknown"}else{match(universal,r["outerNegation"]==true){(true,false)|(false,true)=>"source-attributed-refutation",_=>"source-attributed-support"}};
  reports.push(json!({"qualifiedStatus":qualification,"originalScope":r,"actualAttributedExistentialProofs":proofs,"namedCounterexampleNotInvented":true}));
 }
 if reports.iter().all(|r|r["qualifiedStatus"]=="unknown"){return Ok(None);}let one=reports.first().map(|r|r["qualifiedStatus"].clone()).filter(|v|*v!="unknown"&&reports.iter().all(|r|r["qualifiedStatus"]==*v));
 Ok(Some(json!({"originalScopeReadings":reports,"sameAttributedConclusionAcrossOriginalReadings":one,"independentOriginalWorldProofUnchanged":true,"countOrExhaustivenessNotInferred":true})))
}
pub(super) fn ordinary(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{
 if s.meaning["act"]!="query"||s.answers["status"]!="unknown"||s.answers["closureComplete"]!=true||s.meaning["questionProjection"]!="existential"{return Ok(false);}
 let query=atoms(&s.meaning)?;let mut budget=grant["work"].as_u64().unwrap_or(0).min(8192);let before=budget;let proofs=prove(s,&query,grant,&mut budget,cancel)?;
 if proofs.is_empty(){return Ok(false);}let labels=proofs.iter().filter_map(|r|r["originalSourceText"].as_str()).take(3).collect::<Vec<_>>().join(" / ");
 s.answers["sourceAttributedExistentialConsequence"]=json!({"originalQuery":query,"proofs":proofs,"nativeWorldProofStillUnknown":true,"namedWitnessEstablished":false});
 s.responses.push(json!({"text":format!("You previously reported an unnamed member satisfying these conditions: {labels}. That supports the existence reading of your question, but I cannot identify a named member from that report alone."),"basis":"source-attributed-existential-consequence"}));s.phase="done".into();s.pending=None;s.blocker=Value::Null;experience(s,"semantic.source-existential-consequence",before.saturating_sub(budget).max(1),Some(true),Value::Null);Ok(true)
}
pub(super) fn roots(s:&Interaction)->BTreeSet<String>{rows(s).iter().filter_map(|r|r["originalSource"].as_str().map(str::to_owned)).collect()}
pub(super) fn surviving(s:&Interaction,removed:&BTreeSet<String>)->Value{json!(rows(s).into_iter().filter(|r|r["originalSource"].as_str().is_some_and(|v|!removed.contains(v))).collect::<Vec<_>>())}
