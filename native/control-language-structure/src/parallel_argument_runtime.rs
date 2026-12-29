//! Look up independently matched participants from actual original bilingual
//! passages. These are source occurrences, not a universal mapping for every
//! argument of this verb in every context.
use serde_json::{json,Value};use std::sync::OnceLock;
const SOURCE:&[u8]=include_bytes!("../assets/native-parallel-argument-examples.json");
static BANK:OnceLock<Result<Value,String>>=OnceLock::new();
pub fn lookup(language:&str,source:&str,target:&str,grant:u64)->Result<Option<Value>,String>{
 if !matches!(language,"fr"|"de"|"ja")||source.is_empty()||target.is_empty()||source.len()>256||target.len()>256{return Ok(None);}
 if grant<(SOURCE.len()as u64).saturating_mul(16).saturating_add(1<<20){return Err("E_RESOURCE: original bilingual participant evidence".into());}
 let b=BANK.get_or_init(||serde_json::from_slice::<Value>(SOURCE).map_err(|e|e.to_string()).and_then(|v|{
  if v["schema"]!="asterion.control.passage-anchored-original-argument-bank/1"||v["knownExamplesDoNotProveNewContext"]!=true{return Err("E_INTEGRITY: original parallel argument pack".into());}Ok(v)
 })).as_ref().map_err(Clone::clone)?;
 let pair=&b["byLanguage"][language][source.to_lowercase().trim()][target.to_lowercase().trim()];if !pair.is_object(){return Ok(None);}
 Ok(Some(json!({"schema":"asterion.control.actual-parallel-argument-occurrences/1","sourceLanguage":language,"targetLanguage":"en","observedSourcePredicate":source,"observedTargetPredicate":target,"actualSourceExamples":pair,"originalSourceAttribution":b["originalSourceAttribution"][language],"originalEnglishDictionarySha256":b["originalEnglishDictionarySha256"],"interlingualSourcePack":b["interlingualSourcePack"],"sourceRolesComparedOnlyAfterParticipantIdentity":true,"unmatchedSlotsAreNotNegativeFacts":true,"sameRolesOrSenseInCurrentUtteranceEstablished":false,"unconditionalTranslationQualified":false,"externalEffectsAuthorized":false})))
}

