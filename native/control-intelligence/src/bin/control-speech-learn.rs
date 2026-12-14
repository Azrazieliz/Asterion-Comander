//! Dedicated local acoustic learner. No JNI/public voice size expansion,
//! microphone access, signing authority or production activation.
use control_intelligence::voice::{temporal::{self,Spec,Trainer},temporal_artifact as artifact,temporal_evidence::{TemporalEvidence,TemporalRecording},temporal_confidence::Gate,source_profile::{self,Profile},scorer::sha256};
use serde_json::{json,Value};
use std::{path::Path,fs::{self,OpenOptions},io::Write};
fn pcm_from(path:&Path,profile:Profile)->Result<Vec<i16>,String>{
    let raw=artifact::read_bounded(path,profile.max_scalar_samples()*2)?;
    if raw.len()%2!=0{return Err("E_CTC_INPUT: exact little-endian PCM16 required".into());}
    Ok(raw.chunks_exact(2).map(|p|i16::from_le_bytes(p.try_into().unwrap())).collect())
}
fn new_file(path:&Path,bytes:&[u8])->Result<(),String>{
    let mut f=OpenOptions::new().create_new(true).write(true).open(path).map_err(|e|e.to_string())?;
    f.write_all(bytes).and_then(|_|f.sync_all()).map_err(|e|e.to_string())
}
fn run(args:&[String])->Result<Value,String>{
    match args.first().map(String::as_str){
        Some("profile") if args.len()==1=>Ok(json!({"contract":temporal::contract(),"buildRevision":env!("CONTROL_BUILD_REVISION"),
            "buildTree":env!("CONTROL_BUILD_TREE"),"nativeInputsSha256":env!("CONTROL_BUILD_INPUTS_SHA256"),
            "sourceDirty":env!("CONTROL_BUILD_DIRTY"),"explicitSourcePin":env!("CONTROL_BUILD_EXPLICIT_PIN"),"recognitionAcquired":false})),
        Some("init") if args.len()==5=>{
            let spec:Spec=serde_json::from_slice(&artifact::read_bounded(Path::new(&args[1]),64*1024)?).map_err(|e|e.to_string())?;
            let t=Trainer::new(spec,args[2].clone(),args[3].clone())?;
            artifact::save(Path::new(&args[4]),&t,None,&json!({"state":"uninitialized_unaccepted"}))
        },
        Some("extend") if args.len()==7=>{
            let(t,m)=artifact::load(Path::new(&args[1]),&args[2])?;
            if m.native_inputs_sha256!=env!("CONTROL_BUILD_INPUTS_SHA256"){return Err("E_ACOUSTIC_PROFILE: native source differs; no implicit migration".into());}
            let spec:Spec=serde_json::from_slice(&artifact::read_bounded(Path::new(&args[3]),64*1024)?).map_err(|e|e.to_string())?;
            let(next,receipt)=t.extend_plan(spec,args[4].clone(),args[5].clone())?;
            artifact::save(Path::new(&args[6]),&next,Some(args[2].clone()),&receipt)
        },
        Some("inspect-checkpoint") if args.len()==3=>{
            let(t,m)=artifact::load(Path::new(&args[1]),&args[2])?;
            Ok(json!({"manifest":m,"spec":t.model.spec,"outputBirthUpdates":t.output_birth(),"recognitionAcquired":false}))
        },
        Some("fit") if args.len()==6=>{
            let(mut t,m)=artifact::load(Path::new(&args[1]),&args[2])?;
            if m.native_inputs_sha256!=env!("CONTROL_BUILD_INPUTS_SHA256"){return Err("E_ACOUSTIC_PROFILE: incompatible native continuation; explicit migration required".into());}
            let rows:Vec<TemporalRecording>=serde_json::from_slice(&artifact::read_bounded(Path::new(&args[3]),32*1024*1024)?).map_err(|e|e.to_string())?;
            let rate=args[4].parse::<f64>().map_err(|_|"E_TYPE: learning rate")?;
            let receipt=t.fit_source_batch(rows,rate)?;
            artifact::save(Path::new(&args[5]),&t,Some(args[2].clone()),&receipt)
        },
        Some("fit-source") if args.len()==6=>{
            #[derive(serde::Deserialize)]
            #[serde(deny_unknown_fields,rename_all="camelCase")]
            struct Row{evidence:TemporalEvidence,pcm_path:String,transcript:String}
            let(mut t,m)=artifact::load(Path::new(&args[1]),&args[2])?;
            if m.native_inputs_sha256!=env!("CONTROL_BUILD_INPUTS_SHA256"){return Err("E_ACOUSTIC_PROFILE: incompatible native continuation".into());}
            let refs:Vec<Row>=serde_json::from_slice(&artifact::read_bounded(Path::new(&args[3]),1024*1024)?).map_err(|e|e.to_string())?;
            if refs.is_empty()||refs.len()>8{return Err("E_RESOURCE: bounded source batch required".into());}
            let mut rows=Vec::new();let mut source_scalars=0usize;
            for row in refs{let pcm=pcm_from(Path::new(&row.pcm_path),t.model.spec.audio_profile)?;
                source_scalars=source_scalars.checked_add(pcm.len()).filter(|n|*n<=12_000_000).ok_or("E_RESOURCE: aggregate source batch bound")?;
                rows.push(TemporalRecording{evidence:row.evidence,pcm,transcript:row.transcript});}
            let rate=args[4].parse::<f64>().map_err(|_|"E_TYPE: learning rate")?;
            let receipt=t.fit_source_batch(rows,rate)?;
            artifact::save(Path::new(&args[5]),&t,Some(args[2].clone()),&receipt)
        },
        Some("convert") if args.len()==6=>{
            let profile=Profile::from_id(&args[1])?;
            let pcm=pcm_from(Path::new(&args[2]),profile)?;
            let chunk=args[4].parse::<usize>().map_err(|_|"E_TYPE: source chunk frames")?;
            let result=source_profile::convert(profile,&pcm,chunk,false)?;
            if result.receipt.source_pcm_sha256!=args[3]{return Err("E_CTC_EVIDENCE: source PCM pin mismatch".into());}
            let path=Path::new(&args[5]);fs::create_dir(path).map_err(|e|e.to_string())?;
            let raw:Vec<u8>=result.pcm.iter().flat_map(|x|x.to_le_bytes()).collect();
            new_file(&path.join("analysis.pcm"),&raw)?;
            let digest=result.receipt.digest()?;
            new_file(&path.join("conversion.json"),&serde_json::to_vec(&result.receipt).map_err(|e|e.to_string())?)?;
            Ok(json!({"receipt":result.receipt,"conversionReceiptSha256":digest,"recognitionAcquired":false}))
        },
        Some("calibrate") if args.len()==6=>{
            let base=artifact::decode_model(&artifact::read_bounded(Path::new(&args[1]),artifact::MAX_MODEL)?,&args[2])?;
            let raw=artifact::read_bounded(Path::new(&args[3]),64*1024)?;
            if sha256(&raw)!=args[4]{return Err("E_CTC_CALIBRATION: gate bytes changed".into());}
            let gate:Gate=serde_json::from_slice(&raw).map_err(|e|e.to_string())?;
            let model=base.with_gate(gate,&args[2])?;let bytes=artifact::inference_bytes(&model)?;let pin=sha256(&bytes);
            let dir=Path::new(&args[5]);fs::create_dir(dir).map_err(|e|e.to_string())?;
            new_file(&dir.join("inference.bin"),&bytes)?;
            let receipt=json!({"schema":"asterion.control.temporal-calibrated-artifact/1","baseArtifactSha256":args[2],
                "artifactSha256":pin,"gateSha256":args[4],"nativeInputsSha256":env!("CONTROL_BUILD_INPUTS_SHA256"),
                "weightsUnchanged":true,"recognitionAcquired":false});
            new_file(&dir.join("calibration.json"),&serde_json::to_vec(&receipt).map_err(|e|e.to_string())?)?;Ok(receipt)
        },
        Some("verify-calibration") if args.len()==5=>{
            let base=artifact::decode_model(&artifact::read_bounded(Path::new(&args[1]),artifact::MAX_MODEL)?,&args[2])?;
            let calibrated=artifact::decode_model(&artifact::read_bounded(Path::new(&args[3]),artifact::MAX_MODEL)?,&args[4])?;
            let gate=calibrated.spec.confidence_gate.clone().ok_or("E_CTC_CALIBRATION: no bound gate")?;
            let expected=base.with_gate(gate.clone(),&args[2])?;
            if expected.spec!=calibrated.spec||expected.parameters().iter().zip(calibrated.parameters()).any(|(a,b)|a.to_bits()!=b.to_bits())
                ||expected.evidence_sha256!=calibrated.evidence_sha256||expected.training_updates!=calibrated.training_updates{
                return Err("E_CTC_CALIBRATION: learning state or numerical profile changed".into());
            }
            Ok(json!({"baseArtifactSha256":args[2],"artifactSha256":args[4],"gate":gate,"weightsUnchanged":true,"recognitionAcquired":false}))
        },
        Some("describe") if args.len()==3=>{
            let bytes=artifact::read_bounded(Path::new(&args[1]),artifact::MAX_MODEL)?;
            let model=artifact::decode_model(&bytes,&args[2])?;
            let digest=|value:&Value|->Result<String,String>{Ok(sha256(&serde_json::to_vec(value).map_err(|e|e.to_string())?))};
            // Spec hash uses the serialized struct byte order used by admission, not a Value map.
            Ok(json!({"artifactSha256":args[2],"language":model.spec.language,"trainingUpdates":model.training_updates,
                "audioProfile":model.spec.audio_profile.id(),"sourceProfileContract":model.spec.audio_profile.contract(),"spec":model.spec,"specSha256":sha256(&serde_json::to_vec(&model.spec).map_err(|e|e.to_string())?),
                "vocabularySha256":sha256(&serde_json::to_vec(&model.spec.vocabulary).map_err(|e|e.to_string())?),
                "temporalContractSha256":digest(&temporal::contract())?,"evidenceSha256":model.evidence_sha256,
                "nativeInputsSha256":env!("CONTROL_BUILD_INPUTS_SHA256"),"recognitionAcquired":false}))
        },
        Some("infer") if args.len()==5||args.len()==6=>{
            let bytes=artifact::read_bounded(Path::new(&args[1]),artifact::MAX_MODEL)?;
            let model=artifact::decode_model(&bytes,&args[2])?;
            if model.training_updates==0{return Err("E_UNQUALIFIED: no learned state in selected artifact".into());}
            let profile=model.spec.audio_profile;
            let pcm=pcm_from(Path::new(&args[3]),profile)?;
            let chunk=args[4].parse::<usize>().map_err(|_|"E_TYPE: chunk size")?;
            let start=std::time::Instant::now();
            let truncated=match args.get(5).map(String::as_str){None|Some("complete")=>false,Some("truncated")=>true,_=>return Err("E_TYPE: explicit complete or truncated endpoint".into())};
            let mut out=temporal::infer_source_pcm(&model,&pcm,chunk,truncated)?;
            let raw:Vec<u8>=pcm.iter().flat_map(|x|x.to_le_bytes()).collect();
            out["artifactSha256"]=json!(args[2]);out["pcmSha256"]=json!(sha256(&raw));out["observedSamples"]=json!(pcm.len()/profile.channels()as usize);
            out["audioProfile"]=json!(profile.id());
            out["elapsedMicros"]=json!(u64::try_from(start.elapsed().as_micros()).unwrap_or(u64::MAX));
            Ok(out)
        },
        _=>Err("usage: control-speech-learn profile | init SPEC.json PLAN_SHA EXCLUSIONS_SHA NEW_DIR | extend PRIOR_DIR MANIFEST_SHA SPEC.json NEW_PLAN_SHA EXCLUSIONS_SHA NEW_DIR | inspect-checkpoint DIR MANIFEST_SHA | fit PRIOR_DIR MANIFEST_SHA PRIVATE_BATCH.json RATE NEW_DIR | fit-source PRIOR_DIR MANIFEST_SHA SOURCE_REFS.json RATE NEW_DIR | convert PROFILE SOURCE.pcm SOURCE_SHA CHUNK_FRAMES NEW_DIR | calibrate BASE SHA GATE_JSON GATE_SHA NEW_DIR | verify-calibration BASE SHA CALIBRATED SHA | describe INFERENCE.bin SHA | infer INFERENCE.bin SHA PRIVATE_PCM16LE CHUNK_SAMPLES [complete|truncated]".into()),
    }
}
fn main(){
    let args:Vec<_>=std::env::args().skip(1).collect();
    match run(&args){Ok(v)=>println!("{v}"),Err(e)=>{eprintln!("{}",json!({"error":e,"recognitionAcquired":false}));std::process::exit(2);}}
}
