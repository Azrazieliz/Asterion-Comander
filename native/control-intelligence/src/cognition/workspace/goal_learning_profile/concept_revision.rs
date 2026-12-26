//! Value-free revision of a contested concept scope from current independent
//! support and contradiction witnesses. A restriction is fitted without
//! evaluation labels, then evaluated on a frozen source-hash partition.
use super::*;
fn structural_shape(v:&Value,depth:usize)->Value{if depth>5{return json!("nested");}match v{
 Value::Object(o)=>{let mut items=o.values().map(|x|structural_shape(x,depth+1)).collect::<Vec<_>>();items.sort_by_key(Value::to_string);items.truncate(64);json!({"objectChildren":items})},
 Value::Array(a)=>{let shapes=a.iter().take(128).map(|v|structural_shape(v,depth+1).to_string()).collect::<BTreeSet<_>>();json!({"collectionItemShapes":shapes,"empty":a.is_empty()})},
 Value::String(_)=>json!("string"),Value::Number(_)=>json!("number"),Value::Bool(_)=>json!("boolean"),Value::Null=>json!("null")}}
/// Context features exclude relation truth, count of satisfied cases, exact
/// identity values, source ids, path labels, and external/generated outcomes.
pub(super) fn descriptors(row:&Value,evidence:&Value)->Value{
 let mut out=serde_json::Map::new();if let Some(kind)=row["sourceKind"].as_str().filter(|v|v.len()<=128){out.insert("sourceObservationKind".into(),json!(kind));}
 if let Some(raw)=row["sourceJson"].as_str(){if let Ok(v)=serde_json::from_str::<Value>(raw){out.insert("anonymousSourceStructure".into(),json!(sha(&structural_shape(&v,0).to_string())));}}
 for key in ["firstRoleObservationProfile","secondRoleObservationProfile","conditionalSourceCorrespondenceOnly","observationOrderOnly"]{let v=&evidence[key];if v.is_boolean()||v.as_str().is_some_and(|x|x.len()<128){out.insert(key.into(),v.clone());}}
 Value::Object(out)
}
fn heldout(pin:&str)->bool{pin.as_bytes().first().and_then(|b|(*b as char).to_digit(16)).is_some_and(|n|n%3==0)}
fn support(row:&Value)->bool{row["state"]=="supported-on-current-observations"}
fn evaluate(rows:&[&Value],name:&str,value:&Value)->(usize,usize,usize,usize){let(mut tp,mut tn,mut fp,mut fn_)=(0,0,0,0);for r in rows{let predicted=&r["valueFreeContextDescriptors"][name]==value;match(predicted,support(r)){(true,true)=>tp+=1,(false,false)=>tn+=1,(true,false)=>fp+=1,(false,true)=>fn_+=1}}(tp,tn,fp,fn_)}
/// A candidate restriction must distinguish independently observed support
/// and counterexamples across both disjoint fit and heldout partitions.
/// Missing features are unknown, not negative evidence; use only complete
/// comparable descriptors. The result remains a proposal, not activation.
pub(super) fn propose(rows:&[&Value])->Value{
 let mut fit=Vec::new();let mut evaluation=Vec::new();let mut seen=BTreeSet::<String>::new();for row in rows{let Some(pin)=row["currentSourceSha256"].as_str()else{continue;};let witnesses=row["currentIndependentWitnessPins"].as_array().into_iter().flatten().filter_map(Value::as_str).collect::<BTreeSet<_>>();if witnesses.is_empty()||witnesses.iter().any(|w|seen.contains(*w)){continue;}seen.extend(witnesses.into_iter().map(str::to_owned));if heldout(pin){evaluation.push(*row);}else{fit.push(*row);}}
 if fit.iter().filter(|r|support(r)).count()<2||fit.iter().filter(|r|!support(r)).count()<2||evaluation.iter().all(|r|support(r))||evaluation.iter().all(|r|!support(r)){return json!({"state":"independent-contrasting-context-observations-needed","fitObservationCount":fit.len(),"independentEvaluationObservationCount":evaluation.len(),"proposedRestrictionActivated":false});}
 let mut candidates=BTreeMap::<String,BTreeSet<String>>::new();for row in fit.iter().filter(|r|support(r)){for(k,v)in row["valueFreeContextDescriptors"].as_object().into_iter().flatten(){candidates.entry(k.clone()).or_default().insert(v.to_string());}}
 let mut frozen=Vec::new();for(key,values)in candidates{if fit.iter().any(|r|r["valueFreeContextDescriptors"].get(&key).is_none()){continue;}for raw in values{let Ok(value)=serde_json::from_str::<Value>(&raw)else{continue;};let(tp,tn,fp,fn_)=evaluate(&fit,&key,&value);if tp>=2&&tn>=2&&fp==0&&fn_==0{frozen.push((key.clone(),value,tp,tn));}}}
 let mut proposals=Vec::new();for(key,value,fit_positive,fit_negative)in frozen{if evaluation.iter().any(|r|r["valueFreeContextDescriptors"].get(&key).is_none()){continue;}let(tp,tn,fp,fn_)=evaluate(&evaluation,&key,&value);let passed=tp>0&&tn>0&&fp==0&&fn_==0;
  proposals.push(json!({"restriction": {"observedContextDescriptor":key,"requiredAbstractContextValue":value},"fitSupportingSources":fit_positive,"fitContrarySourcesExcluded":fit_negative,"freshIndependentSupportingSources":tp,"freshIndependentContrarySourcesExcluded":tn,"freshIncorrectInclusionCount":fp,"freshIncorrectExclusionCount":fn_,"sourceDisjointRestrictionAssessmentPassed":passed,"state":if passed{"candidate-observed-scope-restriction"}else{"fresh-contrasting-source-rejects-restriction"},"proposedRestrictionActivated":false}));}
 let body=json!({"state":if proposals.iter().any(|p|p["sourceDisjointRestrictionAssessmentPassed"]==true){"independently-observed-narrower-concept-scope-proposed"}else{"concept-scope-revision-unresolved"},"candidateRestrictions":proposals,"fitSourcePins":fit.iter().map(|r|&r["currentSourceSha256"]).collect::<Vec<_>>(),"independentEvaluationSourcePins":evaluation.iter().map(|r|&r["currentSourceSha256"]).collect::<Vec<_>>(),"historicalValuesReused":false,"proposedRestrictionActivated":false,"externalEffectsAuthorized":false});json!({"body":body,"digest":sha(&body.to_string())})
}
#[cfg(test)]
mod tests{use super::*;#[test]fn scope_restriction_requires_fresh_contrasting_sources(){let rows=[("1a",true,"ordered"),("2b",true,"ordered"),("4c",false,"unordered"),("5d",false,"unordered"),("0e",true,"ordered"),("3f",false,"unordered")].iter().map(|(pin,yes,context)|json!({"currentSourceSha256":pin,"currentIndependentWitnessPins":[pin],"state":if *yes{"supported-on-current-observations"}else{"contradicted-on-current-observations"},"valueFreeContextDescriptors":{"context":context}})).collect::<Vec<_>>();let refs=rows.iter().collect::<Vec<_>>();let result=propose(&refs);assert_eq!(result["body"]["candidateRestrictions"][0]["sourceDisjointRestrictionAssessmentPassed"],true);assert_eq!(result["body"]["proposedRestrictionActivated"],false);}}