/// Resolve a learned independently compared structural role program against
/// the exact current source role inventory. The returned mapping is not a
/// claim that the current predicates or world participants are equivalent.
pub fn contextual_role_programs(reports:&[Value],source:&str,target:&str,source_roles:&[String],target_roles:Option<&[String]>)->Result<Vec<Value>,String>{
 use std::collections::BTreeSet;
 let mut expected=source_roles.to_vec();expected.sort();if expected.len()<2||expected.windows(2).any(|p|p[0]==p[1]){return Ok(vec![]);}
 let requested_target=target_roles.map(|r|{let mut v=r.to_vec();v.sort();v});
 let mut out=Vec::new();
 for report in reports{if report["schema"]!="asterion.control.reviewed-native-compositional-role-programs/1"||report["hostOriginalParallelCorpusBytesRevalidated"]!=true||report["roleLabelsWereNotIdentityAnchors"]!=true||report["predicateMeaningOrWorldIdentityEstablished"]!=false||report["externalEffectsAuthorized"]!=false{continue;}
  let forward=report["sourceLanguage"]==source&&report["targetLanguage"]==target;let reverse=report["sourceLanguage"]==target&&report["targetLanguage"]==source;if !forward&&!reverse{continue;}
  for p in report["actualQualifiedRolePrograms"].as_array().into_iter().flatten(){if p["schema"]!="asterion.control.original-compositional-role-program/1"||p["actualFitFrozenBeforeHeldout"]!=true||p["actualFreshPredicateRoleProgramQualified"]!=true||p["partialRoleEvidenceNotTreatedAsComplete"]!=true||p["predicateMeaningOrWorldIdentityEstablished"]!=false||p["externalEffectsAuthorized"]!=false{continue;}
   let first=if forward{"sourceRoles"}else{"targetRoles"};let second=if forward{"targetRoles"}else{"sourceRoles"};
   if p[first]!=json!(expected)||requested_target.as_ref().is_some_and(|v|p[second]!=json!(v)){continue;}
   let digest=crate::hash(serde_json::to_string(&json!([p["sourceRoles"],p["targetRoles"],p["actualBijection"]])).map_err(|e|e.to_string())?.as_bytes());
   if p["programDigest"]!=digest{return Err("E_INTEGRITY: original role program content changed".into());}
   let docs=|name:&str|p[name].as_array().into_iter().flatten().filter_map(Value::as_str).collect::<BTreeSet<_>>();
   let fit=docs("fitDocuments");let held=docs("heldFreshDocuments");
   let predicates=|name:&str|p[name].as_array().into_iter().flatten().map(Value::to_string).collect::<BTreeSet<_>>();
   let fit_pred=predicates("fitPredicatePairs");let held_pred=predicates("heldFreshPredicatePairs");
   let lower=|correct:u64,total:u64|if total==0{0.}else{let n=total as f64;let p=correct as f64/n;let z=1.96;(p+z*z/(2.*n)-z*(p*(1.-p)/n+z*z/(4.*n*n)).sqrt())/(1.+z*z/n)};
   let fit_support=p["fitSupport"].as_u64().unwrap_or(0);let fit_opposition=p["fitOpposingPrograms"].as_u64().unwrap_or(u64::MAX);let held_support=p["heldFreshPredicateSupport"].as_u64().unwrap_or(0);
   if fit.len()<2||held.len()<2||!fit.is_disjoint(&held)||fit_pred.len()<2||held_pred.len()<2||!fit_pred.is_disjoint(&held_pred)||fit_support<3||lower(fit_support,fit_support.saturating_add(fit_opposition))<0.5||held_support<2||lower(held_support,held_support)<0.5||p["heldFreshPredicateOppositions"]!=0||p["heldKnownPredicateOppositions"]!=0||!["actualFitWitnessDigest","actualIndependentFreshWitnessDigest","actualOpposingFreshWitnessDigest"].iter().all(|field|p[*field].as_str().is_some_and(|s|s.len()==64&&s.bytes().all(|b|b.is_ascii_hexdigit()))){return Err("E_INTEGRITY: original structural role program independent evidence changed".into());}
   let mut source_seen=BTreeSet::new();let mut target_seen=BTreeSet::new();let mut mapping=Vec::new();
   for row in p["actualBijection"].as_array().into_iter().flatten(){let (a,b)=if forward{("sourceRole","targetRole")}else{("targetRole","sourceRole")};let x=row[a].as_str().ok_or("E_INTEGRITY: original role program source label")?;let y=row[b].as_str().ok_or("E_INTEGRITY: original role program target label")?;
    if !source_seen.insert(x)||!target_seen.insert(y){return Err("E_INTEGRITY: original role program not bijective".into());}mapping.push(json!({"sourceRole":x,"targetRole":y}));}
   if json!(source_seen)!=p[first]||json!(target_seen)!=p[second]{return Err("E_INTEGRITY: original role program omitted source or target obligation".into());}
   out.push(json!({"actualOriginalRoleProgram":p,"actualMappedRoleInventory":mapping,"actualSourceRoles":p[first],"actualTargetRoles":p[second],"actualReverseProgramDirection":reverse,"actualOriginalReviewedWorkSourceRoot":report["sourceRoot"],"actualOriginalReviewedWorkResultDigest":report["resultDigest"],"actualOriginalCorpusPins":[report["sourceOriginalSha256"],report["targetOriginalSha256"]],"actualIndependentlyTransferredStructuralProgram":true,"actualCurrentPredicateOrParticipantIdentityEstablished":false,"externalEffectsAuthorized":false}));
  }
 }
 Ok(out)
}
