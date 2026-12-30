//! Exact measured foreground-source fields for the existing native goal
//! workflow and research adapters. The original source bytes are retained
//! only in the current authorized source packet. No transcript candidate,
//! raw waveform, predicted identity or speech timing is a dataflow port.
use serde_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet};
pub(super) const KIND:&str="reviewed-original-acoustic-observation";
const PCM:&str="/actualForegroundPcmCaptureReceipt";
const UNTRANSCRIBED:&str="/actualOriginalUntranscribedAcousticObservation";
const REVISION:&str="/actualNativeSpeechRecognitionCandidateReceipt/actualNativeAcousticPrefixRevision";
fn hex(v:&str)->bool{v.len()==64&&v.bytes().all(|b|b.is_ascii_hexdigit())}
fn sha(v:&str)->String{asterion_store::persistence::hash(v.as_bytes())}
#[derive(Clone)]pub(super) struct Projection{pub pcm_sha:String,pub fields:BTreeMap<String,String>}
fn numeric_measurement(v:&Value)->bool{match v{Value::Number(_)|Value::Null=>true,Value::Array(a)=>a.iter().all(numeric_measurement),Value::Object(o)=>o.values().all(numeric_measurement),_=>false}}
fn add_field(doc:&Value,prefix:&str,name:&str,fields:&mut BTreeMap<String,String>,allow_array:bool){
 let path=format!("{prefix}/{name}");let Some(value)=doc.pointer(&path)else{return;};
 if value.as_u64().is_some()||allow_array&&value.as_array().is_some_and(|v|!v.is_empty())&&numeric_measurement(value){
  fields.insert(path,name.strip_prefix("actual").unwrap_or(name).to_owned());
 }
}
fn valid_energy_rows(pcm:&Value,frames:u64)->bool{
 let Some(rows)=pcm["actualAcceptedAcousticEnergySpans"].as_array()else{return false;};let mut at=0u64;
 for r in rows{let(Some(a),Some(b),Some(sum),Some(peak))=(r["actualFirstAcceptedSampleFrame"].as_u64(),r["actualEndExclusiveAcceptedSampleFrame"].as_u64(),r["actualSumSquaredPcm16Samples"].as_u64(),r["actualAbsolutePeakPcm16"].as_u64())else{return false;};
  if a<at||b<=a||b>frames||peak>32768||sum>(b-a).saturating_mul(32768*32768).saturating_mul(pcm["actualInterleavedChannelCount"].as_u64().unwrap_or(0)){return false;}at=b;
 }true
}
fn checked_numeric_rows(v:&Value,expected:&[&str])->bool{v.as_array().is_some_and(|rows|rows.iter().all(|r|r.as_object().is_some_and(|o|o.len()==expected.len())&&expected.iter().all(|k|r[*k].as_u64().is_some())))}
pub(super) fn project(root:&str,doc:&Value)->Option<Projection>{
 let recognized=root.strip_prefix("reviewed-elysium-voice:").is_some_and(hex)&&matches!(doc["schema"].as_str(),Some("asterion.control.elysium-reviewed-live-voice-source/1"|"asterion.control.elysium-reviewed-foreground-voice-source/2"|"asterion.control.elysium-reviewed-attached-voice-source/3"));
 let untranscribed=root.strip_prefix("reviewed-elysium-acoustic:").is_some_and(hex)&&doc["schema"]=="asterion.control.elysium-untranscribed-foreground-acoustic-source/1";
 if !(recognized||untranscribed)||doc["newMicrophoneOrScreenCaptureAuthorized"]!=false||doc["durableAudioOrConversationRetentionAuthorized"]!=false||untranscribed&&(doc["ownerUtteranceOrExternalExecutionAuthorized"]!=false||doc.get("actualNativeSpeechRecognitionCandidateReceipt").is_some()||doc.pointer(&format!("{UNTRANSCRIBED}/recognitionAcquired"))!=Some(&Value::Bool(false))){return None;}
 let pcm=doc.pointer(PCM)?;let pcm_sha=pcm["actualPcm16LittleEndianSha256"].as_str().filter(|v|hex(v))?;let frames=pcm["actualAcceptedPcmFrameCount"].as_u64()?;let rate=pcm["actualSampleRateHz"].as_u64()?;let channels=pcm["actualInterleavedChannelCount"].as_u64()?;
 let opened=pcm["actualCaptureOpenedElapsedMs"].as_u64()?;let first=pcm["actualFirstAcceptedChunkElapsedMs"].as_u64()?;let last=pcm["actualLastAcceptedChunkElapsedMs"].as_u64()?;let closed=pcm["actualCaptureClosedElapsedMs"].as_u64()?;
 if !(8000..=96000).contains(&rate)||frames==0||frames>30*rate||!matches!(channels,1|2)||opened>first||first>last||last>closed||pcm["rawPcmOrAudioFileRetained"]!=false||pcm["microphoneClosureConfirmed"]!=true||pcm["absoluteAcousticWordTimingEstablished"]!=false||pcm["acousticEnergyNotSpeechOrSpeakerIdentity"]!=true{return None;}
 let mut fields=BTreeMap::new();
 for name in ["actualAcceptedPcmFrameCount","actualSampleRateHz","actualInterleavedChannelCount","actualCaptureOpenedElapsedMs","actualFirstAcceptedChunkElapsedMs","actualLastAcceptedChunkElapsedMs","actualCaptureClosedElapsedMs","actualDeviceMonotonicClockWitnessCount","actualLastDeviceFramePosition","actualLastDeviceMonotonicNanos"]{add_field(doc,PCM,name,&mut fields,false);}
 if valid_energy_rows(pcm,frames)&&checked_numeric_rows(&pcm["actualAcceptedAcousticEnergySpans"],&["actualFirstAcceptedSampleFrame","actualEndExclusiveAcceptedSampleFrame","actualSumSquaredPcm16Samples","actualAbsolutePeakPcm16"]){add_field(doc,PCM,"actualAcceptedAcousticEnergySpans",&mut fields,true);}
 if checked_numeric_rows(&pcm["actualAcceptedDeviceClockAnchorReceipts"],&["actualReadFrameCountAtWitness","actualDeviceFramePosition","actualDeviceMonotonicNanos","actualHostMonotonicBeforeNanos","actualHostMonotonicAfterNanos","actualHostElapsedBeforeNanos","actualHostElapsedAfterNanos","actualDeviceBufferFrames"]){add_field(doc,PCM,"actualAcceptedDeviceClockAnchorReceipts",&mut fields,true);}
 let prefix=if untranscribed{UNTRANSCRIBED}else{REVISION};if let Some(revision)=doc.pointer(prefix){
  let final_source=&revision["actualFinalSourceIdentity"];let structure=&revision["actualOriginalAcousticStructureReceipt"];
  if final_source["actualOriginalAcceptedPcmSha256"]==pcm_sha&&final_source["actualOriginalAcceptedPcmSourceFrames"]==json!(frames)&&crate::voice::source_acoustic_structure::valid(structure,pcm,final_source){
   let prefix=format!("{prefix}/actualOriginalAcousticStructureReceipt");for name in ["actualAnalysisWindowSourceFrames","actualSpectralFftSize","actualOriginalFrequencyBandEdgesHz","actualAnalysisGroupCompleteWindows","actualAnalyzedCompleteSourceFrames","actualUnanalyzedTrailingSourceFrames"]{add_field(doc,&prefix,name,&mut fields,true);}
   let keys=["actualFirstOriginalAcceptedPcmFrame","actualEndExclusiveOriginalAcceptedPcmFrame","actualCompleteAnalysisWindowCount","actualPerBandSpectralPowerSumNanounits","actualTotalSpectralPowerSumNanounits","actualSpectralPowerFrequencyMomentNanoMilliHz","actualSpectralCentroidMilliHz","actualStrongestMeasuredFrequencyBandIndices","actualDcRemovedMeanSquareSumNanounits","actualDcRemovedMeanSquareRangeNanounits","actualAdjacentSpectralDistributionDifferenceSumPpm","actualAdjacentAnalysisComparisonCount"];
   if structure["actualOriginalAcousticStructureSpans"].as_array().is_some_and(|rows|rows.iter().all(|r|r.as_object().is_some_and(|o|o.len()==keys.len()&&keys.iter().all(|k|o.contains_key(*k)))&&numeric_measurement(r))){add_field(doc,&prefix,"actualOriginalAcousticStructureSpans",&mut fields,true);}
  }
 }
 (!fields.is_empty()).then_some(Projection{pcm_sha:pcm_sha.into(),fields})
}
const PROJECTION:&str="asterion.control.exact-foreground-acoustic-workflow-measurements/1";
fn projection_scope(root:&str,parent_sha:&str,projected_sha:&str,refs:&Value)->Option<String>{asterion_store::operative::digest("control.goal-workflow.exact-acoustic-measurement-projection",&json!([root,parent_sha,projected_sha,refs])).ok()}
fn field_ref_valid(root:&str,pointer:&str,r:&Value)->bool{
 let (suffix,epistemic)=if root.starts_with("reviewed-elysium-acoustic:"){("actual-untranscribed-pcm-source","observed")}else if pointer.starts_with(REVISION){("conditional-recognition","hypothesis")}else{("actual-pcm-source","observed")};
 r["sourceRoot"]==root&&r["sourceFactId"]==format!("{root}:{suffix}")&&r["sourceFactDigest"].as_str().is_some_and(hex)&&r["actualOriginalSourceFactEpistemic"]==epistemic
}
fn measurement_value(pointer:&str,v:&Value)->bool{let field=pointer.rsplit('/').next().unwrap_or("");if matches!(field,"actualAcceptedAcousticEnergySpans"|"actualAcceptedDeviceClockAnchorReceipts"|"actualOriginalFrequencyBandEdgesHz"|"actualOriginalAcousticStructureSpans"){v.as_array().is_some_and(|a|!a.is_empty())&&numeric_measurement(v)}else{v.as_u64().is_some()}}
fn approved_original_role(pointer:&str,role:&str)->bool{
 let PCM_fields=["actualAcceptedPcmFrameCount","actualSampleRateHz","actualInterleavedChannelCount","actualCaptureOpenedElapsedMs","actualFirstAcceptedChunkElapsedMs","actualLastAcceptedChunkElapsedMs","actualCaptureClosedElapsedMs","actualDeviceMonotonicClockWitnessCount","actualLastDeviceFramePosition","actualLastDeviceMonotonicNanos","actualAcceptedAcousticEnergySpans","actualAcceptedDeviceClockAnchorReceipts"];
 let measured=["actualAnalysisWindowSourceFrames","actualSpectralFftSize","actualOriginalFrequencyBandEdgesHz","actualAnalysisGroupCompleteWindows","actualAnalyzedCompleteSourceFrames","actualUnanalyzedTrailingSourceFrames","actualOriginalAcousticStructureSpans"];
 let Some((prefix,field))=pointer.rsplit_once('/')else{return false;};
 field.strip_prefix("actual")==Some(role)&&(prefix==PCM&&PCM_fields.contains(&field)||[format!("{UNTRANSCRIBED}/actualOriginalAcousticStructureReceipt"),format!("{REVISION}/actualOriginalAcousticStructureReceipt")].iter().any(|p|p==prefix)&&measured.contains(&field))
}
/// Materialize a deterministic *source-derived* measurement projection,
/// not a replacement original. The actual original full bytes never enter
/// skill/research inputs; every exposed value retains its exact original
/// pointer, source-root hash and admissible fact receipt.
pub(super) fn observation(root:&str,parent_sha:&str,original:&Value,projection:&Projection,facts:&BTreeMap<String,Value>)->Option<Value>{
 if root.rsplit_once(':').map(|(_,x)|x)!=Some(parent_sha)||!hex(parent_sha){return None;}
 let mut values=BTreeMap::<String,Value>::new();let mut lineage=BTreeMap::<String,Value>::new();let mut pointers=vec![];
 for (pointer,role)in &projection.fields{
  let fact=facts.get(pointer)?;let value=original.pointer(pointer)?;
  if !field_ref_valid(root,pointer,fact)||!approved_original_role(pointer,role)||!measurement_value(pointer,value)||values.insert(role.clone(),value.clone()).is_some(){return None;}
  let projected_pointer=format!("/actualMeasurementValues/{role}");lineage.insert(projected_pointer.clone(),json!({"actualOriginalSourcePointer":pointer,"actualOriginalMeasurementFactReference":fact,"actualOriginalMeasuredValueSha256":sha(&value.to_string())}));pointers.push(projected_pointer);
 }
 let lineage=json!(lineage);let body=json!({"schema":PROJECTION,"actualOriginalReviewedSourceRoot":root,"actualOriginalReviewedSourceSha256":parent_sha,"actualOriginalAcceptedPcmSha256":projection.pcm_sha,"actualMeasurementValues":values,"actualExactOriginalMeasurementFieldLineage":lineage,"actualSourceProjectionNotOriginalFullBytes":true,"actualRawPcmOrTranscriptRoleAdmitted":false,"actualWorldSpeechSpeakerOrPhysicalIdentityEstablished":false,"externalEffectsAuthorized":false});
 let raw=body.to_string();let digest=sha(&raw);let scope=projection_scope(root,parent_sha,&digest,&lineage)?;
 Some(json!({"sourceId":root,"sourceKind":KIND,"sourceScopeDigest":scope,"sourceSha256":digest,"sourceJson":raw,"selectedPointers":pointers,"originalIndependentWitnessSha256s":[parent_sha,projection.pcm_sha],"actualOriginalReviewedSourceSha256":parent_sha,"actualAcousticMeasurementSourceFieldsOnly":true,"actualRawPcmOrTranscriptRoleAdmitted":false,"originalSourceSelected":true,"externalEffectsAuthorized":false}))
}
/// Revalidate independently at every workflow/research source consumer.
/// An exact selected pointer may name only the actual projected numeric
/// field with exact original lineage, never a recognition candidate.
pub(super) fn checked(row:&Value,doc:&Value)->Option<()>{
 let root=row["sourceId"].as_str()?;let source_sha=row["sourceSha256"].as_str().filter(|s|hex(s))?;let raw=row["sourceJson"].as_str()?;let parent_sha=row["actualOriginalReviewedSourceSha256"].as_str().filter(|s|hex(s))?;
 let pcm_sha=doc["actualOriginalAcceptedPcmSha256"].as_str().filter(|v|hex(v))?;let lineage=doc["actualExactOriginalMeasurementFieldLineage"].as_object()?;
 let exact_keys=["schema","actualOriginalReviewedSourceRoot","actualOriginalReviewedSourceSha256","actualOriginalAcceptedPcmSha256","actualMeasurementValues","actualExactOriginalMeasurementFieldLineage","actualSourceProjectionNotOriginalFullBytes","actualRawPcmOrTranscriptRoleAdmitted","actualWorldSpeechSpeakerOrPhysicalIdentityEstablished","externalEffectsAuthorized"];
 if doc.as_object().is_none_or(|o|o.len()!=exact_keys.len()||exact_keys.iter().any(|k|!o.contains_key(*k))){return None;}
 if row["sourceKind"]!=KIND||row["originalSourceSelected"]!=true||row["externalEffectsAuthorized"]!=false||row["actualAcousticMeasurementSourceFieldsOnly"]!=true||row["actualRawPcmOrTranscriptRoleAdmitted"]!=false||
    doc["schema"]!=PROJECTION||doc["actualOriginalReviewedSourceRoot"]!=root||doc["actualOriginalReviewedSourceSha256"]!=parent_sha||root.strip_prefix("reviewed-elysium-voice:").or_else(||root.strip_prefix("reviewed-elysium-acoustic:"))!=Some(parent_sha)||
    doc["actualSourceProjectionNotOriginalFullBytes"]!=true||doc["actualRawPcmOrTranscriptRoleAdmitted"]!=false||doc["actualWorldSpeechSpeakerOrPhysicalIdentityEstablished"]!=false||doc["externalEffectsAuthorized"]!=false||
    row["originalIndependentWitnessSha256s"]!=json!([parent_sha,pcm_sha])||sha(raw)!=source_sha||row["sourceScopeDigest"].as_str()!=projection_scope(root,parent_sha,source_sha,&doc["actualExactOriginalMeasurementFieldLineage"]).as_deref(){return None;}
 let values=doc["actualMeasurementValues"].as_object()?;if values.is_empty()||values.len()!=lineage.len(){return None;}for(role,value)in values{
  let projected_pointer=format!("/actualMeasurementValues/{role}");let l=lineage.get(&projected_pointer)?;let original=l["actualOriginalSourcePointer"].as_str()?;
  if l.as_object().is_none_or(|o|o.len()!=3)||l["actualOriginalMeasurementFactReference"].as_object().is_none_or(|o|o.len()!=4){return None;}
  if !approved_original_role(original,role)||!field_ref_valid(root,original,&l["actualOriginalMeasurementFactReference"])||!measurement_value(original,value)||l["actualOriginalMeasuredValueSha256"]!=sha(&value.to_string()){return None;}
 }
 let mut selected=BTreeSet::new();for path in row["selectedPointers"].as_array()?.iter(){let path=path.as_str()?;if !selected.insert(path)||!lineage.contains_key(path){return None;}}
 (!selected.is_empty()).then_some(())
}
