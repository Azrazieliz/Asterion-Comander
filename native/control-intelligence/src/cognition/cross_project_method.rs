//! Transfer actual retained source/research/relational methods to fresh
//! original destination evidence. Historical claims and values are not
//! imported: a prior schema can rank relevant original readings, never act
//! as the destination answer. Requalification uses separately selected
//! destination original evidence and preserves disagreement/uncertainty.
use serde_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet};
use std::sync::atomic::{AtomicBool,Ordering};
type R<T>=Result<T,String>;
fn sha(s:&str)->String{asterion_store::persistence::hash(s.as_bytes())}
fn st<'a>(v:&'a Value,k:&str)->R<&'a str>{v[k].as_str().filter(|s|!s.trim().is_empty()).ok_or_else(||format!("E_INPUT: cross-project method {k}"))}
fn stop(c:&AtomicBool)->R<()>{if c.load(Ordering::Acquire){Err("E_CANCELLED: cross-project original method study".into())}else{Ok(())}}
fn canon(s:&str)->String{s.chars().filter(|c|c.is_alphanumeric()).flat_map(char::to_lowercase).collect()}
fn ids(v:&Value)->R<BTreeSet<String>>{
 let mut out=BTreeSet::new();for r in v.as_array().ok_or("E_SCOPE: separately selected destination method sources")?{if !out.insert(r.as_str().ok_or("E_SCOPE: exact source identity")?.to_owned()){return Err("E_SCOPE: duplicate destination source".into());}}
 if out.is_empty(){return Err("E_SCOPE: selected original destination source required".into());}Ok(out)
}
fn scoped(q:&Value,selected:&BTreeSet<String>)->Value{
 let rows=|key:&str|q[key].as_array().into_iter().flatten().filter(|r|r["sourceId"].as_str().is_some_and(|id|selected.contains(id))).cloned().collect::<Vec<_>>();
 json!({"objective":q["objective"],"objectiveSource":q["originLeaseDigest"],"sourceObservations":rows("sourceObservations"),"sourceScopes":rows("sourceScopes"),
  "originalExplanatoryDocuments":rows("originalExplanatoryDocuments"),"grant":q["grant"],"externalEffectsAuthorized":false})
}
fn pin_set(v:&Value)->R<BTreeSet<String>>{
 if v.is_null(){return Ok(BTreeSet::new());}let rows=v.as_array().filter(|a|a.len()<=2048).ok_or("E_SCOPE: original content witness extent")?;
 let mut pins=BTreeSet::new();for row in rows{let p=row.as_str().filter(|p|p.len()==64&&p.bytes().all(|b|b.is_ascii_hexdigit())).ok_or("E_INTEGRITY: original content witness pin")?;if !pins.insert(p.to_owned()){return Err("E_INTEGRITY: duplicate original content witness pin".into());}}Ok(pins)
}
fn reviewed_source_partitions(q:&Value)->R<(BTreeSet<String>,BTreeSet<String>)>{
 let f=ids(&q["fitSourceIds"])?;let e=ids(&q["evaluationSourceIds"])?;if !f.is_disjoint(&e){return Err("E_SCOPE: fresh destination method source partitions intersect".into());}
 let mut historic=pin_set(&q["originOriginalContentPins"])?;historic.extend(pin_set(&q["originArtifact"]["body"]["originalSourceContentPins"])?);
 let mut seen=BTreeSet::new();let mut pins=BTreeMap::new();
 for r in q["sourceObservations"].as_array().into_iter().flatten().chain(q["originalExplanatoryDocuments"].as_array().into_iter().flatten()){
  let id=st(r,"sourceId")?;let pin=st(r,"sourceSha256")?;let scope=st(r,"sourceScopeDigest")?;let assessed=e.contains(id);let raw=r["sourceJson"].as_str().or_else(||r["originalText"].as_str()).ok_or("E_EVIDENCE: exact destination original source content required")?;
  if !seen.insert(id.to_owned())||(!f.contains(id)&&!assessed)||sha(raw)!=pin||r["originalSourceSelected"]!=true||r["externalEffectsAuthorized"]!=false||r["providerReportedOnly"]==true||r["originalSourceOperatorOnly"]==true||
    !q["sourceScopes"].as_array().into_iter().flatten().any(|s|s["sourceId"]==id&&s["scopeDigest"]==scope&&s["ownerSelected"]==true&&s["externalEffectsAuthorized"]==false){return Err("E_SCOPE: exact current original destination source selection required".into());}
  let mut witnesses=pin_set(&r["originalIndependentWitnessSha256s"])?;witnesses.insert(pin.into());
  for p in witnesses{if historic.contains(&p)||pins.insert(p,assessed).is_some_and(|prior|prior!=assessed){return Err("E_SCOPE: original destination source/upstream partitions overlap origin or each other".into());}}
 }
 if seen.len()!=f.len()+e.len(){return Err("E_SCOPE: exact original destination source unavailable".into());}Ok((f,e))
}
fn normalized_prior(origin:&Value,origin_pins:&Value)->R<Value>{
 let b=&origin["body"];if origin["digest"].as_str()!=Some(sha(&b.to_string()).as_str()){return Err("E_INTEGRITY: exact origin research/source method changed".into());}
 let mut schemas=Vec::new();
 match b["schema"].as_str(){
  Some("asterion.control.portable-source-synthesis-method/1")=>{
   if b["observedValuesRetained"]!=false||b["historicalAuthorityRetained"]!=false{return Err("E_SCOPE: source synthesis origin method is not value-free".into());}
   schemas=b["actualObservedRoleSchemas"].as_array().cloned().unwrap_or_default();
  },
  Some("asterion.control.source-work-skill/1")=>{
   if b["observedValuesRetained"]!=false||b["networkAuthorityRetained"]!=false{return Err("E_SCOPE: retained source method is not value-free".into());}
   for r in b["roles"].as_array().into_iter().flatten(){schemas.push(json!({"roleKind":"typed-field","fieldRole":r["logicalFieldName"],"type":r["valueType"]}));}
  },
  Some("asterion.control.reusable-explanatory-research-skill/1")=>{
   if b["historicalValuesRetained"]!=false||b["authorityRetained"]!=false{return Err("E_SCOPE: retained explanatory method is not value-free".into());}
   schemas.push(json!({"roleKind":"typed-field","fieldRole":b["targetRole"],"type":b["targetType"]}));
   for r in b["typedExplanatoryRoles"].as_array().into_iter().flatten(){schemas.push(json!({"roleKind":"typed-field","fieldRole":r["role"],"type":r["type"]}));}
  },
  _=>return Err("E_SCOPE: actual retained portable source/research method required".into())
 }
 let mut all_pins=pin_set(origin_pins)?;all_pins.extend(pin_set(&b["originalSourceContentPins"])?);
 let body=json!({"schema":"asterion.control.portable-source-synthesis-method/1","originalObjective":b["originalObjective"],
  "actualObservedRoleSchemas":schemas,"originalSourceContentPins":all_pins,"originMethodDigest":origin["digest"],
  "observedValuesRetained":false,"historicalAuthorityRetained":false,"independentTransferQualificationEstablished":false});
 Ok(json!({"body":body,"digest":sha(&body.to_string())}))
}
fn transient_catalog(priors:&[(&str,&Value)])->Value{
 let methods=priors.iter().map(|(name,v)|((*name).to_owned(),(*v).clone())).collect::<BTreeMap<_,_>>();
 json!({"methods":methods,"methodPins":priors.iter().map(|(_,m)|json!({"artifactDigest":m["digest"],"sourceDependencies":[]})).collect::<Vec<_>>()})
}
fn role_schemas(method:&Value)->BTreeSet<String>{method["body"]["actualObservedRoleSchemas"].as_array().into_iter().flatten().map(Value::to_string).collect()}
fn relational(q:&Value,fit:&BTreeSet<String>,evaluation:&BTreeSet<String>,origin:&Value,c:&AtomicBool)->R<Value>{
 let b=&origin["body"];if origin["digest"].as_str()!=Some(sha(&b.to_string()).as_str())||b["historicalValuesRetained"]!=false||b["externalEffectsAuthorized"]!=false{
  return Err("E_SCOPE: exact value-free retained relational abstraction required".into());
 }
 // Freeze the destination semantic role correspondence on fresh fit
 // sources. The independently selected assessment graph cannot choose a
 // different mapping after seeing its original held-out outcomes.
 let mut construction=scoped(q,fit);construction["transferAbstraction"]=origin.clone();construction["fitSourceIds"]=json!([]);construction["evaluationSourceIds"]=json!(fit);
 let fit_preview=super::knowledge_revision::revise(&construction,c)?;
 let role_choices=&fit_preview["body"]["freshRelationRoleTransfer"];
 let exact=role_choices["mappingChoices"].as_array().into_iter().flatten().filter(|m|{
  [("leftRole","leftRole"),("rightRole","rightRole"),("outcomeRole","predictedObservedDirectRole")].iter()
   .all(|(mkey,bkey)|canon(m[*mkey].as_str().unwrap_or(""))==canon(b[*bkey].as_str().unwrap_or("")))
 }).collect::<Vec<_>>();
 if exact.len()!=1{return Ok(json!({"state":"cross-project-relational-abstraction-role-review-required","actualFreshOriginalMappingChoices":fit_preview,
  "originLeaseDigest":q["originLeaseDigest"],"assessmentLabelsConsultedForMapping":false,"causalTruthEstablished":false,"externalEffectsAuthorized":false,"activationAuthorized":false,"complete":true}));}
 let frozen=exact[0];
 let mut study=scoped(q,evaluation);study["transferAbstraction"]=origin.clone();study["fitSourceIds"]=json!([]);study["evaluationSourceIds"]=json!(evaluation);
 let preview=super::knowledge_revision::revise(&study,c)?;
 let transfer=&preview["body"]["freshRelationRoleTransfer"];
 let current=transfer["mappingChoices"].as_array().into_iter().flatten().filter(|m|
  ["leftRole","rightRole","outcomeRole"].iter().all(|k|m[*k]==frozen[*k])).collect::<Vec<_>>();
 if current.len()!=1{return Ok(json!({"state":"cross-project-relational-abstraction-fresh-assessment-role-unavailable","originalFrozenFitMapping":frozen,
  "actualSeparateAssessmentRolePreview":preview,"originLeaseDigest":q["originLeaseDigest"],"externalEffectsAuthorized":false,"activationAuthorized":false,"complete":true}));}
 study["selectedTransferDigest"]=current[0]["transferDigest"].clone();study["abstractionTransferScopeDigest"]=transfer["abstractionTransferScopeDigest"].clone();
 let result=super::knowledge_revision::revise(&study,c)?;
 let supported=result["body"]["freshRelationRoleTransfer"]["freshIndependentSupportEstablished"]==true;
 Ok(json!({"state":if supported{"cross-project-relational-abstraction-fresh-source-supported"}else{"cross-project-relational-abstraction-unqualified"},
  "body":result["body"],"digest":result["digest"],"originalEvidenceGraph":result["originalEvidenceGraph"],"originLeaseDigest":q["originLeaseDigest"],
  "originalFrozenFitMapping":frozen,"originalFitEvidenceGraphDigest":fit_preview["body"]["currentOriginalEvidenceGraphDigest"],
  "assessmentLabelsConsultedForMapping":false,"originMethodDigest":origin["digest"],"freshIndependentSourceSupportEstablished":supported,
  "historicalValuesRetained":false,"causalTruthEstablished":false,"externalEffectsAuthorized":false,"activationAuthorized":false,"complete":true}))
}
pub(super) fn study(q:&Value,c:&AtomicBool)->R<Value>{
 stop(c)?;
 if q["externalEffectsAuthorized"]!=false||q["pureDestinationStudyOnly"]!=true||st(q,"originLeaseDigest")?.len()!=64{return Err("E_SCOPE: reviewed origin and destination method study only".into());}
 let(fit,eval)=reviewed_source_partitions(q)?;let origin=&q["originArtifact"];
 if origin["body"]["schema"]=="asterion.control.relational-discriminative-abstraction/1"{return relational(q,&fit,&eval,origin,c);}
 let prior=normalized_prior(origin,&q["originOriginalContentPins"])?;
 let revision=sha(&json!([q["objective"],q["originLeaseDigest"],origin["digest"],q["fitSourceIds"],q["evaluationSourceIds"],
  q["sourceObservations"].as_array().into_iter().flatten().chain(q["originalExplanatoryDocuments"].as_array().into_iter().flatten()).map(|r|json!([r["sourceId"],r["sourceSha256"],r["sourceScopeDigest"],r["selectedPointers"],r["originalIndependentWitnessSha256s"]])).collect::<Vec<_>>()]).to_string());
 if q["checkpoint"].is_null(){
  let mut source=scoped(q,&fit);source["projectCompetenceCatalog"]=transient_catalog(&[("origin-method-role-prior",&prior)]);
  let result=super::workspace::source_synthesis_work(&source,c)?;
  if result["state"]!="source-synthesis-original-evidence-reviewed"{return Ok(json!({"state":"cross-project-source-method-original-fit-unresolved","actualFreshOriginalFit":result,
   "originLeaseDigest":q["originLeaseDigest"],"externalEffectsAuthorized":false,"activationAuthorized":false,"complete":true}));}
  let body=json!({"schema":"asterion.control.cross-project-method-cursor/1","revision":revision,"destinationOriginalFit":result});
  return Ok(json!({"state":"suspended","checkpoint":{"body":body,"digest":sha(&body.to_string())},"externalEffectsAuthorized":false,"activationAuthorized":false}));
 }
 let cursor=&q["checkpoint"];let b=&cursor["body"];
 if b["schema"]!="asterion.control.cross-project-method-cursor/1"||b["revision"]!=revision||cursor["digest"].as_str()!=Some(sha(&b.to_string()).as_str()){
  return Err("E_SCOPE: original destination method study changed".into());
 }
 let fitted=&b["destinationOriginalFit"];let candidate=&fitted["body"]["portableMethodCandidate"];
 let mut assessment=scoped(q,&eval);assessment["projectCompetenceCatalog"]=transient_catalog(&[("destination-new-fit-method",candidate),("origin-method-role-prior",&prior)]);
 let fresh=super::workspace::source_synthesis_work(&assessment,c)?;
 let fresh_method=&fresh["body"]["portableMethodCandidate"];
 let origin_roles=role_schemas(&prior);let fit_roles=role_schemas(candidate);let eval_roles=role_schemas(fresh_method);
 let supported_roles=fit_roles.intersection(&eval_roles).cloned().collect::<BTreeSet<_>>();
 let origin_fresh_roles=origin_roles.intersection(&supported_roles).cloned().collect::<BTreeSet<_>>();
 let prior_fit=origin_roles.intersection(&fit_roles).count();let prior_eval=origin_roles.intersection(&eval_roles).count();
 let supported=!supported_roles.is_empty()&&fresh["state"]=="source-synthesis-original-evidence-reviewed";
 let reused_prior=supported&&!origin_fresh_roles.is_empty();
 // Compact current procedure to only role schemas independently repeated
 // across the actual original destination partitions. A role occurring in
 // fit and a different role in holdout cannot qualify origin transfer.
 let mut compact=candidate["body"].clone();
 let schema_values=supported_roles.iter().map(|r|serde_json::from_str::<Value>(r).map_err(|_|"E_INTEGRITY: exact supported destination role schema")).collect::<Result<Vec<_>,_>>()?;
 compact["actualObservedRoleSchemas"]=json!(schema_values);
 let mut current_pins=pin_set(&candidate["body"]["originalSourceContentPins"])?;current_pins.extend(pin_set(&fresh_method["body"]["originalSourceContentPins"])?);
 // Bind all admitted original source/upstream pins participating in the
 // separate destination acquisition/assessment scope, not only wrapper bytes.
 for r in q["sourceObservations"].as_array().into_iter().flatten().chain(q["originalExplanatoryDocuments"].as_array().into_iter().flatten()){
  current_pins.insert(st(r,"sourceSha256")?.into());current_pins.extend(pin_set(&r["originalIndependentWitnessSha256s"])?);
 }
 compact["originalSourceContentPins"]=json!(current_pins);
 compact["actualIndependentRoleSupport"]=json!({"originalConstructionMethodDigest":candidate["digest"],"originalSeparateAssessmentMethodDigest":fresh_method["digest"],"repeatedExactRoleSchemaCount":supported_roles.len(),"actualRoleCoverageComparedOnSameFreshSources":true,"truthOrProcedureOutcomeQualified":false});
 compact["oneCompatiblePredecessorMethodDigest"]=if reused_prior{origin["digest"].clone()}else{Value::Null};
 let retained=json!({"body":compact,"digest":sha(&compact.to_string())});
 let newly_supported=supported_roles.difference(&origin_roles).count();
 let origin_unobserved=origin_roles.difference(&supported_roles).count();
 // This is a role-coverage competition, not an outcome/speed comparison.
 // Do not suppress a prior method merely because source roles were absent.
 let disposition=if !supported{"no-fresh-role-support"}else if !reused_prior{"new-destination-role-method-origin-transfer-unestablished"}else if newly_supported>0{"retain-expanded-destination-role-method-with-one-compatible-predecessor"}else{"reuse-compatible-role-procedure-with-fresh-local-source-pins"};
 let body=json!({"schema":"asterion.control.cross-project-original-source-method-requalification/1","originalObjective":q["objective"],
  "portableMethodCandidate":if supported{retained}else{Value::Null},"originMethodDigest":origin["digest"],"actualDestinationOriginalFit":fitted,"actualDestinationOriginalAssessment":fresh,
  "freshRoleSchemaSupport":{"exactDestinationRoleShapesSupportedAcrossDisjointSources":supported_roles.len(),"originRoleShapesSeenInDestinationFit":prior_fit,
    "originRoleShapesSeenInDestinationAssessment":prior_eval,"sameOriginRoleShapesSupportedInBothDestinationPartitions":origin_fresh_roles.len(),"originRolePriorTransferSupported":reused_prior,
    "actualSameFreshSourceRoleCoverageComparison":{"disposition":disposition,"actualNewlySupportedRoleCount":newly_supported,"originalRoleCountNotObservedInBothFreshPartitions":origin_unobserved,"oneCompatiblePredecessorMethodDigest":if reused_prior{origin["digest"].clone()}else{Value::Null},"absenceIsNotAnObservedFailure":true,"procedureOutcomeImprovementEstablished":false},
    "sourceTruthIndependentlyEstablished":false,"semanticRoleEquivalenceIndependentlyEstablished":false},
  "historicalValuesRetained":false,"historicalAuthorityRetained":false,"externalEffectsAuthorized":false});
 Ok(json!({"state":if supported{"cross-project-source-method-freshly-supported"}else{"cross-project-source-method-unqualified"},
  "body":body,"digest":sha(&body.to_string()),"originLeaseDigest":q["originLeaseDigest"],"freshSourceRoleSupportEstablished":supported,
  "originMethodRoleTransferSupported":reused_prior,"externalEffectsAuthorized":false,"activationAuthorized":false,"complete":true}))
}
