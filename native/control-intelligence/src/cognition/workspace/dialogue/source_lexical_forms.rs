//! One original-source inflection projection for ordinary conversational
//! operators and metalinguistic acquisition. A surface spelling is not
//! necessarily the lexical lemma; retain all source-attested alternatives
//! and role-compatible original morphology without guessing a language.
use super::*;
pub(super) fn surface_forms(model:&control_language_structure::StructureModel,surface:&str,memory:u64)->Result<BTreeMap<String,Value>,String>{
 let raw=surface.to_lowercase();let mut result=BTreeMap::from([(raw.clone(),json!({"actualOriginalSurface":surface,"basis":"exact-original-surface"}))]);
 if let Some(space)=&model.semantic{for lemma in space.lemmas(surface){result.entry(lemma).or_insert(json!({"actualOriginalSurface":surface,"basis":"native-original-attested-lemma","sourceSemanticRevision":space.revision}));}}
 if matches!(model.language.as_str(),"fr"|"de"|"ja"){if let Some(pack)=match control_language_structure::multilingual_pack::get(&model.language,memory){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")=>None,Err(e)=>return Err(e)}{if let Some(lemmas)=pack.finite_source_lemmas.get(&raw){for lemma in lemmas{result.entry(lemma.clone()).or_insert(json!({"actualOriginalSurface":surface,"basis":"native-original-finite-form-lemma-inventory","actualSourceFitSha256":pack.surface["fitSha256"],"sourceMorphologyInventoryRevision":pack.surface["revision"]}));}}}}
 Ok(result)
}
pub(super) fn token_forms(model:&control_language_structure::StructureModel,node:&Value,memory:u64)->Result<BTreeMap<String,Value>,String>{
 let surface=node["surface"].as_str().or_else(||node["originalText"].as_str()).unwrap_or("");let mut result=surface_forms(model,surface,memory)?;
 if matches!(model.language.as_str(),"fr"|"de"|"ja"){if let Some(pack)=match control_language_structure::multilingual_pack::get(&model.language,memory){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")=>None,Err(e)=>return Err(e)}{
  let token=json!({"surface":surface,"partOfSpeech":node["partOfSpeech"],"tag":node.get("tag").or_else(||node.get("observedStructuralTag")),"relation":node.get("relation").or_else(||node.get("dependentRole")),"byteSpan":node.get("byteSpan").or_else(||node.get("originalSpan"))});
  let profile=match control_language_structure::source_morphosyntax::token_profiles(pack,&token,memory/8){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")||e.starts_with("E_SOURCE")=>None,Err(e)=>return Err(e)};if let Some(profile)=profile{for row in profile["actualOriginalRoleCompatibleProfiles"].as_array().into_iter().flatten(){let Some(lemma)=row["lemma"].as_str()else{continue;};result.entry(lemma.into()).or_insert(json!({"actualOriginalSurface":surface,"basis":"native-original-role-compatible-morphological-lemma","actualSourceRoleMorphologyProfile":row,"actualOriginalSourceMorphologyReceipt":profile}));}}
 }}
 Ok(result)
}
