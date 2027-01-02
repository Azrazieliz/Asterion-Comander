//! Offline empirical rejection-policy fitting on the already sealed
//! calibration partition. No evaluation data, weight updates, signatures,
//! installation or acceptance authority are admitted here.
use control_intelligence::voice::{offline_corpus::*,scorer::sha256,temporal_artifact::{self,read_bounded},
    temporal_confidence::{Features,Gate,SCHEMA as GATE_SCHEMA}};
use serde::Deserialize;
use serde_json::{json,Value};
use std::{collections::BTreeSet,env,fs::{self,OpenOptions},io::Write,path::Path};

#[derive(Deserialize)]
#[serde(deny_unknown_fields,rename_all="camelCase")]
struct Policy{schema:String,minimum_utterances:usize,minimum_correct_accepted:usize,maximum_wrong_accepted:usize}
#[derive(Clone,Copy)]
struct Sample{features:[f64;5],correct:bool}
fn feature_values(f:Features)->[f64;5]{
    // All five axes are expressed as minimum thresholds; entropy is reversed.
    [f.sequence_margin,f.active_frame_fraction,f.greedy_nonblank_fraction,
        f.mean_best_sequence_log_mass,-f.mean_posterior_entropy]
}
fn accepts(t:&[f64;5],s:&Sample)->bool{t.iter().zip(s.features).all(|(minimum,v)|v>=*minimum)}
fn counts(t:&[f64;5],samples:&[Sample])->(usize,usize){
    samples.iter().filter(|s|accepts(t,s)).fold((0,0),|(good,bad),s|if s.correct{(good+1,bad)}else{(good,bad+1)})
}
#[derive(Clone,Copy)]
struct Candidate{axis:usize,threshold:f64,good_lost:usize,bad_lost:usize}
fn better(a:Candidate,b:Candidate)->bool{
    // Deterministic greedy tightening: prefer the largest reduction in wrong
    // accepts per correct accept lost. Exact integer comparison; no float ties
    // in the scoring objective. No global optimum is asserted.
    let left=a.bad_lost as u128*(b.good_lost as u128+1);
    let right=b.bad_lost as u128*(a.good_lost as u128+1);
    left>right||left==right&&(a.bad_lost>b.bad_lost||
        a.bad_lost==b.bad_lost&&(a.good_lost<b.good_lost||
            a.good_lost==b.good_lost&&(a.axis<b.axis||
                a.axis==b.axis&&a.threshold.total_cmp(&b.threshold).is_lt())))
}
fn select(samples:&[Sample],policy:&Policy)->Result<([f64;5],usize,usize)>{
    if policy.schema!="asterion.control.temporal-development-gate-policy/1"||policy.minimum_utterances==0||
        policy.minimum_correct_accepted==0{return Err("E_CTC_CALIBRATION: explicit nonempty development policy required".into());}
    let mut thresholds=[0.0,0.0,0.0,-1e6,-5.0];
    loop{
        let (good,bad)=counts(&thresholds,samples);
        if good<policy.minimum_correct_accepted{return Err("E_CTC_CALIBRATION: insufficient correct eligible development evidence".into());}
        if bad<=policy.maximum_wrong_accepted{return Ok((thresholds,good,bad));}
        let active=samples.iter().filter(|s|accepts(&thresholds,s)).collect::<Vec<_>>();
        let mut best=None;
        for axis in 0..5{
            let mut rows=active.iter().map(|s|(s.features[axis],s.correct)).collect::<Vec<_>>();
            rows.sort_by(|a,b|a.0.total_cmp(&b.0));
            let(mut good_lost,mut bad_lost,mut i)=(0,0,0);
            while i<rows.len(){
                let value=rows[i].0;
                // Inclusive threshold: reject only preceding, strictly lower
                // feature groups. Equal scores cannot be split by labels.
                if value>thresholds[axis]&&bad_lost>0&&good-good_lost>=policy.minimum_correct_accepted{
                    let candidate=Candidate{axis,threshold:value,good_lost,bad_lost};
                    if best.is_none_or(|old|better(candidate,old)){best=Some(candidate);}
                }
                while i<rows.len()&&rows[i].0==value{
                    if rows[i].1{good_lost+=1;}else{bad_lost+=1;}i+=1;
                }
            }
        }
        let candidate=best.ok_or("E_CTC_CALIBRATION: sealed development features cannot meet the supplied rejection policy")?;
        thresholds[candidate.axis]=candidate.threshold;
    }
}
fn write_new(path:&Path,bytes:&[u8])->Result<String>{
    let mut file=OpenOptions::new().create_new(true).write(true).open(path).map_err(|e|e.to_string())?;
    file.write_all(bytes).and_then(|_|file.sync_all()).map_err(|e|e.to_string())?;Ok(sha256(bytes))
}
fn run(base_path:&Path,base_pin:&str,score_dir:&Path,report_pin:&str,policy_path:&Path,output:&Path)->Result<()>{
    require_clean_native_build()?;
    let base=pinned(base_path,base_pin,temporal_artifact::model_file_limit())?;
    let model=temporal_artifact::decode_model(&base,base_pin)?;
    if model.training_updates==0||model.spec.confidence_gate.is_some(){return Err("E_CTC_CALIBRATION: fitted uncalibrated base required".into());}
    let report_bytes=pinned(&score_dir.join("report.json"),report_pin,MAX_PLAN)?;
    let report:Value=parse(&report_bytes)?;
    if report["schema"]!="asterion.control.temporal-score-report/1"||report["purpose"]!="calibration"||
        report["artifactSha256"]!=base_pin||report["completePartition"]!=true||
        report["recognitionAcquired"]!=false||report["nativeInputsSha256"]!=env!("CONTROL_BUILD_INPUTS_SHA256"){
        return Err("E_CTC_CALIBRATION: exact unaccepted calibration report required; evaluation reports forbidden".into());
    }
    let run_pin=report["runSha256"].as_str().ok_or("E_CTC_CALIBRATION: missing run pin")?;
    let run:Value=parse(&pinned(&score_dir.join("run.json"),run_pin,MAX_PLAN)?)?;
    let rows=report["rowReceipts"].as_array().ok_or("E_CTC_CALIBRATION: complete row receipts required")?;
    if run["purpose"]!="calibration"||run["artifactSha256"]!=base_pin||
        run["scoreManifestSha256"]!=report["scoreManifestSha256"]||run["expectedUtterances"]!=json!(rows.len())||
        report["measurements"]["utterances"]!=json!(rows.len()){
        return Err("E_CTC_CALIBRATION: substituted or incomplete calibration run".into());
    }
    let policy_bytes=read_bounded(policy_path,64*1024)?;
    let policy:Policy=parse(&policy_bytes)?;
    if rows.len()<policy.minimum_utterances{return Err("E_CTC_CALIBRATION: development corpus below policy minimum".into());}
    let mut samples=Vec::new();let mut ids=BTreeSet::new();
    for (i,pin) in rows.iter().enumerate(){
        let pin=pin.as_str().ok_or("E_CTC_CALIBRATION: row hash")?;
        let row:Value=parse(&pinned(&score_dir.join(format!("row-{i:08}.json")),pin,MAX_PLAN)?)?;
        let id=row["id"].as_str().ok_or("E_CTC_CALIBRATION: row identity")?;
        if row["schema"]!="asterion.control.temporal-utterance-score/1"||row["runSha256"]!=run_pin||
            row["nativeRecognitionAcquired"]!=false||!ids.insert(id.to_owned()){
            return Err("E_CTC_CALIBRATION: substituted or duplicate development row".into());
        }
        if row["candidateEligible"]!=true{continue;}
        let f:Features=serde_json::from_value(row["developmentDecisionFeatures"].clone()).map_err(|e|e.to_string())?;
        if !f.valid(){return Err("E_CTC_CALIBRATION: invalid measured decision features".into());}
        let errors=row["measurements"]["rawCharacterErrors"].as_u64().ok_or("E_CTC_CALIBRATION: missing actual reference errors")?;
        let words=row["measurements"]["rawWordErrors"].as_u64().ok_or("E_CTC_CALIBRATION: missing actual word errors")?;
        samples.push(Sample{features:feature_values(f),correct:errors==0&&words==0});
    }
    let(thresholds,good,bad)=select(&samples,&policy)?;
    let gate=Gate{schema:GATE_SCHEMA.into(),base_artifact_sha256:base_pin.into(),
        development_evidence_sha256:sha256(&serde_json::to_vec(rows).map_err(|e|e.to_string())?),
        development_manifest_sha256:run["scoreManifestSha256"].as_str().ok_or("E_CTC_CALIBRATION: exact development manifest pin")?.into(),
        calibration_policy_sha256:sha256(&policy_bytes),
        minimum_sequence_margin:thresholds[0],minimum_active_fraction:thresholds[1],
        minimum_greedy_nonblank_fraction:thresholds[2],minimum_mean_best_sequence_log_mass:thresholds[3],
        maximum_mean_posterior_entropy:-thresholds[4]};
    gate.validate()?;
    let candidate=model.with_gate(gate.clone(),base_pin)?;
    let candidate_bytes=temporal_artifact::inference_bytes(&candidate)?;
    fs::create_dir(output).map_err(|e|format!("E_IO: new calibration candidate directory required: {e}"))?;
    let artifact_pin=write_new(&output.join("inference.bin"),&candidate_bytes)?;
    let gate_pin=write_new(&output.join("gate.json"),&serde_json::to_vec(&gate).map_err(|e|e.to_string())?)?;
    let receipt=json!({"schema":"asterion.control.temporal-calibration-receipt/1",
        "artifactSha256":artifact_pin,"baseArtifactSha256":base_pin,"gateSha256":gate_pin,
        "calibrationReportSha256":report_pin,"developmentManifestSha256":gate.development_manifest_sha256,
        "calibrationPolicySha256":gate.calibration_policy_sha256,"observedUtterances":rows.len(),
        "eligibleUtterances":samples.len(),"correctAccepted":good,"wrongAccepted":bad,
        "algorithm":"deterministic greedy inclusive threshold tightening on actual development reference errors",
        "globallyOptimal":false,"weightsChanged":false,"evaluationDataRead":false,
        "confidenceProbabilityCalibrated":false,"recognitionAcquired":false,"independentQualification":false,
        "activationAuthorized":false});
    let receipt_pin=write_new(&output.join("manifest.json"),&serde_json::to_vec(&receipt).map_err(|e|e.to_string())?)?;
    println!("{}",json!({"state":"development_calibrated_unaccepted","artifactSha256":artifact_pin,
        "manifestSha256":receipt_pin,"correctAccepted":good,"wrongAccepted":bad,"recognitionAcquired":false}));
    Ok(())
}
fn main(){
    let args=env::args().skip(1).collect::<Vec<_>>();
    let result=if args.len()==6{run(Path::new(&args[0]),&args[1],Path::new(&args[2]),&args[3],Path::new(&args[4]),Path::new(&args[5]))}
        else{Err("usage: control-voice-calibrate BASE_INFERENCE BASE_SHA SCORE_DIR REPORT_SHA POLICY.json NEW_OUTPUT_DIR".into())};
    if let Err(error)=result{eprintln!("{}",json!({"state":"blocked","error":error,"recognitionAcquired":false}));std::process::exit(1);}
}
#[cfg(test)]
mod tests{
    use super::*;
    fn policy()->Policy{Policy{schema:"asterion.control.temporal-development-gate-policy/1".into(),
        minimum_utterances:3,minimum_correct_accepted:2,maximum_wrong_accepted:0}}
    fn sample(m:f64,correct:bool)->Sample{Sample{features:[m,0.5,0.5,-1.0,-0.5],correct}}
    #[test]fn calibration_requires_actual_separable_development_errors(){
        // Numerical decision-feature fixtures only, not acoustic recordings.
        let rows=[sample(0.1,false),sample(0.4,true),sample(0.8,true)];
        let(t,good,bad)=select(&rows,&policy()).unwrap();
        assert_eq!((good,bad),(2,0));assert_eq!(t[0],0.4);
        let impossible=[sample(0.4,false),sample(0.4,true),sample(0.8,true)];
        assert!(select(&impossible,&policy()).is_err());
    }
}
