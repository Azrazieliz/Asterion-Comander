//! Acquire a new relational operator from exact owner-admitted source,
//! derive its typed argument binding from an original constructive objective,
//! and retain reusable executable semantics rather than a named operator list.
use super::{digest,nonempty,repository};use serde_json::{json,Value};use std::{collections::BTreeMap,sync::atomic::{AtomicBool,Ordering}};
fn words(source:&str)->Vec<String>{source.split(|c:char|!c.is_alphanumeric()&&c!='_').filter(|v|!v.is_empty()).map(str::to_lowercase).collect()}
pub(super) fn derive(q:&Value,memory:u64,cancel:&AtomicBool)->Result<Value,String>{
 let objective=nonempty(q,"objective")?;let source=nonempty(q,"sourceRoot")?;let w=words(&objective);
 let Some(action)=w.iter().position(|v|matches!(v.as_str(),"assign"|"allocate"|"choose"))else{return Ok(json!({"complete":false,"reason":"original finite constructive assignment role unresolved"}));};
 if !w.iter().any(|t|matches!(t.as_str(),"assigned"|"allocation"|"assign")){return Ok(json!({"complete":false,"reason":"original assigned value binding unresolved"}));}
 let entries=q["entries"].as_array().ok_or("E_SOURCE: original reviewed mechanism source entries")?;
 let mut linked_candidates=vec![];
 for entry in entries{
  if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: original relational source acquisition".into());}
  let symbol=entry["symbol"].as_str().unwrap_or("").to_lowercase();
  if symbol.is_empty()||!w.contains(&symbol){continue;}
  let linked=match repository::import(&json!({"snapshot":q["snapshot"],"entry":entry,"grant":{"memoryBytes":memory}}),cancel){
   Ok(v)=>v,Err(error)if error.starts_with("E_RESOURCE")||error.starts_with("E_CANCELLED")=>return Err(error),Err(_)=>continue};
  let binding=&linked["originalEntryBinding"];
  let returns_boolean=binding["returnProjection"]=="boolean"||matches!(binding["returnType"].as_str(),Some("Boolean"|"boolean"));
  if !returns_boolean{continue;}
  let projection=match entry["language"].as_str(){
   Some("rust")=>super::rust_repository::validate_inputs(&q["snapshot"],entry,std::iter::empty::<&Value>()).and_then(|p|super::source_projection::rust(&p)),
   Some("java")=>super::source_projection::java(binding),
   _=>Ok(binding["inputProjection"].clone()),
  };
  if let Ok(projection)=projection{if super::source_projection::validate(&projection).is_ok(){linked_candidates.push((entry.clone(),linked,projection));}}
 }
 if linked_candidates.len()!=1{return Ok(json!({"complete":false,"reason":"original objective does not identify a unique source-grounded typed boolean predicate","sourceCandidates":linked_candidates.iter().map(|(entry,_,_)|entry).collect::<Vec<_>>()}));}
 let (entry,linked,projection)=linked_candidates.pop().unwrap();
 let fields=projection["shape"]["fields"].as_object().ok_or("E_SOURCE: original predicate argument fields")?;
 let unmatched=fields.keys().filter(|name|!w.contains(&name.to_lowercase())).cloned().collect::<Vec<_>>();
 // The original statement identifies named source arguments. An unambiguous
 // remaining argument is a reviewable assigned-value binding, not a guessed
 // external function or a manually added domain operator.
 if unmatched.len()!=1||fields.len()<2{return Ok(json!({"complete":false,"reason":"original typed predicate arguments do not have a unique source-derived assigned-value correspondence","unresolvedArguments":unmatched}));}
 let assigned=unmatched[0].clone();let argument_bindings=fields.keys().map(|name|if *name==assigned{json!({"parameter":name,"kind":"assigned-value","variableField":"id"})}else{json!({"parameter":name,"kind":"row-value","field":name})}).collect::<Vec<_>>();
 let label=w[action+1..].iter().skip_while(|v|matches!(v.as_str(),"every"|"each"|"all"|"a"|"an"|"the")).take_while(|v|!matches!(v.as_str(),"a"|"an"|"to"|"one"|"allowed"|"from"|"and"|"with")).take(4).cloned().collect::<Vec<_>>().join(" ");
 let source_row=json!({"sourceRoot":source,"span":[0,objective.len()],"text":objective});let requirement=digest("control.mechanism.owned-predicate.requirement",&source_row)?;
 let relation_field=format!("relation_{}",entry["symbol"].as_str().unwrap());
 let identity=json!({"entry":entry,"snapshotDigest":linked["snapshotDigest"],"closureDigest":linked["closureDigest"],"programDigest":linked["programDigest"],"sourceClosure":linked["sourceClosure"]});
 let samples=super::repository_probes::typed_input_samples(&projection,&linked["program"],memory,cancel)?;
 Ok(json!({"schema":"asterion.control.constructive-relational-contract/1","complete":true,"fullOriginalObjectiveInterpreted":false,"scope":"original source-grounded constructive mechanism; not complete general application",
  "sourceClauses":[{"id":requirement,"source":source_row}],"originalDomainLabel":label,"domainMode":"explicit-domains","mapping":{"variables":"variables","relationRows":argument_bindings},
  "predicates":[{"quantifier":"owned-program-relation","relationField":relation_field,"sourceRequirement":requirement,"argumentBindings":argument_bindings,"program":linked["program"],"inputProjection":projection,"sourceIdentity":identity,"assignedParameter":assigned}],
  "assumptions":[{"sourceRequirement":requirement,"proposal":"use the unique original predicate's unbound typed argument as the assigned value, named original arguments as source row values","originalRequirement":false}],
  "sourceInputSamples":samples,"originalAlgorithmProvidedByOwner":false,"sourcePredicateAcquiredNotInvented":true}))
}
pub(super) fn original_predicate(program:&Value,input:&Value,cancel:&AtomicBool)->Result<bool,String>{
 let mut vm=crate::cognition::continuation::start(program,input)?;
 loop{
  let result=crate::cognition::continuation::resume(&vm,&json!({"steps":16384,"memoryBytes":128<<20}),cancel)?;
  match result["state"].as_str(){Some("completed")=>return result["result"].as_bool().ok_or("E_TYPE: actual original predicate did not return bool".into()),
    Some("suspended")=>{if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: original predicate observation".into());}
      let kind=result["blocker"]["kind"].as_str().unwrap_or("");if !matches!(kind,"renewable-step-grant"|"work-grant"|""){return Err(format!("E_RESOURCE: original source predicate evaluation {kind}"));}vm=result["checkpoint"].clone();},
    _=>return Err("E_SOURCE: original predicate computation unresolved".into())}
 }
}
pub(super) fn evaluate(predicate:&Value,input:&Value,cancel:&AtomicBool)->Result<bool,String>{
 if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: original predicate evaluation".into());}
 if let Some(expression)=predicate.get("originalSemanticExpression"){super::mechanism_semantic_expression::evaluate(expression,input)}
 else{original_predicate(&predicate["program"],input,cancel)}
}
pub(super) fn bound_input(predicate:&Value,row:&Value,assignment:&BTreeMap<String,Value>)->Result<Value,String>{
 let mut input=serde_json::Map::new();for binding in predicate["argumentBindings"].as_array().ok_or("E_SOURCE: original typed argument binding")?{
  let name=binding["parameter"].as_str().ok_or("E_SOURCE: original named parameter")?;
  let value=if binding["kind"]=="assigned-value"{let field=binding["variableField"].as_str().unwrap();assignment.get(&row[field].to_string()).ok_or("E_SOURCE: original related assignment absent")?.clone()}
  else{row[binding["field"].as_str().unwrap()].clone()};
  input.insert(name.to_owned(),value);
 }
 let input=Value::Object(input);if !super::source_projection::matches(&predicate["inputProjection"],&input)?{return Err("E_TYPE: source predicate projected input differs from original signature".into());}Ok(input)
}
pub(super) fn prospective(contract:&Value,cancel:&AtomicBool)->Result<Vec<Value>,String>{
 let predicate=&contract["predicates"][0];let assigned=predicate["assignedParameter"].as_str().ok_or("E_SOURCE: assigned source parameter")?;
 let field=predicate["relationField"].as_str().ok_or("E_SOURCE: acquired relation field")?;
 let samples=contract["sourceInputSamples"].as_array().ok_or("E_SOURCE: source-specific typed input cases")?;
 // Recover actual original predicate behavior from source-derived examples,
 // then construct multi-variable problems with known feasible/contradictory
 // domains. This is original source behavior, not independently labeled intent.
 let mut positives=vec![];let mut negatives=vec![];
 for input in samples{
  if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: source-specific prospective mechanism cases".into());}
  let observed=evaluate(predicate,input,cancel)?;
  if observed{positives.push(input.clone());}else{negatives.push(input.clone());}
 }
 if positives.is_empty()||negatives.is_empty(){return Err("E_EVIDENCE: original Boolean relation did not cover both observed outcomes".into());}
 let mut result=vec![];
 // Source-specific case roots retain actual original scalar inputs.
 for ordinal in 0..10{
  let selected=match ordinal{2|4|7=>&negatives,_=>&positives};
  let count=if ordinal>=8{4}else{2};
  let mut variables=vec![];let mut rows=vec![];
  for i in 0..count{let observation=&selected[(ordinal*3+i*5)%selected.len()];let id=format!("source_member_{ordinal}_{i}");
   let mut row=serde_json::Map::new();row.insert("id".into(),json!(id));for b in predicate["argumentBindings"].as_array().unwrap().iter().filter(|b|b["kind"]=="row-value"){let key=b["field"].as_str().unwrap();row.insert(key.into(),observation[key].clone());}
   rows.push(Value::Object(row));
   let mut domain=vec![observation[assigned].clone()];
   if matches!(ordinal,1|3|5|8|9){for extra in [positives.first().unwrap(),negatives.first().unwrap()]{if !domain.contains(&extra[assigned]){domain.push(extra[assigned].clone());}}}
   variables.push(json!({"id":id,"domain":domain}));
  }
  if ordinal==6{rows[0]["id"]=json!("unbound-source-variable");}
  let mut problem=json!({"variables":variables,(field):rows});
  // Generate interacting source-expression and cross-member scenarios.
  // They deliberately include constrained/unconstrained, competing,
  // cyclic, self-referential, and chain-shaped relationship observations.
  for (j,p) in contract["predicates"].as_array().unwrap().iter().skip(1).enumerate(){
   if p["quantifier"]!="all-input-relation-rows"{return Err("E_SOURCE: unsupported composed original relation".into());}
   let other=p["relationField"].as_str().ok_or("E_SOURCE: composed relation field")?;
   let ids=problem["variables"].as_array().unwrap().iter().map(|v|v["id"].clone()).collect::<Vec<_>>();
   let edge=|a:usize,b:usize|json!({"left":ids[a],"right":ids[b]});
   let relations=if ordinal==0{vec![]}else if ordinal==7{vec![edge(0,0)]}else if ordinal==4{vec![json!({"left":ids[0],"right":"unbound-source-variable"})]}
       else if ordinal>=8{(0..count-1).filter(|i|(i+j+ordinal)%2==0||j==0).map(|i|if j%2==0{edge(i,i+1)}else{edge(i+1,i)}).collect()}
       else if ordinal==2{vec![edge(0,1),edge(1,0)]}else{vec![edge(j%2,(j+1)%2)]};
   problem[other]=json!(relations);
  }
  let expected=super::mechanism_invention::oracle(contract,&problem,cancel)?;
  result.push(json!({"id":digest("control.mechanism.owned-predicate-case",&json!({"source":predicate["sourceIdentity"],"ordinal":ordinal,"problem":problem}))?,"input":problem,"expectedSatisfiable":expected,"partition":if matches!(ordinal,0|1|2|3){"fit"}else if matches!(ordinal,4|5|8){"candidate-selection"}else{"final-evaluation"},"origin":if predicate.get("originalSemanticExpression").is_some(){"automatically derived original typed expression input cases assessed by separate semantic evaluator; not independently authored original intent"}else{"automatically composed actual source-observed typed predicate inputs; not independently authored original intent"},"independentlyAuthored":false}));
 }
 Ok(result)
}
