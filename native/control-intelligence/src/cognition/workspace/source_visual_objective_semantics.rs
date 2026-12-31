//! Bind actual source-label references to independently acquired linguistic
//! clause roles before asking a visual graph a question. Several clauses
//! may request several routes; neither adjacency nor a linguistic ordering
//! entails an arrow direction, execution, or physical causation.
use super::*;
use control_perception_core::source_graph_reasoning::{Reference,SourceRouteConstraint};
fn span(v:&Value)->Option<(u64,u64)>{let a=v[0].as_u64()?;let b=v[1].as_u64()?;(a<b).then_some((a,b))}
fn lemmas(model:&control_language_structure::StructureModel,raw:&str)->BTreeSet<String>{let mut out=BTreeSet::from([raw.to_lowercase()]);if let Some(v)=&model.semantic{out.extend(v.lemmas(raw));}out}
fn relation_mode(terms:&BTreeSet<String>)->Option<&'static str>{
 // These are general linguistic relation operators, not source role names
 // or application-specific question patterns. They are used only inside an
 // original independently parsed clause containing exact source-role spans.
 let directed=terms.iter().any(|w|matches!(w.as_str(),"flow"|"reach"|"lead"|"precede"|"follow"|"depend"|"directed"|"direction"));
 let connected=terms.iter().any(|w|matches!(w.as_str(),"connect"|"connection"|"link"|"join"|"relate"|"relationship"|"route"|"path"|"sequence"|"chain"|"network"|"trace"));
 if directed{Some("directed-source-relation-requested")}else if connected{Some("source-connection-adjacency-requested")}else{None}
}
fn marker(raw:&str)->Option<&'static str>{match raw.to_lowercase().as_str(){"from"=>Some("from"),"to"|"toward"|"towards"=>Some("to"),"via"|"through"=>Some("via"),"without"|"excluding"|"except"=>Some("avoid"),_=>None}}
pub(super) fn routes(question:&str,refs:&[Reference],memory:u64,c:&AtomicBool)->Result<Option<Vec<SourceRouteConstraint>>,String>{
 if refs.len()<2||refs.len()>24||question.len()>4096{return Ok(None);}let model=match control_language_structure::embedded::model(memory/2){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")=>return Ok(None),Err(e)=>return Err(e)};
 let graph=if let Ok(boundary)=control_language_structure::embedded_boundary::model(memory/4){control_language_structure::discourse::analyze_document(model,boundary,question,memory/2,c)?}else{control_language_structure::analyze(model,question,memory/2,c)?};
 let contract=control_language_structure::objective::source_contract_from_graph(model,question,&graph,&Value::Null)?;
 routes_from_scope(question,question,0,refs,model,&contract,c)
}
/// The ordinary source reader already acquired the exact original
/// obligation contract. Do not reparse or reinterpret its endpoints from
/// the answer: restrict that immutable contract to the exact child scope.
pub(super) fn routes_from_current_contract(question:&str,original:&str,offset:usize,refs:&[Reference],contract:&Value,memory:u64,c:&AtomicBool)->Result<Option<Vec<SourceRouteConstraint>>,String>{
 if refs.len()<2||question.len()>4096{return Ok(None);}
 let model=match control_language_structure::embedded::model(memory/2){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")=>return Ok(None),Err(e)=>return Err(e)};
 if contract["sourceStructureRevision"]!=model.revision{return Ok(None);}
 routes_from_scope(question,original,offset,refs,model,contract,c)
}
fn routes_from_scope(question:&str,original:&str,offset:usize,refs:&[Reference],model:&control_language_structure::StructureModel,contract:&Value,c:&AtomicBool)->Result<Option<Vec<SourceRouteConstraint>>,String>{
 let Some(end)=offset.checked_add(question.len())else{return Ok(None);};
 if original.get(offset..end)!=Some(question)||contract["originalObjective"]!=original||contract["originalSha256"]!=asterion_store::persistence::hash(original.as_bytes()){return Ok(None);}
 let lower=offset as u64;let upper=end as u64;
 let scope=&contract["originalStructuralScopeGraph"];let Some(tokens)=scope["originalSourceTokens"].as_array()else{return Ok(None);};let Some(clauses)=scope["clauses"].as_array()else{return Ok(None);};let mut proposed=Vec::new();let mut unique=BTreeSet::new();let mut used=BTreeSet::new();
 for clause in clauses.iter().take(16){if c.load(Ordering::Acquire){return Err("E_CANCELLED: native source visual objective".into());}let owner=clause["ownedSourceTokenIds"].as_array().into_iter().flatten().filter_map(Value::as_u64).collect::<BTreeSet<_>>();let mut scoped=Vec::new();
  for (i,r) in refs.iter().enumerate(){let Some((local_a,local_b))=span(&r.witness["actualOriginalQuestionByteSpan"])else{continue;};if local_b>question.len() as u64{continue;}let Some((a,b))=local_a.checked_add(lower).zip(local_b.checked_add(lower))else{continue;};if original.get(a as usize..b as usize).is_none(){continue;}let relevant=tokens.iter().filter(|t|t["predictedPartOfSpeech"]!="PUNCT"&&span(&t["originalSpan"]).is_some_and(|(x,y)|x<b&&a<y)).collect::<Vec<_>>();if relevant.is_empty()||!relevant.iter().all(|t|t["tokenId"].as_u64().is_some_and(|id|owner.contains(&id))){continue;}let ids=relevant.iter().filter_map(|t|t["tokenId"].as_u64()).collect::<BTreeSet<_>>();let marks=tokens.iter().filter(|t|span(&t["originalSpan"]).is_some_and(|(x,y)|x>=lower&&y<=upper)&&t["predictedDependencyRole"].as_str().is_some_and(|r|r=="case"||r=="mark")&&t["predictedParent"].as_u64().is_some_and(|id|ids.contains(&id))).filter_map(|t|marker(t["originalText"].as_str()?)).collect::<BTreeSet<_>>();if marks.len()>1{continue;}scoped.push((i,r,marks.iter().next().copied(),[a,b]));}
  if scoped.len()<2||scoped.len()>8{continue;}scoped.sort_by_key(|r|r.3[0]);let mut terms=BTreeSet::new();for t in tokens.iter().filter(|t|t["tokenId"].as_u64().is_some_and(|id|owner.contains(&id))&&matches!(t["predictedPartOfSpeech"].as_str(),Some("NOUN"|"VERB"|"ADJ"|"ADV"))){let Some(s)=span(&t["originalSpan"])else{continue;};if s.0<lower||s.1>upper||scoped.iter().any(|r|s.0<r.3[1]&&r.3[0]<s.1){continue;}if let Some(raw)=t["originalText"].as_str(){terms.extend(lemmas(model,raw));}}
  let Some(mode)=relation_mode(&terms)else{continue;};let mut from=None;let mut to=None;let mut via=vec![];let mut avoid=BTreeSet::new();let mut free=vec![];let mut conflict=false;
  for (_,r,mark,_) in &scoped{match mark{Some("from")=>conflict|=from.replace(r.node.clone()).is_some(),Some("to")=>conflict|=to.replace(r.node.clone()).is_some(),Some("via")=>via.push(r.node.clone()),Some("avoid")=>{avoid.insert(r.node.clone());},_=>free.push(r.node.clone())}}
  if from.is_none()&&!free.is_empty(){from=Some(free.remove(0));}if to.is_none()&&!free.is_empty(){to=Some(free.remove(0));}if conflict||!free.is_empty(){continue;}let(Some(from),Some(to))=(from,to)else{continue;};if from==to||avoid.contains(&from)||avoid.contains(&to)||via.iter().any(|i|avoid.contains(i)){continue;}
  let key=json!([from,to,via,avoid,mode]).to_string();if !unique.insert(key){continue;}used.extend(scoped.iter().map(|r|r.0));proposed.push(SourceRouteConstraint{from,to,via,avoid,witness:json!({"schema":"asterion.control.native-source-visual-objective-route/1","actualOriginalQuestion":question,"actualOriginalParentSourceSha256":contract["originalSha256"],"actualOriginalParentClauseSpan":[lower,upper],"actualOriginalClauseScope":clause,"actualOriginalSourceRoleBindings":scoped.iter().map(|(_,r,m,b)|json!({"actualReference":r.phrase,"actualQuestionByteSpan":[b[0]-lower,b[1]-lower],"actualParentOriginalQuestionByteSpan":b,"actualSourceRoleId":r.node,"actualOriginalReferenceWitness":r.witness,"actualGrammaticalRouteOrientationMarker":m})).collect::<Vec<_>>(),"actualRequestedRelationMode":mode,"actualOriginalRelationLexemeEvidence":terms,"objectiveOrderingNotObservedFlow":true,"sourceIdentityRequiresVisualEvidence":true})});
 }
 if proposed.is_empty(){return Ok(None);}let unresolved=refs.iter().enumerate().filter(|(i,_)|!used.contains(i)).map(|(_,r)|json!({"actualUnresolvedObjectiveSourceReference":r.phrase,"actualOriginalReferenceWitness":r.witness})).collect::<Vec<_>>();for route in &mut proposed{route.witness["actualOtherUnresolvedObjectiveReferences"]=json!(unresolved);route.witness["actualNativeStructureRevision"]=json!(model.revision);}Ok(Some(proposed))
}
