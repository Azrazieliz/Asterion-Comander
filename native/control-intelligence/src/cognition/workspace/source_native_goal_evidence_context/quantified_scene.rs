//! A retained quantified question receives the same original normalized
//! scope and open-world truth projection as ordinary native reasoning.
//! Conditional source worlds contribute actual compatible members,
//! witnesses and counterexamples, never an arbitrary-binder theorem.
use super::*;
pub(super) fn normalized_readings(query:&Value)->Option<Vec<Value>>{
 if query["act"]!="scoped-quantified-query"||query["dependencyAtomsNotConjoined"]!=true{return None;}
 let rows=query["readings"].as_array()?.iter().map(|r|crate::cognition::workspace::open_dialogue::normalized_quantified_source_scope(r).ok()).collect::<Option<Vec<_>>>()?;
 (!rows.is_empty()).then_some(rows)
}
pub(super) struct ResultSet{pub worlds:Vec<Value>,pub proof_ids:BTreeSet<String>,pub refs:Vec<Value>,pub roots:BTreeSet<String>,pub complete:bool}
fn coherent(c:&Check)->bool{!c.support.is_empty()&&c.oppose.is_empty()&&!c.contested}
fn contradictory(c:&Check)->bool{c.contested||!c.support.is_empty()&&!c.oppose.is_empty()}
pub(super) fn evaluate(s:&Interaction,live:&Live,docs:&Docs,scene:&Value,query:&Value,names:&Names,worlds:&[String],candidates:&BTreeMap<(String,usize),Vec<Candidate>>,proof_index:&BTreeMap<String,&Candidate>,work:&mut u64,memory:u64,c:&AtomicBool)->Result<Option<ResultSet>,String>{
 let Some(readings)=normalized_readings(query)else{return Ok(None);};
 let mut result=ResultSet{worlds:vec![],proof_ids:BTreeSet::new(),refs:vec![],roots:BTreeSet::new(),complete:true};let mut remaining=worlds.len().saturating_mul(readings.len()).max(1)as u64;
 for world in worlds{let mut outcomes=vec![];let mut world_complete=true;for reading in &readings{stop(c)?;
  let mut local=*work/remaining;remaining=remaining.saturating_sub(1).max(1);let before=local;if local==0{result.complete=false;world_complete=false;continue;}
  let Some(binder)=reading["boundVariable"].as_str()else{return Ok(None);};let Some(operator)=reading["operator"].as_str()else{return Ok(None);};let outer=reading["outerNegation"]==true;
  let restriction:Vec<Atom>=match serde_json::from_value(reading["restriction"].clone()){Ok(v)=>v,Err(_)=>return Ok(None)};let conclusion:Atom=match serde_json::from_value(reading["conclusion"].clone()){Ok(v)=>v,Err(_)=>return Ok(None)};
  if reading["temporalScope"]["past"]==true&&s.time.is_none(){outcomes.push(json!({"actualOriginalNormalizedQuantifiedScope":reading,"status":"unknown","actualOriginalTemporalScopeUnresolved":true,"actualKnownDomainMembers":[],"actualConditionalWitnessMembers":[],"actualConditionalCounterexampleMembers":[],"actualContestedMembers":[],"actualKnownDomainMemberSurfaces":[],"actualConditionalWitnessSurfaces":[],"actualConditionalCounterexampleSurfaces":[],"actualContestedMemberSurfaces":[],"actualNoArbitraryBinderProof":true,"absenceIsFalse":false}));*work=work.saturating_sub(1);continue;}
  let conditions=restriction.iter().chain(std::iter::once(&conclusion)).enumerate().map(|(i,a)|Condition{identity:hash(&json!([reading,i,a])),atom:a.clone(),kind:(if i<restriction.len(){"original-quantified-restriction"}else{"original-quantified-conclusion"}).into()}).collect::<Vec<_>>();
  let(states,finished)=analyze_world(scene,names,&conditions,world,candidates,&mut local,memory/(worlds.len().saturating_mul(readings.len()).max(1)as u64),c)?;*work=work.saturating_sub(before.saturating_sub(local));world_complete&=finished;result.complete&=finished;
  let(mut domain,mut affirmative,mut contrary,mut contests)=(BTreeMap::<String,Value>::new(),BTreeMap::<String,Value>::new(),BTreeMap::<String,Value>::new(),BTreeMap::<String,Value>::new());
  let(mut domain_surfaces,mut witness_surfaces,mut contrary_surfaces,mut contest_surfaces)=(BTreeSet::<String>::new(),BTreeSet::<String>::new(),BTreeSet::<String>::new(),BTreeSet::<String>::new());let mut proof_rows=vec![];
  for state in states{stop(c)?;if state.checks.len()!=conditions.len(){world_complete=false;result.complete=false;continue;}let bound=state.binding.variables.get(binder);let restrictive=&state.checks[..restriction.len()];let conclusion_proof=&state.checks[restriction.len()];let matching=restrictive.iter().all(coherent)&&bound.is_some();let disputed_domain=restrictive.iter().any(contradictory)&&restrictive.iter().all(|c|!c.support.is_empty());let disputed_conclusion=matching&&contradictory(conclusion_proof);
   if let Some(member)=bound{let key=member.to_string();if matching{domain.insert(key.clone(),member.clone());domain_surfaces.insert(source_value(s,scene,live,docs,member,&mut result.refs));
    if coherent(conclusion_proof){affirmative.insert(key.clone(),member.clone());witness_surfaces.insert(source_value(s,scene,live,docs,member,&mut result.refs));}
    if !conclusion_proof.oppose.is_empty()&&!conclusion_proof.contested&&conclusion_proof.support.is_empty(){contrary.insert(key.clone(),member.clone());contrary_surfaces.insert(source_value(s,scene,live,docs,member,&mut result.refs));}
   }
   if disputed_domain||disputed_conclusion{contests.insert(key,member.clone());contest_surfaces.insert(source_value(s,scene,live,docs,member,&mut result.refs));}}
   let mut checks=vec![];for (condition,check)in conditions.iter().zip(&state.checks){let mut ids=vec![];for id in check.support.iter().chain(&check.oppose){if let Some(p)=proof_index.get(id){result.proof_ids.insert(id.clone());result.roots.extend(p.roots.iter().cloned());result.refs.extend(p.refs.iter().cloned());ids.push(id.clone());}}checks.push(json!({"actualOriginalQuantifierCondition":condition.atom,"actualOriginalScopeRole":condition.kind,"actualConditionalSupport":check.state(),"actualExactConditionalSourceProofIds":ids,"actualPositiveSourceProofs":check.support,"actualContrarySourceProofs":check.oppose}));}
   for key in &state.binding.role_witnesses{if let Some(refs)=names.proof_refs.get(key){result.refs.extend(refs.iter().cloned());}}
   proof_rows.push(json!({"actualSameQuantifiedVariableAssignment":state.binding.variables,"actualSameNamedSourceRoleBindings":state.binding.references,"actualSourceRoleWitnesses":state.binding.role_witnesses,"actualOriginalQuantifierConditions":checks,"actualRestrictedDomainMemberConditionallyEstablished":matching,"actualRestrictionOrConclusionContested":disputed_domain||disputed_conclusion,"actualSourceMemberNotPhysicalIdentity":true}));
  }
  let status=crate::cognition::workspace::open_dialogue::quantified_support_status(operator,outer,false,!affirmative.is_empty(),!contrary.is_empty(),!contests.is_empty()).unwrap_or("unknown");
  outcomes.push(json!({"actualOriginalNormalizedQuantifiedScope":reading,"status":status,"actualAllOriginalConditionsWithinSourceWorldEvaluated":finished,"actualKnownDomainMembers":domain.into_values().collect::<Vec<_>>(),"actualConditionalWitnessMembers":affirmative.into_values().collect::<Vec<_>>(),"actualConditionalCounterexampleMembers":contrary.into_values().collect::<Vec<_>>(),"actualContestedMembers":contests.into_values().collect::<Vec<_>>(),"actualKnownDomainMemberSurfaces":domain_surfaces,"actualConditionalWitnessSurfaces":witness_surfaces,"actualConditionalCounterexampleSurfaces":contrary_surfaces,"actualContestedMemberSurfaces":contest_surfaces,"actualOriginalJointQuantifierProofs":proof_rows,"actualNoArbitraryBinderProof":true,"actualKnownDomainNotExhaustive":true,"absenceIsFalse":false}));
 }
 let statuses=outcomes.iter().filter_map(|r|r["status"].as_str()).collect::<BTreeSet<_>>();let invariant=outcomes.len()==readings.len()&&statuses.len()==1;
 let status=if invariant{match *statuses.first().unwrap_or(&"unknown"){"supported"=>"conditionally-source-supported","refuted"=>"conditionally-source-opposed","inconsistent"=>"conditional-source-conflict",_=>"source-evidence-unresolved"}}else{"competing-conditional-source-quantifier-interpretations"};
 let material=outcomes.iter().map(|r|json!([r["actualOriginalNormalizedQuantifiedScope"]["operator"],r["actualOriginalNormalizedQuantifiedScope"]["outerNegation"],r["status"],r["actualKnownDomainMemberSurfaces"],r["actualConditionalWitnessSurfaces"],r["actualConditionalCounterexampleSurfaces"],r["actualContestedMemberSurfaces"]]).to_string()).collect::<BTreeSet<_>>();
 result.worlds.push(json!({"actualSourceWorldIdentity":world,"actualConditionalSourceOutcome":status,"actualAllOriginalQuantifiedReadingsEvaluatedInSourceWorld":world_complete&&outcomes.len()==readings.len(),"actualOriginalQuantifierOutcomeInvariantAcrossReadings":invariant,"actualIndependentQuantifiedReadingOutcomes":outcomes,"actualMaterialSourceQuantifierOutcome":material,"actualNoObservedDomainPromotedToUniversalProof":true,"actualOuterQuantifierNegationPreserved":true}));
 }
 Ok(Some(result))
}
pub(super) fn body(s:&Interaction,worlds:&[Value])->Option<String>{
 let lang=s.language.as_str();let mut phrases=BTreeSet::<String>::new();let mut useful=false;
 for world in worlds{for row in world["actualIndependentQuantifiedReadingOutcomes"].as_array().into_iter().flatten(){
  let status=row["status"].as_str()?;let domain=row["actualKnownDomainMemberSurfaces"].as_array()?.iter().filter_map(Value::as_str).collect::<Vec<_>>();let witnesses=row["actualConditionalWitnessSurfaces"].as_array()?.iter().filter_map(Value::as_str).collect::<Vec<_>>();let contrary=row["actualConditionalCounterexampleSurfaces"].as_array()?.iter().filter_map(Value::as_str).collect::<Vec<_>>();let contested=row["actualContestedMemberSurfaces"].as_array()?.iter().filter_map(Value::as_str).collect::<Vec<_>>();
  useful|=!domain.is_empty()||!contested.is_empty()||status!="unknown";
  let status=match status{"supported"=>"conditionally-source-supported","refuted"=>"conditionally-source-opposed","inconsistent"=>"conditional-source-conflict",_=>"source-evidence-unresolved"};let mut text=localized_status(lang,status).to_owned();let universal=row["actualOriginalNormalizedQuantifiedScope"]["operator"]=="universal";
  let contrary_label=match(lang,universal){("fr",true)=>"contre-exemples",("de",true)=>"Gegenbeispiele",("ja",true)=>"反例",(_,true)=>"counterexamples",("fr",false)=>"membres étayant la conclusion contraire",("de",false)=>"Mitglieder mit gestützter Gegenaussage",("ja",false)=>"反対の結論を支持する対象",(_,false)=>"members supporting the contrary conclusion"};
  for(label,values)in [(match lang{"fr"=>"membres observés","de"=>"beobachtete Mitglieder","ja"=>"観察された該当対象",_=>"observed members"},domain),(match lang{"fr"=>"exemples étayés","de"=>"gestützte Beispiele","ja"=>"根拠のある例",_=>"supported examples"},witnesses),(contrary_label,contrary),(match lang{"fr"=>"membres contestés","de"=>"strittige Mitglieder","ja"=>"根拠が対立する対象",_=>"contested members"},contested)]{if !values.is_empty(){text.push_str(&format!("; {label}: {}",values.join(", ")));}}
  phrases.insert(text);
 }}
 if !useful||phrases.is_empty(){return None;}let body=phrases.into_iter().collect::<Vec<_>>().join(" / ");
 Some(match lang{"fr"=>format!("D’après les interprétations de la source : {body}. Ces observations ne constituent pas une population exhaustive ni une preuve universelle."),"de"=>format!("Nach den Quellendeutungen: {body}. Die Beobachtungen sind keine vollständige Population und kein universeller Beweis."),"ja"=>format!("資料の解釈に基づく結果：{body}。観察した対象は全数でも普遍的な証明でもありません。"),_=>format!("From the reviewed source interpretations: {body}. These observations are neither an exhaustive population nor a universal proof.")})
}
