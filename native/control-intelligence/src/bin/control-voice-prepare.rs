//! Prepare an exact fit plan from explicitly admitted original recordings.
//! Held-out identities are provided by the independent evaluator; this
//! operator never opens a calibration or evaluation recording/transcript.
use control_intelligence::voice::{offline_corpus::*,scorer::{self,sha256},sequence::Evidence,
    source_profile,temporal::{self,Spec},temporal_artifact::read_bounded,
    temporal_evidence::{ConvertedEvidence,TemporalEvidence}};
use serde::Deserialize;
use serde_json::json;
use std::{collections::BTreeSet,env,fs::OpenOptions,io::Write,path::{Path,PathBuf}};

#[derive(Deserialize)]
#[serde(deny_unknown_fields,rename_all="camelCase")]
struct Row{
    id:String,audio_file:PathBuf,transcript_file:PathBuf,source_root:String,source_sha256:String,
    transcript_sha256:String,speaker_id:String,source_group:String,permission_id:String,kind:String,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields,rename_all="camelCase")]
struct Inventory{
    schema:String,permission_manifest_sha256:String,spec:Spec,fit:Vec<Row>,excluded:Vec<Excluded>,
    learning_rate:f64,batch_size:usize,epochs:u64,
}
fn fit_vocabulary(chars:BTreeSet<char>)->Result<Vec<String>>{
    if chars.is_empty()||chars.iter().any(|c|c.is_control())||chars.len()>=96{
        return Err("E_CTC_VOCABULARY: exact fit observation exceeds native Unicode inventory; no symbol was dropped".into());
    }
    Ok(std::iter::once(String::new()).chain(chars.into_iter().map(|c|c.to_string())).collect())
}
fn prepare(inventory_path:&Path,permission_path:&Path,output:&Path)->Result<()>{
    require_clean_native_build()?;
    let bytes=read_bounded(inventory_path,MAX_PLAN)?;let mut inventory:Inventory=parse(&bytes)?;
    if inventory.schema!="asterion.control.temporal-fit-inventory/1"||!inventory.spec.vocabulary.is_empty()||
        inventory.spec.confidence_gate.is_some()||!inventory.spec.lexical_prior.is_empty()||inventory.fit.is_empty()||inventory.fit.len()>temporal::MAX_EVIDENCE{
        return Err("E_CTC_PREPARE: explicit original fit inventory, empty fit-only vocabulary and uncalibrated profile required".into());
    }
    // Validate the numerical profile before opening any candidate audio. The
    // vocabulary itself will be fitted only after actual reference admission.
    let mut profile=inventory.spec.clone();profile.vocabulary=vec!["".into(),"a".into()];profile.validate()?;
    let permissions:Permissions=parse(&pinned(permission_path,&inventory.permission_manifest_sha256,MAX_PLAN)?)?;
    if permissions.schema!="asterion.control.acoustic-permissions/1"{return Err("E_CTC_PERMISSION: exact fit permission manifest required".into());}
    let mut allowed=BTreeSet::new();
    for p in &permissions.authorized_sources{
        if p.permitted_use!="fit"||!hash(&p.source_sha256)||p.permission_id.is_empty()||p.source_root.is_empty(){
            return Err("E_CTC_PERMISSION: fit-only source permission metadata required".into());
        }
        allowed.insert((p.permission_id.as_str(),p.source_root.as_str(),p.source_sha256.as_str()));
    }
    let base=inventory_path.canonicalize().map_err(|e|e.to_string())?.parent().ok_or("E_CTC_PREPARE: inventory directory required")?.to_owned();
    let output_parent=output.parent().filter(|p|!p.as_os_str().is_empty()).unwrap_or(Path::new(".")).canonicalize().map_err(|e|e.to_string())?;
    if output_parent!=base{return Err("E_CTC_PREPARE: plan must remain beside its original relative source inventory".into());}
    let mut seen=BTreeSet::new();let mut original_sources=BTreeSet::new();let mut chars=BTreeSet::new();let mut lexical_prior=std::collections::BTreeMap::<String,u64>::new();let mut fit=Vec::new();
    for row in inventory.fit{
        // Fail before file access if this identity belongs to held-out work
        // or lacks the operator's separately pinned permission metadata.
        if row.kind!="human"||!hash(&row.source_sha256)||!hash(&row.transcript_sha256)||
            !allowed.contains(&(row.permission_id.as_str(),row.source_root.as_str(),row.source_sha256.as_str()))||
            !seen.insert(row.id.clone())||!original_sources.insert(row.source_sha256.clone())||
            inventory.excluded.iter().any(|e|e.id==row.id||e.source_sha256==row.source_sha256||
                e.speaker_id==row.speaker_id||e.source_group==row.source_group){
            return Err("E_CTC_PREPARE: duplicate, held-out or unauthorized fit source".into());
        }
        let (pcm,transcript)=decode_original(&base,&row.audio_file,&row.transcript_file,profile.audio_profile,
            &row.source_sha256,&row.transcript_sha256)?;
        if transcript.chars().any(char::is_control){return Err("E_CTC_PREPARE: reference contains unsupported control symbols; no normalization was performed".into());}
        let (labels,_)=temporal::fit_label_symbols(&profile,&transcript)?;chars.extend(labels.chars());
        for word in temporal::fit_lexical_words(&profile,&transcript){let n=lexical_prior.entry(word).or_default();*n=n.checked_add(1).ok_or("E_RESOURCE: source lexical count overflow")?;}
        let raw_pcm=scorer::pcm_sha256(&pcm);
        let source_frames=pcm.len()as u64/profile.audio_profile.channels()as u64;
        let mut e=Evidence{id:row.id,source_root:row.source_root,source_sha256:row.source_sha256,
            pcm_sha256:raw_pcm.clone(),transcript_sha256:row.transcript_sha256,speaker_id:row.speaker_id,
            source_group:row.source_group,permission_id:row.permission_id,permitted_use:"fit".into(),kind:row.kind,
            start_sample:0,end_sample:pcm.len()as u64,label_kind:"utterance_text".into()};
        let evidence=if profile.audio_profile.is_original(){TemporalEvidence::Original(e)}
            else{
                let converted=source_profile::convert(profile.audio_profile,&pcm,2048,false)?;
                let conversion_pin=converted.receipt.digest()?;
                e.pcm_sha256=converted.receipt.analysis_pcm_sha256.clone();e.end_sample=converted.pcm.len()as u64;
                let provenance=sha256(&serde_json::to_vec(&json!({"sourceRoot":e.source_root,"sourceSha256":e.source_sha256,
                    "sourcePcmSha256":raw_pcm,"transcriptSha256":e.transcript_sha256,"speaker":e.speaker_id,
                    "work":e.source_group,"permission":e.permission_id,"sourceProfile":profile.audio_profile.id(),
                    "conversionReceiptSha256":conversion_pin})).map_err(|e|e.to_string())?);
                TemporalEvidence::Converted(ConvertedEvidence{schema:"asterion.control.temporal-converted-evidence/1".into(),
                    analysis_evidence:e,source_profile:profile.audio_profile,source_pcm_sha256:raw_pcm,source_frames,
                    source_provenance_sha256:provenance,conversion_receipt_sha256:conversion_pin})
            };
        evidence.validate(profile.audio_profile)?;
        fit.push(FitRow{audio_file:row.audio_file,transcript_file:row.transcript_file,evidence});
    }
    inventory.spec.vocabulary=fit_vocabulary(chars)?;inventory.spec.lexical_prior=lexical_prior;
    let plan=Plan{schema:"asterion.control.temporal-fit-plan/1".into(),permission_manifest_sha256:inventory.permission_manifest_sha256,
        spec:inventory.spec,fit,excluded:inventory.excluded,learning_rate:inventory.learning_rate,
        batch_size:inventory.batch_size,epochs:inventory.epochs};
    // Includes decoded PCM overlaps against sealed evaluator identities.
    plan.validate(&permissions)?;
    let bytes=serde_json::to_vec(&plan).map_err(|e|e.to_string())?;let pin=sha256(&bytes);
    let mut file=OpenOptions::new().create_new(true).write(true).open(output).map_err(|e|e.to_string())?;
    file.write_all(&bytes).and_then(|_|file.sync_all()).map_err(|e|e.to_string())?;
    println!("{}",json!({"state":"fit_plan_prepared","fitPlanSha256":pin,"fitRecordings":plan.fit.len(),
        "fitVocabularyScalars":plan.spec.vocabulary.len()-1,"permissionMetadataMatched":true,
        "sourceRightsIndependentlyVerified":false,"heldOutAudioRead":false,"recognitionAcquired":false}));
    Ok(())
}
fn main(){
    let args=env::args().skip(1).collect::<Vec<_>>();
    let result=if args.len()==3{prepare(Path::new(&args[0]),Path::new(&args[1]),Path::new(&args[2]))}
        else{Err("usage: control-voice-prepare FIT_INVENTORY.json PERMISSIONS.json NEW_FIT_PLAN.json".into())};
    if let Err(error)=result{eprintln!("{}",json!({"state":"blocked","error":error,"recognitionAcquired":false}));std::process::exit(1);}
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn inventory_uses_every_actual_fit_symbol_without_normalization(){
        let chars="é aA".chars().collect::<BTreeSet<_>>();
        let result=fit_vocabulary(chars).unwrap();
        assert_eq!(result,vec![""," ","A","a","é"]);
        assert!(fit_vocabulary("a\n".chars().collect()).is_err());
    }
}
