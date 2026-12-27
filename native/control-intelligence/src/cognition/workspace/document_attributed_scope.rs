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
#[path="document_lexical_condition_semantics.rs"]mod lexical_condition_semantics;
pub(super) fn circumstance_assessment(s:&Interaction,composition:&Value,grant:&Value,c:&AtomicBool)->Result<Value,String>{
 let mut assessment=condition_plan::assessment(s,composition,grant,c)?;
 if composition["actualAttributedOperatorScopes"].as_array().into_iter().flatten().any(|r|r["exactSourceOperatorScope"]["actualLexicalOperatorScopes"].as_array().is_some_and(|v|v.iter().any(|x|x["actualLexicalPreconditionDirection"].is_object()))){
  if let Some(questions)=assessment["actualQuestionConditionalPlans"].as_array().cloned(){
   let mut child=grant.clone();child["work"]=json!(grant["work"].as_u64().unwrap_or(4096)/questions.len().max(1)as u64);let mut rows=vec![];
   for (i,q) in questions.iter().enumerate(){rows.push(json!({"actualOriginalQuestionScenarioIndex":i,"actualLexicalQuestionConditionalPlan":q,"actualLexicalPrerequisiteAssessments":lexical_condition_semantics::assess(s,composition,q,&child,c)?}));}
   assessment["actualIndependentLexicalQuestionScenarioAssessments"]=json!(rows);return Ok(assessment);
  }
  let question=if assessment["actualQuestionConditionalPlan"].is_object(){Some(assessment["actualQuestionConditionalPlan"].clone())}else{condition_plan::actual_question_plan(s,grant,c)?};
  if let Some(question)=question{assessment["actualLexicalPrerequisiteAssessments"]=json!(lexical_condition_semantics::assess(s,composition,&question,grant,c)?);assessment["actualLexicalQuestionConditionalPlan"]=question;}
 }
 Ok(assessment)
}
pub(super) fn realize_circumstance(assessment:&Value)->Vec<String>{let mut out=condition_plan::realize_assessment(assessment);let language=assessment["actualLexicalQuestionConditionalPlan"]["originalSourceLanguage"].as_str().unwrap_or("en");out.extend(lexical_condition_semantics::realize(assessment,language));for row in assessment["actualIndependentLexicalQuestionScenarioAssessments"].as_array().into_iter().flatten(){let language=row["actualLexicalQuestionConditionalPlan"]["originalSourceLanguage"].as_str().unwrap_or("en");out.extend(lexical_condition_semantics::realize(row,language));}out}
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
fn lexical_scope_projection(model:&control_language_structure::StructureModel,graph:&Value,raw:&str,bank:&mut control_language_structure::lexical_scope_semantics::Bank,c:&AtomicBool)->Result<Option<Value>,String>{
 let rows=control_language_structure::lexical_scope_semantics::project(model,graph,raw,0,bank,c)?;
 let mut scopes=vec![];
 for mut row in rows{
  let Some(candidates)=row["actualOriginalLexicalScopeCandidates"].as_object()else{continue;};
  let candidates=candidates.iter().map(|(k,v)|(k.clone(),v.clone())).collect::<BTreeMap<_,_>>();
  let kinds=control_language_structure::lexical_scope_semantics::force_candidates(&candidates,&["necessity","optionality","permission","prohibition","capacity","possibility","impossibility","intention","expectation"]);
  if kinds.is_empty(){continue;}
  row["actualCandidateModalForces"]=json!(kinds);
  let negative=row["actualOriginalMatrixNegation"].as_array().is_some_and(|v|!v.is_empty());
  let quantifier=row["actualOriginalNominalNegativeQuantifier"].as_array().is_some_and(|v|!v.is_empty());
  // Only an active lexical requirement with independently witnessed
  // subject/object roles licenses the directional prerequisite reading.
  // Optionality, modal negation, and scope competitors are different.
  let precondition=row["actualOriginalAttachment"]=="nominal-object"&&kinds.len()==1&&kinds[0]=="necessity"&&!negative&&!quantifier&&row["actualOriginalNominalSubjectRole"].is_object()&&row["actualOriginalNominalObjectRole"].is_object();
  row["actualLexicalPreconditionDirection"]=if precondition{json!({"actualRequiredObjectRole":row["actualOriginalNominalObjectRole"],"actualDependentSubjectRole":row["actualOriginalNominalSubjectRole"],"requirementNotSufficiency":true,"converseNotEstablished":true,"actualSourceAttributionOnly":true})}else{Value::Null};
  scopes.push(row);
 }
 if scopes.is_empty(){return Ok(None);}
 Ok(Some(json!({"act":"source-attributed-operator-scope","actualSourceScopeRelations":[],"actualSourceConditionalPlan":Value::Null,"actualLexicalOperatorScopes":scopes,"originalSourceLanguage":model.language,"originalSourceStructureRevision":model.revision,"completeLocalSourceTokenCoverage":true,"semanticAlternativesNotResolved":true,"worldFactsAsserted":false,"externalEffectsAuthorized":false})))
}
fn signature(v:&Value)->Value{if let Some(scopes)=v["actualLexicalOperatorScopes"].as_array(){return json!(scopes.iter().map(|r|json!([r["matrixPredicateByteSpan"],r["actualOriginalAttachment"],r["actualCandidateModalForces"],r["originalContentTokenIds"],r["actualOriginalMatrixNegation"],r["actualOriginalNominalSubjectRole"]["actualRoleHead"]["originalSpan"],r["actualOriginalNominalObjectRole"]["actualRoleHead"]["originalSpan"],r["actualPotentialSubjectControllers"]])).collect::<Vec<_>>());}let r=&v["actualSourceScopeRelations"][0];json!([r["operatorKind"],r["possibleOperatorMeanings"],r["originalMainClause"]["exactContentSpan"],r["originalMainClause"]["originalPredicate"]["originalSpan"],r["originalSubordinateClause"]["exactContentSpan"],r["originalSubordinateClause"]["originalPredicate"]["originalSpan"],condition_plan::signature(&v["actualSourceConditionalPlan"])])}
pub(super) fn acquire(raw:&str,root:&str,memory:u64,c:&AtomicBool)->Result<Option<Value>,String>{
 if raw.len()>800||raw.trim_end().ends_with(['?','？']){return Ok(None);}
 let model=control_language_structure::embedded::model(memory)?;let graph=control_language_structure::analyze(model,raw,memory,c)?;let scope=control_language_structure::conceptual_roles::structural_scope(model,&graph,raw,0)?;let mut lexical_bank=control_language_structure::lexical_scope_semantics::Bank::new(memory,512);let conventional=project(raw,&scope);let lexical=conventional.is_none();let Some(mut reading)=(if lexical{lexical_scope_projection(model,&graph,raw,&mut lexical_bank,c)?}else{conventional})else{return Ok(None);};
 // Independent structural alternatives are retained, and any different
 // operator attachment or covered span prevents qualified summary.
 let lattice=control_language_structure::joint_structure::analyze_hypotheses(model,raw,4,6,memory/4,c)?;let mut alternatives=vec![];let mut unresolved=0usize;let expected=signature(&reading);
 for row in lattice["hypotheses"].as_array().into_iter().flatten(){stop(c)?;let scope=control_language_structure::conceptual_roles::structural_scope(model,&row["graph"],raw,0)?;let approved=if lexical{lexical_scope_projection(model,&row["graph"],raw,&mut lexical_bank,c)?}else{project(raw,&scope)};if let Some(r)=approved{let sig=signature(&r);if sig!=expected&&!alternatives.contains(&sig){alternatives.push(sig);}}else{unresolved+=1;}}
 reading["actualCompetingOperatorScopeSignatures"]=json!(alternatives);reading["alternativeScopeAgreement"]=json!(alternatives.is_empty());reading["unresolvedAlternativeScopeCount"]=json!(unresolved);reading["allAlternativeScopesIndependentlyResolved"]=json!(unresolved==0&&alternatives.is_empty());
 Ok(Some(json!({"meaning":reading,"actualSource":root,"sharedStructuralInterpreter":true,"attributedScopeNotRuleOrFact":true,"sourceTruthIndependentlyEstablished":false,"externalEffectsAuthorized":false})))
}
fn lexical_role_text(scope:&Value,ids:&Value)->Option<String>{
 let ids=ids.as_array()?.iter().filter_map(Value::as_u64).collect::<BTreeSet<_>>();let mut tokens=scope["originalScopeGraph"]["originalSourceTokens"].as_array()?.iter().filter(|n|id(n).is_some_and(|v|ids.contains(&v))&&n["predictedPartOfSpeech"]!="PUNCT").collect::<Vec<_>>();
 tokens.sort_by_key(|n|n["originalSpan"][0].as_u64().unwrap_or(0));let text=tokens.iter().filter_map(|n|n["originalText"].as_str()).collect::<Vec<_>>().join(" ");(!text.is_empty()).then_some(text)
}
fn lexical_source_surface(scope:&Value,language:&str)->Option<String>{
 let forces=scope["actualCandidateModalForces"].as_array()?;let [force]=forces.as_slice()else{return None;};let force=force.as_str()?;
 if scope["actualLexicalPreconditionDirection"].is_object(){
  let pre=&scope["actualLexicalPreconditionDirection"];let prerequisite=lexical_role_text(scope,&pre["actualRequiredObjectRole"]["sourceRoleScopeTokenIds"])?;let dependent=lexical_role_text(scope,&pre["actualDependentSubjectRole"]["sourceRoleScopeTokenIds"])?;
  let mut result=match language{"fr"=>format!("La source présente « {prerequisite} » comme une condition nécessaire de « {dependent} », sans établir qu’elle suffit."),"de"=>format!("Die Quelle nennt „{prerequisite}“ als notwendige Voraussetzung für „{dependent}“, nicht als hinreichende Bedingung."),_=>format!("The source identifies “{prerequisite}” as a prerequisite for “{dependent}”, not as sufficient by itself.")};
  // Separate actual conditional attachments: don't turn a guarded
  // requirement into an unconditional source law.
  if scope["originalScopeGraph"]["scopeEdges"].as_array().is_some_and(|v|v.iter().any(|e|e["actualPredictedAttachment"]=="advcl")){
   result.push_str(match language{"fr"=>" La condition d’origine reste à établir.","de"=>" Die ursprüngliche Bedingung ist weiterhin nachzuweisen.",_=>" Its original condition still needs to be established."});
  }
  return Some(result)
 }
 let content=lexical_role_text(scope,&scope["originalContentTokenIds"])?;let negative=scope["actualOriginalMatrixNegation"].as_array().is_some_and(|v|!v.is_empty());
 let label=match(language,force,negative){("fr","necessity",false)=>"obligation ou nécessité",("fr","necessity",true)=>"nécessité niée",("fr","permission",false)=>"permission déclarée",("fr","permission",true)=>"permission niée",("fr","prohibition",false)=>"interdiction déclarée",("fr","prohibition",true)=>"interdiction niée",("fr","optionality",false)=>"possibilité facultative",("fr",_,_)=>"modalité déclarée",("de","necessity",false)=>"Notwendigkeit oder Vorgabe",("de","necessity",true)=>"verneinte Notwendigkeit",("de","permission",false)=>"angegebene Erlaubnis",("de","permission",true)=>"verneinte Erlaubnis",("de","prohibition",false)=>"angegebenes Verbot",("de",_,_)=>"angegebene Modalität",(_,"necessity",false)=>"necessity or obligation",(_,"necessity",true)=>"negated necessity",(_,"permission",false)=>"reported permission",(_,"permission",true)=>"negated permission",(_,"prohibition",false)=>"reported prohibition",(_,"prohibition",true)=>"negated prohibition",(_,"optionality",false)=>"optionality",(_,"capacity",false)=>"reported capacity",(_,"possibility",false)=>"possibility",(_,"impossibility",false)=>"impossibility",_=>"reported modal scope"};
 Some(match language{"fr"=>format!("Portée de la source ({label}) : « {content} ». Le résultat n’est pas observé."),"de"=>format!("Quellenaussage ({label}): „{content}“. Das Ergebnis ist nicht beobachtet."),_=>format!("Source-described {label}: “{content}”. This is not an observed outcome.")})
}
pub(super) fn realize(composition:&Value,language:&str)->Vec<String>{
 let mut out=vec![];let mut seen=BTreeSet::new();
 for row in composition["actualAttributedOperatorScopes"].as_array().into_iter().flatten(){let m=&row["exactSourceOperatorScope"];if m["alternativeScopeAgreement"]!=true{continue;}for scope in m["actualLexicalOperatorScopes"].as_array().into_iter().flatten(){if let Some(text)=lexical_source_surface(scope,language){if seen.insert(text.clone()){out.push(text);}}if out.len()>=3{return out;}}if m["originalSourceLanguage"]!=language{continue;}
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
