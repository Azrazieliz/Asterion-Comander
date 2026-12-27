//! Typed source experiments reuse the same native connected rule induction
//! and frozen held comparison as project source learning. The Lab host
//! presents only its explicitly reviewed construction original bytes before
//! the cursor freezes all viable conditional explanations; held bytes are
//! accepted only in the distinct evaluation phase.
use super::{R,hash,suspended,abstain,t};
use serde_json::{json,Value};use std::collections::{BTreeMap,BTreeSet};
use std::sync::atomic::{AtomicBool,Ordering};
fn stop(c:&AtomicBool)->R<()>{if c.load(Ordering::Acquire){Err("E_CANCELLED: native typed original experiment".into())}else{Ok(())}}
fn esc(p:&str)->String{p.replace('~',"~0").replace('/',"~1")}
fn locate(v:&Value,p:&str,found:&mut BTreeMap<(String,usize),Vec<String>>,depth:usize,budget:&mut usize)->R<()>{
 if *budget==0{return Err("E_RESOURCE: original typed experiment record search extent".into());}*budget-=1;if depth>10{return Ok(());}
 if let Some(o)=v.as_object(){if o.len()==3&&v["id"].is_string()&&v["facts"].is_array()&&v["outcome"].is_object(){if let(Some(pred),Some(args))=(v["outcome"]["predicate"].as_str(),v["outcome"].get("arguments").or_else(||v["outcome"].get("args")).and_then(Value::as_array)){found.entry((pred.into(),args.len())).or_default().push(p.into());return Ok(());}}
 for(k,x)in o{locate(x,&format!("{p}/{}",esc(k)),found,depth+1,budget)?;}
 }else if let Some(a)=v.as_array(){for(i,x)in a.iter().enumerate(){locate(x,&format!("{p}/{i}"),found,depth+1,budget)?;}}Ok(())
}
fn selected<'a>(q:&'a Value,s:&Value,role:&str)->R<Vec<(Value,&'a str)>>{
 if q["sourceRole"]!=role{return Err("E_SCOPE: exact source role for private typed experiment".into());}let key=format!("{role}Sources");
 let originals=q["originals"].as_array().ok_or("E_SCOPE: selected typed experiment source originals")?;
 let scopes=s[key.as_str()].as_array().cloned().unwrap_or_else(||vec![s[role].clone()]);
 if originals.len()!=scopes.len()||originals.is_empty()||originals.len()>8{return Err("E_SCOPE: exact bounded original typed experiment partitions".into());}
 let mut out=Vec::new();for(scope,original)in scopes.into_iter().zip(originals){
  let raw=t(original,"text")?;if raw.len()>512*1024||original["sourceRoot"]!=scope["sourceRoot"]||original["sourceRevision"]!=scope["sourceRevision"]||scope["sourceSha256"]!=hash(raw){return Err("E_INTEGRITY: original typed experimental source bytes changed".into());}out.push((scope,raw));}Ok(out)
}
fn groups(original:&[(Value,&str)],partition:&str,c:&AtomicBool)->R<BTreeMap<(String,usize),Vec<Value>>>{
 let mut groups=BTreeMap::<(String,usize),Vec<Value>>::new();for(scope,text)in original{stop(c)?;let doc=serde_json::from_str::<Value>(text).map_err(|_|"E_TYPE: actual original typed relation source must be JSON")?;let mut found=BTreeMap::new();locate(&doc,"",&mut found,0,&mut 16_000)?;
 for(target,pointers)in found{if pointers.is_empty(){continue;}groups.entry(target).or_default().push(json!({"sourceRoot":scope["sourceRoot"],"sourceSha256":scope["sourceSha256"],"sourceScopeDigest":scope["scopeDigest"],"originalText":text,"recordPointers":pointers,"partition":partition,"originalIndependentWitnessSha256s":[scope["sourceSha256"]]}));}}
 Ok(groups)
}
fn identities(sources:&[Value])->Vec<Value>{sources.iter().map(|r|{let mut p=r.clone();p.as_object_mut().expect("native relational source row").remove("originalText");p}).collect()}
fn words(s:&str)->BTreeSet<String>{s.split(|c:char|!c.is_alphanumeric()).filter(|x|x.len()>1).map(str::to_lowercase).collect()}
pub(super) fn construction(q:&Value,s:&Value,trial:&str,grant:&Value,c:&AtomicBool)->R<Value>{
 let originals=selected(q,s,"construction")?;if originals.len()<2{return Ok(abstain("independently qualified typed scientific mechanisms require at least two separately selected construction originals and a separate blind original",json!({"actualConstructionOriginalCount":originals.len()})));}
 let all=groups(&originals,"fit",c)?;let objective=t(s,"objective")?;let terms=words(objective);let explicit=all.keys().filter(|(p,_)|!words(p).is_disjoint(&terms)).cloned().collect::<BTreeSet<_>>();
 let mut ranked=all.into_iter().collect::<Vec<_>>();ranked.sort_by_key(|(target,_)|!explicit.contains(target));let mut pending=Vec::new();let mut unresolved=Vec::new();for(target,sources)in ranked{stop(c)?;if sources.len()<2{unresolved.push(json!({"target":target,"actualConstructionSourceCount":sources.len(),"additionalOriginalConstructionSourceRequired":true}));continue;}pending.push(json!({"target":target,"sources":sources}));}
 advance_construction(json!({"phase":"relational-fit","trial":trial,"remainingFitGroups":pending,"frozenTypedAlternatives":[],"pendingFitCheckpoint":null,"actualUnresolvedConstructionRoles":unresolved,"heldOutcomesOpened":false}),grant,c)
}
pub(super) fn advance_construction(mut v:Value,grant:&Value,c:&AtomicBool)->R<Value>{
 stop(c)?;
 if let Some(group)=v["remainingFitGroups"].as_array().and_then(|a|a.first()).cloned(){
  let target=&group["target"];let request=if v["pendingFitCheckpoint"].is_null(){json!({"relationalSources":group["sources"],"grant":grant})}else{json!({"checkpoint":v["pendingFitCheckpoint"],"grant":grant})};
  let report=match super::super::semantic::freeze_relational_hypotheses(&request,c){Ok(r)=>r,Err(e)if e.starts_with("E_EVALUATION:")||e.starts_with("E_INPUT:")||e.starts_with("E_RESOURCE:")=>json!({"state":"source-study-unresolved","reason":e}),Err(e)=>return Err(e)};
  if report["state"]=="source-search-resource-suspended"{v["pendingFitCheckpoint"]=report["checkpoint"].clone();return suspended(&v,"none");}
  if report["state"]=="source-relational-hypotheses-frozen"{let source_ids=identities(group["sources"].as_array().ok_or("E_INTEGRITY: original fit groups")?);v["frozenTypedAlternatives"].as_array_mut().ok_or("E_INTEGRITY: frozen typed alternatives")?.push(json!({"target":target,"frozen":report["frozen"],"fitSourceIdentities":source_ids}));}
  else{v["actualUnresolvedConstructionRoles"].as_array_mut().ok_or("E_INTEGRITY: unresolved fit roles")?.push(json!({"target":target,"actualSourceFitReport":report}));}
  v["pendingFitCheckpoint"]=Value::Null;v["remainingFitGroups"].as_array_mut().ok_or("E_INTEGRITY: remaining fit groups")?.remove(0);
 }
 if v["remainingFitGroups"].as_array().is_some_and(|a|!a.is_empty()){return suspended(&v,"none");}
 let frozen=v["frozenTypedAlternatives"].as_array().ok_or("E_INTEGRITY: frozen typed alternatives")?;
 if frozen.is_empty(){return Ok(abstain("original typed experiment did not establish any source-fitting conditional mechanism",json!({"actualUnresolvedConstructionRoles":v["actualUnresolvedConstructionRoles"]})));}
 let manifest=hash(&json!(frozen).to_string());let v=json!({"phase":"relational-blind","trial":v["trial"],"frozenTypedAlternatives":frozen,"frozenStudyManifest":manifest,"actualUnresolvedConstructionRoles":v["actualUnresolvedConstructionRoles"],"heldOutcomesOpened":false});
 suspended(&v,"blind")
}
pub(super) fn assess(q:&Value,s:&Value,v:&Value,grant:&Value,c:&AtomicBool)->R<Value>{
 let original=selected(q,s,"blind")?;let frozen=v["frozenTypedAlternatives"].as_array().ok_or("E_INTEGRITY: frozen typed experiment alternatives")?;
 if v["heldOutcomesOpened"]!=false||v["frozenStudyManifest"]!=hash(&json!(frozen).to_string()){return Err("E_INTEGRITY: frozen original scientific competing mechanisms changed".into());}
 let mut groups=groups(&original,"held",c)?;let mut pending=Vec::new();let mut gaps=Vec::new();
 for group in frozen{stop(c)?;let target=serde_json::from_value::<(String,usize)>(group["target"].clone()).map_err(|_|"E_INTEGRITY: frozen typed target role")?;
 let Some(sources)=groups.remove(&target)else{gaps.push(json!({"target":target,"state":"original_blind_relation_unavailable","actualOutcomeEstablished":false}));continue;};pending.push(json!({"group":group,"sources":sources}));}
 advance_assessment(s,json!({"phase":"relational-assess","trial":v["trial"],"remainingHeldGroups":pending,"pendingHeldCheckpoint":null,"studies":[],"gaps":gaps,"actualUnresolvedConstructionRoles":v["actualUnresolvedConstructionRoles"],"frozenStudyManifest":v["frozenStudyManifest"],"heldOutcomesOpened":true}),grant,c)
}
pub(super) fn advance_assessment(s:&Value,mut v:Value,grant:&Value,c:&AtomicBool)->R<Value>{
 stop(c)?;
 if let Some(item)=v["remainingHeldGroups"].as_array().and_then(|a|a.first()).cloned(){
 let group=&item["group"];let target=serde_json::from_value::<(String,usize)>(group["target"].clone()).map_err(|_|"E_INTEGRITY: frozen typed target role")?;
 let sources=item["sources"].as_array().ok_or("E_INTEGRITY: retained held source group")?;
 let request=if v["pendingHeldCheckpoint"].is_null(){json!({"relationalSources":sources,"frozen":group["frozen"],"grant":grant})}else{json!({"checkpoint":v["pendingHeldCheckpoint"],"grant":grant})};
 let report=match super::super::semantic::assess_relational_hypotheses(&request,c){Ok(r)=>r,Err(e)if e.starts_with("E_EVALUATION:")||e.starts_with("E_INPUT:")||e.starts_with("E_RESOURCE:")=>json!({"state":"original_blind_relation_not_independent_or_incomplete","reason":e}),Err(e)=>return Err(e)};
 if report["state"]=="independent-source-assessment-resource-suspended"{v["pendingHeldCheckpoint"]=report["checkpoint"].clone();return suspended(&v,"none");}
 if report["schema"]!="asterion.control.independently-qualified-relational-mechanism/1"{v["gaps"].as_array_mut().ok_or("E_INTEGRITY: original held gaps")?.push(json!({"target":target,"actualAssessmentUnresolved":report}));}
 else{
 let mut original_ids=group["fitSourceIdentities"].as_array().cloned().ok_or("E_INTEGRITY: frozen original fit source identities")?;original_ids.extend(identities(sources));
 original_ids.retain(|row|report["originalSourcePins"].as_array().is_some_and(|pins|pins.iter().any(|pair|pair[0]==row["sourceRoot"]&&pair[1]==row["sourceSha256"])));
 let basis=hash(&json!({"sources":original_ids}).to_string());
 v["studies"].as_array_mut().ok_or("E_INTEGRITY: original held studies")?.push(json!({"logicalRole":target.0,"actualTargetArity":target.1,"originalSourceIdentities":original_ids,"originalRelationalSourceBasisDigest":basis,"nativeIndependentRelationalAssessment":report,"hostExactOriginalRecordPointersAndPartitionsRevalidated":false,"actualExactNativeOriginalRecordPointersAndPartitionsVerified":true,"externalEffectsAuthorized":false}));}
 v["pendingHeldCheckpoint"]=Value::Null;v["remainingHeldGroups"].as_array_mut().ok_or("E_INTEGRITY: retained held groups")?.remove(0);
 }
 if v["remainingHeldGroups"].as_array().is_some_and(|a|!a.is_empty()){return suspended(&v,"none");}
 let studies=v["studies"].as_array().ok_or("E_INTEGRITY: retained held studies")?;let gaps=&v["gaps"];
 let qualified=studies.iter().filter(|r|r["nativeIndependentRelationalAssessment"]["generalizedRuleQualified"]==true).count();
 let mut originals=s["constructionSources"].as_array().cloned().unwrap_or_else(||vec![s["construction"].clone()]);originals.extend(s["blindSources"].as_array().cloned().unwrap_or_else(||vec![s["blind"].clone()]));
 Ok(json!({"schema":"asterion.control.frozen-typed-relational-experiment/1","state":"completed-typed-relational-experiment","originalObjective":s["objective"],"project":s["project"],"exactOriginals":originals,"actualIndependentRelationalMechanismStudies":studies,"actualUnresolvedOriginalConstructionRoles":v["actualUnresolvedConstructionRoles"],"actualUnresolvedBlindRoleAssessments":gaps,"frozenStudyManifest":v["frozenStudyManifest"],"qualifiedDistinctRelationCount":qualified,"blindOutcomesUsedToSelectOrFitMechanism":false,"measuredValuesAreOwnerProvidedNotGenerated":true,"rowIndependenceIndependentlyEstablished":false,"causalDirectionEstablished":false,"worldTruthEstablished":false,"automaticSkillAdmission":false,"publicationAuthorized":false,"externalEffectsAuthorized":false}))
}
