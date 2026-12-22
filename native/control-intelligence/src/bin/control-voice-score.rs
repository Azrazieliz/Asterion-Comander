//! Offline evaluation of a complete native temporal candidate on one exact
//! sealed held-out partition. This operator never trains, installs, signs,
//! opens a microphone or changes confidence thresholds.
use control_intelligence::voice::{offline_corpus::*,scorer::sha256,sequence::Evidence,
    temporal,temporal_artifact::{self,read_bounded}};
use serde::Deserialize;
use serde_json::{json,Value};
use std::{collections::{BTreeMap,BTreeSet},env,fs::{self,OpenOptions},io::Write,path::{Path,PathBuf},time::Instant};

#[derive(Deserialize)]
#[serde(deny_unknown_fields,rename_all="camelCase")]
struct Row{
    audio_file:PathBuf,transcript_file:PathBuf,evidence:Evidence,source_pcm_sha256:String,
    #[serde(default)] conversion_receipt_sha256:Option<String>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields,rename_all="camelCase")]
struct Manifest{
    schema:String,purpose:String,fit_plan_sha256:String,base_manifest_sha256:String,
    artifact_sha256:String,artifact_file:Option<PathBuf>,permission_manifest_sha256:String,
    rows:Vec<Row>,
}
fn policy()->Value{json!({"schema":"asterion.control.temporal-score-policy/1",
    "words":"exact Unicode tokens split on whitespace; no case or punctuation normalization",
    "characters":"exact Unicode scalar sequence, including whitespace",
    "abstention":"empty final hypothesis counted as deletions, never removed from the denominator",
    "rawCandidate":"best surviving acoustic hypothesis reported separately",
    "latency":"host native inference wall time, excludes file I/O and is not phone latency",
    "qualification":"measurements only, independent evaluator policy and signature still required"})}
fn distance<T:Eq>(reference:&[T],hypothesis:&[T])->u64{
    let mut previous=(0..=hypothesis.len()as u64).collect::<Vec<_>>();
    let mut current=vec![0;previous.len()];
    for (i,left) in reference.iter().enumerate(){
        current[0]=i as u64+1;
        for (j,right) in hypothesis.iter().enumerate(){
            current[j+1]=(previous[j+1]+1).min(current[j]+1).min(previous[j]+u64::from(left!=right));
        }
        std::mem::swap(&mut previous,&mut current);
    }
    previous[hypothesis.len()]
}
#[derive(Default)]
struct Counts{words:u64,chars:u64,word_errors:u64,char_errors:u64,raw_word_errors:u64,raw_char_errors:u64,abstentions:u64,utterances:u64,nanos:u128}
impl Counts{
    fn score(&mut self,reference:&str,raw:&str,final_text:Option<&str>,elapsed:u128)->Result<Value>{
        let reference_words=reference.split_whitespace().collect::<Vec<_>>();let reference_chars=reference.chars().collect::<Vec<_>>();
        let accepted=final_text.unwrap_or("");let words=accepted.split_whitespace().collect::<Vec<_>>();
        let chars=accepted.chars().collect::<Vec<_>>();
        let raw_words=raw.split_whitespace().collect::<Vec<_>>();let raw_chars=raw.chars().collect::<Vec<_>>();
        if reference_words.is_empty()||reference_chars.is_empty(){return Err("E_CTC_SCORE: nonempty exact reference required".into());}
        let we=distance(&reference_words,&words);let ce=distance(&reference_chars,&chars);
        let rw=distance(&reference_words,&raw_words);let rc=distance(&reference_chars,&raw_chars);
        self.words+=reference_words.len()as u64;self.chars+=reference_chars.len()as u64;
        self.word_errors+=we;self.char_errors+=ce;self.raw_word_errors+=rw;self.raw_char_errors+=rc;
        self.utterances+=1;self.abstentions+=u64::from(final_text.is_none());self.nanos+=elapsed;
        Ok(json!({"referenceWords":reference_words.len(),"referenceCharacters":reference_chars.len(),
            "wordErrors":we,"characterErrors":ce,"rawWordErrors":rw,"rawCharacterErrors":rc,
            "abstained":final_text.is_none(),"nativeInferenceWallNanos":elapsed.to_string()}))
    }
    fn report(&self)->Value{
        let rate=|errors:u64,count:u64|if count==0{Value::Null}else{json!(errors as f64/count as f64)};
        json!({"utterances":self.utterances,"referenceWords":self.words,"referenceCharacters":self.chars,
            "wordErrors":self.word_errors,"characterErrors":self.char_errors,"wordErrorRate":rate(self.word_errors,self.words),
            "characterErrorRate":rate(self.char_errors,self.chars),"rawWordErrors":self.raw_word_errors,
            "rawCharacterErrors":self.raw_char_errors,"rawWordErrorRate":rate(self.raw_word_errors,self.words),
            "rawCharacterErrorRate":rate(self.raw_char_errors,self.chars),"abstentions":self.abstentions,
            "abstentionRate":rate(self.abstentions,self.utterances),"nativeInferenceWallNanos":self.nanos.to_string()})
    }
}
impl Manifest{
    fn validate(&self,plan:&Plan,permissions:&Permissions)->Result<()> {
        if self.schema!="asterion.control.temporal-score-manifest/1"||!matches!(self.purpose.as_str(),"calibration"|"evaluation")||
            !hash(&self.artifact_sha256)||self.rows.is_empty()||permissions.schema!="asterion.control.acoustic-permissions/1"{
            return Err("E_CTC_SCORE: exact held-out scoring manifest required".into());
        }
        let excluded:BTreeMap<_,_>=plan.excluded.iter().filter(|e|e.partition==self.purpose)
            .map(|e|(e.id.as_str(),e)).collect();
        if excluded.len()!=self.rows.len(){return Err("E_CTC_SPLIT: every sealed partition recording must be scored".into());}
        let mut allowed=BTreeSet::new();
        for p in &permissions.authorized_sources{
            if !hash(&p.source_sha256)||p.permitted_use!=self.purpose||p.permission_id.is_empty()||p.source_root.is_empty(){
                return Err("E_CTC_PERMISSION: separately admitted scoring sources required".into());
            }
            allowed.insert((p.permission_id.as_str(),p.source_root.as_str(),p.source_sha256.as_str()));
        }
        let mut seen=BTreeSet::new();
        for row in &self.rows{
            let e=&row.evidence;e.validate(&self.purpose)?;
            let pinned=excluded.get(e.id.as_str()).ok_or("E_CTC_SPLIT: recording outside sealed partition")?;
            if !seen.insert(e.id.clone())||e.kind!="human"||e.start_sample!=0||
                e.source_sha256!=pinned.source_sha256||e.pcm_sha256!=pinned.pcm_sha256||
                row.source_pcm_sha256!=pinned.source_pcm_sha256||e.speaker_id!=pinned.speaker_id||e.source_group!=pinned.source_group||
                !allowed.contains(&(e.permission_id.as_str(),e.source_root.as_str(),e.source_sha256.as_str())){
                return Err("E_CTC_SPLIT: substituted held-out recording, duplicate, or absent permission".into());
            }
        }
        Ok(())
    }
}
fn write_new(path:&Path,value:&Value)->Result<String>{
    let bytes=serde_json::to_vec(value).map_err(|e|e.to_string())?;
    let mut out=OpenOptions::new().create_new(true).write(true).open(path).map_err(|e|format!("E_IO: new evaluation receipt required: {e}"))?;
    out.write_all(&bytes).and_then(|_|out.sync_all()).map_err(|e|e.to_string())?;Ok(sha256(&bytes))
}
fn run(plan_path:&Path,fit_permissions:&Path,checkpoint:&Path,checkpoint_pin:&str,
    manifest_path:&Path,permissions_path:&Path,output:&Path)->Result<()>{
    require_clean_native_build()?;
    let plan_bytes=read_bounded(plan_path,MAX_PLAN)?;let plan_pin=sha256(&plan_bytes);
    let plan:Plan=parse(&plan_bytes)?;
    let permissions:Permissions=parse(&pinned(fit_permissions,&plan.permission_manifest_sha256,MAX_PLAN)?)?;
    // Verify only fit metadata; never open a fitting WAV or reference text.
    plan.validate(&permissions)?;
    let (trainer,base)=temporal_artifact::load(checkpoint,checkpoint_pin)?;
    if base.native_inputs_sha256!=env!("CONTROL_BUILD_INPUTS_SHA256"){return Err("E_CTC_SCORE: exact native source build required".into());}
    plan.validate_resume(&trainer,&plan_pin,&plan.exclusions_pin()?)?;
    if trainer.visits!=plan.visits_total()?{return Err("E_CTC_SCORE: incomplete fit plan cannot open sealed evaluation".into());}
    let bytes=read_bounded(manifest_path,MAX_PLAN)?;let manifest_pin=sha256(&bytes);
    let manifest:Manifest=parse(&bytes)?;
    if manifest.fit_plan_sha256!=plan_pin||manifest.base_manifest_sha256!=checkpoint_pin{
        return Err("E_CTC_SCORE: changed fit or checkpoint identity".into());
    }
    let scored_permissions:Permissions=parse(&pinned(permissions_path,&manifest.permission_manifest_sha256,MAX_PLAN)?)?;
    manifest.validate(&plan,&scored_permissions)?;
    let input_root=manifest_path.canonicalize().map_err(|e|e.to_string())?.parent().ok_or("E_CTC_SCORE: manifest directory required")?.to_owned();
    let candidate=if manifest.artifact_sha256==base.inference_sha256{
        if manifest.artifact_file.is_some(){return Err("E_CTC_SCORE: redundant candidate path for exact base".into());}
        trainer.model.clone()
    }else{
        if manifest.purpose!="evaluation"{return Err("E_CTC_SCORE: calibration observes the uncalibrated fitted base only".into());}
        let path=allowed_path(&input_root,manifest.artifact_file.as_ref().ok_or("E_CTC_SCORE: exact calibrated candidate file required")?)?;
        let data=pinned(&path,&manifest.artifact_sha256,temporal_artifact::MAX_MODEL)?;
        let model=temporal_artifact::decode_model(&data,&manifest.artifact_sha256)?;
        let gate=model.spec.confidence_gate.as_ref().ok_or("E_CTC_SCORE: changed candidate lacks separate calibration binding")?;
        let mut profile=model.spec.clone();profile.confidence_gate=None;
        if gate.base_artifact_sha256!=base.inference_sha256||profile!=trainer.model.spec||
            model.training_updates!=trainer.model.training_updates||model.evidence_sha256!=trainer.model.evidence_sha256||
            model.parameters()!=trainer.model.parameters(){
            return Err("E_CTC_SCORE: evaluation candidate differs from the exact fitted base beyond its rejection policy".into());
        }
        model
    };
    fs::create_dir(output).map_err(|e|format!("E_IO: new held-out run directory required: {e}"))?;
    let policy=policy();let policy_pin=sha256(&serde_json::to_vec(&policy).map_err(|e|e.to_string())?);
    let start=json!({"schema":"asterion.control.temporal-score-run/1","purpose":manifest.purpose,"fitPlanSha256":plan_pin,
        "baseManifestSha256":checkpoint_pin,"artifactSha256":manifest.artifact_sha256,"scoreManifestSha256":manifest_pin,
        "evaluationPolicySha256":policy_pin,"policy":policy,"nativeInputsSha256":env!("CONTROL_BUILD_INPUTS_SHA256"),
        "trainingEvidenceSha256":candidate.evidence_sha256,"expectedUtterances":manifest.rows.len(),
        "sourceRightsIndependentlyVerified":false,"recognitionAcquired":false});
    let start_pin=write_new(&output.join("run.json"),&start)?;
    let mut counts=Counts::default();let mut receipts=Vec::new();
    for (i,row) in manifest.rows.iter().enumerate(){
        let e=&row.evidence;let (pcm,transcript)=load_original(&input_root,&row.audio_file,&row.transcript_file,
            candidate.spec.audio_profile,&e.source_sha256,&row.source_pcm_sha256,&e.transcript_sha256)?;
        if candidate.spec.audio_profile.is_original(){
            if e.pcm_sha256!=row.source_pcm_sha256||e.end_sample!=pcm.len()as u64||row.conversion_receipt_sha256.is_some(){
                return Err("E_CTC_SCORE: original PCM extent or identity changed".into());
            }
        }else if row.conversion_receipt_sha256.as_ref().is_none_or(|pin|!hash(pin)){
            return Err("E_CTC_SCORE: separately pinned source conversion receipt required".into());
        }
        let began=Instant::now();
        let inference=temporal::infer_source_pcm(&candidate,&pcm,2048,false)?;
        let elapsed=began.elapsed().as_nanos();
        if !candidate.spec.audio_profile.is_original(){
            if inference["conversionReceiptSha256"]!=json!(row.conversion_receipt_sha256)||
                inference["sourceConversion"]["analysisPcmSha256"]!=e.pcm_sha256||
                inference["sourceConversion"]["clock"]["analysisSamples"].as_u64()!=Some(e.end_sample){
                return Err("E_CTC_SCORE: derived analysis source identity changed".into());
            }
        }
        if inference["recognitionAcquired"]!=false{return Err("E_CTC_SCORE: candidate cannot assert acceptance".into());}
        let raw=inference["bestHypothesis"].as_str().ok_or("E_CTC_SCORE: missing actual acoustic candidate")?;
        let final_text=inference["finalHypothesis"].as_str();
        let measured=counts.score(&transcript,raw,final_text,elapsed)?;
        let mut row_receipt=json!({"schema":"asterion.control.temporal-utterance-score/1","runSha256":start_pin,
            "id":e.id,"sourceSha256":e.source_sha256,"transcriptSha256":e.transcript_sha256,
            "measurements":measured,"abstention":inference["abstention"],"nativeRecognitionAcquired":false});
        // Only calibration consumers get decision features. Evaluation
        // does not expose gold references or per-row tuning features.
        if manifest.purpose=="calibration"{
            row_receipt["developmentDecisionFeatures"]=inference["decisionFeatures"].clone();
            row_receipt["candidateEligible"]=inference["candidateEligible"].clone();
        }
        receipts.push(write_new(&output.join(format!("row-{i:08}.json")),&row_receipt)?);
    }
    let report=json!({"schema":"asterion.control.temporal-score-report/1","runSha256":start_pin,
        "purpose":manifest.purpose,"artifactSha256":manifest.artifact_sha256,"fitPlanSha256":plan_pin,
        "baseManifestSha256":checkpoint_pin,"scoreManifestSha256":manifest_pin,"evaluationPolicySha256":policy_pin,
        "nativeInputsSha256":env!("CONTROL_BUILD_INPUTS_SHA256"),"rowReceipts":receipts,
        "measurements":counts.report(),"completePartition":true,"independentlyQualified":false,
        "recognitionAcquired":false,"activationAuthorized":false});
    // Manifest-last result: interrupted runs cannot be mistaken for a full score.
    let pin=write_new(&output.join("report.json"),&report)?;
    println!("{}",json!({"state":"measured_unaccepted","reportSha256":pin,"measurements":report["measurements"],
        "completePartition":true,"recognitionAcquired":false,"independentlyQualified":false}));
    Ok(())
}
fn main(){
    let args=env::args().skip(1).collect::<Vec<_>>();
    let result=if args.len()==7{run(Path::new(&args[0]),Path::new(&args[1]),Path::new(&args[2]),&args[3],
        Path::new(&args[4]),Path::new(&args[5]),Path::new(&args[6]))}
        else{Err("usage: control-voice-score FIT_PLAN FIT_PERMISSIONS CHECKPOINT CHECKPOINT_SHA SCORE_MANIFEST SCORE_PERMISSIONS NEW_OUTPUT_DIR".into())};
    if let Err(error)=result{eprintln!("{}",json!({"state":"blocked","error":error,"recognitionAcquired":false}));std::process::exit(1);}
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test] fn exact_error_accounting_includes_abstention(){
        let mut counts=Counts::default();
        counts.score("one two","one ten",Some("one ten"),100).unwrap();
        counts.score("three four","three four",None,200).unwrap();
        let report=counts.report();
        assert_eq!(report["referenceWords"],4);assert_eq!(report["wordErrors"],3);
        assert_eq!(report["rawWordErrors"],1);assert_eq!(report["wordErrorRate"],0.75);assert_eq!(report["abstentions"],1);
        assert_eq!(distance(&['é','a'],&['e','a','b']),2);
    }
}
