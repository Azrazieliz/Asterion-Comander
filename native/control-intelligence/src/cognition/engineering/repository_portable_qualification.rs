//! Independently assessed native pure computation is itself a reusable
//! capability even when a requested source package, language lowering, or
//! module composition remains unresolved. Export only the actually frozen
//! native program and original source-disjoint actual outcome proof.
use super::*;
pub(super) fn qualify(q:&Value,root:&str,objective:&str,p:&Value,pin:&str,fit_executions:&[Value],independent:&[Value],selected_experience:&[Value],donors:&[Donor],selected:&BTreeSet<usize>,memory:u64,c:&AtomicBool,result:&mut Value)->Result<(),String>{
 if result["portableNativeSystemSkill"].is_object(){return Ok(());}
 if independent.len()<2||independent.iter().any(|r|r["matched"]!=true||r["actual"]!=r["expected"]||r["executionReceipt"].is_null())||fit_executions.iter().map(|r|r["input"].to_string()).collect::<BTreeSet<_>>().len()<2{return Ok(());}
 if q["independentEvaluationDocument"].is_null(){return Ok(());}
  let mut support=q["portableSkillOriginalEvidenceSources"].as_array().cloned().unwrap_or_default();
  let mut seen=support.iter().map(|r|json!([r["sourceId"],r["sourceSha256"],r["sourceScopeDigest"]]).to_string()).collect::<BTreeSet<_>>();
  let mut inherited=selected.iter().flat_map(|i|repository_cross_source_abstraction::lineage(&donors[*i]).1).collect::<BTreeSet<_>>();inherited.insert(asterion_store::persistence::hash(objective.as_bytes()));
  for donor in selected_experience{
    for r in donor["originalEvidenceSources"].as_array().into_iter().flatten(){
      let mut source=json!({"sourceId":r["sourceId"],"sourceSha256":r["sourceSha256"],"sourceScopeDigest":r["sourceScopeDigest"],"supportKind":"source-operator"});
      if r["originalIndependentWitnessSha256s"].is_array(){source["originalIndependentWitnessSha256s"]=r["originalIndependentWitnessSha256s"].clone();}
      if seen.insert(json!([source["sourceId"],source["sourceSha256"],source["sourceScopeDigest"]]).to_string()){support.push(source);}
    }
  }
  let acceptance=&q["independentEvaluationDocument"];
  if acceptance["sha256"].as_str().is_some_and(|p|inherited.contains(p)){return Err("E_PROVENANCE: previous acquired source competence overlaps independent current source-system qualification".into());}
  if !support.is_empty()&&support.iter().any(|r|r["sourceId"]==acceptance["sourceRoot"]&&r["sourceSha256"]==acceptance["sha256"]&&r["supportKind"]=="independent-assessment"){
   let candidate=json!({"complete":true,"externalEffectsAuthorized":false,"publicationAuthorized":false,"sourceRoot":root,"originalObjective":objective,"program":p,"prospectiveEvaluation":fit_executions,"originalEvidenceSources":support,"originalSourceContentPins":inherited});
   let name=format!("source-system-{}",&pin[..24]);let request=json!({"name":name,"objective":objective,"sourceRoot":root,"candidates":[candidate],"grant":q["grant"]});
   match super::super::super::native_skill::create(&request,c){
    Ok(created) if created["state"]=="native-computation-skill-created"=>{
     let independent_support=support.iter().find(|row|row["sourceId"]==acceptance["sourceRoot"]&&row["sourceSha256"]==acceptance["sha256"]&&row["supportKind"]=="independent-assessment").ok_or("E_PROVENANCE: exact original independent observed interface support")?;
     let cap=match super::super::super::native_skill::expand_independently_observed_source_interface(&created["capsule"],independent,independent_support,memory){Ok(v)=>v,Err(e)if e.starts_with("E_CANCELLED")=>return Err(e),Err(e)=>{result["portableNativeSystemSkillUnresolved"]=json!(e);return Ok(());}};
     let stage=&cap["body"]["stages"][0];
     let mut body=json!({"schema":"asterion.control.independently-assessed-source-system-skill/1","originalSourceSystemDigest":pin,"capsuleDigest":cap["digest"],"actualIndependentEvaluationSourceRoot":acceptance["sourceRoot"],"actualIndependentEvaluationSourceSha256":acceptance["sha256"],"actualIndependentOutcomeReceiptDigest":digest("control.source-system.independent-outcome",&json!(independent))?,"actualIndependentOutcomeCount":independent.len(),"actualFittedNativeExecutionCount":fit_executions.len(),"sourceEvidencePins":support,"actualInheritedOriginalSourceContentPins":inherited,"actualNativeInterpretedProgramQualified":true,"actualGeneratedPackageQualificationSeparate":true,"actualGeneratedPackageCompiled":false,"externalEffectsAuthorized":false});
     if let Some(expansion)=stage.get("actualIndependentObservedInterfaceExpansion"){body["actualIndependentObservedInterfaceExpansionDigest"]=expansion["digest"].clone();}
     result["actualNativeComputationIndependentlyQualified"]=json!(true);result["actualGeneratedPackageQualificationSeparate"]=json!(true);result["portableNativeSystemSkill"]=cap.clone();result["portableNativeSystemSkillQualification"]=json!({"body":body,"digest":digest("control.source-system.skill-qualification",&body)?});
    },Ok(_)=>{},Err(e)if e.starts_with("E_CANCELLED")=>return Err(e),Err(e)=>result["portableNativeSystemSkillUnresolved"]=json!(e)
   }
  }
 Ok(())
}
