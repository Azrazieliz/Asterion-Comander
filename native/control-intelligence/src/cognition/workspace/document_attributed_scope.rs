//! Attributed grammar-grounded scope for original process text whose open
//! predicate has no qualified world-semantic reading. This preserves the
//! source relationship as a relationship, without treating it as a fact/rule.
use super::*;
fn id(n:&Value)->Option<u64>{n["tokenId"].as_u64()}
fn span(n:&Value)->Option<(usize,usize)>{Some((n["originalSpan"][0].as_u64()? as usize,n["originalSpan"][1].as_u64()? as usize))}
fn local_text(raw:&str,tokens:&[Value],clause:&Value,excluded:&BTreeSet<u64>)->Option<Value>{
 let ids=clause["ownedSourceTokenIds"].as_array()?.iter().filter_map(Value::as_u64).collect::<BTreeSet<_>>();
 let mut parts=tokens.iter().filter(|n|id(n).is_some_and(|i|ids.contains(&i)&&!excluded.contains(&i))&&n["predictedPartOfSpeech"]!="PUNCT").map(span).collect::<Option<Vec<_>>>()?;parts.sort_unstable();
 let a=parts.first()?.0;let b=parts.last()?.1;if parts.windows(2).any(|p|raw.get(p[0].1..p[1].0).is_none_or(|v|!v.chars().all(char::is_whitespace))){return None;}
 Some(json!({"exactOriginalContent":raw.get(a..b)?,"exactContentSpan":[a,b],"originalPredicate":clause["predicate"],"originalRoleWitnesses":clause["argumentRoleWitnesses"],"localOperatorWitnesses":clause["localOperatorWitnesses"],"participantIdentityNotEstablished":true}))
}
#[path="document_condition_plan.rs"]mod condition_plan;
pub(super) fn circumstance_assessment(s:&Interaction,composition:&Value,grant:&Value,c:&AtomicBool)->Result<Value,String>{condition_plan::assessment(s,composition,grant,c)}
pub(super) fn realize_circumstance(assessment:&Value)->Vec<String>{condition_plan::realize_assessment(assessment)}
fn project(raw:&str,scope:&Value)->Option<Value>{
 let tokens=scope["originalSourceTokens"].as_array()?;let clauses=scope["clauses"].as_array()?;
 if tokens.iter().any(|t|span(t).and_then(|(a,b)|raw.get(a..b))!=t["originalText"].as_str())||scope["unassignedOriginalTokens"].as_array()?.iter().any(|t|t["predictedPartOfSpeech"]!="PUNCT"){return None;}
 let plan=condition_plan::project(raw,scope);let mut result=vec![];
 // A complete two-clause scope with a single independently classified
 // marker. Reject unassigned roles/third clauses rather than flattening them.
 if clauses.len()==2&&plan.is_none(){
  let edges=scope["scopeEdges"].as_array()?;let [edge]=edges.as_slice()else{return None;};
  let marks=edge["originalOperatorMarkers"].as_array()?;let [mark]=marks.as_slice()else{return None;};let meanings=mark["candidateOperatorMeanings"].as_array()?;
  if meanings.is_empty()||meanings.iter().any(|m|m=="unclassified-subordinate-scope"||m=="coordination-scope-unresolved")||!mark["originalMarkerModifiers"].as_array()?.is_empty(){return None;}
  let main=clauses.iter().find(|r|r["clauseTokenId"]==edge["parentClauseTokenId"])?;let subordinate=clauses.iter().find(|r|r["clauseTokenId"]==edge["childClauseTokenId"])?;
  if main["hasIndependentSubject"]!=true||subordinate["hasIndependentSubject"]!=true{return None;}
  let omitted=BTreeSet::from([id(&mark["originalMarker"])?]);let x=local_text(raw,tokens,main,&BTreeSet::new())?;let y=local_text(raw,tokens,subordinate,&omitted)?;
  result.push(json!({"operatorKind":"subordinate-scope","actualOperatorSource":mark,"possibleOperatorMeanings":meanings,"originalMainClause":x,"originalSubordinateClause":y,"logicalDirectionEstablished":false}));
 }else if clauses.len()==1{
  let clause=&clauses[0];if clause["hasIndependentSubject"]!=true{return None;}
  let mods=clause["localOperatorWitnesses"].as_array()?.iter().filter(|r|r["candidateOperatorFamilies"].as_array().is_some_and(|v|v.iter().any(|v|v=="modal-or-auxiliary"))&&r["originalOperator"]["predictedDependencyRole"].as_str().is_some_and(|v|v=="aux"||v=="aux:modal")).collect::<Vec<_>>();let [op]=mods.as_slice()else{return None;};
  let token=&op["originalOperator"];let word=token["originalText"].as_str()?.to_lowercase();let kinds=match word.as_str(){"must"=>vec!["necessity","obligation"],"should"=>vec!["expectation","obligation"],"may"=>vec!["possibility","permission"],"might"=>vec!["possibility"],"can"|"could"=>vec!["capacity","permission","possibility"],"will"=>vec!["future-commitment","prediction"],"would"=>vec!["conditional-intention","hypothetical-expectation"],"shall"=>vec!["future-commitment","obligation"],_=>return None};
  // Preserve actual modal and negation in the content. The modal may be
  // inside the contiguous clause so deleting it would fabricate a span.
  let content=local_text(raw,tokens,clause,&BTreeSet::new())?;result.push(json!({"operatorKind":"modal-scope","actualOperatorSource":op,"possibleOperatorMeanings":kinds,"originalMainClause":content,"modalNegationScopeNotResolved":true}));
 }else if plan.is_none(){return None;}
 Some(json!({"act":"source-attributed-operator-scope","actualSourceScopeRelations":result,"actualSourceConditionalPlan":plan,"originalSourceStructureRevision":scope["sourceStructureRevision"],"originalSourceLanguage":scope["sourceLanguage"],"completeLocalSourceTokenCoverage":true,"semanticAlternativesNotResolved":true,"worldFactsAsserted":false,"externalEffectsAuthorized":false}))
}
fn signature(v:&Value)->Value{let r=&v["actualSourceScopeRelations"][0];json!([r["operatorKind"],r["possibleOperatorMeanings"],r["originalMainClause"]["exactContentSpan"],r["originalMainClause"]["originalPredicate"]["originalSpan"],r["originalSubordinateClause"]["exactContentSpan"],r["originalSubordinateClause"]["originalPredicate"]["originalSpan"],condition_plan::signature(&v["actualSourceConditionalPlan"])])}
pub(super) fn acquire(raw:&str,root:&str,memory:u64,c:&AtomicBool)->Result<Option<Value>,String>{
 if raw.len()>800||raw.trim_end().ends_with(['?','？']){return Ok(None);}
 let model=control_language_structure::embedded::model(memory)?;let graph=control_language_structure::analyze(model,raw,memory,c)?;let scope=control_language_structure::conceptual_roles::structural_scope(model,&graph,raw,0)?;let Some(mut reading)=project(raw,&scope)else{return Ok(None);};
 // Independent structural alternatives are retained, and any different
 // operator attachment or covered span prevents qualified summary.
 let lattice=control_language_structure::joint_structure::analyze_hypotheses(model,raw,4,6,memory/4,c)?;let mut alternatives=vec![];let mut unresolved=0usize;let expected=signature(&reading);
 for row in lattice["hypotheses"].as_array().into_iter().flatten(){stop(c)?;let scope=control_language_structure::conceptual_roles::structural_scope(model,&row["graph"],raw,0)?;if let Some(r)=project(raw,&scope){let sig=signature(&r);if sig!=expected&&!alternatives.contains(&sig){alternatives.push(sig);}}else{unresolved+=1;}}
 reading["actualCompetingOperatorScopeSignatures"]=json!(alternatives);reading["alternativeScopeAgreement"]=json!(alternatives.is_empty());reading["unresolvedAlternativeScopeCount"]=json!(unresolved);reading["allAlternativeScopesIndependentlyResolved"]=json!(unresolved==0&&alternatives.is_empty());
 Ok(Some(json!({"meaning":reading,"actualSource":root,"sharedStructuralInterpreter":true,"attributedScopeNotRuleOrFact":true,"sourceTruthIndependentlyEstablished":false,"externalEffectsAuthorized":false})))
}
pub(super) fn realize(composition:&Value,language:&str)->Vec<String>{
 let mut out=vec![];let mut seen=BTreeSet::new();
 for row in composition["actualAttributedOperatorScopes"].as_array().into_iter().flatten(){let m=&row["exactSourceOperatorScope"];if m["alternativeScopeAgreement"]!=true||m["originalSourceLanguage"]!=language{continue;}
 let plan=&m["actualSourceConditionalPlan"];if plan["completeOriginalClauseScope"]==true&&plan["possibleGuardMeanings"]==json!(["conditional-trigger"]){if let Some(result)=plan["originalGuardedConsequence"]["exactOriginalContent"].as_str(){let conditions=plan["originalGuardClauses"].as_array().into_iter().flatten().filter_map(|g|g["exactOriginalContent"].as_str()).collect::<Vec<_>>();if !conditions.is_empty(){let guard=conditions.join(if plan["guardCombination"]=="any"{" or "}else{" and "});if seen.insert(json!([guard,result]).to_string()){out.push(format!("Source condition reading: {guard}. Stated consequence under that condition: {result}."));}}}if out.len()>=3{return out;}}
 for r in m["actualSourceScopeRelations"].as_array().into_iter().flatten(){let Some(main)=r["originalMainClause"]["exactOriginalContent"].as_str()else{continue;};if r["operatorKind"]=="modal-scope"{let kinds=r["possibleOperatorMeanings"].as_array().into_iter().flatten().filter_map(Value::as_str).collect::<Vec<_>>();if !kinds.is_empty()&&seen.insert(json!([main,kinds]).to_string()){out.push(format!("Source-stated modal constraint ({}, not an observed outcome): {main}.",kinds.join(" / ")));}if out.len()>=3{return out;}continue;}let Some(sub)=r["originalSubordinateClause"]["exactOriginalContent"].as_str()else{continue;};let key=json!([main,sub,r["possibleOperatorMeanings"]]).to_string();if !seen.insert(key){continue;}
  // Exact scope decomposition highlights the condition/decision without
  // claiming its clauses independently true or composing an unqualified rule.
  if r["possibleOperatorMeanings"]==json!(["conditional-trigger"]){out.push(format!("Source condition reading: {sub}. Stated consequence under that condition: {main}."));}
  else if r["possibleOperatorMeanings"]==json!(["subordinate-before-main"]){out.push(format!("Source-described sequence: {sub}; then {main}."));}
  else if r["possibleOperatorMeanings"]==json!(["main-before-subordinate"]){out.push(format!("Source-described sequence: {main}; then {sub}."));}
  else if r["possibleOperatorMeanings"]==json!(["subordinate-reported-explanation"]){out.push(format!("Source-described result: {main}. Its stated explanation: {sub}."));}
  if out.len()>=3{return out;}
 }}out
}
