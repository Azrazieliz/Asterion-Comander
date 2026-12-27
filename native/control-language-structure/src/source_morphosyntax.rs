//! Exact original source morphology retained separately from the compact
//! predictive dependency tags. A source-attested token profile is evidence
//! for grammatical alternatives, not a new factual entity/property.
//! Shard admission is byte-bounded and independently hash checked.
use super::{multilingual_pack::Pack,Result};
use serde_json::{json,Value};
use sha2::{Digest,Sha256};
use std::{collections::{BTreeMap,BTreeSet},io::Read,sync::{Arc,Mutex,OnceLock}};

const FR_MANIFEST:&str=include_str!("../assets/multilingual-fr-original-morphosyntax-manifest.json");
const FR_BYTES:&[u8]=include_bytes!("../assets/multilingual-fr-original-morphosyntax.bin");
const SCHEMA:&str="asterion.control.original-source-morphosyntax-bundle/1";
fn hash(data:&[u8])->String{format!("{:x}",Sha256::digest(data))}
static FR:OnceLock<Result<Value>>=OnceLock::new();
fn manifest(pack:&Pack)->Result<Option<&'static Value>>{
 if pack.model.language!="fr"{return Ok(None);}
 let m=FR.get_or_init(||{
  let m:Value=serde_json::from_str(FR_MANIFEST).map_err(|e|e.to_string())?;
  if m["schema"]!=SCHEMA||m["language"]!="fr"||m["sourceOnlyNoTraining"]!=true||m["heldoutUsed"]!=false||m["source"]["originalIndependentTestUsed"]!=false||m["packedBytes"].as_u64()!=Some(FR_BYTES.len()as u64)||m["packedSha256"]!=hash(FR_BYTES){return Err("E_INTEGRITY: original morphology source bundle".into());}
  // Verify contiguous disjoint sections before admitting any source.
  let mut ranges=m["sections"].as_object().ok_or("E_INTEGRITY: original morphology section index")?.values().map(|r|Some((r["offset"].as_u64()?,r["packedBytes"].as_u64()?))).collect::<Option<Vec<_>>>().ok_or("E_INTEGRITY: original morphology section extent")?;
  ranges.sort();let mut end=0;for(start,n)in ranges{if start!=end||n==0{return Err("E_INTEGRITY: original morphology section partition".into());}end=start.checked_add(n).ok_or("E_INTEGRITY: original morphology section overflow")?;}if end!=FR_BYTES.len()as u64{return Err("E_INTEGRITY: original morphology source coverage".into());}
  Ok(m)
 }).as_ref().map_err(Clone::clone)?;
 if m["originalNativeSurfaceRevision"]!=pack.surface["revision"]||m["originalStructureRevision"]!=pack.model.revision||m["source"]["originalRetainedFitSha256"]!=pack.surface["fitSha256"]||m["source"]!=pack.manifest["surfaceSourceManifest"]{return Err("E_INTEGRITY: source morphology revision/fit identity changed".into());}
 Ok(Some(m))
}
struct Cache{age:u64,extent:u64,rows:BTreeMap<String,(Arc<Value>,u64,u64)>}
static CACHE:OnceLock<Mutex<Cache>>=OnceLock::new();
fn section(pack:&Pack,key:&str,memory:u64)->Result<Option<Arc<Value>>>{
 let Some(m)=manifest(pack)?else{return Ok(None);};let Some(r)=m["sections"].get(key)else{return Ok(None);};let n=r["decodedBytes"].as_u64().ok_or("E_INTEGRITY: original morphology decoded extent")?;
 let required=n.saturating_mul(9).saturating_add(1<<16);if memory<required{return Err(format!("E_RESOURCE: original morphology shard needs {required} bytes"));}
 let cache=CACHE.get_or_init(||Mutex::new(Cache{age:0,extent:0,rows:BTreeMap::new()}));let id=format!("{}:{key}",m["packedSha256"].as_str().unwrap_or(""));
 if let Ok(mut c)=cache.lock(){c.age=c.age.saturating_add(1);let now=c.age;if let Some((v,_,age))=c.rows.get_mut(&id){*age=now;return Ok(Some(v.clone()));}}
 let a=usize::try_from(r["offset"].as_u64().ok_or("E_INTEGRITY: morphology offset")?).map_err(|_|"E_RESOURCE: morphology offset")?;let len=usize::try_from(r["packedBytes"].as_u64().ok_or("E_INTEGRITY: morphology extent")?).map_err(|_|"E_RESOURCE: morphology extent")?;
 let bytes=FR_BYTES.get(a..a.checked_add(len).ok_or("E_INTEGRITY: morphology section overflow")?).ok_or("E_INTEGRITY: morphology section outside source")?;
 if r["packedSha256"]!=hash(bytes){return Err("E_INTEGRITY: original morphology packed section changed".into());}
 let mut decoded=Vec::new();flate2::read::GzDecoder::new(bytes).take(n.saturating_add(1)).read_to_end(&mut decoded).map_err(|e|e.to_string())?;
 if decoded.len()as u64!=n||r["decodedSha256"]!=hash(&decoded){return Err("E_INTEGRITY: original morphology decoded section changed".into());}
 let value=Arc::new(serde_json::from_slice::<Value>(&decoded).map_err(|e|e.to_string())?);drop(decoded);
 // Immutable public source cache bounded by actual byte budget, not by
 // admitted linguistic complexity; unresident shards can be decoded again.
 if let Ok(mut c)=cache.lock(){let budget=(memory/8).min(8<<20);while c.extent.saturating_add(required)>budget&&!c.rows.is_empty(){let victim=c.rows.iter().min_by_key(|(_,(_,_,age))|*age).map(|(k,_)|k.clone()).unwrap();if let Some((_,n,_))=c.rows.remove(&victim){c.extent=c.extent.saturating_sub(n);}}
  if required<=budget&&!c.rows.contains_key(&id){c.age=c.age.saturating_add(1);let now=c.age;c.rows.insert(id,(value.clone(),required,now));c.extent=c.extent.saturating_add(required);}
 }
 Ok(Some(value))
}
fn bucket(namespace:&str,word:&str)->String{let h=hash(word.as_bytes());format!("{namespace}:{}",&h[..2])}
fn source_receipt(pack:&Pack,m:&Value,section_key:&str)->Value{json!({"actualOriginalMorphosyntaxBundleSha256":m["packedSha256"],"actualOriginalMorphosyntaxSectionSha256":m["sections"][section_key]["decodedSha256"],"originalStructureRevision":pack.model.revision,"originalSurfaceRevision":pack.surface["revision"],"originalRetainedFitSha256":m["source"]["originalRetainedFitSha256"],"sourceOnlyNoTraining":true,"worldFactsAsserted":false})}
pub fn token_profiles(pack:&Pack,node:&Value,memory:u64)->Result<Option<Value>>{
 let Some(m)=manifest(pack)?else{return Ok(None);};let Some(surface)=node["surface"].as_str().map(str::to_lowercase)else{return Ok(None);};let Some(pos)=node["partOfSpeech"].as_str()else{return Ok(None);};let relation=node["relation"].as_str().unwrap_or("");let key=bucket("surface",&surface);let Some(rows)=section(pack,&key,memory)?else{return Ok(None);};
 let compatible=|r:&&Value|r["pos"]==pos&&node["tag"].as_str().unwrap_or("").split('|').filter_map(|v|v.split_once('=')).all(|(k,v)|r["features"][k].as_str().is_none_or(|f|f.split(',').any(|a|v.split(',').any(|b|a==b))));
 let observed=rows[&surface].as_array().into_iter().flatten().filter(compatible).cloned().collect::<Vec<_>>();if observed.is_empty(){return Ok(None);}
 let exact=observed.iter().filter(|r|r["relation"]==relation).cloned().collect::<Vec<_>>();let source_role=!exact.is_empty();let candidates=if source_role{exact}else{observed};
 Ok(Some(json!({"surface":surface,"originalTokenSpan":node["byteSpan"],"actualSourcePartOfSpeech":pos,"actualSourceDependencyRelation":relation,"actualExactSourceDependencyRelation":source_role,"actualOriginalRoleCompatibleProfiles":candidates,"actualSourceProfileSetComplete":true,"qualification":source_receipt(pack,m,&key),"morphologyNotIdentity":true})))
}
pub fn unique_feature(profile:&Value,key:&str)->Option<String>{
 let rows=profile["actualOriginalRoleCompatibleProfiles"].as_array()?;
 let mut values=BTreeSet::new();for row in rows{let value=row["features"][key].as_str()?;if value.contains(','){return None;}values.insert(value.to_owned());}
 if values.len()==1{values.into_iter().next()}else{None}
}
pub fn lemma_forms(pack:&Pack,kind:&str,lemma:&str,memory:u64)->Result<Option<Value>>{
 let Some(m)=manifest(pack)?else{return Ok(None);};if !matches!(kind,"class"|"property"){return Ok(None);}let label=format!("{kind}:{}",lemma.to_lowercase());let key=bucket("lemma",&label);
 let Some(rows)=section(pack,&key,memory)?else{return Ok(None);};let Some(forms)=rows[&label].as_array()else{return Ok(None);};
 Ok(Some(json!({"kind":kind,"lemma":lemma,"actualOriginalSourceLemmaForms":forms,"qualification":source_receipt(pack,m,&key)})))
}
pub fn grammar(pack:&Pack,memory:u64)->Result<Option<Value>>{
 let Some(m)=manifest(pack)?else{return Ok(None);};let Some(data)=section(pack,"construction",memory)?else{return Ok(None);};
 Ok(Some(json!({"actualOriginalCopularConstructionInventory":data.as_ref(),"qualification":source_receipt(pack,m,"construction")})))
}
