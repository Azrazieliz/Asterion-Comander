//! One original-source inflection projection for ordinary conversational
//! operators and metalinguistic acquisition. A surface spelling is not
//! necessarily the lexical lemma; retain all source-attested alternatives
//! and role-compatible original morphology without guessing a language.
//! Complete immutable source lexical solutions are reused by exact model,
//! normalized source form, POS, feature and dependency-role identity.
//! Current source text/case/span is reattached on every lookup; no owner
//! entity or reference resolution is stored in this shared source cache.
use super::*;
use std::sync::{Mutex,OnceLock};

#[derive(Clone,PartialEq,Eq,PartialOrd,Ord)]
struct Key{language:String,revision:String,surface:String,part:String,tag:String,relation:String,token:bool}
struct Entry{rows:BTreeMap<String,Value>,extent:u64,age:u64}
#[derive(Default)]struct Cache{rows:BTreeMap<Key,Entry>,extent:u64,age:u64}
static CACHE:OnceLock<Mutex<Cache>>=OnceLock::new();
fn key(model:&control_language_structure::StructureModel,surface:&str,node:Option<&Value>)->Key{Key{language:model.language.clone(),revision:model.revision.clone(),surface:surface.to_lowercase(),part:node.and_then(|n|n["partOfSpeech"].as_str()).unwrap_or("").into(),tag:node.and_then(|n|n.get("tag").or_else(||n.get("observedStructuralTag"))).and_then(Value::as_str).unwrap_or("").into(),relation:node.and_then(|n|n.get("relation").or_else(||n.get("dependentRole"))).and_then(Value::as_str).unwrap_or("").into(),token:node.is_some()}}
fn trim(c:&mut Cache,budget:u64){while c.extent>budget{let Some(old)=c.rows.iter().min_by_key(|(_,r)|r.age).map(|(k,_)|k.clone())else{break;};if let Some(row)=c.rows.remove(&old){c.extent=c.extent.saturating_sub(row.extent);}}}
fn bound(memory:u64)->u64{memory/32}
fn reattach(mut rows:BTreeMap<String,Value>,surface:&str,node:Option<&Value>)->BTreeMap<String,Value>{
 for row in rows.values_mut(){row["actualOriginalSurface"]=json!(surface);if let Some(receipt)=row.get_mut("actualOriginalSourceMorphologyReceipt").filter(|v|v.is_object()){receipt["originalTokenSpan"]=node.and_then(|n|n.get("byteSpan").or_else(||n.get("originalSpan"))).cloned().unwrap_or(Value::Null);}}
 rows
}
fn cached(k:&Key,surface:&str,node:Option<&Value>,memory:u64)->Option<BTreeMap<String,Value>>{
 let mut c=CACHE.get_or_init(||Mutex::new(Cache::default())).lock().ok()?;trim(&mut c,bound(memory));c.age=c.age.saturating_add(1);let age=c.age;let row=c.rows.get_mut(k)?;row.age=age;Some(reattach(row.rows.clone(),surface,node))
}
fn remember(k:Key,rows:&BTreeMap<String,Value>,complete:bool,memory:u64){
 // No unknown/owner-authored lexical string is retained here. The exact
 // immutable original corpus must have actually attested this form.
 if !complete||!rows.values().any(|r|r["basis"]!="exact-original-surface"){return;}let mut body=rows.clone();
 for row in body.values_mut(){row["actualOriginalSurface"]=json!(k.surface);if let Some(receipt)=row.get_mut("actualOriginalSourceMorphologyReceipt").and_then(Value::as_object_mut){receipt.remove("originalTokenSpan");}}
 let Ok(extent)=crate::cognition::workspace::serialized_extent(&body)else{return;};let extent=extent.saturating_mul(8).saturating_add(256+k.surface.len()as u64+k.tag.len()as u64+k.relation.len()as u64);let limit=bound(memory);if extent>limit{return;}
 let Ok(mut c)=CACHE.get_or_init(||Mutex::new(Cache::default())).lock()else{return;};trim(&mut c,limit.saturating_sub(extent));if let Some(old)=c.rows.remove(&k){c.extent=c.extent.saturating_sub(old.extent);}c.age=c.age.saturating_add(1);let age=c.age;c.extent=c.extent.saturating_add(extent);c.rows.insert(k,Entry{rows:body,extent,age});
}
fn surface_uncached(model:&control_language_structure::StructureModel,surface:&str,memory:u64)->Result<(BTreeMap<String,Value>,bool),String>{
 let raw=surface.to_lowercase();let mut result=BTreeMap::from([(raw.clone(),json!({"actualOriginalSurface":surface,"basis":"exact-original-surface"}))]);let mut complete=true;
 if let Some(space)=&model.semantic{
  let counts=space.forms.get(&raw);
  for lemma in space.lemmas(surface){let count=counts.and_then(|rows|rows.iter().find(|(value,_)|value==&lemma).map(|(_,n)|*n));
   // An exact spelling attested as a lemma is acquired evidence, not the
   // speculative raw fallback. Keep its actual frequency and provenance.
   result.insert(lemma,json!({"actualOriginalSurface":surface,"basis":"native-original-attested-lemma","sourceSemanticRevision":space.revision,"actualOriginalFormLemmaCount":count}));
  }
 }
 if matches!(model.language.as_str(),"fr"|"de"|"ja"){if let Some(pack)=match control_language_structure::multilingual_pack::get(&model.language,memory){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")=>{complete=false;None},Err(e)=>return Err(e)}{if let Some(lemmas)=pack.finite_source_lemmas.get(&raw){for lemma in lemmas{result.entry(lemma.clone()).or_insert(json!({"actualOriginalSurface":surface,"basis":"native-original-finite-form-lemma-inventory","actualSourceFitSha256":pack.surface["fitSha256"],"sourceMorphologyInventoryRevision":pack.surface["revision"]}));}}}}
 Ok((result,complete))
}
fn surface_with_completeness(model:&control_language_structure::StructureModel,surface:&str,memory:u64)->Result<(BTreeMap<String,Value>,bool),String>{
 let k=key(model,surface,None);if let Some(rows)=cached(&k,surface,None,memory){return Ok((rows,true));}let (rows,complete)=surface_uncached(model,surface,memory)?;remember(k,&rows,complete,memory);Ok((rows,complete))
}
pub(super) fn surface_forms(model:&control_language_structure::StructureModel,surface:&str,memory:u64)->Result<BTreeMap<String,Value>,String>{Ok(surface_with_completeness(model,surface,memory)?.0)}
// A closed grammatical category can use strong empirical form evidence
// where the original corpus has no independently typed morphology. The
// interval separation is deliberately conservative; overlapping candidates
// remain available. No open-class semantic sense is chosen by frequency.
fn empirical_interval(count:u64,total:u64)->(f64,f64){
 let n=total.max(1)as f64;let p=(count as f64/n).clamp(0.,1.);let z=1.96_f64;let factor=1.+z*z/n;
 let center=(p+z*z/(2.*n))/factor;let radius=z*(p*(1.-p)/n+z*z/(4.*n*n)).sqrt()/factor;
 ((center-radius).max(0.),(center+radius).min(1.))
}
fn conditioned_rows(mut rows:BTreeMap<String,Value>,node:&Value,role_profile:Option<&Value>)->BTreeMap<String,Value>{
 let pos=node["partOfSpeech"].as_str().unwrap_or("");
 let all=rows.clone();
 let profile_keys=role_profile.into_iter().flat_map(|profile|profile["actualOriginalRoleCompatibleProfiles"].as_array().into_iter().flatten()).filter_map(|row|row["lemma"].as_str().map(str::to_owned)).collect::<BTreeSet<_>>();
 let mut basis="role-compatible-original-source-morphology";
 if !profile_keys.is_empty(){rows.retain(|lemma,_|profile_keys.contains(lemma));}
 else{
  basis="source-form-evidence-with-grammatical-category";
  if !matches!(pos,"VERB"|"AUX"){rows.retain(|_,r|r["basis"]!="native-original-finite-form-lemma-inventory");}
  if matches!(pos,"DET"|"PRON"|"ADP"|"SCONJ"|"CCONJ"|"PART"|"AUX"){
   let total=rows.values().filter_map(|r|r["actualOriginalFormLemmaCount"].as_u64()).fold(0u64,u64::saturating_add);
   let ranked=rows.iter().filter_map(|(lemma,r)|r["actualOriginalFormLemmaCount"].as_u64().map(|count|(lemma.clone(),count))).collect::<Vec<_>>();
   if let Some((best,count))=ranked.iter().max_by_key(|(_,n)|*n){let lower=empirical_interval(*count,total).0;
    if lower>0.5&&ranked.iter().filter(|(lemma,_)|lemma!=best).all(|(_,n)|empirical_interval(*n,total).1<lower)&&rows.values().all(|r|r["basis"]!="native-original-finite-form-lemma-inventory"){
     rows.retain(|lemma,_|lemma==best);basis="nonoverlapping-original-closed-category-form-evidence";
    }
   }
  }
 }
 if rows.is_empty(){return all;}
 if all.len()!=rows.len(){
  let excluded=all.into_iter().filter(|(lemma,_)|!rows.contains_key(lemma)).collect::<BTreeMap<_,_>>();
  for receipt in rows.values_mut(){receipt["actualOriginalAlternativeLemmaEvidence"]=json!(excluded);receipt["actualOriginalRoleConditioningBasis"]=json!(basis);}
 }
 rows
}
pub(super) fn token_forms(model:&control_language_structure::StructureModel,node:&Value,memory:u64)->Result<BTreeMap<String,Value>,String>{
 let surface=node["surface"].as_str().or_else(||node["originalText"].as_str()).unwrap_or("");let k=key(model,surface,Some(node));if let Some(rows)=cached(&k,surface,Some(node),memory){return Ok(rows);}
 let (mut result,mut complete)=surface_with_completeness(model,surface,memory)?;let mut role_profile=None;
 if matches!(model.language.as_str(),"fr"|"de"|"ja"){if let Some(pack)=match control_language_structure::multilingual_pack::get(&model.language,memory){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")=>{complete=false;None},Err(e)=>return Err(e)}{
  let token=json!({"surface":surface,"partOfSpeech":node["partOfSpeech"],"tag":node.get("tag").or_else(||node.get("observedStructuralTag")),"relation":node.get("relation").or_else(||node.get("dependentRole")),"byteSpan":node.get("byteSpan").or_else(||node.get("originalSpan"))});
  let profile=match control_language_structure::source_morphosyntax::token_profiles(pack,&token,memory/8){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")||e.starts_with("E_SOURCE")=>{complete=false;None},Err(e)=>return Err(e)};if let Some(profile)=profile{for row in profile["actualOriginalRoleCompatibleProfiles"].as_array().into_iter().flatten(){let Some(lemma)=row["lemma"].as_str()else{continue;};let item=result.entry(lemma.into()).or_insert_with(||json!({"actualOriginalSurface":surface}));item["basis"]=json!("native-original-role-compatible-morphological-lemma");item["actualSourceRoleMorphologyProfile"]=row.clone();item["actualOriginalSourceMorphologyReceipt"]=profile.clone();}role_profile=Some(profile);}
 }}
 let result=conditioned_rows(result,node,role_profile.as_ref());remember(k,&result,complete,memory);Ok(result)
}
