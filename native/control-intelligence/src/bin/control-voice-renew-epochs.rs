//! Explicit same-inventory acoustic successor. It renews fit epochs without
//! reading held-out audio, changing the numerical profile, discarding
//! optimizer history, or silently accepting a new native build.
use control_intelligence::voice::{offline_corpus::*,scorer::sha256,temporal_artifact::{self,read_bounded}};
use serde_json::json;
use std::{env,fs::OpenOptions,io::Write,path::Path};

fn run(old_plan_path:&Path,permission_path:&Path,prior:&Path,prior_pin:&str,
    prior_native_inputs:&str,additional_epochs:u64,new_plan_path:&Path,new_checkpoint:&Path)->Result<()>{
    require_clean_native_build()?;
    if additional_epochs==0||!hash(prior_native_inputs){return Err("E_CTC_EPOCH_RENEWAL: positive epochs and exact prior build required".into());}
    let old_bytes=read_bounded(old_plan_path,MAX_PLAN)?;let old_pin=sha256(&old_bytes);
    let mut plan:Plan=parse(&old_bytes)?;
    let permissions:Permissions=parse(&pinned(permission_path,&plan.permission_manifest_sha256,MAX_PLAN)?)?;
    plan.validate(&permissions)?;
    let exclusions=plan.exclusions_pin()?;
    let (mut trainer,manifest)=temporal_artifact::load(prior,prior_pin)?;
    if manifest.native_inputs_sha256!=prior_native_inputs{
        return Err("E_CTC_EPOCH_RENEWAL: prior native build differs from the explicit successor input".into());
    }
    plan.validate_resume(&trainer,&old_pin,&exclusions)?;
    if trainer.visits!=plan.visits_total()?{
        return Err("E_CTC_EPOCH_RENEWAL: complete the prior fit plan before renewing epochs".into());
    }
    let base_inference=temporal_artifact::inference_bytes(&trainer.model)?;
    if sha256(&base_inference)!=manifest.inference_sha256{
        return Err("E_CTC_EPOCH_RENEWAL: identical prior inference bytes required".into());
    }
    let parent=old_plan_path.canonicalize().map_err(|e|e.to_string())?.parent().ok_or("E_CTC_EPOCH_RENEWAL: original source directory required")?.to_owned();
    let destination=new_plan_path.parent().filter(|p|!p.as_os_str().is_empty()).unwrap_or(Path::new(".")).canonicalize().map_err(|e|e.to_string())?;
    if destination!=parent||new_plan_path.exists()||new_checkpoint.exists(){
        return Err("E_CTC_EPOCH_RENEWAL: write an independent plan beside the same original sources and a new checkpoint".into());
    }
    let prior_epochs=plan.epochs;
    plan.epochs=plan.epochs.checked_add(additional_epochs).ok_or("E_RESOURCE: native epoch count overflow")?;
    plan.validate(&permissions)?;
    if plan.exclusions_pin()?!=exclusions{return Err("E_CTC_EPOCH_RENEWAL: sealed evaluator changed".into());}
    let bytes=serde_json::to_vec(&plan).map_err(|e|e.to_string())?;let pin=sha256(&bytes);
    // Every fit row, source permission, decoder, vocabulary and numerical
    // setting remains unchanged. Global Adam counters and exact model
    // bytes survive; only the total visit grant and its plan hash change.
    trainer.plan_sha256=pin.clone();
    plan.validate_resume(&trainer,&pin,&exclusions)?;
    if sha256(&temporal_artifact::inference_bytes(&trainer.model)?)!=manifest.inference_sha256{
        return Err("E_CTC_EPOCH_RENEWAL: renewal altered the fitted model".into());
    }
    let mut file=OpenOptions::new().create_new(true).write(true).open(new_plan_path).map_err(|e|e.to_string())?;
    file.write_all(&bytes).and_then(|_|file.sync_all()).map_err(|e|e.to_string())?;
    let receipt=json!({"schema":"asterion.control.temporal-epoch-renewal/1","priorPlanSha256":old_pin,
        "planSha256":pin,"priorManifestSha256":prior_pin,"priorNativeInputsSha256":prior_native_inputs,
        "nativeInputsSha256":env!("CONTROL_BUILD_INPUTS_SHA256"),"priorEpochs":prior_epochs,
        "totalEpochs":plan.epochs,"retainedVisits":trainer.visits,"retainedUpdates":trainer.updates,
        "sameInferenceSha256":manifest.inference_sha256,"fitRowsChanged":false,"heldOutEvidenceChanged":false,
        "heldOutAudioRead":false,"optimizerReset":false,"recognitionAcquired":false,"activationAuthorized":false});
    let saved=temporal_artifact::save(new_checkpoint,&trainer,Some(prior_pin.into()),&receipt)?;
    println!("{}",json!({"state":"epoch_renewed_unaccepted","manifestSha256":saved["manifestSha256"],
        "newPlanSha256":pin,"priorEpochs":prior_epochs,"totalEpochs":plan.epochs,"visits":trainer.visits,
        "planVisits":plan.visits_total()?,"sameInferenceSha256":manifest.inference_sha256,
        "recognitionAcquired":false,"activationAuthorized":false}));
    Ok(())
}
fn main(){
    let args=env::args().skip(1).collect::<Vec<_>>();
    let result=if args.len()==8{match args[5].parse::<u64>(){
        Ok(epochs)=>run(Path::new(&args[0]),Path::new(&args[1]),Path::new(&args[2]),&args[3],&args[4],epochs,Path::new(&args[6]),Path::new(&args[7])),
        Err(_)=>Err("E_CTC_EPOCH_RENEWAL: explicit positive additional epochs".into())
    }}else{Err("usage: control-voice-renew-epochs OLD_PLAN FIT_PERMISSIONS PRIOR_CHECKPOINT PRIOR_MANIFEST_SHA PRIOR_NATIVE_INPUTS_SHA ADDITIONAL_EPOCHS NEW_PLAN NEW_CHECKPOINT".into())};
    if let Err(error)=result{eprintln!("{}",json!({"state":"blocked","error":error,"recognitionAcquired":false}));std::process::exit(1);}
}
