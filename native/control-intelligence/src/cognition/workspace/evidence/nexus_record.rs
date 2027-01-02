//! Exact host-admitted immutable Nexus record as a structured source.
//! A package record's statements remain source claims, not world truth;
//! no package task, computation, signing, write or retention is granted.
use serde_json::Value;
fn pin(v:&Value)->bool{v.as_str().is_some_and(|s|s.len()==64&&s.bytes().all(|b|b.is_ascii_hexdigit()))}
pub(super) fn validate(root:&str,revision:&str,sha:&str,kind:&str,text:&str,has_supplied_facts:bool)->Result<bool,String>{
 if !root.starts_with("reviewed-nexus-record:"){return Ok(false);}
 // Legacy transient textual projection never acquired structured rights.
 if text.starts_with("Exact immutable Asterion record projection; package SHA-256: "){return Ok(false);}
 let invalid=||"E_EVIDENCE: exact immutable Nexus native record source differs".to_owned();
 let doc:Value=serde_json::from_str(text).map_err(|_|invalid())?;
 if kind!="document"||has_supplied_facts||asterion_store::persistence::hash(text.as_bytes())!=sha||doc.as_object().is_none_or(|o|o.len()!=14)||doc["schema"]!="asterion.control.reviewed-nexus-native-record/1"||
    !pin(&doc["actualPackageItemId"])||!pin(&doc["actualOriginalPackageSha256"])||!pin(&doc["actualOriginalPackageRevision"])||doc["actualOriginalPackageRevision"]!=revision||!pin(&doc["actualOriginalRecordDigest"])||
    !doc["actualOriginalNamespace"].as_str().is_some_and(|v|!v.is_empty())||!matches!(doc["actualOriginalProfile"].as_str(),Some("K01"|"K02"|"K03"|"K04"|"K05"|"K06"|"K07"|"E01"|"E02"|"E03"|"E04"|"E05"|"E06"|"E07"|"E09"))||
    !matches!(doc["actualOriginalRecordCategory"].as_str(),Some("objects"|"assertions"|"relations"|"mechanisms"))||!doc["actualOriginalRecordId"].as_str().is_some_and(|id|!id.is_empty())||
    !doc["actualOriginalNativeRecord"].is_object()||doc["actualOriginalNativeRecord"]["id"]!=doc["actualOriginalRecordId"]||
    ["contentExecutionAuthorized","separateRetentionAuthorized","wholePackageUnderstood","externalEffectsAuthorized"].iter().any(|k|doc[*k]!=false){return Err(invalid());}
 let identity=format!("{}\n{}\n{}\n{}",doc["actualPackageItemId"].as_str().ok_or_else(invalid)?,revision,doc["actualOriginalRecordCategory"].as_str().ok_or_else(invalid)?,doc["actualOriginalRecordDigest"].as_str().ok_or_else(invalid)?);
 if root!=format!("reviewed-nexus-record:{}",asterion_store::persistence::hash(identity.as_bytes())){return Err(invalid());}
 // The host's current lease has already verified the full native record
 // canonical selection digest against an exact re-get. The transport's
 // whole-body SHA and this provenance bind that selection to the observed
 // immutable data without creating a new authority or another truth claim.
 Ok(true)
}
pub(super) fn structured(body:&Value)->bool{body["schema"]=="asterion.control.reviewed-nexus-native-record/1"}
